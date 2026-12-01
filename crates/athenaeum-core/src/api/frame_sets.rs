//! Frame-set workflows shared by both transports.
//!
//! Single source of truth for `auto_generate_frame_sets`: the Tauri command
//! (`commands/frame_sets.rs`) and the Axum route (`routes/frame_sets.rs`) are
//! thin delegations onto the function below. The body is carried over verbatim
//! from the pre-move Tauri copy — only the error adaptation
//! (`map_err(|e| e.to_string())` → `?` on `anyhow::Result`) and the now-injected
//! `emitter` differ.

use anyhow::{anyhow, Result};

use crate::api::ApiError;
use crate::db::{self};
use crate::events::ProgressEmitter;
use crate::models::{FindNewFramesResult, MergeReport, SplitSelection};
use crate::services::ServiceContext;
use crate::sessions::{ReconcileOutcome, RederiveSummary};
use rusqlite::{Connection, OptionalExtension};
use std::collections::HashSet;
use std::sync::Arc;

/// A frame set's own center in degrees, parsed from its stored
/// `objctra`/`objctdec` — the derivation `auto_generate_frame_sets` uses for
/// its `project-set-match` hook right after creating a set, extracted (Task
/// 7) so a caller with just a set id (not fresh clustering metadata) can
/// compute the same thing. `None` when the set doesn't exist or has no
/// usable center coordinates — never an error, same as
/// `record_project_link_intent`'s own read of these two columns.
pub fn frame_set_center_deg(conn: &Connection, frames_set_id: i64) -> Result<Option<(f64, f64)>> {
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT objctra, objctdec FROM frames_set WHERE id = ?1",
            [frames_set_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let Some((Some(ra_str), Some(dec_str))) = row else {
        return Ok(None);
    };
    Ok(
        match (
            crate::coordinates::parse_ra_sexagesimal(&ra_str),
            crate::coordinates::parse_dec_sexagesimal(&dec_str),
        ) {
            (Ok(ra), Ok(dec)) => Some((ra, dec)),
            _ => None,
        },
    )
}

/// `is_custom` of a frame set, or an error naming the id when there is no
/// such set.
fn frame_set_is_custom(conn: &Connection, frames_set_id: i64) -> Result<bool> {
    let flag: Option<i64> = conn
        .query_row(
            "SELECT is_custom FROM frames_set WHERE id = ?1",
            [frames_set_id],
            |row| row.get(0),
        )
        .optional()?;
    flag.map(|v| v != 0)
        .ok_or_else(|| anyhow!("frame set {frames_set_id} not found"))
}

/// Recompute the set's aggregate metadata from its (re-derived) membership.
fn refresh_frame_set_metadata(
    conn: &Connection,
    frames_set_id: i64,
    is_custom: bool,
) -> Result<()> {
    let m = crate::frames_set_metadata::calculate_metadata_for_frame_set(frames_set_id, conn)?;
    db::update_frames_set_metadata(
        conn,
        frames_set_id,
        m.date_obs_start.as_deref(),
        m.date_obs_end.as_deref(),
        m.objctra.as_deref(),
        m.objctdec.as_deref(),
        m.total_exp_time,
        is_custom,
        m.avg_rotation,
        m.min_rotation,
        m.max_rotation,
    )?;
    Ok(())
}

/// A frame set's center and rotation after "refresh coordinates".
#[derive(Debug, Clone, serde::Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct FrameSetPointingUpdate {
    pub objctra: Option<String>,
    pub objctdec: Option<String>,
    pub avg_rotation: Option<f64>,
    pub min_rotation: Option<f64>,
    pub max_rotation: Option<f64>,
    /// Lights the values were taken from.
    pub lights_used: u32,
    /// True when those lights are all plate-solved by Athenaeum.
    pub solved: bool,
}

/// Recompute a frame set's center and rotation from its lights by the one
/// rule (`frames_set_metadata::set_pointing`: Black Hole lights left out,
/// Athenaeum-solved lights preferred) and store them. Nights, sessions,
/// dates and hours are untouched.
pub fn recompute_frame_set_coordinates(
    ctx: &ServiceContext,
    frames_set_id: i64,
) -> Result<FrameSetPointingUpdate> {
    let db = ctx
        .db
        .get()
        .ok_or_else(|| anyhow!("Database not initialized"))?;
    let conn = db.conn();
    let m = crate::frames_set_metadata::calculate_metadata_for_frame_set(frames_set_id, &conn)?;
    let updated = db::update_frames_set_pointing(
        &conn,
        frames_set_id,
        m.objctra.as_deref(),
        m.objctdec.as_deref(),
        m.avg_rotation,
        m.min_rotation,
        m.max_rotation,
    )?;
    if updated == 0 {
        return Err(anyhow!("frame set {frames_set_id} not found"));
    }
    tracing::info!(
        frame_set_id = frames_set_id,
        count = m.pointing_frames,
        solved_only = m.pointing_solved,
        "frame set coordinates recomputed"
    );
    Ok(FrameSetPointingUpdate {
        objctra: m.objctra,
        objctdec: m.objctdec,
        avg_rotation: m.avg_rotation,
        min_rotation: m.min_rotation,
        max_rotation: m.max_rotation,
        lights_used: m.pointing_frames as u32,
        solved: m.pointing_solved,
    })
}

/// Re-derive one frame set's nights and sessions from its member frames and
/// refresh its aggregate metadata — the manual "Recalculate nights" action,
/// which repairs a set an older merge left with one night stored as two rows.
pub fn recalculate_frame_set_nights(
    ctx: &ServiceContext,
    frames_set_id: i64,
) -> Result<RederiveSummary> {
    let db = ctx
        .db
        .get()
        .ok_or_else(|| anyhow!("Database not initialized"))?;
    let mut conn = db.conn();
    let gap_hours = ctx
        .settings
        .get_session_gap_threshold_hours(&conn)
        .unwrap_or(6.0);
    let tx = conn.transaction()?;
    let is_custom = frame_set_is_custom(&tx, frames_set_id)?;
    let summary = crate::sessions::rederive_for_frame_set(&tx, frames_set_id, &[], gap_hours)?;
    refresh_frame_set_metadata(&tx, frames_set_id, is_custom)?;
    tx.commit()?;
    Ok(summary)
}

/// Result of [`reconcile_frame_set_nights`]. `nights`/`sessions` are only
/// meaningful when `changed` is `true` — an unchanged reconcile recomputed
/// nothing worth reporting and leaves them at `0`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct ReconcileSummary {
    pub changed: bool,
    pub nights: usize,
    pub sessions: usize,
}

/// Cheap, idempotent nights/sessions check meant to run on every frame-set
/// page open — unlike [`recalculate_frame_set_nights`], which always
/// rewrites (and so always mints a fresh `sessions.uuid` per session, since
/// `sessions` is a UUID table), this only writes when the stored rows
/// actually disagree with a fresh derivation
/// ([`crate::sessions::reconcile_for_frame_set`]).
///
/// Skips archived sets outright — an archived set's membership is frozen,
/// so there is nothing to reconcile, and its members are never read.
pub fn reconcile_frame_set_nights(
    ctx: &ServiceContext,
    frames_set_id: i64,
) -> Result<ReconcileSummary> {
    let db = ctx
        .db
        .get()
        .ok_or_else(|| anyhow!("Database not initialized"))?;
    let mut conn = db.conn();

    let archived_at: Option<String> = conn
        .query_row(
            "SELECT archived_at FROM frames_set WHERE id = ?1",
            [frames_set_id],
            |row| row.get(0),
        )
        .optional()?
        .ok_or_else(|| anyhow!("frame set {frames_set_id} not found"))?;
    if archived_at.is_some() {
        tracing::debug!(frames_set_id, "nights unchanged");
        return Ok(ReconcileSummary {
            changed: false,
            nights: 0,
            sessions: 0,
        });
    }

    let gap_hours = ctx
        .settings
        .get_session_gap_threshold_hours(&conn)
        .unwrap_or(6.0);
    let tx = conn.transaction()?;
    let outcome = crate::sessions::reconcile_for_frame_set(&tx, frames_set_id, gap_hours)?;
    let summary = match outcome {
        ReconcileOutcome::Unchanged => {
            tx.commit()?;
            tracing::debug!(frames_set_id, "nights unchanged");
            return Ok(ReconcileSummary {
                changed: false,
                nights: 0,
                sessions: 0,
            });
        }
        ReconcileOutcome::Rewritten(summary) => summary,
    };
    let is_custom = frame_set_is_custom(&tx, frames_set_id)?;
    refresh_frame_set_metadata(&tx, frames_set_id, is_custom)?;
    tx.commit()?;
    tracing::info!(
        frames_set_id,
        nights = summary.nights,
        sessions = summary.sessions,
        "nights reconciled"
    );
    Ok(ReconcileSummary {
        changed: true,
        nights: summary.nights,
        sessions: summary.sessions,
    })
}

/// Merge `source_id` into `target_id`: every source night moves over, the
/// target's nights and sessions are re-derived from the union of both
/// memberships (a night is derived data — recomputed, never stitched by
/// date + overlap, which stored one night as two rows), the target's
/// metadata is refreshed and marked custom, and the source set is deleted.
/// One transaction; the same body serves both transports.
pub fn merge_frame_sets(ctx: &ServiceContext, source_id: i64, target_id: i64) -> Result<()> {
    if source_id == target_id {
        return Err(anyhow!("Cannot merge a frame set into itself"));
    }
    let db = ctx
        .db
        .get()
        .ok_or_else(|| anyhow!("Database not initialized"))?;
    let mut conn = db.conn();
    let gap_hours = ctx
        .settings
        .get_session_gap_threshold_hours(&conn)
        .unwrap_or(6.0);
    let tx = conn.transaction()?;
    frame_set_is_custom(&tx, source_id)?;
    frame_set_is_custom(&tx, target_id)?;
    tracing::info!(source_id, target_id, "merging frame sets");

    for night in db::get_imaging_nights_for_set(&tx, source_id)? {
        let night_id = night.id.ok_or_else(|| anyhow!("source night has no id"))?;
        db::reassign_imaging_night_to_frame_set(&tx, night_id, target_id)?;
    }
    let summary = crate::sessions::rederive_for_frame_set(&tx, target_id, &[], gap_hours)?;
    refresh_frame_set_metadata(&tx, target_id, true)?;
    db::delete_frames_set(&tx, source_id)?;
    tx.commit()?;
    tracing::info!(
        source_id,
        target_id,
        frames = summary.frames,
        nights = summary.nights,
        "merge completed"
    );
    Ok(())
}

/// Outcome of one auto-generate run.
///
/// Serialized straight to the frontend by BOTH transports. There is deliberately
/// no `#[serde(rename_all = "camelCase")]`: the wire shape is snake_case, which
/// is what `src/types/helpers.ts::AutoGenerateResult` mirrors. Do not "fix" the
/// casing — it would silently break the Objects page.
#[derive(serde::Serialize)]
pub struct AutoGenerateResult {
    pub sets_created: usize,
    pub frames_clustered: usize,
    pub frames_excluded: usize,
    pub frames_already_in_sets: usize,
    pub exclusion_reasons: Vec<String>,
}

/// Cluster every not-yet-grouped LIGHT frame into frame sets, persisting the
/// excluded ones, detecting imaging nights/sessions per new set, and emitting a
/// `project-set-match` suggestion for any set whose center falls inside one of
/// my collaboration projects.
///
/// `_project_id` is accepted for API compatibility and ignored — frame sets are
/// global (CLAUDE.md); `db::get_light_frames_for_project` ignores it too.
/// `threshold_deg` overrides the persisted grouping threshold when supplied.
pub fn auto_generate_frame_sets(
    ctx: &ServiceContext,
    _project_id: Option<i64>,
    threshold_deg: Option<f64>,
    emitter: &dyn ProgressEmitter,
) -> Result<AutoGenerateResult> {
    let db = ctx
        .db
        .get()
        .ok_or_else(|| anyhow!("Database not initialized"))?;
    let conn = db.conn();

    // Use provided threshold or get from settings
    let threshold_deg = if let Some(custom_threshold) = threshold_deg {
        custom_threshold
    } else {
        ctx.settings.get_grouping_threshold_deg(&conn)?
    };

    // Fetch all LIGHT frames
    let all_frames = db::get_light_frames_for_project(&conn, _project_id.unwrap_or(1))?;

    // Get all frame IDs that are already in any set
    let existing_member_ids = db::get_all_frames_set_member_ids(&conn)?;
    let existing_members_set: std::collections::HashSet<i64> =
        existing_member_ids.into_iter().collect();

    // Filter out frames that are already in sets
    let mut frames_already_in_sets = 0;
    let frames: Vec<(i64, crate::models::Frame)> = all_frames
        .into_iter()
        .filter(|(_, frame)| {
            if let Some(frame_id) = frame.id {
                if existing_members_set.contains(&frame_id) {
                    frames_already_in_sets += 1;
                    return false;
                }
            }
            true
        })
        .collect();

    if frames.is_empty() {
        return Ok(AutoGenerateResult {
            sets_created: 0,
            frames_clustered: 0,
            frames_excluded: 0,
            frames_already_in_sets,
            exclusion_reasons: Vec::new(),
        });
    }

    // Run clustering
    let (clusters, excluded) = crate::clustering::auto_generate_frame_sets(frames, threshold_deg)?;

    // Persist excluded frames to DB (clear old, insert new)
    db::clear_excluded_frames(&conn)?;
    if !excluded.is_empty() {
        db::insert_excluded_frames(&conn, &excluded)?;
    }

    // Create frame sets in a transaction
    let mut sets_created = 0;
    let mut frames_clustered = 0;

    // Get session gap threshold from settings
    let gap_threshold_hours: f64 = ctx
        .settings
        .get_session_gap_threshold_hours(&conn)
        .unwrap_or(6.0);

    for cluster in clusters {
        // Calculate metadata from cluster frames
        let metadata = crate::frames_set_metadata::calculate_metadata_from_frame_ids(
            &cluster.member_frame_ids,
            &conn,
        )?;

        // Create frames_set
        let set_id = db::create_frames_set(
            &conn,
            cluster.name.as_deref(),
            false, // is_custom = false for auto-generated sets
            metadata.date_obs_start.as_deref(),
            metadata.date_obs_end.as_deref(),
            metadata.objctra.as_deref(),
            metadata.objctdec.as_deref(),
            metadata.total_exp_time,
            metadata.avg_rotation,
            metadata.min_rotation,
            metadata.max_rotation,
        )?;

        // Collaboration: suggest linking a new set whose center falls inside one
        // of my projects' target radius (spec §7 join-first-shoot-later; never
        // auto-link — the notification is a suggestion). A center-read failure
        // (a corrupt objctra/objctdec, a DB hiccup) must never abort clustering
        // for every REMAINING cluster in this batch — sweep item 7: warn and
        // skip the suggestion for this one set, same fail-open shape as the
        // `find_matching_projects` arm right below it.
        match frame_set_center_deg(&conn, set_id) {
            Ok(Some((ra, dec))) => {
                match crate::api::collab::find_matching_projects(&conn, ra, dec, set_id) {
                    Ok(matches) if !matches.is_empty() => {
                        crate::events::emit_event(
                            emitter,
                            "project-set-match",
                            &crate::api::collab::ProjectSetMatchEvent {
                                frames_set_id: set_id,
                                set_name: cluster.name.clone(),
                                matches,
                            },
                        );
                    }
                    Ok(_) => {}
                    Err(err) => {
                        tracing::warn!(set_id, error = %format!("{err:#}"), "project match check failed")
                    }
                }
            }
            Ok(None) => {}
            Err(err) => {
                tracing::warn!(set_id, error = %format!("{err:#}"), "frame set center read failed; skipping the collab set-match suggestion for this set");
            }
        }

        // Get frames for session detection
        let frames = db::get_frames_with_files_by_ids(&conn, &cluster.member_frame_ids)?;

        // Detect sessions
        let detected_nights = crate::sessions::detect_sessions(frames, gap_threshold_hours)?;

        // Create imaging nights and sessions
        for night in detected_nights {
            let night_id =
                db::create_imaging_night(&conn, set_id, &night.start_time, &night.end_time)?;

            for session in night.sessions {
                let session_id = db::create_session(
                    &conn,
                    night_id,
                    &session.instrume,
                    session.frame_ids.len() as i32,
                    session.total_exp_time,
                )?;

                db::insert_session_members(&conn, session_id, &session.frame_ids)?;
            }
        }

        sets_created += 1;
        frames_clustered += cluster.member_frame_ids.len();
    }

    Ok(AutoGenerateResult {
        sets_created,
        frames_clustered,
        frames_excluded: excluded.len(),
        frames_already_in_sets,
        exclusion_reasons: excluded.into_iter().map(|(_, reason)| reason).collect(),
    })
}

/// Spec 2026-09-28 §6.1 (F5): the user's word that the set's lights are
/// calibrated by an external tool. Refuses a zipped set (its files are not
/// on disk to seed). Marks the set dirty for auto-publish.
pub fn set_frame_set_attestation(
    ctx: &ServiceContext,
    frames_set_id: i64,
    attested: bool,
) -> Result<(), ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    let zipped: Option<Option<String>> = conn
        .query_row(
            "SELECT archived_at FROM frames_set WHERE id = ?1",
            [frames_set_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| ApiError::Internal(format!("read frames_set: {e}")))?;
    match zipped {
        None => {
            tracing::warn!(frames_set_id, "attestation refused: no such set");
            return Err(ApiError::NotFound(format!(
                "frame set {frames_set_id} not found"
            )));
        }
        Some(Some(_)) => {
            tracing::warn!(frames_set_id, "attestation refused: the set is zipped");
            return Err(ApiError::Invalid(
                "This set is zipped — unarchive it before attesting its calibration.".into(),
            ));
        }
        Some(None) => {}
    }
    crate::db::collab::set_frames_set_attestation(&conn, frames_set_id, attested)
        .map_err(|e| ApiError::Internal(format!("write attestation: {e:#}")))?;
    tracing::info!(frames_set_id, attested, "frame set attestation set");
    #[cfg(all(feature = "render", feature = "solver"))]
    crate::api::collab_autopublish::request_auto_publish_for_sets(&[frames_set_id]);
    Ok(())
}

/// `Internal` error with the "Failed to <what>: <cause>" text both hosts show.
fn failed<E: std::fmt::Display>(what: &'static str) -> impl FnOnce(E) -> ApiError {
    move |e| ApiError::Internal(format!("Failed to {what}: {e}"))
}

/// The ids sorted ascending with repeats removed.
fn sorted_unique(mut ids: Vec<i64>) -> Vec<i64> {
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Refuse a split selection (`kind` = "night", "session" or "frame") that holds
/// an id outside the source set, or that is the whole source set. `ids` is
/// de-duplicated.
fn check_selection_inside(
    kind: &str,
    ids: &[i64],
    source: &HashSet<i64>,
    source_set_id: i64,
) -> Result<(), ApiError> {
    if let Some(id) = ids.iter().find(|id| !source.contains(id)) {
        tracing::warn!(source_set_id, "split refused: selection not in the source set");
        return Err(ApiError::Invalid(format!(
            "Cannot split: {kind} {id} is not in this frame set"
        )));
    }
    if ids.len() >= source.len() {
        tracing::warn!(source_set_id, "split refused: selection would empty the source set");
        return Err(ApiError::Invalid(
            "Cannot split: operation would leave the source frame set empty".to_string(),
        ));
    }
    Ok(())
}

/// Split the selected nights, sessions or frames of `source_set_id` into a new
/// custom frame set named `new_name`, re-detect the new set's nights and
/// sessions, take the split items out of the source and refresh the source's
/// metadata (marked custom). Returns the new set's id; each host builds the
/// returned detail from it. The selection must lie inside the source set: a
/// night, session or frame of another set is refused with `Invalid`, as is a
/// split that would leave the source empty or that selects no frames. One
/// BEGIN IMMEDIATE transaction; any error rolls the whole split back.
pub fn split_frame_set(
    ctx: &ServiceContext,
    source_set_id: i64,
    selection: SplitSelection,
    new_name: &str,
) -> Result<i64, ApiError> {
    tracing::info!(source_set_id, new_name = %new_name, "splitting frame set");

    let db = crate::api::db(ctx)?;
    let mut conn = db.conn();

    // Get session gap threshold from settings
    let gap_threshold_hours: f64 = ctx
        .settings
        .get_session_gap_threshold_hours(&conn)
        .unwrap_or(6.0);

    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(failed("begin transaction"))?;
    let conn: &Connection = &tx;

    // Each arm's ids sorted and de-duplicated: a repeated id must neither
    // inflate the count nor be applied twice.
    let selection = match selection {
        SplitSelection::Nights { ids } => SplitSelection::Nights {
            ids: sorted_unique(ids),
        },
        SplitSelection::Sessions { ids } => SplitSelection::Sessions {
            ids: sorted_unique(ids),
        },
        SplitSelection::Frames { ids } => SplitSelection::Frames {
            ids: sorted_unique(ids),
        },
    };

    // The selection must lie inside the source set and must not be all of it.
    let all_nights =
        db::get_imaging_nights_for_set(conn, source_set_id).map_err(failed("get nights"))?;

    match &selection {
        SplitSelection::Nights { ids } => {
            let source: HashSet<i64> = all_nights.iter().filter_map(|n| n.id).collect();
            check_selection_inside("night", ids, &source, source_set_id)?;
        }
        SplitSelection::Sessions { ids } => {
            let mut source: HashSet<i64> = HashSet::new();
            for night in &all_nights {
                if let Some(night_id) = night.id {
                    let sessions =
                        db::get_sessions_for_night(conn, night_id).map_err(failed("get sessions"))?;
                    source.extend(sessions.iter().filter_map(|s| s.id));
                }
            }
            check_selection_inside("session", ids, &source, source_set_id)?;
        }
        SplitSelection::Frames { ids } => {
            let source: HashSet<i64> = db::get_frame_ids_for_frame_set(conn, source_set_id)
                .map_err(failed("get frames"))?
                .into_iter()
                .collect();
            check_selection_inside("frame", ids, &source, source_set_id)?;
        }
    }

    // Collect frame IDs based on selection type
    let frame_ids: Vec<i64> = match &selection {
        SplitSelection::Nights { ids } => {
            // Get all frames from selected nights
            let mut frames = Vec::new();
            for night_id in ids {
                let mut stmt = conn
                    .prepare(
                        "SELECT DISTINCT sm.frame_id
                         FROM session_members sm
                         JOIN sessions s ON sm.session_id = s.id
                         WHERE s.imaging_night_id = ?1",
                    )
                    .map_err(failed("prepare query"))?;

                let night_frames: Vec<i64> = stmt
                    .query_map([night_id], |row| row.get(0))
                    .map_err(failed("query frames"))?
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(failed("collect frames"))?;

                frames.extend(night_frames);
            }
            frames
        }
        SplitSelection::Sessions { ids } => {
            // Get all frames from selected sessions
            let mut frames = Vec::new();
            for session_id in ids {
                let session_frames = db::get_frame_ids_for_session(conn, *session_id)
                    .map_err(failed("get session frames"))?;
                frames.extend(session_frames);
            }
            frames
        }
        SplitSelection::Frames { ids } => {
            // Use frame IDs directly
            ids.clone()
        }
    };

    tracing::debug!(count = frame_ids.len(), "split will move frames");

    if frame_ids.is_empty() {
        return Err(ApiError::Invalid("No frames to split".to_string()));
    }

    // Calculate metadata for new frame set
    let metadata = crate::frames_set_metadata::calculate_metadata_from_frame_ids(&frame_ids, conn)
        .map_err(failed("calculate metadata"))?;

    // Create new frame set (always custom)
    let new_set_id = db::create_frames_set(
        conn,
        Some(new_name),
        true, // Always custom after split
        metadata.date_obs_start.as_deref(),
        metadata.date_obs_end.as_deref(),
        metadata.objctra.as_deref(),
        metadata.objctdec.as_deref(),
        metadata.total_exp_time,
        metadata.avg_rotation,
        metadata.min_rotation,
        metadata.max_rotation,
    )
    .map_err(failed("create frame set"))?;

    tracing::debug!(set_id = new_set_id, "created new frame set");

    // Get frames with file info for session detection
    let frames =
        db::get_frames_with_files_by_ids(conn, &frame_ids).map_err(failed("get frames"))?;

    // Detect nights for new frame set
    let detected_nights = crate::sessions::detect_sessions(frames, gap_threshold_hours)
        .map_err(failed("detect sessions"))?;

    tracing::debug!(
        count = detected_nights.len(),
        "detected nights for new frame set"
    );

    // Create nights and sessions for new frame set
    for night in detected_nights {
        let night_id = db::create_imaging_night(conn, new_set_id, &night.start_time, &night.end_time)
            .map_err(failed("create night"))?;

        for session in night.sessions {
            let session_id = db::create_session(
                conn,
                night_id,
                &session.instrume,
                session.frame_ids.len() as i32,
                session.total_exp_time,
            )
            .map_err(failed("create session"))?;

            db::insert_session_members(conn, session_id, &session.frame_ids)
                .map_err(failed("insert session members"))?;
        }
    }

    // Remove split frames from source frame set based on selection type
    match selection {
        SplitSelection::Nights { ids } => {
            // Delete entire nights from source
            for night_id in ids {
                conn.execute("DELETE FROM imaging_nights WHERE id = ?1", [night_id])
                    .map_err(failed("delete night"))?;
            }
        }
        SplitSelection::Sessions { ids } => {
            // Delete sessions from source
            for session_id in ids {
                conn.execute("DELETE FROM sessions WHERE id = ?1", [session_id])
                    .map_err(failed("delete session"))?;
            }
        }
        SplitSelection::Frames { ids } => {
            // Remove specific frames from source frameset's sessions only
            for frame_id in ids {
                conn.execute(
                    "DELETE FROM session_members
                     WHERE frame_id = ?1
                     AND session_id IN (
                        SELECT s.id FROM sessions s
                        JOIN imaging_nights n ON s.imaging_night_id = n.id
                        WHERE n.frames_set_id = ?2
                     )",
                    rusqlite::params![frame_id, source_set_id],
                )
                .map_err(failed("remove frame"))?;
            }
        }
    }

    // Recalculate metadata for source frame set and mark as custom
    tracing::debug!(source_set_id, "recalculating metadata for source frame set");
    let source_metadata =
        crate::frames_set_metadata::calculate_metadata_for_frame_set(source_set_id, conn)
            .map_err(failed("calculate source metadata"))?;

    db::update_frames_set_metadata(
        conn,
        source_set_id,
        source_metadata.date_obs_start.as_deref(),
        source_metadata.date_obs_end.as_deref(),
        source_metadata.objctra.as_deref(),
        source_metadata.objctdec.as_deref(),
        source_metadata.total_exp_time,
        true, // Mark as custom after split
        source_metadata.avg_rotation,
        source_metadata.min_rotation,
        source_metadata.max_rotation,
    )
    .map_err(failed("update source metadata"))?;

    tx.commit().map_err(failed("commit split"))?;

    tracing::info!(source_set_id, new_set_id, "split completed successfully");

    Ok(new_set_id)
}

/// Create a custom frame set from a list of frame ids: metadata from the
/// frames, nights and sessions detected with the session-gap setting, or one
/// single night with an "Unknown" session when detection finds none. Returns the
/// new set's id. One BEGIN IMMEDIATE transaction; any error rolls it all back.
pub fn create_frame_set_from_selection(
    ctx: &ServiceContext,
    name: &str,
    frame_ids: &[i64],
) -> Result<i64, ApiError> {
    tracing::info!(name = %name, count = frame_ids.len(), "creating frame set from selection");

    if frame_ids.is_empty() {
        return Err(ApiError::Internal(
            "Cannot create frame set with no frames".to_string(),
        ));
    }

    let db = crate::api::db(ctx)?;
    let mut conn = db.conn();

    // Session gap threshold, read before the transaction opens.
    let gap_threshold_hours: f64 = ctx
        .settings
        .get_session_gap_threshold_hours(&conn)
        .unwrap_or(6.0);

    let tx = conn
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(failed("begin transaction"))?;
    let conn: &Connection = &tx;

    // Calculate metadata from frame IDs
    let metadata = crate::frames_set_metadata::calculate_metadata_from_frame_ids(frame_ids, conn)
        .map_err(failed("calculate metadata"))?;

    tracing::debug!(
        date_obs_start = ?metadata.date_obs_start,
        date_obs_end = ?metadata.date_obs_end,
        objctra = ?metadata.objctra,
        objctdec = ?metadata.objctdec,
        total_exp_time = ?metadata.total_exp_time,
        "calculated frame set metadata"
    );

    // Create the custom frames_set
    let set_id = db::create_frames_set(
        conn,
        Some(name),
        true, // is_custom = true
        metadata.date_obs_start.as_deref(),
        metadata.date_obs_end.as_deref(),
        metadata.objctra.as_deref(),
        metadata.objctdec.as_deref(),
        metadata.total_exp_time,
        metadata.avg_rotation,
        metadata.min_rotation,
        metadata.max_rotation,
    )
    .map_err(failed("create frames_set"))?;

    tracing::debug!(set_id, "created frames_set");

    // Get frames with file info for session detection
    let frames =
        db::get_frames_with_files_by_ids(conn, frame_ids).map_err(failed("get frames"))?;

    // Detect nights from selected frames using gap threshold
    tracing::debug!(
        count = frames.len(),
        gap_threshold_hours,
        "detecting nights from frames"
    );

    let detected_nights = crate::sessions::detect_sessions(frames, gap_threshold_hours)
        .map_err(failed("detect sessions"))?;

    tracing::debug!(count = detected_nights.len(), "nights detected");

    if detected_nights.is_empty() {
        tracing::debug!("no nights detected, creating single night with all frames");

        let now = chrono::Utc::now();
        let night_start = now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let night_end =
            (now + chrono::Duration::hours(1)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);

        let night_id = db::create_imaging_night(conn, set_id, &night_start, &night_end)
            .map_err(failed("create imaging_night"))?;

        let session_id = db::create_session(
            conn,
            night_id,
            "Unknown",
            frame_ids.len() as i32,
            metadata.total_exp_time,
        )
        .map_err(failed("create session"))?;

        db::insert_session_members(conn, session_id, frame_ids)
            .map_err(failed("add frames to session"))?;

        tracing::debug!(name = %name, set_id, count = frame_ids.len(), "created custom frame set");
    } else {
        for (night_idx, night) in detected_nights.iter().enumerate() {
            tracing::debug!(
                night_index = night_idx + 1,
                total_nights = detected_nights.len(),
                start = %night.start_time,
                end = %night.end_time,
                "processing night"
            );

            let night_id = db::create_imaging_night(conn, set_id, &night.start_time, &night.end_time)
                .map_err(failed("create imaging_night"))?;

            for session in &night.sessions {
                let session_id = db::create_session(
                    conn,
                    night_id,
                    &session.instrume,
                    session.frame_ids.len() as i32,
                    session.total_exp_time,
                )
                .map_err(failed("create session"))?;

                db::insert_session_members(conn, session_id, &session.frame_ids)
                    .map_err(failed("add frames to session"))?;
            }
        }

        tracing::debug!(name = %name, set_id, nights = detected_nights.len(), frames = frame_ids.len(), "created custom frame set");
    }

    tx.commit().map_err(failed("commit frame set"))?;

    Ok(set_id)
}

/// Hands an `Arc<dyn ProgressEmitter>` to the scanner, which takes a sized emitter.
struct SharedEmitter(Arc<dyn ProgressEmitter>);

impl ProgressEmitter for SharedEmitter {
    fn emit_json(&self, event_name: &str, payload: serde_json::Value) {
        self.0.emit_json(event_name, payload);
    }
}

/// Find LIGHT frames in the catalog that would match this frame set by
/// coordinate proximity but aren't currently in any set.
///
/// When `scan_first` is true, the caller wants disks re-scanned before
/// matching. To avoid duplicate scan work:
///  - if any scan is already running, wait for all active scans to finish
///    (polling `active_scans` every 500 ms, 5 min cap; `Timeout` past it)
///  - otherwise, when `scan_when_idle` is `Some`, run one scan cycle across all
///    monitor-enabled roots (progress through that emitter) and re-arm the
///    content index, then do the match; when it is `None` nothing is scanned
///
/// `scan_when_idle` is the one place the two hosts differ: the desktop passes
/// `Some` (it scans), the web passes `None` (a fresh scan over many NAS roots
/// would tie up a request for minutes; callers start one explicitly).
/// The returned `scan_was_awaited` flag tells the UI whether it waited vs.
/// triggered a fresh scan, so the "Waiting for running scan…" banner can be
/// shown accurately.
pub async fn find_new_frames_for_set(
    ctx: Arc<ServiceContext>,
    frames_set_id: i64,
    scan_first: bool,
    scan_when_idle: Option<Arc<dyn ProgressEmitter>>,
) -> Result<FindNewFramesResult, ApiError> {
    let mut scan_was_awaited = false;

    if scan_first {
        // Check whether any active scan is running. If so, await completion
        // instead of firing another scan on the same root.
        let active_initially = {
            let scans = ctx.active_scans.lock().unwrap();
            !scans.is_empty()
        };

        if active_initially {
            scan_was_awaited = true;
            // Poll until no active scans remain. Cap at 5 minutes.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5 * 60);
            loop {
                let still_active = {
                    let scans = ctx.active_scans.lock().unwrap();
                    !scans.is_empty()
                };
                if !still_active {
                    break;
                }
                if std::time::Instant::now() >= deadline {
                    return Err(ApiError::Timeout(
                        "Timed out waiting for active scan to finish".to_string(),
                    ));
                }
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        } else if let Some(emitter) = scan_when_idle {
            // No scan running — kick off a scan on each monitor-enabled root.
            // The scanner is idempotent, so this is cheap on unchanged dirs.
            let roots: Vec<i64> = {
                let db = crate::api::db(&ctx)?;
                let conn = db.conn();
                db::get_scan_roots(&conn)
                    .map_err(|e| ApiError::Internal(e.to_string()))?
                    .into_iter()
                    .filter(|r| r.enabled && r.monitor_enabled)
                    .filter_map(|r| r.id)
                    .collect()
            };

            // One scan over all the roots: every root's frame files are walked before any zip is read.
            for (root_id, outcome) in
                crate::scanner::run_registered_scans(&ctx, &SharedEmitter(emitter.clone()), &roots)
            {
                if let Err(e) = outcome {
                    if !e.contains("already in progress") {
                        tracing::warn!(root_id, error = %e, "find_new_frames: scan of root failed");
                    }
                }
            }
            // Third path that ingests files on desktop, so it re-arms the
            // content index like the other two. Once, after the loop — the job
            // re-derives its own work from the catalog and is single-flight, so
            // a per-root call would just be a redundant no-op. (A caller that
            // passes no emitter never starts a scan here, so it has nothing to
            // re-arm.)
            {
                let ctx_for_index = Arc::clone(&ctx);
                std::thread::spawn(move || {
                    crate::api::content_index::autostart_after_user_scan(&ctx_for_index, emitter);
                });
            }
        }
    }

    // Match pass: unclustered lights within the configured threshold.
    let db = crate::api::db(&ctx)?;
    let conn = db.conn();
    let threshold_deg = ctx
        .settings
        .get_grouping_threshold_deg(&conn)
        .map_err(|e| ApiError::Internal(format!("Failed to read threshold: {}", e)))?;

    let candidates = crate::auto_merge::find_candidates_for_set(&conn, frames_set_id, threshold_deg)
        .map_err(|e| ApiError::Internal(format!("Failed to find candidates: {}", e)))?;

    Ok(FindNewFramesResult {
        candidates,
        scan_was_awaited,
    })
}

/// Attach the given frames to the frame set (via session detection + append)
/// and record an audit-log entry. `source` is "button" or "monitor".
///
/// Frames are re-resolved from `frame_ids` so the backend can't be tricked by a
/// stale client-supplied `CandidateFrame` payload. Emits `auto-merge-complete`
/// through `emitter` when the merge added frames.
pub fn auto_merge_new_frames_for_set(
    ctx: &ServiceContext,
    frames_set_id: i64,
    frame_ids: &[i64],
    source: &str,
    emitter: &dyn ProgressEmitter,
) -> Result<MergeReport, ApiError> {
    let db = crate::api::db(ctx)?;

    // Rebuild CandidateFrame structs from frame_ids so clients can't inject
    // fabricated coordinates past the validation loop.
    let candidates = {
        let conn = db.conn();
        let threshold_deg = ctx
            .settings
            .get_grouping_threshold_deg(&conn)
            .map_err(failed("read threshold"))?;
        let all = crate::auto_merge::find_candidates_for_set(&conn, frames_set_id, threshold_deg)
            .map_err(failed("find candidates"))?;
        let wanted: std::collections::HashSet<i64> = frame_ids.iter().copied().collect();
        all.into_iter()
            .filter(|c| wanted.contains(&c.frame_id))
            .collect::<Vec<_>>()
    };

    let threshold_arcmin = {
        let conn = db.conn();
        ctx.settings
            .get_grouping_threshold_arcsec(&conn)
            .map_err(failed("read threshold"))?
            / 60.0
    };
    let gap_hours = {
        let conn = db.conn();
        ctx.settings
            .get_session_gap_threshold_hours(&conn)
            .unwrap_or(6.0)
    };

    // Look up the set's name (best effort) to make the event payload useful
    // for the frontend toast/notification.
    let frames_set_name: Option<String> = {
        let conn = db.conn();
        conn.query_row(
            "SELECT name FROM frames_set WHERE id = ?1",
            rusqlite::params![frames_set_id],
            |row| row.get::<_, Option<String>>(0),
        )
        .ok()
        .flatten()
    };

    // merge_candidates opens its own transaction on the connection.
    let mut conn = db.conn();
    let report = crate::auto_merge::merge_candidates(
        &mut conn,
        frames_set_id,
        candidates,
        source,
        threshold_arcmin,
        gap_hours,
    )
    .map_err(|e| ApiError::Internal(format!("Auto-merge failed: {e}")))?;

    // Fire the event if the merge actually added frames. The frontend
    // dedupes by (frames_set_id, timestamp) so duplicate emits from
    // rapid-fire merges are harmless.
    if report.added_count > 0 {
        let payload = crate::monitor::orchestrator::AutoMergeCompleteEvent {
            frames_set_id,
            frames_set_name,
            source: report.source.clone(),
            added_count: report.added_count,
            skipped_count: report.skipped_count,
            threshold_arcmin,
            timestamp: chrono::Utc::now().to_rfc3339(),
        };
        crate::events::emit_event(emitter, "auto-merge-complete", &payload);
    }

    Ok(report)
}

// ────────────────────────────────────────────────────────────────────────────
// Listing, detail and one-statement edits both hosts used to carry by hand
// ────────────────────────────────────────────────────────────────────────────

/// A frame set with its member counts, as the frame-set list shows it.
#[derive(serde::Serialize)]
pub struct FramesSetWithCount {
    pub frames_set: crate::models::FramesSet,
    pub member_count: usize,
    /// Members (counted in `member_count`) whose file lives inside a zip.
    pub zip_member_count: usize,
    /// Second copies of a frame the set already holds — not in `member_count`, never used.
    pub duplicate_count: usize,
}

/// All frame sets with their member, zip-member and duplicate counts.
/// `project_id` is kept for the wire shape and ignored by the catalog query.
pub fn get_frames_sets(
    ctx: &ServiceContext,
    project_id: i64,
) -> Result<Vec<FramesSetWithCount>, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();

    let sets = db::get_frames_sets_by_project(&conn, project_id)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let zip_counts = db::get_frames_set_zip_member_counts(&conn)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let duplicate_counts = db::get_frames_set_duplicate_counts(&conn)
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(sets
        .into_iter()
        .map(|(set, count)| FramesSetWithCount {
            zip_member_count: set.id.and_then(|id| zip_counts.get(&id).copied()).unwrap_or(0),
            duplicate_count: set.id.and_then(|id| duplicate_counts.get(&id).copied()).unwrap_or(0),
            frames_set: set,
            member_count: count,
        })
        .collect())
}

/// The frame set row with `frames_set_id`, or `Internal("Frame set not found")`
/// (both hosts always answered that as a 500, never a 404).
fn load_frames_set(
    conn: &Connection,
    frames_set_id: i64,
) -> Result<crate::models::FramesSet, ApiError> {
    let sets = db::get_frames_sets_by_project(conn, 1)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    sets.into_iter()
        .find(|(set, _)| set.id == Some(frames_set_id))
        .map(|(set, _)| set)
        .ok_or_else(|| ApiError::Internal("Frame set not found".to_string()))
}

/// Frame set detail with its imaging nights and sessions. A set without any
/// stored nights returns an empty night list rather than an error.
pub fn get_frame_set_detail(
    ctx: &ServiceContext,
    frames_set_id: i64,
) -> Result<crate::models::FrameSetDetail, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();

    let frames_set = load_frames_set(&conn, frames_set_id)?;

    let sessions_exist = db::sessions_exist_for_frame_set(&conn, frames_set_id)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    if !sessions_exist {
        return Ok(crate::models::FrameSetDetail {
            frames_set,
            nights: Vec::new(),
        });
    }

    let mut nights = db::get_imaging_nights_with_sessions(&conn, frames_set_id)
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    let catalog = ctx
        .app_data_dir()
        .and_then(|dir| crate::analysis::transparency::installed_catalog_identity(&dir));
    fill_light_transparency(&conn, frames_set_id, catalog.as_deref(), &mut nights);
    Ok(crate::models::FrameSetDetail { frames_set, nights })
}

/// What a light carries when the transparency read failed (display only, never an error of the detail command).
pub(crate) const TRANSPARENCY_UNREADABLE: &str = "transparency could not be read";

/// The row value of a light whose transparency read failed: no numbers, the reason says so.
fn unreadable_transparency() -> crate::models::Transparency {
    crate::models::Transparency {
        zero_point: None,
        zp_stars: None,
        zp_sigma: None,
        loss_mag: None,
        reason: Some(TRANSPARENCY_UNREADABLE.to_string()),
    }
}

/// The transparency of every light (non-master `Light`) of the set's `nights`, from ONE `transparency_for_frames`
/// call (never one per frame). `catalog` is the installed star catalogue's identity, `None` when none is installed.
/// A read that fails is a `warn` and gives every light [`unreadable_transparency`]: the frame-set detail never fails
/// over a display field. This is a read; it triggers no zero-point computation. Rows other than lights keep the
/// `unmeasured` value the nights read gave them.
fn fill_light_transparency(
    conn: &Connection,
    frames_set_id: i64,
    catalog: Option<&str>,
    nights: &mut [crate::models::ImagingNightWithSessions],
) {
    let is_light = |row: &crate::models::SessionFrameRow| {
        row.frame.as_ref().is_some_and(|f| {
            f.imagetyp == Some(crate::models::ImageType::Light) && !f.is_master && f.id.is_some()
        })
    };
    let ids: Vec<i64> = nights
        .iter()
        .flat_map(|n| n.sessions.iter())
        .flat_map(|s| s.frames.iter())
        .filter(|r| is_light(r))
        .filter_map(|r| r.frame.as_ref().and_then(|f| f.id))
        .collect();
    if ids.is_empty() {
        return;
    }
    let read = crate::analysis::transparency::transparency_for_frames(conn, catalog, &ids);
    let mut map = match read {
        Ok(map) => Some(map),
        Err(e) => {
            tracing::warn!(
                frames_set_id,
                lights = ids.len(),
                error = %format!("{e:#}"),
                "frame set detail: transparency read failed"
            );
            None
        }
    };
    for row in nights
        .iter_mut()
        .flat_map(|n| n.sessions.iter_mut())
        .flat_map(|s| s.frames.iter_mut())
        .filter(|r| is_light(r))
    {
        let Some(id) = row.frame.as_ref().and_then(|f| f.id) else { continue };
        row.transparency = match map.as_mut() {
            Some(m) => m.remove(&id).unwrap_or_else(crate::models::Transparency::unmeasured),
            None => unreadable_transparency(),
        };
    }
}

/// Delete a frame set (cascade removes its nights, sessions and members).
pub fn delete_frames_set(ctx: &ServiceContext, frames_set_id: i64) -> Result<(), ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::delete_frames_set(&conn, frames_set_id).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Delete every auto-generated frame set (`is_custom = 0`); returns how many.
pub fn delete_auto_generated_frame_sets(ctx: &ServiceContext) -> Result<usize, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::delete_auto_generated_frame_sets(&conn).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Rename a frame set.
pub fn rename_frames_set(
    ctx: &ServiceContext,
    frames_set_id: i64,
    new_name: &str,
) -> Result<(), ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::update_frames_set_name(&conn, frames_set_id, new_name)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

/// Mark a frame set custom (one-way from auto-generated): its metadata is
/// recalculated from its members and stored with `is_custom = 1`. Returns the
/// updated row.
pub fn mark_frame_set_custom(
    ctx: &ServiceContext,
    frames_set_id: i64,
) -> Result<crate::models::FramesSet, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();

    // Get current metadata to preserve it
    let metadata =
        crate::frames_set_metadata::calculate_metadata_for_frame_set(frames_set_id, &conn)
            .map_err(failed("calculate metadata"))?;

    db::update_frames_set_metadata(
        &conn,
        frames_set_id,
        metadata.date_obs_start.as_deref(),
        metadata.date_obs_end.as_deref(),
        metadata.objctra.as_deref(),
        metadata.objctdec.as_deref(),
        metadata.total_exp_time,
        true, // Mark as custom
        metadata.avg_rotation,
        metadata.min_rotation,
        metadata.max_rotation,
    )
    .map_err(failed("update frame set"))?;

    load_frames_set(&conn, frames_set_id)
}

/// Archive a frame set (it moves to the Archive tab).
pub fn archive_frame_set(ctx: &ServiceContext, frames_set_id: i64) -> Result<(), ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::set_frame_set_archived(&conn, frames_set_id, true).map_err(failed("archive frame set"))
}

/// How many frames are in the excluded list (lightweight check).
pub fn get_excluded_frames_count(ctx: &ServiceContext) -> Result<i64, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::get_excluded_frames_count(&conn).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Every excluded frame with its full file + frame metadata. Drives the
/// Excluded Frames page's Missing-Metadata-style repair toolbar.
pub fn get_excluded_frames_with_metadata(
    ctx: &ServiceContext,
) -> Result<Vec<crate::models::ExcludedFrameRow>, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::get_excluded_frames_with_metadata(&conn).map_err(|e| ApiError::Internal(e.to_string()))
}

/// Remove the given file ids from the `excluded_frames` table.
///
/// Used by the Excluded Frames page after a metadata edit: once the user has
/// fixed the offending fields the row should leave the excluded list, even
/// though the underlying frame may or may not satisfy the next auto-generate
/// pass — the user has explicitly told us the metadata is now correct. Returns
/// the number of rows actually deleted.
pub fn remove_files_from_excluded(
    ctx: &ServiceContext,
    file_ids: &[i64],
) -> Result<usize, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    db::delete_excluded_frames_by_file_ids(&conn, file_ids).map_err(failed("remove from excluded"))
}

/// The auto-merge audit log for a frame set, newest first.
pub fn get_frame_set_merge_log(
    ctx: &ServiceContext,
    frames_set_id: i64,
    limit: Option<i64>,
) -> Result<Vec<crate::models::MergeLogEntry>, ApiError> {
    let db = crate::api::db(ctx)?;
    let conn = db.conn();
    crate::auto_merge::log_ops::get_log_entries(&conn, frames_set_id, limit)
        .map_err(|e| ApiError::Internal(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::events::NullEmitter;
    use crate::services::ServiceContext;
    use rusqlite::{params, Connection};

    fn seed_light_at(conn: &Connection, id: i64, date_obs: &str) {
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format)
             VALUES (?1, ?2, ?3, 0, '2026-01-01T00:00:00Z', 'FITS')",
            params![id, format!("/t/{id}.fits"), format!("{id}.fits")],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames (id, file_id, imagetyp, instrume, date_obs, exptime)
             VALUES (?1, ?1, 'Light', 'CamA', ?2, 60.0)",
            params![id, date_obs],
        )
        .unwrap();
    }

    fn seed_set_with_night(conn: &Connection, set_id: i64, start: &str, end: &str, ids: &[i64]) {
        conn.execute(
            "INSERT INTO frames_set (id, name) VALUES (?1, ?2)",
            params![set_id, format!("Set {set_id}")],
        )
        .unwrap();
        let night_id = db::create_imaging_night(conn, set_id, start, end).unwrap();
        let session_id =
            db::create_session(conn, night_id, "CamA", ids.len() as i32, None).unwrap();
        db::insert_session_members(conn, session_id, ids).unwrap();
    }

    fn count(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    /// The two halves of one night (a post-flip cluster merged back) become
    /// ONE night row on the target; the source set is gone, the target is
    /// custom, and no member is lost.
    #[test]
    fn merge_frame_sets_rederives_the_nights_and_deletes_the_source() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            seed_light_at(&conn, 10, "2025-09-13T21:55:00Z");
            seed_light_at(&conn, 11, "2025-09-13T23:30:00Z");
            seed_light_at(&conn, 12, "2025-09-13T22:36:00Z");
            seed_light_at(&conn, 13, "2025-09-14T01:59:00Z");
            seed_set_with_night(
                &conn,
                1,
                "2025-09-13T21:55:00Z",
                "2025-09-13T23:30:00Z",
                &[10, 11],
            );
            seed_set_with_night(
                &conn,
                2,
                "2025-09-13T22:36:00Z",
                "2025-09-14T01:59:00Z",
                &[12, 13],
            );
        }

        merge_frame_sets(&ctx, 2, 1).unwrap();

        let conn = ctx.db.get().unwrap().conn();
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM imaging_nights WHERE frames_set_id = 1"
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM session_members m JOIN sessions s ON s.id = m.session_id
                 JOIN imaging_nights n ON n.id = s.imaging_night_id WHERE n.frames_set_id = 1"
            ),
            4
        );
        assert_eq!(
            count(&conn, "SELECT COUNT(*) FROM frames_set WHERE id = 2"),
            0
        );
        assert_eq!(
            count(&conn, "SELECT is_custom FROM frames_set WHERE id = 1"),
            1
        );
        assert!(
            merge_frame_sets(&ctx, 1, 1).is_err(),
            "self-merge is refused"
        );
        assert!(
            merge_frame_sets(&ctx, 99, 1).is_err(),
            "a missing source is refused"
        );
    }

    /// Splitting one frame out of a three-frame set makes a new custom set
    /// holding that frame, leaves the other two in the source (custom now),
    /// and refuses a split that would empty the source.
    #[test]
    fn split_frame_set_moves_the_selected_frames_into_a_new_custom_set() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            seed_light_at(&conn, 10, "2025-09-13T21:55:00Z");
            seed_light_at(&conn, 11, "2025-09-13T22:10:00Z");
            seed_light_at(&conn, 12, "2025-09-13T22:30:00Z");
            seed_set_with_night(
                &conn,
                1,
                "2025-09-13T21:55:00Z",
                "2025-09-13T22:30:00Z",
                &[10, 11, 12],
            );
        }

        let new_id = split_frame_set(&ctx, 1, SplitSelection::Frames { ids: vec![12] }, "Cut")
            .expect("split");

        let conn = ctx.db.get().unwrap().conn();
        let members_of = |set_id: i64| {
            count(
                &conn,
                &format!(
                    "SELECT COUNT(*) FROM session_members m JOIN sessions s ON s.id = m.session_id
                     JOIN imaging_nights n ON n.id = s.imaging_night_id WHERE n.frames_set_id = {set_id}"
                ),
            )
        };
        assert_eq!(members_of(new_id), 1);
        assert_eq!(members_of(1), 2);
        assert_eq!(
            count(
                &conn,
                &format!("SELECT is_custom FROM frames_set WHERE id = {new_id}")
            ),
            1
        );
        assert_eq!(count(&conn, "SELECT is_custom FROM frames_set WHERE id = 1"), 1);
        drop(conn);

        assert!(matches!(
            split_frame_set(&ctx, 1, SplitSelection::Frames { ids: vec![10, 11] }, "All"),
            Err(ApiError::Invalid(_))
        ));
        assert!(matches!(
            split_frame_set(&ctx, 1, SplitSelection::Frames { ids: vec![] }, "None"),
            Err(ApiError::Invalid(_))
        ));
    }

    /// A custom set built from a frame selection is custom and holds exactly
    /// those frames, reachable through its nights and sessions; an empty
    /// selection is refused.
    #[test]
    fn create_frame_set_from_selection_builds_a_custom_set_holding_the_frames() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            seed_light_at(&conn, 10, "2025-09-13T21:55:00Z");
            seed_light_at(&conn, 11, "2025-09-13T22:10:00Z");
        }

        let set_id = create_frame_set_from_selection(&ctx, "Mine", &[10, 11]).expect("create");

        let conn = ctx.db.get().unwrap().conn();
        assert_eq!(
            count(
                &conn,
                &format!("SELECT is_custom FROM frames_set WHERE id = {set_id}")
            ),
            1
        );
        assert_eq!(
            count(
                &conn,
                &format!(
                    "SELECT COUNT(*) FROM session_members m JOIN sessions s ON s.id = m.session_id
                     JOIN imaging_nights n ON n.id = s.imaging_night_id WHERE n.frames_set_id = {set_id}"
                )
            ),
            2
        );
        drop(conn);
        assert!(create_frame_set_from_selection(&ctx, "Empty", &[]).is_err());
    }

    /// Set 1 = night N1 {10, 11} + night N2 {12}; set 2 = night N3 {20, 21}.
    /// Returns `(N1, N2, N3)` night ids.
    fn seed_two_sets_for_split(conn: &Connection) -> (i64, i64, i64) {
        seed_light_at(conn, 10, "2025-09-13T21:55:00Z");
        seed_light_at(conn, 11, "2025-09-13T22:10:00Z");
        seed_light_at(conn, 12, "2025-09-15T21:00:00Z");
        seed_light_at(conn, 20, "2025-09-20T21:00:00Z");
        seed_light_at(conn, 21, "2025-09-20T21:20:00Z");
        seed_set_with_night(
            conn,
            1,
            "2025-09-13T21:55:00Z",
            "2025-09-13T22:10:00Z",
            &[10, 11],
        );
        let night2 = db::create_imaging_night(conn, 1, "2025-09-15T21:00:00Z", "2025-09-15T21:00:00Z")
            .unwrap();
        let session2 = db::create_session(conn, night2, "CamA", 1, None).unwrap();
        db::insert_session_members(conn, session2, &[12]).unwrap();
        seed_set_with_night(
            conn,
            2,
            "2025-09-20T21:00:00Z",
            "2025-09-20T21:20:00Z",
            &[20, 21],
        );
        let night_of = |set_id: i64, first: bool| -> i64 {
            let order = if first { "ASC" } else { "DESC" };
            count(
                conn,
                &format!(
                    "SELECT id FROM imaging_nights WHERE frames_set_id = {set_id}
                     ORDER BY id {order} LIMIT 1"
                ),
            )
        };
        (night_of(1, true), night_of(1, false), night_of(2, true))
    }

    fn members_of_set(conn: &Connection, set_id: i64) -> i64 {
        count(
            conn,
            &format!(
                "SELECT COUNT(*) FROM session_members m JOIN sessions s ON s.id = m.session_id
                 JOIN imaging_nights n ON n.id = s.imaging_night_id WHERE n.frames_set_id = {set_id}"
            ),
        )
    }

    /// A night, session or frame id that belongs to ANOTHER set is refused as
    /// `Invalid`, and the refusal leaves both sets exactly as they were.
    #[test]
    fn split_frame_set_refuses_ids_of_another_set_and_changes_nothing() {
        let (_tmp, ctx) = test_ctx();
        let (n3, s3) = {
            let conn = ctx.db.get().unwrap().conn();
            let (_n1, _n2, n3) = seed_two_sets_for_split(&conn);
            let s3 = count(
                &conn,
                &format!("SELECT id FROM sessions WHERE imaging_night_id = {n3}"),
            );
            (n3, s3)
        };

        let selections = [
            SplitSelection::Nights { ids: vec![n3] },
            SplitSelection::Sessions { ids: vec![s3] },
            SplitSelection::Frames { ids: vec![10, 20] },
        ];
        for selection in selections {
            let label = format!("{selection:?}");
            let result = split_frame_set(&ctx, 1, selection, "Cut");
            assert!(
                matches!(result, Err(ApiError::Invalid(_))),
                "{label}: expected Invalid, got {result:?}"
            );

            let conn = ctx.db.get().unwrap().conn();
            assert_eq!(count(&conn, "SELECT COUNT(*) FROM frames_set"), 2, "{label}");
            assert_eq!(
                count(&conn, "SELECT COUNT(*) FROM imaging_nights WHERE frames_set_id = 2"),
                1,
                "{label}"
            );
            assert_eq!(members_of_set(&conn, 2), 2, "{label}");
            assert_eq!(
                count(&conn, "SELECT COUNT(*) FROM imaging_nights WHERE frames_set_id = 1"),
                2,
                "{label}"
            );
            assert_eq!(members_of_set(&conn, 1), 3, "{label}");
            assert_eq!(
                count(&conn, "SELECT is_custom FROM frames_set WHERE id = 1"),
                0,
                "{label}"
            );
        }
    }

    /// A step that fails after the new set was written (here the delete of the
    /// split night) undoes the whole split: no new set, the source untouched.
    #[test]
    fn split_frame_set_rolls_back_when_a_step_fails() {
        let (_tmp, ctx) = test_ctx();
        let n2 = {
            let conn = ctx.db.get().unwrap().conn();
            let (_n1, n2, _n3) = seed_two_sets_for_split(&conn);
            conn.execute_batch(
                "CREATE TRIGGER injected_split_failure BEFORE DELETE ON imaging_nights
                 BEGIN SELECT RAISE(ABORT, 'injected split failure'); END",
            )
            .unwrap();
            n2
        };

        let result = split_frame_set(&ctx, 1, SplitSelection::Nights { ids: vec![n2] }, "Cut");
        assert!(
            matches!(result, Err(ApiError::Internal(_))),
            "expected Internal, got {result:?}"
        );

        let conn = ctx.db.get().unwrap().conn();
        assert_eq!(
            count(&conn, "SELECT COUNT(*) FROM frames_set WHERE name = 'Cut'"),
            0
        );
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM frames_set"), 2);
        assert_eq!(members_of_set(&conn, 1), 3);
        assert_eq!(
            count(&conn, "SELECT is_custom FROM frames_set WHERE id = 1"),
            0
        );
    }

    /// A step that fails while the new set's members are written leaves no
    /// frame set, night or session behind.
    #[test]
    fn create_frame_set_from_selection_rolls_back_when_a_step_fails() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            seed_light_at(&conn, 10, "2025-09-13T21:55:00Z");
            seed_light_at(&conn, 11, "2025-09-13T22:10:00Z");
            conn.execute_batch(
                "CREATE TRIGGER injected_create_failure BEFORE INSERT ON session_members
                 BEGIN SELECT RAISE(ABORT, 'injected create failure'); END",
            )
            .unwrap();
        }

        let result = create_frame_set_from_selection(&ctx, "Mine", &[10, 11]);
        assert!(
            matches!(result, Err(ApiError::Internal(_))),
            "expected Internal, got {result:?}"
        );

        let conn = ctx.db.get().unwrap().conn();
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM frames_set"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM imaging_nights"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM sessions"), 0);
    }

    /// (d) An archived set is skipped outright: `Unchanged`, and its
    /// membership is never even read — no night row is created for a set
    /// that has no stored nights to begin with.
    #[test]
    fn reconcile_frame_set_nights_skips_an_archived_set() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            conn.execute(
                "INSERT INTO frames_set (id, name, archived_at) VALUES (1, 'X', '2026-01-01T00:00:00Z')",
                [],
            )
            .unwrap();
            // Not wired into any session — an archived-set reconcile must
            // never read this far.
            seed_light_at(&conn, 10, "2025-10-17T22:04:00Z");
        }

        let summary = reconcile_frame_set_nights(&ctx, 1).unwrap();
        assert!(!summary.changed);
        assert_eq!((summary.nights, summary.sessions), (0, 0));

        let conn = ctx.db.get().unwrap().conn();
        assert_eq!(
            count(
                &conn,
                "SELECT COUNT(*) FROM imaging_nights WHERE frames_set_id = 1"
            ),
            0
        );
    }

    /// A minimal real-`Database` [`ServiceContext`] (tempdir SQLite, no keychain
    /// involved anywhere). Copied verbatim from `api::collab` / `api::sync`
    /// tests: a TEMPDIR-FILE-backed `Database` (not `:memory:`) so the pool can
    /// hand out multiple connections that all see one database.
    fn test_ctx() -> (tempfile::TempDir, ServiceContext) {
        let tmp = tempfile::tempdir().unwrap();
        let database = crate::db::Database::new(tmp.path().join("catalog.db")).unwrap();
        ctx_over(tmp, database)
    }

    /// [`test_ctx`] whose every pooled connection runs with the lowered
    /// bound-parameter limit (`db::test_support`, issue #29).
    fn test_ctx_with_lowered_variable_limit() -> (tempfile::TempDir, ServiceContext) {
        let tmp = tempfile::tempdir().unwrap();
        let database = crate::db::Database::new_for_test_with_lowered_variable_limit(
            tmp.path().join("catalog.db"),
        )
        .unwrap();
        ctx_over(tmp, database)
    }

    fn ctx_over(
        tmp: tempfile::TempDir,
        database: crate::db::Database,
    ) -> (tempfile::TempDir, ServiceContext) {
        use crate::cache::MemoryImageCache;
        use crate::services::compute_queue::ComputeQueue;
        use crate::services::operation_queue::OperationQueue;
        use crate::settings::SettingsManager;
        use std::collections::HashMap;
        #[cfg(all(feature = "render", feature = "solver"))]
        use std::sync::RwLock;
        use std::sync::{Arc, Mutex, OnceLock};

        let db_cell = OnceLock::new();
        let _ = db_cell.set(database);
        let ctx = ServiceContext {
            db: db_cell,
            settings: Arc::new(SettingsManager::new()),
            memory_cache: Arc::new(Mutex::new(MemoryImageCache::new(10, 5))),
            active_scans: Arc::new(Mutex::new(HashMap::new())),
            active_exports: Arc::new(Mutex::new(HashMap::new())),
            active_analyses: Arc::new(Mutex::new(HashMap::new())),
            active_plate_solves: Arc::new(Mutex::new(HashMap::new())),
            active_archives: Arc::new(Mutex::new(HashMap::new())),
            active_master_builds: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(all(feature = "render", feature = "solver"))]
            active_stacks: Arc::new(Mutex::new(HashMap::new())),
            #[cfg(all(feature = "render", feature = "solver"))]
            dso_catalog: Arc::new(RwLock::new(None)),
            image_pool: Arc::new(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(1)
                    .build()
                    .unwrap(),
            ),
            operation_queue: OperationQueue::start(),
            compute_queue: ComputeQueue::new(),
            iroh_node: std::sync::Arc::new(tokio::sync::Mutex::new(None)),
            zip_cache: std::sync::Arc::new(crate::zip_store::cache::ZipCache::for_tests()),
            apply_running: Default::default(),
        };
        (tmp, ctx)
    }

    /// Seed one cataloged LIGHT frame (files row + frames row). `ra`/`dec` are
    /// `None` for the coordless frame the clustering filter must exclude.
    fn insert_light(
        conn: &Connection,
        id: i64,
        object: &str,
        date_obs: &str,
        ra: Option<f64>,
        dec: Option<f64>,
    ) {
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format)
             VALUES (?1, ?2, ?3, 1024, '2026-01-01T00:00:00Z', 'FITS')",
            params![
                id,
                format!("/tmp/frame_{id}.fits"),
                format!("frame_{id}.fits")
            ],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames
             (id, file_id, object, date_obs, imagetyp, exptime, filter, ra, dec,
              instrume, telescop, focallen, xbinning, ybinning, rotation)
             VALUES (?1, ?1, ?2, ?3, 'Light', 300.0, 'L', ?4, ?5,
                     'TestCam', 'TestScope', 200.0, 1, 1, 0.0)",
            params![id, object, date_obs, ra, dec],
        )
        .unwrap();
    }

    /// Three LIGHTs within the default 3° grouping threshold cluster into ONE
    /// set; a fourth LIGHT with no usable coordinates lands in `excluded_frames`
    /// with the clustering filter's "Invalid coordinates" reason.
    #[test]
    fn auto_generate_clusters_close_lights_and_excludes_coordless() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            insert_light(
                &conn,
                1,
                "M31",
                "2026-03-05T22:10:00+00:00",
                Some(10.00),
                Some(41.00),
            );
            insert_light(
                &conn,
                2,
                "M31",
                "2026-03-05T22:20:00+00:00",
                Some(10.01),
                Some(41.01),
            );
            insert_light(
                &conn,
                3,
                "M31",
                "2026-03-05T22:30:00+00:00",
                Some(10.02),
                Some(41.02),
            );
            insert_light(
                &conn,
                4,
                "NoCoords",
                "2026-03-05T22:40:00+00:00",
                None,
                None,
            );
        }

        let result =
            auto_generate_frame_sets(&ctx, Some(1), None, &NullEmitter).expect("auto-generate");

        assert_eq!(result.sets_created, 1, "three close LIGHTs = one set");
        assert_eq!(result.frames_clustered, 3);
        assert_eq!(result.frames_excluded, 1, "the coordless frame is excluded");
        assert_eq!(result.frames_already_in_sets, 0);
        assert_eq!(result.exclusion_reasons.len(), 1);
        assert!(
            result.exclusion_reasons[0].contains("Invalid coordinates"),
            "unexpected exclusion reason: {}",
            result.exclusion_reasons[0]
        );

        // The excluded frame is persisted, and the three clustered frames really
        // landed in session_members under one frames_set.
        let conn = ctx.db.get().unwrap().conn();
        let excluded: i64 = crate::db::get_excluded_frames_count(&conn).unwrap();
        assert_eq!(excluded, 1);
        let sets: i64 = conn
            .query_row("SELECT COUNT(*) FROM frames_set", [], |r| r.get(0))
            .unwrap();
        assert_eq!(sets, 1);
        let members: i64 = conn
            .query_row("SELECT COUNT(*) FROM session_members", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            members, 3,
            "session detection put all three lights in sessions"
        );
    }

    /// Issue #29, end to end, on a connection that binds at most 999 values
    /// (`lower_variable_limit`; production fails the same way at 32 766): 1 500
    /// lights at one pointing are one cluster. Objects Library "Generate"
    /// (`auto_generate_frame_sets`), the list the page reloads, then the reads
    /// `FrameSetDetail` makes on open (reconcile, detail, calibration hierarchy,
    /// analysis, reference, project status) and its recalculate-nights button
    /// all succeed with the right counts.
    #[test]
    fn objects_library_at_scale_under_a_lowered_variable_limit() {
        const N: i64 = 1_500;
        let (_tmp, ctx) = test_ctx_with_lowered_variable_limit();
        {
            let conn = ctx.db.get().unwrap().conn();
            // The guard itself: a statement over the limit must fail here.
            let over: Vec<i64> = (0..1_000).collect();
            let sql = format!("SELECT COUNT(*) FROM frames WHERE id IN ({})", db::bind_placeholders(over.len()));
            assert!(
                conn.prepare(&sql).is_err(),
                "the test connection must refuse a statement of 1 000 bound values"
            );
            conn.execute_batch("BEGIN").unwrap();
            let start = chrono::DateTime::parse_from_rfc3339("2026-03-05T20:00:00+00:00").unwrap();
            for id in 1..=N {
                let at = start + chrono::Duration::minutes(id);
                insert_light(&conn, id, "M31", &at.to_rfc3339(), Some(10.0), Some(41.0));
            }
            conn.execute_batch("COMMIT").unwrap();
        }

        let result =
            auto_generate_frame_sets(&ctx, Some(1), None, &NullEmitter).expect("auto-generate");
        assert_eq!(result.sets_created, 1, "one pointing is one cluster");
        assert_eq!(result.frames_clustered, N as usize);
        assert_eq!(result.frames_excluded, 0);

        let sets = get_frames_sets(&ctx, 1).expect("the Objects list reloads");
        assert_eq!(sets.len(), 1);
        assert_eq!(sets[0].member_count, N as usize);
        let set_id = sets[0].frames_set.id.unwrap();
        assert_eq!(sets[0].frames_set.total_exp_time, Some(N as f64 * 300.0));

        let reconciled = reconcile_frame_set_nights(&ctx, set_id).expect("reconcile on open");
        assert!(!reconciled.changed, "the nights generation stored are the derived ones");
        let detail = get_frame_set_detail(&ctx, set_id).expect("detail on open");
        let in_sessions: usize = detail
            .nights
            .iter()
            .flat_map(|n| &n.sessions)
            .map(|s| s.frames.len())
            .sum();
        assert_eq!(in_sessions, N as usize, "every light sits in a session of the set");
        crate::api::calibration::get_calibration_hierarchy_for_frame_set(&ctx, set_id)
            .expect("calibration hierarchy on open");
        crate::api::analysis::get_analysis_for_frame_set(&ctx, set_id).expect("analysis on open");
        crate::api::collab::get_frame_set_project_status(&ctx, set_id).expect("project status on open");
        {
            let conn = ctx.db.get().unwrap().conn();
            crate::registration::db::get_frame_set_reference(&conn, set_id).expect("reference on open");
        }

        // Recalculate nights (the page's button) rewrites every night and session.
        recalculate_frame_set_nights(&ctx, set_id).expect("recalculate nights");
        let again = get_frame_set_detail(&ctx, set_id).expect("detail after recalculate");
        let again_members: usize = again
            .nights
            .iter()
            .flat_map(|n| &n.sessions)
            .map(|s| s.frames.len())
            .sum();
        assert_eq!(again_members, N as usize);
    }

    /// A second run finds every LIGHT already in a set: no new sets, and the
    /// already-in-sets counter reports them.
    #[test]
    fn auto_generate_skips_frames_already_in_sets() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = ctx.db.get().unwrap().conn();
            insert_light(
                &conn,
                1,
                "M31",
                "2026-03-05T22:10:00+00:00",
                Some(10.00),
                Some(41.00),
            );
            insert_light(
                &conn,
                2,
                "M31",
                "2026-03-05T22:20:00+00:00",
                Some(10.01),
                Some(41.01),
            );
        }

        let first = auto_generate_frame_sets(&ctx, Some(1), None, &NullEmitter).expect("first run");
        assert_eq!(first.sets_created, 1);

        let second =
            auto_generate_frame_sets(&ctx, Some(1), None, &NullEmitter).expect("second run");
        assert_eq!(second.sets_created, 0);
        assert_eq!(second.frames_clustered, 0);
        assert_eq!(second.frames_already_in_sets, 2);
    }

    /// Spec §6.1 (F5): flips `calibrated_externally`/`attested_at`, refuses a
    /// zipped set, and refuses a set that does not exist.
    #[test]
    fn attestation_command_flips_the_flag_marks_dirty_and_refuses_a_zipped_set() {
        let (_tmp, ctx) = test_ctx();
        let set_id = {
            let conn = crate::api::db(&ctx).unwrap().conn();
            conn.execute("INSERT INTO frames_set (name) VALUES ('S')", [])
                .unwrap();
            conn.last_insert_rowid()
        };
        crate::api::frame_sets::set_frame_set_attestation(&ctx, set_id, true).unwrap();
        #[cfg(all(feature = "render", feature = "solver"))]
        assert!(
            crate::api::collab_autopublish::is_set_dirty_for_test(set_id),
            "set_frame_set_attestation must mark the set dirty for auto-publish"
        );
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            assert!(crate::db::collab::frames_set_attested(&conn, set_id).unwrap());
            conn.execute(
                "UPDATE frames_set SET is_archived = 1, archived_at = '2026-09-01T00:00:00Z' WHERE id = ?1",
                [set_id],
            )
            .unwrap();
        }
        assert!(matches!(
            crate::api::frame_sets::set_frame_set_attestation(&ctx, set_id, false),
            Err(crate::api::ApiError::Invalid(_))
        ));
        assert!(matches!(
            crate::api::frame_sets::set_frame_set_attestation(&ctx, 4242, true),
            Err(crate::api::ApiError::NotFound(_))
        ));
    }

    #[test]
    fn rename_archive_and_delete_a_frame_set() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            conn.execute("INSERT INTO frames_set (id, name) VALUES (1, 'A'), (2, 'B')", [])
                .unwrap();
        }
        rename_frames_set(&ctx, 1, "Renamed").unwrap();
        archive_frame_set(&ctx, 1).unwrap();
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            assert_eq!(
                conn.query_row("SELECT name FROM frames_set WHERE id = 1", [], |r| r
                    .get::<_, String>(0))
                    .unwrap(),
                "Renamed"
            );
            assert_eq!(count(&conn, "SELECT is_archived FROM frames_set WHERE id = 1"), 1);
        }
        delete_frames_set(&ctx, 2).unwrap();
        let conn = crate::api::db(&ctx).unwrap().conn();
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM frames_set"), 1);
    }

    #[test]
    fn delete_auto_generated_frame_sets_keeps_the_custom_ones() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            conn.execute(
                "INSERT INTO frames_set (id, name, is_custom) VALUES (1, 'Auto', 0), (2, 'Mine', 1)",
                [],
            )
            .unwrap();
        }
        assert_eq!(delete_auto_generated_frame_sets(&ctx).unwrap(), 1);
        let conn = crate::api::db(&ctx).unwrap().conn();
        assert_eq!(count(&conn, "SELECT id FROM frames_set"), 2);
    }

    #[test]
    fn mark_frame_set_custom_stores_the_flag_and_returns_the_row() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            seed_light_at(&conn, 10, "2025-09-13T21:55:00Z");
            seed_set_with_night(&conn, 1, "2025-09-13T21:55:00Z", "2025-09-13T21:55:00Z", &[10]);
        }
        let set = mark_frame_set_custom(&ctx, 1).unwrap();
        assert_eq!(set.id, Some(1));
        assert!(set.is_custom);
        let conn = crate::api::db(&ctx).unwrap().conn();
        assert_eq!(count(&conn, "SELECT is_custom FROM frames_set WHERE id = 1"), 1);
        drop(conn);
        assert!(get_frame_set_detail(&ctx, 1).unwrap().nights.len() == 1);
        // A missing set is `Internal`: both hosts always answered 500 for it, never 404.
        assert!(matches!(get_frame_set_detail(&ctx, 99), Err(ApiError::Internal(_))));
    }

    #[test]
    fn remove_files_from_excluded_deletes_only_the_given_files() {
        let (_tmp, ctx) = test_ctx();
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            seed_light_at(&conn, 10, "2025-09-13T21:55:00Z");
            seed_light_at(&conn, 11, "2025-09-13T21:56:00Z");
            conn.execute(
                "INSERT INTO excluded_frames (file_id, reason) VALUES (10, 'x'), (11, 'y')",
                [],
            )
            .unwrap();
        }
        assert_eq!(get_excluded_frames_count(&ctx).unwrap(), 2);
        assert_eq!(remove_files_from_excluded(&ctx, &[10]).unwrap(), 1);
        assert_eq!(get_excluded_frames_count(&ctx).unwrap(), 1);
    }

    // ── Transparency of the lights in the detail (wave 6.5, display only) ──────

    /// Installs a stand-in star catalogue under the context's app-data folder (the identity reads the tier file's
    /// name, size and time only) and returns its identity, the one a stored zero point must carry to count.
    fn install_fake_catalogue(tmp: &tempfile::TempDir) -> String {
        let dir = tmp.path().join("catalogs").join("smac_gaia");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("stars.smac"), b"x").unwrap();
        crate::analysis::transparency::installed_catalog_identity(tmp.path()).expect("the fake catalogue reads")
    }

    fn seed_analysis(conn: &Connection, id: i64, zero_point: f64, catalog: &str) {
        let analysis = crate::models::FrameAnalysis {
            id: None,
            frame_id: id,
            file_id: id,
            stars_detected: 200,
            median_fwhm: 4.0,
            median_eccentricity: 0.1,
            median_snr: 100.0,
            median_hfr: 2.0,
            frame_snr: 30.0,
            snr_weight: 1.0,
            psf_signal: 100.0,
            background: 100.0,
            noise: 5.0,
            detection_threshold: 5.0,
            width: 4000,
            height: 3000,
            source_channels: 1,
            trail_r_squared: 0.0,
            possibly_trailed: false,
            median_beta: None,
            quality_score: None,
            config_hash: Some("t".into()),
            analyzed_at: "2026-03-01T23:00:00Z".into(),
            measure_version: Some(crate::star_measure::MEASURE_VERSION),
            stars_refused: None,
            frame_verdict: None,
            zero_point: Some(zero_point),
            zp_stars: Some(80),
            zp_sigma: Some(0.03),
            zp_version: Some(crate::analysis::zero_point::ZP_VERSION),
            zp_catalog: Some(catalog.to_string()),
            zp_refusal: None,
            zp_list_stars: None,
            zp_window_bright: None,
            zp_window_slope: None,
        };
        crate::plate_solve::storage::insert_plate_solve(
            conn,
            &crate::plate_solve::storage::PlateSolveRecord {
                id: None,
                frame_id: id,
                crpix1: 2000.0,
                crpix2: 1500.0,
                crval1: 10.0,
                crval2: 41.0,
                cd1_1: -2.5e-4,
                cd1_2: 0.0,
                cd2_1: 0.0,
                cd2_2: 2.5e-4,
                sip_order: None,
                sip_a_coeffs: None,
                sip_b_coeffs: None,
                sip_ap_coeffs: None,
                sip_bp_coeffs: None,
                matched_stars: 300,
                total_detected: 400,
                rms_residual_px: 0.3,
                rms_residual_arcsec: 0.3,
                pixel_scale_arcsec: 1.0,
                field_rotation_deg: 0.0,
                solve_time_ms: 10,
                catalog_used: "test".into(),
                algorithm_used: "test".into(),
                solved_at: "2026-03-01T23:00:00Z".into(),
                expected_catalog_stars_in_fov: None,
                inlier_ratio: None,
                log10_odds: None,
            },
        )
        .unwrap();
        crate::db::analysis::upsert_frame_analysis(conn, &analysis).unwrap();
    }

    /// Frame set 1 over two nights with 30 analysed lights whose zero points run 20.00 .. 20.29 (the nearest-rank
    /// reference of the rig is 20.26, so the 20.00 frame lost 0.26 mag), one light with no analysis and one dark.
    /// Returns the ids `(thirty lights, the unanalysed light, the dark)`.
    fn seed_set_with_a_reference(conn: &Connection, catalog: &str) -> (Vec<i64>, i64, i64) {
        conn.execute("INSERT INTO frames_set (id, name) VALUES (1, 'M 31')", []).unwrap();
        let mut sessions = Vec::new();
        for night in 1..=2 {
            conn.execute(
                "INSERT INTO imaging_nights (frames_set_id, start_time, end_time) VALUES (1, ?1, ?1)",
                [format!("2026-03-0{night}T20:00:00Z")],
            )
            .unwrap();
            let night_id = conn.last_insert_rowid();
            conn.execute("INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'CamA')", [night_id]).unwrap();
            sessions.push(conn.last_insert_rowid());
        }
        let mut next = 1i64;
        let mut add = |imagetyp: &str, night: usize| -> i64 {
            let id = next;
            next += 1;
            conn.execute(
                "INSERT INTO files (id, path, filename, size, modified_at, format)
                 VALUES (?1, ?2, ?3, 0, '2026-03-01T00:00:00Z', 'FITS')",
                params![id, format!("/t/{id}.fits"), format!("{id}.fits")],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO frames (id, file_id, imagetyp, is_master, instrume, telescop, focallen, gain, xbinning,
                                     filter, date_obs, exptime)
                 VALUES (?1, ?1, ?2, 0, 'CamA', 'Scope', 540.0, 56.0, 1, 'L', ?3, 120.0)",
                params![id, imagetyp, format!("2026-03-0{}T21:{:02}:00Z", night + 1, id % 60)],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
                [sessions[night], id],
            )
            .unwrap();
            id
        };
        let mut lights = Vec::new();
        for i in 0..30usize {
            let id = add("Light", i % 2);
            seed_analysis(conn, id, 20.0 + 0.01 * i as f64, catalog);
            lights.push(id);
        }
        let unanalysed = add("Light", 0);
        let dark = add("Dark", 0);
        (lights, unanalysed, dark)
    }

    fn rows_by_frame_id(detail: &crate::models::FrameSetDetail) -> std::collections::HashMap<i64, crate::models::SessionFrameRow> {
        detail
            .nights
            .iter()
            .flat_map(|n| n.sessions.iter())
            .flat_map(|s| s.frames.iter().cloned())
            .map(|r| (r.frame.as_ref().and_then(|f| f.id).expect("a frame id"), r))
            .collect()
    }

    #[test]
    fn frame_set_detail_carries_each_lights_transparency() {
        let (tmp, ctx) = test_ctx();
        let catalog = install_fake_catalogue(&tmp);
        let (lights, unanalysed, dark) = {
            let conn = crate::api::db(&ctx).unwrap().conn();
            seed_set_with_a_reference(&conn, &catalog)
        };
        let detail = get_frame_set_detail(&ctx, 1).unwrap();
        let rows = rows_by_frame_id(&detail);
        // The hazy light (zero point 20.00) lost the difference to the reference 20.26.
        let hazy = &rows[&lights[0]].transparency;
        assert!((hazy.loss_mag.expect("a loss") - 0.26).abs() < 1e-9, "{hazy:?}");
        assert_eq!(hazy.reason, None);
        assert_eq!(hazy.zero_point, Some(20.0));
        // A light at the reference lost nothing.
        assert!(rows[&lights[26]].transparency.loss_mag.expect("a loss").abs() < 1e-9);
        // A light with no analysis says why.
        let t = &rows[&unanalysed].transparency;
        assert_eq!((t.loss_mag, t.reason.as_deref()), (None, Some("not analysed yet")));
        // A dark is no light: it keeps the unmeasured value, and the read did not ask for it.
        assert_eq!(rows[&dark].transparency, crate::models::Transparency::unmeasured());
        // The wire name.
        let wire = serde_json::to_value(&rows[&lights[0]]).unwrap();
        assert!(wire["transparency"]["lossMag"].is_number(), "{wire}");
    }

    #[test]
    fn frame_set_detail_survives_a_transparency_failure() {
        let (tmp, ctx) = test_ctx();
        let catalog = install_fake_catalogue(&tmp);
        let lights = {
            let conn = crate::api::db(&ctx).unwrap().conn();
            let seeded = seed_set_with_a_reference(&conn, &catalog);
            // The read needs the analysis table: without it the transparency read fails.
            conn.execute("DROP TABLE frame_analysis", []).unwrap();
            seeded.0
        };
        let detail = get_frame_set_detail(&ctx, 1).expect("the detail never fails over a display field");
        let rows = rows_by_frame_id(&detail);
        assert_eq!(rows.len(), 32, "every file is still listed");
        for id in &lights {
            let t = &rows[id].transparency;
            assert_eq!(t.loss_mag, None);
            // This sentence is produced only by the Err branch of the read (`unreadable_transparency`); a per-frame
            // reason is another sentence, so the assertion proves the read really errored for every light.
            assert_eq!(t.reason.as_deref(), Some("transparency could not be read"));
        }
    }

    /// The read path measures nothing: a light with a current analysis, star rows and a solve but no stored zero point
    /// shows a reason and no numbers, and its five zero point columns are still NULL afterwards.
    #[test]
    fn frame_set_detail_does_not_measure_anything() {
        let (tmp, ctx) = test_ctx();
        let catalog = install_fake_catalogue(&tmp);
        let (lights, _, _) = {
            let conn = crate::api::db(&ctx).unwrap().conn();
            seed_set_with_a_reference(&conn, &catalog)
        };
        let target = lights[5];
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            conn.execute(
                "UPDATE frame_analysis SET zero_point = NULL, zp_stars = NULL, zp_sigma = NULL, zp_version = NULL,
                                           zp_catalog = NULL, zp_refusal = NULL, zp_list_stars = NULL,
                                           zp_window_bright = NULL, zp_window_slope = NULL WHERE frame_id = ?1",
                [target],
            )
            .unwrap();
            let analysis_id: i64 =
                conn.query_row("SELECT id FROM frame_analysis WHERE frame_id = ?1", [target], |r| r.get(0)).unwrap();
            conn.execute(
                "INSERT INTO star_metrics (frame_analysis_id, x, y, peak, flux, fwhm, fwhm_x, fwhm_y, eccentricity, theta,
                                           fit_method, fit_residual)
                 VALUES (?1, 10, 10, 1000, 5000, 4, 4, 4, 0.1, 0, 'gaussian', 0.01)",
                [analysis_id],
            )
            .unwrap();
        }
        let detail = get_frame_set_detail(&ctx, 1).unwrap();
        let t = &rows_by_frame_id(&detail)[&target].transparency;
        assert_eq!((t.zero_point, t.zp_stars, t.zp_sigma, t.loss_mag), (None, None, None, None), "{t:?}");
        assert_eq!(
            t.reason.as_deref(),
            Some("transparency not measured yet — run Analyze on its frame set")
        );
        #[allow(clippy::type_complexity)]
        let columns: (
            Option<f64>,
            Option<i64>,
            Option<f64>,
            Option<i64>,
            Option<String>,
            Option<String>,
            Option<i64>,
            Option<f64>,
            Option<f64>,
        ) = {
            let conn = crate::api::db(&ctx).unwrap().conn();
            conn.query_row(
                "SELECT zero_point, zp_stars, zp_sigma, zp_version, zp_catalog,
                        zp_refusal, zp_list_stars, zp_window_bright, zp_window_slope
                 FROM frame_analysis WHERE frame_id = ?1",
                [target],
                |r| {
                    Ok((
                        r.get(0)?,
                        r.get(1)?,
                        r.get(2)?,
                        r.get(3)?,
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                        r.get(8)?,
                    ))
                },
            )
            .unwrap()
        };
        assert_eq!(columns, (None, None, None, None, None, None, None, None, None), "the read path computed nothing");
    }

    /// A master `Light` row keeps the placeholder: it is not a light of the read (it was not among the ids asked), so
    /// it has no loss even though its rig has a reference and it has an analysis of its own.
    #[test]
    fn a_master_light_keeps_the_placeholder() {
        let (tmp, ctx) = test_ctx();
        let catalog = install_fake_catalogue(&tmp);
        let master = 100i64;
        {
            let conn = crate::api::db(&ctx).unwrap().conn();
            let (lights, _, _) = seed_set_with_a_reference(&conn, &catalog);
            let session: i64 = conn
                .query_row("SELECT session_id FROM session_members WHERE frame_id = ?1", [lights[0]], |r| r.get(0))
                .unwrap();
            conn.execute(
                "INSERT INTO files (id, path, filename, size, modified_at, format)
                 VALUES (?1, '/t/master.fits', 'master.fits', 0, '2026-03-01T00:00:00Z', 'FITS')",
                [master],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO frames (id, file_id, imagetyp, is_master, instrume, telescop, focallen, gain, xbinning,
                                     filter, date_obs)
                 VALUES (?1, ?1, 'Light', 1, 'CamA', 'Scope', 540.0, 56.0, 1, 'L', '2026-03-02T21:59:00Z')",
                [master],
            )
            .unwrap();
            conn.execute("INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)", [session, master]).unwrap();
            // Far below the reference (20.26): were it asked about, it would show a loss of 1.26 mag.
            seed_analysis(&conn, master, 19.0, &catalog);
        }
        let detail = get_frame_set_detail(&ctx, 1).unwrap();
        let rows = rows_by_frame_id(&detail);
        let row = rows.get(&master).expect("the master is listed in the detail");
        assert!(row.frame.as_ref().is_some_and(|f| f.is_master));
        assert_eq!(row.transparency, crate::models::Transparency::unmeasured());
        assert_eq!(row.transparency.loss_mag, None);
        // The reference exists: an ordinary light of the same rig has its loss.
        let hazy = rows.values().find(|r| r.frame.as_ref().is_some_and(|f| f.id == Some(1))).unwrap();
        assert!(hazy.transparency.loss_mag.is_some(), "{:?}", hazy.transparency);
    }
}

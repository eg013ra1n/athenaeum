// collab: catalog-side storage for Stage II collaboration projects (slice 3).
//
// Three tables (created in `db/schema.rs::init_db`), all owned here:
//
//   * `collab_projects` — poll cache, one row per project I'm a member of.
//     Refreshed wholesale on each hub poll; holds the RAW signed membership
//     snapshot (payload + signature, base64) so slice-4's project
//     `PeerAuthorizer` can re-verify offline without re-fetching.
//   * `project_links` — local project↔frame-set links. NEVER sent to the hub
//     (spec §7); the hub knows nothing about which of my sets back a project.
//   * `project_link_intents` — "publish as project" deep-link intents: when the
//     portal /new form was prefilled from a set, the next poll auto-links the
//     newly appeared project whose target matches (spec §8).

use anyhow::Result;
use rusqlite::{params, Connection, OptionalExtension};

/// Column list shared by every read query, so `row_from_sql`'s index-based
/// `row.get(N)` calls can't silently drift out of sync with the SELECT.
const SELECT_COLS: &str = "project_id, slug, title, data_role, is_coordinator, require_approval, \
    pending_frames, project_status, target_name, target_ra_deg, target_dec_deg, \
    target_radius_deg, membership_version, snapshot_payload_b64, snapshot_signature_b64, \
    members_json, thresholds_version, thresholds_rules_json, auto_replicate, gov_caps_json, \
    synced_caps_json, hub_version, manifest_cursor, dictionary_version, dictionary_json, \
    policy_json, replication_paused, publish_mode, fetched_at, feed_epoch, holder_seq";

/// Spec 2026-10-01 P3: what the auto worker does for a project (local only).
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize, ts_rs::TS,
)]
#[serde(rename_all = "camelCase")]
pub enum PublishMode {
    #[default]
    Manual,
    AutoCalibrate,
    Automatic,
}

impl PublishMode {
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Manual => "manual",
            Self::AutoCalibrate => "auto_calibrate",
            Self::Automatic => "automatic",
        }
    }

    pub fn from_db(s: &str) -> Self {
        match s {
            "manual" => Self::Manual,
            "auto_calibrate" => Self::AutoCalibrate,
            "automatic" => Self::Automatic,
            other => {
                tracing::warn!(value = other, "unknown publish mode; read as manual");
                Self::Manual
            }
        }
    }
}

/// One cached collaboration project (poll snapshot, refreshed wholesale).
#[derive(Debug, Clone, PartialEq)]
pub struct CollabProjectRow {
    pub project_id: String,
    pub slug: String,
    pub title: String,
    pub data_role: String,
    pub is_coordinator: bool,
    pub require_approval: bool,
    /// The hub's `pendingFrames` moderation count (v3; was `pendingAnnouncements`).
    pub pending_frames: i64,
    pub project_status: String,
    pub target_name: String,
    pub target_ra_deg: f64,
    pub target_dec_deg: f64,
    pub target_radius_deg: f64,
    pub membership_version: i64,
    /// RAW signed snapshot (base64) — payload + detached signature — kept so
    /// slice-4's project `PeerAuthorizer` can re-verify offline.
    pub snapshot_payload_b64: String,
    pub snapshot_signature_b64: String,
    pub members_json: String,
    pub thresholds_version: Option<i32>,
    pub thresholds_rules_json: Option<String>,
    /// D3 §3.3 auto-replication toggle (default ON). LOCAL preference, never hub
    /// state: populated on read, **ignored on write** — [`upsert_project`] leaves
    /// the column out entirely so a wholesale poll refresh can't clobber it, and
    /// [`set_auto_replicate`] is the only writer.
    pub auto_replicate: bool,
    /// Current governance caps (current caps + a `"coordinator"` element when
    /// `is_coordinator`), '[]' default. HUB state, but with no dedicated
    /// setter — wholesale-refreshed by [`upsert_project`] like the rest of the
    /// poll snapshot.
    pub gov_caps_json: String,
    /// Caps as of the last successful manifest sync (P9). Written only by
    /// [`set_sync_state`]; [`upsert_project`] leaves it untouched.
    pub synced_caps_json: String,
    /// Last `projects.version` fully applied (0 default). Written only by
    /// [`set_sync_state`]; [`upsert_project`] leaves it untouched.
    pub hub_version: i64,
    /// Manifest-page cursor (P9): the highest `manifestVersion` applied so far
    /// (0 default). Written only by [`set_sync_state`]; [`upsert_project`]
    /// leaves it untouched.
    pub manifest_cursor: i64,
    /// Filter dictionary version, when the hub has one. Written only by
    /// [`set_dictionary`]; [`upsert_project`] leaves it untouched.
    pub dictionary_version: Option<i32>,
    /// Filter dictionary entries (JSON), when the hub has one. Written only by
    /// [`set_dictionary`]; [`upsert_project`] leaves it untouched.
    pub dictionary_json: Option<String>,
    /// LOCAL replication policy (default `{"mode":"all"}`). Written only by
    /// [`set_policy`]; [`upsert_project`] leaves it untouched.
    pub policy_json: String,
    /// LOCAL loss-guard trip flag (P14). Written only by
    /// [`set_replication_paused`]; [`upsert_project`] leaves it untouched.
    pub replication_paused: bool,
    /// LOCAL publish mode (spec 2026-10-01 P3), default Manual. Written only by
    /// [`set_publish_mode`]; [`upsert_project`] leaves it untouched.
    pub publish_mode: PublishMode,
    /// Set by SQL (`datetime('now')`); ignored on write, populated on read.
    pub fetched_at: String,
    /// The live feed's epoch cursor (wave 3, plan P5), paired with
    /// `hub_version` (`db::collab::set_feed_version`). `None` before the live
    /// session has ever synced this project. Written only by
    /// [`set_feed_version`]/[`set_holder_seq`]; [`upsert_project`] leaves it
    /// untouched, and [`mark_lost`] resets it like the rest of the sync state.
    pub feed_epoch: Option<String>,
    /// The device's position in the project's holder-map delta sequence
    /// (wave 3, plan P5/§6.1); `-1` means "no local holder map yet". Written
    /// only by [`set_holder_seq`]/[`set_feed_version`].
    pub holder_seq: i64,
}

fn row_from_sql(row: &rusqlite::Row) -> rusqlite::Result<CollabProjectRow> {
    Ok(CollabProjectRow {
        project_id: row.get(0)?,
        slug: row.get(1)?,
        title: row.get(2)?,
        data_role: row.get(3)?,
        is_coordinator: row.get::<_, i64>(4)? != 0,
        require_approval: row.get::<_, i64>(5)? != 0,
        pending_frames: row.get(6)?,
        project_status: row.get(7)?,
        target_name: row.get(8)?,
        target_ra_deg: row.get(9)?,
        target_dec_deg: row.get(10)?,
        target_radius_deg: row.get(11)?,
        membership_version: row.get(12)?,
        snapshot_payload_b64: row.get(13)?,
        snapshot_signature_b64: row.get(14)?,
        members_json: row.get(15)?,
        thresholds_version: row.get(16)?,
        thresholds_rules_json: row.get(17)?,
        auto_replicate: row.get::<_, i64>(18)? != 0,
        gov_caps_json: row.get(19)?,
        synced_caps_json: row.get(20)?,
        hub_version: row.get(21)?,
        manifest_cursor: row.get(22)?,
        dictionary_version: row.get(23)?,
        dictionary_json: row.get(24)?,
        policy_json: row.get(25)?,
        replication_paused: row.get::<_, i64>(26)? != 0,
        publish_mode: PublishMode::from_db(&row.get::<_, String>(27)?),
        fetched_at: row.get(28)?,
        feed_epoch: row.get(29)?,
        holder_seq: row.get(30)?,
    })
}

/// Insert or refresh the cache row for one project. Keyed on `project_id`; every
/// non-PK column is overwritten and `fetched_at` is stamped `datetime('now')`.
/// A refresh of a project marked lost ([`mark_lost`]) is a re-join: it clears
/// `lost_at`.
///
/// Twelve columns are deliberately NOT in the list, each written only by
/// dedicated setters so a wholesale poll refresh can never clobber it:
/// `auto_replicate`/`policy_json`/`replication_paused`/`publish_mode` are LOCAL
/// preferences; `manifest_cursor`/`synced_caps_json` are the manifest-sync
/// cursor ([`set_sync_state`], P9); `hub_version` is written by
/// [`set_sync_state`] AND by the wave-3 feed's [`set_feed_version`] (it is
/// also the live-feed version cursor, plan P5); `dictionary_version`/
/// `dictionary_json` are the filter dictionary ([`set_dictionary`]);
/// `feed_epoch`/`holder_seq` are the wave-3 live-feed cursor
/// ([`set_feed_version`], [`set_holder_seq`], [`set_holder_seq_only`],
/// [`reset_holder_seq`]); `canonical_grid_json` is the cached canonical grid
/// ([`set_canonical_grid`]). [`mark_lost`] resets the cursor columns. A freshly
/// inserted row takes each column's schema default.
pub fn upsert_project(conn: &Connection, row: &CollabProjectRow) -> Result<()> {
    conn.execute(
        "INSERT INTO collab_projects
            (project_id, slug, title, data_role, is_coordinator, require_approval,
             pending_frames, project_status, target_name, target_ra_deg, target_dec_deg,
             target_radius_deg, membership_version, snapshot_payload_b64, snapshot_signature_b64,
             members_json, thresholds_version, thresholds_rules_json, gov_caps_json)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)
         ON CONFLICT(project_id) DO UPDATE SET
            slug = excluded.slug,
            title = excluded.title,
            data_role = excluded.data_role,
            is_coordinator = excluded.is_coordinator,
            require_approval = excluded.require_approval,
            pending_frames = excluded.pending_frames,
            project_status = excluded.project_status,
            target_name = excluded.target_name,
            target_ra_deg = excluded.target_ra_deg,
            target_dec_deg = excluded.target_dec_deg,
            target_radius_deg = excluded.target_radius_deg,
            membership_version = excluded.membership_version,
            snapshot_payload_b64 = excluded.snapshot_payload_b64,
            snapshot_signature_b64 = excluded.snapshot_signature_b64,
            members_json = excluded.members_json,
            thresholds_version = excluded.thresholds_version,
            thresholds_rules_json = excluded.thresholds_rules_json,
            gov_caps_json = excluded.gov_caps_json,
            lost_at = NULL,
            fetched_at = datetime('now')",
        params![
            row.project_id,
            row.slug,
            row.title,
            row.data_role,
            row.is_coordinator as i64,
            row.require_approval as i64,
            row.pending_frames,
            row.project_status,
            row.target_name,
            row.target_ra_deg,
            row.target_dec_deg,
            row.target_radius_deg,
            row.membership_version,
            row.snapshot_payload_b64,
            row.snapshot_signature_b64,
            row.members_json,
            row.thresholds_version,
            row.thresholds_rules_json,
            row.gov_caps_json,
        ],
    )?;
    Ok(())
}

/// The account's publishing device for a project (amendment A6): the one
/// device of this account that may announce NEW frames.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PublishingDevice {
    /// Base64 of the device's public key (P3), as `own_device_id` spells it.
    pub device_id: String,
    pub name: Option<String>,
}

/// The cached publishing device of a project; `None` when nothing is bound
/// (or the project is not cached).
pub fn publishing_device(conn: &Connection, project_id: &str) -> Result<Option<PublishingDevice>> {
    let row: Option<(Option<String>, Option<String>)> = conn
        .query_row(
            "SELECT publishing_device_id, publishing_device_name FROM collab_projects
             WHERE project_id = ?1",
            params![project_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    Ok(match row {
        Some((Some(device_id), name)) => Some(PublishingDevice { device_id, name }),
        _ => None,
    })
}

/// Store the project's publishing device as the hub last reported it
/// (`/me/projects`, a `409 publishing_device`, or the switch reply) — the
/// ONLY writer of the two columns. Returns whether the bound DEVICE changed
/// (a rename alone is written but is not a change). A project that is not
/// cached is left alone (`false`).
pub fn set_publishing_device(
    conn: &Connection,
    project_id: &str,
    device: Option<&PublishingDevice>,
) -> Result<bool> {
    Ok(replace_publishing_device(conn, project_id, device)?.is_some())
}

/// [`set_publishing_device`], reporting the move: `Some(previous device)`
/// when the bound DEVICE changed (`Some(None)` = it was unbound), `None`
/// when it did not (or the project is not cached).
pub fn replace_publishing_device(
    conn: &Connection,
    project_id: &str,
    device: Option<&PublishingDevice>,
) -> Result<Option<Option<String>>> {
    // IMMEDIATE: it reads the stored binding before it writes (the project
    // rule for every read-then-write transaction).
    let tx = rusqlite::Transaction::new_unchecked(conn, rusqlite::TransactionBehavior::Immediate)?;
    let before: Option<Option<String>> = tx
        .query_row(
            "SELECT publishing_device_id FROM collab_projects WHERE project_id = ?1",
            params![project_id],
            |r| r.get(0),
        )
        .optional()?;
    let Some(before) = before else {
        return Ok(None);
    };
    tx.execute(
        "UPDATE collab_projects SET publishing_device_id = ?2, publishing_device_name = ?3
         WHERE project_id = ?1",
        params![
            project_id,
            device.map(|d| d.device_id.as_str()),
            device.and_then(|d| d.name.as_deref()),
        ],
    )?;
    tx.commit()?;
    Ok((before.as_deref() != device.map(|d| d.device_id.as_str())).then_some(before))
}

/// Record the manifest-sync cursor after a successful fetch (P9): the highest
/// `manifestVersion` applied (`manifest_cursor`) and the caps as of that sync
/// (`synced_caps_json`); plus the `projects.version` the version poll vouched
/// for (`hub_version`) — `None` leaves `hub_version` as it is (ruling R12: a
/// sync outside the poll never vouches for a version). The only writer of
/// `manifest_cursor`/`synced_caps_json` besides [`mark_lost`], which resets
/// them; `hub_version` is ALSO written by [`set_feed_version`] (the wave-3
/// live-feed version cursor, plan P5). A wholesale [`upsert_project`] poll
/// refresh never touches any of the three.
pub fn set_sync_state(
    conn: &Connection,
    project_id: &str,
    hub_version: Option<i64>,
    manifest_cursor: i64,
    synced_caps_json: &str,
) -> Result<()> {
    conn.execute(
        "UPDATE collab_projects
         SET hub_version = COALESCE(?2, hub_version), manifest_cursor = ?3,
             synced_caps_json = ?4
         WHERE project_id = ?1",
        params![project_id, hub_version, manifest_cursor, synced_caps_json],
    )?;
    Ok(())
}

/// Mark a project lost — the hub no longer lists it for me (R14). The row is
/// kept (my own frame rows hang off it) but hidden from [`list_projects`];
/// the sync state resets so a re-join fetches the whole manifest again (the
/// replica rows were deleted with the loss), including the wave-3 live-feed
/// cursor (`feed_epoch`/`holder_seq`) — a re-join is a fresh live session too.
/// A no-op on a row already lost. Returns the rows updated.
pub fn mark_lost(conn: &Connection, project_id: &str) -> Result<usize> {
    let n = conn.execute(
        "UPDATE collab_projects
         SET lost_at = datetime('now'), hub_version = 0, manifest_cursor = 0,
             synced_caps_json = '[]', feed_epoch = NULL, holder_seq = -1
         WHERE project_id = ?1 AND lost_at IS NULL",
        params![project_id],
    )?;
    Ok(n)
}

/// When a project was marked lost, or `None` when it is live (or unknown).
pub fn lost_at(conn: &Connection, project_id: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT lost_at FROM collab_projects WHERE project_id = ?1",
            params![project_id],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}

/// Record the project's filter dictionary (version + entries JSON), or clear it
/// (`None`, `None`) when the hub has none. The ONLY writer of these two
/// columns.
pub fn set_dictionary(
    conn: &Connection,
    project_id: &str,
    version: Option<i32>,
    entries_json: Option<&str>,
) -> Result<()> {
    conn.execute(
        "UPDATE collab_projects SET dictionary_version = ?2, dictionary_json = ?3
         WHERE project_id = ?1",
        params![project_id, version, entries_json],
    )?;
    Ok(())
}

/// The hub's canonical grid as last cached (spec §6.1, plan 6b-2 C16): the
/// canonical JSON of the normalized typed grid, never the hub's own text.
/// Written only here (`upsert_project` leaves the column alone). Returns
/// whether the stored value changed, which is what the refresh reports as a
/// grid move.
pub fn set_canonical_grid(
    conn: &Connection,
    project_id: &str,
    grid_json: Option<&str>,
) -> Result<bool> {
    let n = conn.execute(
        "UPDATE collab_projects SET canonical_grid_json = ?2
         WHERE project_id = ?1 AND canonical_grid_json IS NOT ?2",
        params![project_id, grid_json],
    )?;
    Ok(n > 0)
}

/// The cached canonical grid JSON (`None` when the hub has none).
pub fn canonical_grid(conn: &Connection, project_id: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT canonical_grid_json FROM collab_projects WHERE project_id = ?1",
            params![project_id],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}

/// Hub project-page extras (spec 2026-09-29 §5.5/§5.6): the goals JSON and
/// `[{displayName, lastSeenAt}]`. Written only here, beside `upsert_project`.
pub fn set_page_extras(
    conn: &Connection,
    project_id: &str,
    goals_json: Option<&str>,
    members_seen_json: &str,
) -> Result<()> {
    conn.execute(
        "UPDATE collab_projects SET goals_json = ?2, members_seen_json = ?3 WHERE project_id = ?1",
        params![project_id, goals_json, members_seen_json],
    )?;
    Ok(())
}

/// The project-page extras as last cached (`(None, "[]")` when never set).
pub fn page_extras(conn: &Connection, project_id: &str) -> Result<(Option<String>, String)> {
    Ok(conn.query_row(
        "SELECT goals_json, members_seen_json FROM collab_projects WHERE project_id = ?1",
        params![project_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?)
}

/// Advance the feed's version cursor (plan P5: `hub_version` is that cursor)
/// and stamp `feed_epoch`. The only writer of `feed_epoch` besides
/// [`set_holder_seq`] and [`mark_lost`] (which resets it); `hub_version` is
/// also written by [`set_sync_state`].
pub fn set_feed_version(
    conn: &Connection,
    project_id: &str,
    epoch: &str,
    version: i64,
) -> Result<usize> {
    Ok(conn.execute(
        "UPDATE collab_projects SET feed_epoch = ?2, hub_version = ?3 WHERE project_id = ?1",
        params![project_id, epoch, version],
    )?)
}

/// Advance the holder cursor AND stamp `feed_epoch` in the same write. Not
/// the only writer of either column any more (fix round 3, item 5 fixes this
/// doc's earlier "ONLY writer" claim): [`set_holder_seq_only`] writes
/// `holder_seq` alone, and [`mark_lost`] resets both. Callers that must NOT
/// move `feed_epoch` (an epoch reload's holder-side snapshot loading BEFORE
/// anything stamps the new epoch — fix round 2, item 2) use
/// [`set_holder_seq_only`] instead, never this function.
pub fn set_holder_seq(
    conn: &Connection,
    project_id: &str,
    epoch: &str,
    holder_seq: i64,
) -> Result<usize> {
    Ok(conn.execute(
        "UPDATE collab_projects SET feed_epoch = ?2, holder_seq = ?3 WHERE project_id = ?1",
        params![project_id, epoch, holder_seq],
    )?)
}

/// Set ONLY `holder_seq`, never `feed_epoch` (fix round 2, item 2; named and
/// generalized in fix round 3, item 5 — the [`crate::api::collab_live::feed::HolderSide`]
/// contract: every implementation persists its own seq through THIS setter
/// alone, never through [`set_holder_seq`], which would also stamp
/// `feed_epoch` and reopen the I1 bug one call earlier (a holder-side write
/// that moves the epoch before its own reload, or a re-announce that follows
/// it, has actually finished).
pub fn set_holder_seq_only(conn: &Connection, project_id: &str, holder_seq: i64) -> Result<usize> {
    Ok(conn.execute(
        "UPDATE collab_projects SET holder_seq = ?2 WHERE project_id = ?1",
        params![project_id, holder_seq],
    )?)
}

/// Reset the holder cursor to "no local holder map" (`-1`) WITHOUT touching
/// `feed_epoch` (fix round 2, item 2) — [`set_holder_seq_only`] with `-1`.
/// An epoch reload's holder-side snapshot must load fresh BEFORE anything
/// stamps the new epoch: `feed_epoch` moves only in the caller's own final
/// `set_feed_version` write, once the holder reload and the own-frame
/// re-announce have both already succeeded.
pub fn reset_holder_seq(conn: &Connection, project_id: &str) -> Result<usize> {
    set_holder_seq_only(conn, project_id, -1)
}

/// Set the LOCAL replication policy (JSON, e.g. `{"mode":"all"}`). The ONLY
/// writer of `policy_json`.
pub fn set_policy(conn: &Connection, project_id: &str, policy_json: &str) -> Result<()> {
    conn.execute(
        "UPDATE collab_projects SET policy_json = ?2 WHERE project_id = ?1",
        params![project_id, policy_json],
    )?;
    Ok(())
}

/// Set the LOCAL loss-guard trip flag (P14). The ONLY writer of
/// `replication_paused`.
pub fn set_replication_paused(conn: &Connection, project_id: &str, paused: bool) -> Result<()> {
    conn.execute(
        "UPDATE collab_projects SET replication_paused = ?2 WHERE project_id = ?1",
        params![project_id, paused as i64],
    )?;
    Ok(())
}

/// Set the LOCAL publish mode (spec 2026-10-01 P3). The ONLY writer of
/// `publish_mode`. Returns the number of rows updated (0 when the project
/// isn't cached), same contract as [`set_auto_replicate`].
pub fn set_publish_mode(conn: &Connection, project_id: &str, mode: PublishMode) -> Result<usize> {
    let updated = conn.execute(
        "UPDATE collab_projects SET publish_mode = ?2 WHERE project_id = ?1",
        params![project_id, mode.as_db()],
    )?;
    Ok(updated)
}

/// Persist the last publish run's summary JSON (local only).
pub fn set_last_publish_run(conn: &Connection, project_id: &str, json: &str) -> Result<()> {
    conn.execute(
        "UPDATE collab_projects SET last_publish_run = ?2 WHERE project_id = ?1",
        params![project_id, json],
    )?;
    Ok(())
}

pub fn last_publish_run(conn: &Connection, project_id: &str) -> Result<Option<String>> {
    Ok(conn
        .query_row(
            "SELECT last_publish_run FROM collab_projects WHERE project_id = ?1",
            [project_id],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()?
        .flatten())
}

/// All cached projects I am still a member of, ordered by title. Projects
/// marked lost ([`mark_lost`]) are left out; [`get_project`] still reads them.
pub fn list_projects(conn: &Connection) -> Result<Vec<CollabProjectRow>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT {SELECT_COLS} FROM collab_projects WHERE lost_at IS NULL ORDER BY title"
    ))?;
    let rows = stmt
        .query_map([], row_from_sql)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// One cached project by id, if present.
pub fn get_project(conn: &Connection, project_id: &str) -> Result<Option<CollabProjectRow>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLS} FROM collab_projects WHERE project_id = ?1"),
        params![project_id],
        row_from_sql,
    )
    .optional()
    .map_err(Into::into)
}

/// The lost-aware read (R14, carried from the Task 8 review to wave 2 Task
/// 11): `None` when the project was never cached, OR when it is marked lost
/// (`lost_at` set — this device is no longer a member). Every ACTION path
/// that takes a project id (publish, link, sync, approve/reject, policy,
/// resolve-loss, auto-publish toggle) reads through here instead of
/// [`get_project`], so a lost project's id can no longer be used to act on
/// it; [`list_projects`] already hides lost projects from the card list, and
/// a read-only detail lookup keeps using [`get_project`] directly.
pub fn get_live_project(conn: &Connection, project_id: &str) -> Result<Option<CollabProjectRow>> {
    let Some(row) = get_project(conn, project_id)? else {
        return Ok(None);
    };
    if lost_at(conn, project_id)?.is_some() {
        return Ok(None);
    }
    Ok(Some(row))
}

/// Set one project's auto-replication preference (D3 §3.3) — the ONLY writer of
/// `collab_projects.auto_replicate`. Returns the number of rows updated (0 when
/// the project isn't cached, e.g. a membership pruned between read and write).
pub fn set_auto_replicate(conn: &Connection, project_id: &str, enabled: bool) -> Result<usize> {
    let updated = conn.execute(
        "UPDATE collab_projects SET auto_replicate = ?2 WHERE project_id = ?1",
        params![project_id, enabled as i64],
    )?;
    Ok(updated)
}

/// Link a frame set to a project locally (idempotent — a repeated link is a
/// no-op). NEVER sent to the hub.
pub fn link_set(conn: &Connection, project_id: &str, frames_set_id: i64) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO project_links (project_id, frames_set_id) VALUES (?1, ?2)",
        params![project_id, frames_set_id],
    )?;
    Ok(())
}

/// Remove a project↔frame-set link. Returns the number of rows removed (0 when
/// the link was already gone, e.g. cascaded away by a set delete).
pub fn unlink_set(conn: &Connection, project_id: &str, frames_set_id: i64) -> Result<usize> {
    let removed = conn.execute(
        "DELETE FROM project_links WHERE project_id = ?1 AND frames_set_id = ?2",
        params![project_id, frames_set_id],
    )?;
    Ok(removed)
}

/// The frame-set ids linked to a project, ascending.
pub fn linked_set_ids(conn: &Connection, project_id: &str) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT frames_set_id FROM project_links WHERE project_id = ?1 ORDER BY frames_set_id",
    )?;
    let ids = stmt
        .query_map(params![project_id], |r| r.get(0))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(ids)
}

/// Whether a given frame set is linked to a project.
pub fn is_set_linked(conn: &Connection, project_id: &str, frames_set_id: i64) -> Result<bool> {
    let exists: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM project_links WHERE project_id = ?1 AND frames_set_id = ?2)",
        params![project_id, frames_set_id],
        |r| r.get(0),
    )?;
    Ok(exists)
}

/// Every project id linked to any of the given frame sets, deduplicated
/// (collab v3 wave 2, Task 10, R16): `request_auto_publish_for_sets` stores
/// the raw set ids without a DB handle at the call site, so the auto-publish
/// worker resolves them to projects here at drain time.
pub fn project_ids_for_sets(conn: &Connection, set_ids: &[i64]) -> Result<Vec<String>> {
    if set_ids.is_empty() {
        return Ok(Vec::new());
    }
    // Chunked at MAX_BIND_PARAMS (issue #29); the DISTINCT is redone across
    // chunks with a set, and the result comes back sorted.
    let ids = super::query_in_chunks(
        conn,
        set_ids,
        &[],
        |placeholders| {
            format!(
                "SELECT DISTINCT project_id FROM project_links WHERE frames_set_id IN ({placeholders})"
            )
        },
        |r| r.get::<_, String>(0),
    )?;
    let distinct: std::collections::BTreeSet<String> = ids.into_iter().collect();
    Ok(distinct.into_iter().collect())
}

/// Record a "publish as project" intent for a set (its target RA/Dec captured at
/// prefill time). The next poll matches a newly appeared project's target
/// against this and auto-links the source set. Returns the new intent id.
pub fn add_link_intent(
    conn: &Connection,
    frames_set_id: i64,
    ra_deg: f64,
    dec_deg: f64,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO project_link_intents (frames_set_id, ra_deg, dec_deg) VALUES (?1, ?2, ?3)",
        params![frames_set_id, ra_deg, dec_deg],
    )?;
    Ok(conn.last_insert_rowid())
}

/// All pending link intents as `(intent_id, frames_set_id, ra_deg, dec_deg)`,
/// oldest first.
pub fn list_link_intents(conn: &Connection) -> Result<Vec<(i64, i64, f64, f64)>> {
    let mut stmt = conn.prepare(
        "SELECT id, frames_set_id, ra_deg, dec_deg FROM project_link_intents ORDER BY id",
    )?;
    let rows = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(rows)
}

/// Delete a link intent once it's been consumed (or abandoned).
pub fn delete_link_intent(conn: &Connection, intent_id: i64) -> Result<()> {
    conn.execute(
        "DELETE FROM project_link_intents WHERE id = ?1",
        params![intent_id],
    )?;
    Ok(())
}

/// Delete link intents older than `days` days (by `created_at`). A stale intent
/// must not silently auto-link an unrelated "new" project that appears weeks
/// later, so the refresh loop expires them first. Returns the number removed.
pub fn delete_intents_older_than(conn: &Connection, days: i64) -> Result<usize> {
    let removed = conn.execute(
        "DELETE FROM project_link_intents WHERE created_at < datetime('now', ?1)",
        params![format!("-{days} days")],
    )?;
    Ok(removed)
}

// ── Filter mappings (spec 2026-09-28 §3.1) ──────────────────────────────────

#[derive(Debug, Clone, PartialEq)]
pub struct FilterMappingRow {
    pub account: String,
    pub instrume: String,
    pub filter_raw: String,
    pub canonical: String,
}

/// Every mapping of `account` (lower-cased by the caller — `api::collab`
/// lower-cases the signed-in e-mail once).
pub fn filter_mappings_for_account(
    conn: &Connection,
    account: &str,
) -> Result<Vec<FilterMappingRow>> {
    let mut stmt = conn.prepare(
        "SELECT account, instrume, filter_raw, canonical FROM collab_filter_mappings \
         WHERE account = ?1 ORDER BY instrume, filter_raw",
    )?;
    let rows = stmt
        .query_map(params![account], |r| {
            Ok(FilterMappingRow {
                account: r.get(0)?,
                instrume: r.get(1)?,
                filter_raw: r.get(2)?,
                canonical: r.get(3)?,
            })
        })?
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Trims `instrume`/`filter_raw` itself (defence in depth — the gate and
/// `api::collab::set_filter_mappings` already trim, but a caller that skips
/// that step must not silently create a key the gate's trimmed comparison
/// can never match).
pub fn upsert_filter_mapping(
    conn: &Connection,
    account: &str,
    instrume: &str,
    filter_raw: &str,
    canonical: &str,
) -> Result<()> {
    let instrume = instrume.trim();
    let filter_raw = filter_raw.trim();
    conn.execute(
        "INSERT INTO collab_filter_mappings (account, instrume, filter_raw, canonical, updated_at) \
         VALUES (?1, ?2, ?3, ?4, datetime('now')) \
         ON CONFLICT(account, instrume, filter_raw) DO UPDATE SET \
           canonical = excluded.canonical, updated_at = excluded.updated_at",
        params![account, instrume, filter_raw, canonical],
    )?;
    Ok(())
}

/// `true` when a row was removed. Trims `instrume`/`filter_raw` (same defence
/// in depth as [`upsert_filter_mapping`]).
pub fn delete_filter_mapping(
    conn: &Connection,
    account: &str,
    instrume: &str,
    filter_raw: &str,
) -> Result<bool> {
    let instrume = instrume.trim();
    let filter_raw = filter_raw.trim();
    let n = conn.execute(
        "DELETE FROM collab_filter_mappings WHERE account = ?1 AND instrume = ?2 AND filter_raw = ?3",
        params![account, instrume, filter_raw],
    )?;
    Ok(n > 0)
}

// ── Frame-set attestation (spec 2026-09-28 §6.1) ────────────────────────────

/// `false` when no such set. Clearing also clears `attested_at`.
pub fn set_frames_set_attestation(
    conn: &Connection,
    frames_set_id: i64,
    attested: bool,
) -> Result<bool> {
    let n = if attested {
        conn.execute(
            "UPDATE frames_set SET calibrated_externally = 1, attested_at = datetime('now') WHERE id = ?1",
            params![frames_set_id],
        )?
    } else {
        conn.execute(
            "UPDATE frames_set SET calibrated_externally = 0, attested_at = NULL WHERE id = ?1",
            params![frames_set_id],
        )?
    };
    Ok(n > 0)
}

/// `false` when no such set (the same "missing row reads as unattested"
/// convention as everywhere else in this module).
pub fn frames_set_attested(conn: &Connection, frames_set_id: i64) -> Result<bool> {
    let v: Option<i64> = conn
        .query_row(
            "SELECT calibrated_externally FROM frames_set WHERE id = ?1",
            params![frames_set_id],
            |r| r.get(0),
        )
        .optional()?;
    Ok(v.unwrap_or(0) != 0)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use rusqlite::Connection;

    fn test_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        conn
    }

    pub(crate) fn sample_row(id: &str) -> CollabProjectRow {
        CollabProjectRow {
            project_id: id.to_string(),
            slug: format!("{id}-slug"),
            title: format!("Project {id}"),
            data_role: "send_receive".into(),
            is_coordinator: true,
            require_approval: false,
            pending_frames: 0,
            project_status: "active".into(),
            target_name: "M101".into(),
            target_ra_deg: 210.8,
            target_dec_deg: 54.35,
            target_radius_deg: 1.5,
            membership_version: 1,
            snapshot_payload_b64: "cGF5bG9hZA==".into(),
            snapshot_signature_b64: "c2ln".into(),
            members_json: "[]".into(),
            thresholds_version: Some(1),
            thresholds_rules_json: Some("[]".into()),
            gov_caps_json: "[]".into(),
            // all ignored on write (local preference / sync-state / dictionary)
            auto_replicate: true,
            synced_caps_json: "[]".into(),
            hub_version: 0,
            manifest_cursor: 0,
            dictionary_version: None,
            dictionary_json: None,
            policy_json: r#"{"mode":"all"}"#.into(),
            replication_paused: false,
            publish_mode: crate::db::collab::PublishMode::Automatic,
            fetched_at: String::new(), // set by SQL
            feed_epoch: None,
            holder_seq: -1,
        }
    }

    /// D3 §3.3: the auto-replication toggle defaults ON, is written only through
    /// [`set_auto_replicate`], and a hub poll's wholesale re-upsert must never
    /// clobber it (the column is deliberately absent from `upsert_project`'s
    /// column list — it is LOCAL preference, never hub state).
    #[test]
    fn auto_replicate_defaults_on_and_survives_a_poll_upsert() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        assert!(
            get_project(&conn, "p-1").unwrap().unwrap().auto_replicate,
            "default ON — joining a project starts pulling published contributions"
        );

        assert_eq!(set_auto_replicate(&conn, "p-1", false).unwrap(), 1);
        assert!(!get_project(&conn, "p-1").unwrap().unwrap().auto_replicate);

        // A poll re-upserts every hub-mirrored column; the toggle is not one.
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        assert!(
            !get_project(&conn, "p-1").unwrap().unwrap().auto_replicate,
            "the hub poll never writes the local toggle"
        );
        assert!(
            !list_projects(&conn).unwrap()[0].auto_replicate,
            "the list view carries the same value"
        );

        assert_eq!(
            set_auto_replicate(&conn, "no-such-project", true).unwrap(),
            0,
            "an unknown project touches nothing"
        );
    }

    /// R14: a lost project is hidden, keeps its row and resets its sync
    /// state; a refresh upsert (re-join) clears the stamp. R12: a sync that
    /// vouches for no version leaves `hub_version` alone.
    #[test]
    fn mark_lost_hides_resets_and_a_rejoin_clears() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        set_sync_state(&conn, "p-1", Some(9), 7, r#"["x"]"#).unwrap();
        set_sync_state(&conn, "p-1", None, 8, "[]").unwrap();
        // `set_feed_version` also advances `hub_version` (P5: it IS that
        // cursor) — pass the same value `set_sync_state` already vouched for
        // so this doesn't disturb the assertion right below.
        set_feed_version(&conn, "p-1", "epoch-1", 9).unwrap();
        let row = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!((row.hub_version, row.manifest_cursor), (9, 8));

        assert_eq!(mark_lost(&conn, "p-1").unwrap(), 1);
        assert_eq!(mark_lost(&conn, "p-1").unwrap(), 0, "already lost");
        assert!(lost_at(&conn, "p-1").unwrap().is_some());
        assert!(list_projects(&conn).unwrap().is_empty(), "hidden");
        let row = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!((row.hub_version, row.manifest_cursor), (0, 0));
        assert_eq!(
            (row.feed_epoch, row.holder_seq),
            (None, -1),
            "the live-feed cursor resets with the rest of the sync state"
        );

        upsert_project(&conn, &sample_row("p-1")).unwrap();
        assert!(
            lost_at(&conn, "p-1").unwrap().is_none(),
            "a re-join clears it"
        );
        assert_eq!(list_projects(&conn).unwrap().len(), 1);
    }

    #[test]
    fn cache_upsert_list_roundtrip() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        upsert_project(&conn, &sample_row("p-2")).unwrap();

        // Upsert updates in place (no duplicate rows).
        let mut updated = sample_row("p-1");
        updated.title = "Renamed".into();
        updated.membership_version = 5;
        upsert_project(&conn, &updated).unwrap();

        let all = list_projects(&conn).unwrap();
        assert_eq!(all.len(), 2);
        let p1 = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!(p1.title, "Renamed");
        assert_eq!(p1.membership_version, 5);
        assert!(!p1.fetched_at.is_empty());
    }

    /// v3 (Task 2): a wholesale poll refresh ([`upsert_project`]) must never
    /// clobber the LOCAL columns — `publish_mode`, `policy_json` and
    /// `replication_paused` — any more than it clobbers `auto_replicate`.
    /// Wave 3 (Task 1): the same holds for the live-feed cursor
    /// (`feed_epoch`/`holder_seq`), set by [`set_feed_version`]/
    /// [`set_holder_seq`].
    /// A6 fix round 2 (M2): a catalog cached before A6 gets its manifest and
    /// feed cursors reset ONCE when the binding column first appears, so the
    /// next hello re-fetches (and re-derives `own` per device for) every
    /// row; a later `init_db` leaves the cursors alone.
    #[test]
    fn a_pre_a6_catalog_is_resynced_from_zero_once() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        set_sync_state(&conn, "p-1", Some(7), 5, "[]").unwrap();
        // The old shape: no binding columns yet.
        conn.execute_batch(
            "ALTER TABLE collab_projects DROP COLUMN publishing_device_id;
             ALTER TABLE collab_projects DROP COLUMN publishing_device_name;",
        )
        .unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        let row = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!(
            (row.hub_version, row.manifest_cursor),
            (0, 0),
            "full resync forced"
        );
        set_sync_state(&conn, "p-1", Some(9), 6, "[]").unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        let row = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!((row.hub_version, row.manifest_cursor), (9, 6), "only once");
    }

    /// A6: the binding store reports a DEVICE move (not a rename), survives
    /// a wholesale poll refresh, and ignores an uncached project.
    #[test]
    fn publishing_device_is_stored_and_reports_a_move() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        assert_eq!(publishing_device(&conn, "p-1").unwrap(), None);
        let a = PublishingDevice {
            device_id: "QUFB".into(),
            name: Some("Obs PC".into()),
        };
        assert!(
            set_publishing_device(&conn, "p-1", Some(&a)).unwrap(),
            "first bind"
        );
        let renamed = PublishingDevice {
            name: Some("Observatory".into()),
            ..a.clone()
        };
        assert!(
            !set_publishing_device(&conn, "p-1", Some(&renamed)).unwrap(),
            "a rename is not a move"
        );
        assert_eq!(
            publishing_device(&conn, "p-1").unwrap(),
            Some(renamed.clone())
        );
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        assert_eq!(
            publishing_device(&conn, "p-1").unwrap(),
            Some(renamed),
            "a poll refresh leaves the binding to its own writer"
        );
        assert!(
            set_publishing_device(&conn, "p-1", None).unwrap(),
            "unbound"
        );
        assert_eq!(publishing_device(&conn, "p-1").unwrap(), None);
        assert!(
            !set_publishing_device(&conn, "p-x", Some(&a)).unwrap(),
            "not cached"
        );
    }

    #[test]
    fn set_canonical_grid_reports_whether_it_changed() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        assert_eq!(canonical_grid(&conn, "p-1").unwrap(), None);
        assert!(set_canonical_grid(&conn, "p-1", Some("a")).unwrap());
        assert!(
            !set_canonical_grid(&conn, "p-1", Some("a")).unwrap(),
            "same value: no change"
        );
        assert!(set_canonical_grid(&conn, "p-1", None).unwrap());
        assert!(!set_canonical_grid(&conn, "p-1", None).unwrap());
    }

    #[test]
    fn upsert_project_preserves_local_columns() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();

        set_publish_mode(&conn, "p-1", PublishMode::AutoCalibrate).unwrap();
        set_policy(&conn, "p-1", r#"{"mode":"filter","filters":["R"]}"#).unwrap();
        set_replication_paused(&conn, "p-1", true).unwrap();
        set_feed_version(&conn, "p-1", "epoch-1", 9).unwrap();
        set_holder_seq(&conn, "p-1", "epoch-1", 3).unwrap();
        set_canonical_grid(&conn, "p-1", Some("{\"x\":1}")).unwrap();

        // A poll re-upserts every hub-mirrored column.
        let mut refreshed = sample_row("p-1");
        refreshed.title = "Refreshed".into();
        upsert_project(&conn, &refreshed).unwrap();

        let row = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!(row.title, "Refreshed", "the hub-mirrored column DID update");
        assert_eq!(
            row.publish_mode,
            PublishMode::AutoCalibrate,
            "publish_mode must survive the poll"
        );
        assert_eq!(
            row.policy_json, r#"{"mode":"filter","filters":["R"]}"#,
            "policy_json must survive the poll"
        );
        assert!(
            row.replication_paused,
            "replication_paused must survive the poll"
        );
        assert_eq!(
            canonical_grid(&conn, "p-1").unwrap().as_deref(),
            Some("{\"x\":1}"),
            "the grid must survive the poll"
        );
        assert_eq!(
            (row.feed_epoch.as_deref(), row.holder_seq),
            (Some("epoch-1"), 3),
            "the live-feed cursor must survive the poll"
        );
    }

    /// Fix round 2, item 2: `reset_holder_seq` touches ONLY `holder_seq` —
    /// `feed_epoch` must survive untouched, unlike `set_holder_seq`.
    #[test]
    fn reset_holder_seq_never_touches_feed_epoch() {
        let conn = test_conn();
        upsert_project(&conn, &sample_row("p-1")).unwrap();
        set_holder_seq(&conn, "p-1", "epoch-1", 3).unwrap();

        reset_holder_seq(&conn, "p-1").unwrap();

        let row = get_project(&conn, "p-1").unwrap().unwrap();
        assert_eq!(row.holder_seq, -1, "holder_seq reset");
        assert_eq!(
            row.feed_epoch.as_deref(),
            Some("epoch-1"),
            "feed_epoch untouched by the reset"
        );
    }

    /// v3 (Task 2): a catalog created before the rename still has
    /// `pending_announcements`. `init_db` must rename it to `pending_frames` in
    /// place, and a second `init_db` run (the next app start) must be a no-op.
    #[test]
    fn rename_pending_announcements_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();

        // Reproduce the pre-v3 shape exactly (no v3 columns at all).
        conn.execute("DROP TABLE collab_projects", []).unwrap();
        conn.execute(
            "CREATE TABLE collab_projects (
                project_id             TEXT PRIMARY KEY,
                slug                   TEXT NOT NULL,
                title                  TEXT NOT NULL,
                data_role              TEXT NOT NULL,
                is_coordinator         INTEGER NOT NULL DEFAULT 0,
                require_approval       INTEGER NOT NULL DEFAULT 0,
                pending_announcements  INTEGER NOT NULL DEFAULT 0,
                project_status         TEXT NOT NULL DEFAULT 'active',
                target_name            TEXT NOT NULL,
                target_ra_deg          REAL NOT NULL,
                target_dec_deg         REAL NOT NULL,
                target_radius_deg      REAL NOT NULL,
                membership_version     INTEGER NOT NULL,
                snapshot_payload_b64   TEXT NOT NULL,
                snapshot_signature_b64 TEXT NOT NULL,
                members_json           TEXT NOT NULL,
                thresholds_version     INTEGER,
                thresholds_rules_json  TEXT,
                fetched_at             TEXT NOT NULL DEFAULT (datetime('now'))
            )",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO collab_projects
                (project_id, slug, title, data_role, pending_announcements, target_name,
                 target_ra_deg, target_dec_deg, target_radius_deg, membership_version,
                 snapshot_payload_b64, snapshot_signature_b64, members_json)
             VALUES ('p-1', 'slug', 'Title', 'send_receive', 3, 'M42', 83.8, -5.4, 1.0, 1, 'x', 'x', '[]')",
            [],
        )
        .unwrap();

        let has = |col: &str| -> bool {
            let n: i64 = conn
                .query_row(
                    "SELECT COUNT(*) FROM pragma_table_info('collab_projects') WHERE name = ?1",
                    params![col],
                    |r| r.get(0),
                )
                .unwrap();
            n > 0
        };
        assert!(has("pending_announcements") && !has("pending_frames"));

        // Next app start, twice — the rename must be idempotent.
        crate::db::schema::init_db(&conn).unwrap();
        crate::db::schema::init_db(&conn).unwrap();

        assert!(
            has("pending_frames") && !has("pending_announcements"),
            "pending_announcements must be renamed to pending_frames, not duplicated"
        );
        let pending: i64 = conn
            .query_row(
                "SELECT pending_frames FROM collab_projects WHERE project_id = 'p-1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            pending, 3,
            "the existing moderation count survives the rename"
        );
    }

    #[test]
    fn links_and_intents_respect_fk_cascade() {
        let conn = test_conn();
        // A real frames_set row for the FK.
        conn.execute("INSERT INTO frames_set (name) VALUES ('S1')", [])
            .unwrap();
        let set_id = conn.last_insert_rowid();

        link_set(&conn, "p-1", set_id).unwrap();
        link_set(&conn, "p-1", set_id).unwrap(); // idempotent
        assert!(is_set_linked(&conn, "p-1", set_id).unwrap());
        assert_eq!(linked_set_ids(&conn, "p-1").unwrap(), vec![set_id]);

        let intent = add_link_intent(&conn, set_id, 210.8, 54.35).unwrap();
        assert_eq!(list_link_intents(&conn).unwrap().len(), 1);
        delete_link_intent(&conn, intent).unwrap();
        assert!(list_link_intents(&conn).unwrap().is_empty());

        // Deleting the set cascades the link away.
        add_link_intent(&conn, set_id, 1.0, 2.0).unwrap();
        conn.execute("DELETE FROM frames_set WHERE id = ?1", [set_id])
            .unwrap();
        assert!(linked_set_ids(&conn, "p-1").unwrap().is_empty());
        assert!(list_link_intents(&conn).unwrap().is_empty());

        assert_eq!(unlink_set(&conn, "p-1", set_id).unwrap(), 0, "already gone");
    }

    /// [`project_ids_for_sets`] feeds the auto-publish worker's set→project
    /// resolution (collab v3 wave 2, Task 10): two sets, one shared between
    /// two projects, one unlinked; dedup and the unrelated project are both
    /// pinned.
    #[test]
    fn project_ids_for_sets_dedups_and_ignores_unlinked() {
        let conn = test_conn();
        conn.execute("INSERT INTO frames_set (name) VALUES ('S1')", [])
            .unwrap();
        let set_a = conn.last_insert_rowid();
        conn.execute("INSERT INTO frames_set (name) VALUES ('S2')", [])
            .unwrap();
        let set_b = conn.last_insert_rowid();
        conn.execute("INSERT INTO frames_set (name) VALUES ('S3')", [])
            .unwrap();
        let set_unlinked = conn.last_insert_rowid();
        let _ = set_unlinked;

        link_set(&conn, "p-1", set_a).unwrap();
        link_set(&conn, "p-2", set_a).unwrap();
        link_set(&conn, "p-1", set_b).unwrap();

        let mut ids = project_ids_for_sets(&conn, &[set_a, set_b]).unwrap();
        ids.sort();
        assert_eq!(ids, vec!["p-1".to_string(), "p-2".to_string()]);

        assert!(project_ids_for_sets(&conn, &[set_unlinked])
            .unwrap()
            .is_empty());
        assert!(project_ids_for_sets(&conn, &[]).unwrap().is_empty());
    }

    #[test]
    fn expires_only_stale_link_intents() {
        let conn = test_conn();
        conn.execute("INSERT INTO frames_set (name) VALUES ('S1')", [])
            .unwrap();
        let set_id = conn.last_insert_rowid();

        // One fresh intent (created_at = now via the column default).
        let fresh = add_link_intent(&conn, set_id, 1.0, 2.0).unwrap();
        // One stale intent, backdated 8 days past its default created_at.
        let stale = add_link_intent(&conn, set_id, 3.0, 4.0).unwrap();
        conn.execute(
            "UPDATE project_link_intents SET created_at = datetime('now', '-8 days') WHERE id = ?1",
            params![stale],
        )
        .unwrap();

        let removed = delete_intents_older_than(&conn, 7).unwrap();
        assert_eq!(removed, 1, "only the 8-day-old intent expires");

        let remaining: Vec<i64> = list_link_intents(&conn)
            .unwrap()
            .into_iter()
            .map(|(id, ..)| id)
            .collect();
        assert_eq!(remaining, vec![fresh], "the fresh intent survives");
    }

    #[test]
    fn filter_mappings_are_scoped_by_account_and_upserted_by_key() {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::db::Database::new(tmp.path().join("c.db")).unwrap();
        let conn = db.conn();
        upsert_filter_mapping(&conn, "a@x.io", "QHY268M", "Slot 0", "L").unwrap();
        upsert_filter_mapping(&conn, "a@x.io", "QHY268M", "", "None").unwrap();
        upsert_filter_mapping(&conn, "b@x.io", "QHY268M", "Slot 0", "R").unwrap();
        // Same key again: replaced, not duplicated.
        upsert_filter_mapping(&conn, "a@x.io", "QHY268M", "Slot 0", "Ha").unwrap();

        let a = filter_mappings_for_account(&conn, "a@x.io").unwrap();
        assert_eq!(a.len(), 2);
        let slot = a.iter().find(|m| m.filter_raw == "Slot 0").unwrap();
        assert_eq!(slot.canonical, "Ha");
        assert_eq!(
            a.iter()
                .find(|m| m.filter_raw.is_empty())
                .unwrap()
                .canonical,
            "None"
        );
        assert_eq!(
            filter_mappings_for_account(&conn, "b@x.io").unwrap()[0].canonical,
            "R"
        );
        assert!(filter_mappings_for_account(&conn, "nobody@x.io")
            .unwrap()
            .is_empty());

        // A padded key trims to the SAME row (defence in depth — the gate
        // compares trimmed keys, so an untrimmed caller must not fork it).
        upsert_filter_mapping(&conn, "a@x.io", " QHY268M ", " Slot 0 ", "L").unwrap();
        let a = filter_mappings_for_account(&conn, "a@x.io").unwrap();
        assert_eq!(
            a.len(),
            2,
            "the padded key updated the existing row, not a new one"
        );
        let slot = a.iter().find(|m| m.filter_raw == "Slot 0").unwrap();
        assert_eq!(slot.instrume, "QHY268M");
        assert_eq!(slot.canonical, "L");

        assert!(
            delete_filter_mapping(&conn, "a@x.io", " QHY268M ", " Slot 0 ").unwrap(),
            "a padded key also deletes the trimmed row"
        );
        assert!(!delete_filter_mapping(&conn, "a@x.io", "QHY268M", "Slot 0").unwrap());
        assert_eq!(
            filter_mappings_for_account(&conn, "a@x.io").unwrap().len(),
            1
        );
    }

    #[test]
    fn frames_set_attestation_flag_round_trips() {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::db::Database::new(tmp.path().join("c.db")).unwrap();
        let conn = db.conn();
        conn.execute("INSERT INTO frames_set (name) VALUES ('S')", [])
            .unwrap();
        let id = conn.last_insert_rowid();
        assert!(!frames_set_attested(&conn, id).unwrap());
        assert!(set_frames_set_attestation(&conn, id, true).unwrap());
        assert!(frames_set_attested(&conn, id).unwrap());
        let at: Option<String> = conn
            .query_row(
                "SELECT attested_at FROM frames_set WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        assert!(at.is_some());
        assert!(set_frames_set_attestation(&conn, id, false).unwrap());
        assert!(!frames_set_attested(&conn, id).unwrap());
        let at: Option<String> = conn
            .query_row(
                "SELECT attested_at FROM frames_set WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        assert!(at.is_none());
        assert!(!set_frames_set_attestation(&conn, 9999, true).unwrap());
        // The set reader carries the flag.
        set_frames_set_attestation(&conn, id, true).unwrap();
        let (set, _) = crate::db::get_frames_sets_by_project(&conn, 1)
            .unwrap()
            .into_iter()
            .find(|(s, _)| s.id == Some(id))
            .unwrap();
        assert!(set.calibrated_externally);
        assert!(set.attested_at.is_some());
    }

    #[test]
    fn frames_set_attested_missing_id_reads_as_unattested() {
        let tmp = tempfile::tempdir().unwrap();
        let db = crate::db::Database::new(tmp.path().join("c.db")).unwrap();
        let conn = db.conn();
        assert!(!frames_set_attested(&conn, 9999).unwrap());
    }

    /// Issue #29 (C15): more set ids than the lowered variable limit; the
    /// DISTINCT holds across chunks.
    #[test]
    fn project_ids_for_sets_dedups_across_chunks() {
        let conn = test_conn();
        crate::db::test_support::lower_variable_limit(&conn);
        {
            let tx = conn.unchecked_transaction().unwrap();
            for id in 1..=1_500_i64 {
                tx.execute("INSERT INTO frames_set (id, name) VALUES (?1, 'S')", [id]).unwrap();
                // Two projects, both linked from sets in both chunks.
                link_set(&tx, if id % 2 == 0 { "p-even" } else { "p-odd" }, id).unwrap();
            }
            tx.commit().unwrap();
        }
        let set_ids: Vec<i64> = (1..=1_500).collect();
        assert_eq!(
            project_ids_for_sets(&conn, &set_ids).unwrap(),
            vec!["p-even".to_string(), "p-odd".to_string()]
        );
    }
}

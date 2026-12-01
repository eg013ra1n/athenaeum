//! Shared helpers for the manual-selection calibration endpoints.
//!
//! Both `athenaeum-tauri` and `athenaeum-web` expose
//! `get_calibration_sets_for_manual_selection` and
//! `get_subcalibration_sets_for_manual_selection`. Their bodies route through
//! `configurable_matcher::find_calibration_candidates` (the same engine
//! auto-link uses), and use these helpers to (1) build a synthetic `Frame`
//! from frame IDs / a calibration set id, and (2) load the engine's
//! `CalibrationCandidate` results back into the legacy `CalibrationSetWithScore`
//! response shape the React modals already consume.

use crate::calibration::finder::{CalibrationCandidate, CandidateMatchDetails};
use crate::models::{
    CalibrationSetDetail, CalibrationSetWithScore, Frame, ImageType, MatchDetails,
    ParameterStatus, ParameterVerdict,
};
use anyhow::{anyhow, Context, Result};
use chrono::{DateTime, Utc};
use rusqlite::{Connection, OptionalExtension};
use std::collections::HashMap;

/// Build a synthetic `Frame` representing the average parameters of the
/// supplied light frames so the candidate engine sees the same shape it uses
/// for auto-link. It carries the selection's most common size and a
/// representative file (that size's lowest frame id) for the origin.
pub fn synthesize_frame_for_lights(conn: &Connection, frame_ids: &[i64]) -> Result<Frame> {
    if frame_ids.is_empty() {
        return Err(anyhow!("No frame IDs provided"));
    }

    // Chunks of MAX_BIND_PARAMS (issue #29): a whole frame set can be selected.
    // The ids are sorted and de-duplicated by the helper and each chunk is
    // `ORDER BY id`, so the merged rows come back in id order exactly as the
    // one statement returned them (the size tie-break below depends on it).
    struct LightRow {
        instrume: Option<String>,
        binning: Option<String>,
        gain: Option<f64>,
        offset: Option<f64>,
        filter: Option<String>,
        temp: Option<f64>,
        exptime: Option<f64>,
        focallen: Option<f64>,
        telescop: Option<String>,
        date_obs: Option<String>,
        frame_id: i64,
        file_id: i64,
        size: Option<(i32, i32)>,
    }
    let light_rows = crate::db::query_in_chunks(
        conn,
        frame_ids,
        &[],
        |list| {
            format!(
                "SELECT instrume, binning, gain, offset, filter, ccd_temp, exptime, focallen, telescop, date_obs, id, file_id, naxis1, naxis2
                 FROM frames WHERE id IN ({list}) ORDER BY id"
            )
        },
        |row| {
            Ok(LightRow {
                instrume: row.get(0).ok(),
                binning: row.get(1).ok(),
                gain: row.get(2).ok(),
                offset: row.get(3).ok(),
                filter: row.get(4).ok(),
                temp: row.get::<_, Option<f64>>(5).ok().flatten(),
                exptime: row.get::<_, Option<f64>>(6).ok().flatten(),
                focallen: row.get(7).ok(),
                telescop: row.get(8).ok(),
                date_obs: row.get::<_, Option<String>>(9).ok().flatten(),
                frame_id: row.get::<_, i64>(10)?,
                file_id: row.get::<_, i64>(11)?,
                size: row
                    .get::<_, Option<i32>>(12)?
                    .zip(row.get::<_, Option<i32>>(13)?),
            })
        },
    )
    .context("querying frames")?;

    let mut instrumes: Vec<Option<String>> = Vec::new();
    let mut binnings: Vec<Option<String>> = Vec::new();
    let mut gains: Vec<Option<f64>> = Vec::new();
    let mut offsets: Vec<Option<f64>> = Vec::new();
    let mut filters: Vec<Option<String>> = Vec::new();
    let mut focallens: Vec<Option<f64>> = Vec::new();
    let mut telescops: Vec<Option<String>> = Vec::new();
    let mut temps: Vec<f64> = Vec::new();
    let mut exptimes: Vec<f64> = Vec::new();
    let mut earliest_date: Option<String> = None;
    let mut sized: Vec<(i64, i64, Option<(i32, i32)>)> = Vec::new();

    for r in light_rows {
        instrumes.push(r.instrume);
        binnings.push(r.binning);
        gains.push(r.gain);
        offsets.push(r.offset);
        filters.push(r.filter);
        if let Some(t) = r.temp {
            temps.push(t);
        }
        if let Some(e) = r.exptime {
            exptimes.push(e);
        }
        focallens.push(r.focallen);
        telescops.push(r.telescop);
        sized.push((r.frame_id, r.file_id, r.size));
        if let Some(d) = r.date_obs {
            earliest_date = match earliest_date.take() {
                Some(prev) if prev <= d => Some(prev),
                _ => Some(d),
            };
        }
    }

    // Geometry: the selection's most common size (ties -> the size whose first
    // frame has the lowest id), and that frame's file as the representative
    // whose stored header supplies the origin. `manual_assign_calibration`
    // re-checks every frame, so a minority size is refused there, not here.
    let mut by_size: HashMap<(i32, i32), (usize, i64, i64)> = HashMap::new(); // count, first frame id, its file id
    for &(frame_id, file_id, size) in &sized {
        if let Some(size) = size {
            let entry = by_size.entry(size).or_insert((0, frame_id, file_id));
            entry.0 += 1;
        }
    }
    if by_size.len() > 1 {
        tracing::warn!(
            count = by_size.len(),
            "lights in the manual selection differ in frame size; candidates are judged against the most common size"
        );
    }
    let chosen = by_size
        .into_iter()
        .max_by(|a, b| a.1 .0.cmp(&b.1 .0).then(b.1 .1.cmp(&a.1 .1)))
        .map(|(size, (_, _, file_id))| (size, file_id));

    let avg_temp = if temps.is_empty() {
        None
    } else {
        Some(temps.iter().sum::<f64>() / temps.len() as f64)
    };
    let avg_exptime = if exptimes.is_empty() {
        None
    } else {
        Some(exptimes.iter().sum::<f64>() / exptimes.len() as f64)
    };
    let date_obs = earliest_date
        .as_ref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));

    Ok(Frame {
        id: None,
        file_id: chosen.map(|c| c.1).unwrap_or(0),
        object: None,
        date_obs,
        telescop: most_common_option(&telescops),
        instrume: most_common_option(&instrumes),
        exptime: avg_exptime,
        filter: most_common_option(&filters),
        imagetyp: Some(ImageType::Light),
        is_master: false,
        gain: most_common_f64(&gains),
        offset: most_common_f64(&offsets),
        binning: most_common_option(&binnings),
        xbinning: None,
        ybinning: None,
        ccd_temp: avg_temp,
        set_temp: None,
        focallen: most_common_f64(&focallens),
        xpixsz: None,
        ypixsz: None,
        naxis1: chosen.map(|c| c.0 .0),
        naxis2: chosen.map(|c| c.0 .1),
        ra: None,
        dec: None,
        sitelat: None,
        lat_obs: None,
        sitelong: None,
        long_obs: None,
        objctra: None,
        objctdec: None,
        override_: false,
        swcreate: None,
        bayerpat: None,
        xbayroff: None,
        ybayroff: None,
        roworder: None,
        rotation: None,
        uuid: None,
        updated_at: None,
    })
}

/// Build a synthetic `Frame` from a calibration set's stored parameters and
/// determine which `source_type` (`flats` / `darks`) the candidate engine
/// should use when looking for sub-calibration.
pub fn synthesize_frame_for_set(conn: &Connection, set_id: i64) -> Result<(Frame, String)> {
    let mut stmt = conn.prepare(
        "SELECT imagetyp, instrume, binning, gain, offset, exptime, filter,
                ccd_temp, focallen, date_start
         FROM calibration_set WHERE id = ?1",
    ).context("preparing set lookup")?;

    let (imagetyp, instrume, binning, gain, offset, exptime, filter, ccd_temp, focallen, date_start): (
        String, Option<String>, Option<String>, Option<f64>, Option<f64>,
        Option<f64>, Option<String>, Option<f64>, Option<f64>, Option<String>,
    ) = stmt
        .query_row([set_id], |row| {
            Ok((
                row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?,
                row.get(5)?, row.get(6)?, row.get(7)?, row.get(8)?, row.get(9)?,
            ))
        })
        .with_context(|| format!("Calibration set {} not found", set_id))?;

    let source_type = match imagetyp.as_str() {
        "Flat" | "MasterFlat" => "flats",
        "Dark" | "MasterDark" => "darks",
        other => {
            return Err(anyhow!(
                "Sub-calibration is not defined for parent set imagetyp '{}'",
                other
            ))
        }
    }
    .to_string();

    let set_geometry = crate::calibration::geometry::geometry_for_set(conn, set_id)?;
    if set_geometry.mixed {
        tracing::warn!(
            set_id,
            "calibration set members differ in frame size; its sub-calibration list cannot judge geometry"
        );
    }
    let representative_file_id: i64 = conn
        .query_row(
            "SELECT f.file_id FROM calibration_set_frames csf
             JOIN frames f ON f.id = csf.frame_id
             WHERE csf.set_id = ?1 ORDER BY csf.frame_id LIMIT 1",
            [set_id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(0);

    let date_obs = date_start
        .as_ref()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|dt| dt.with_timezone(&Utc));

    let frame = Frame {
        id: None,
        file_id: representative_file_id,
        object: None,
        date_obs,
        telescop: None,
        instrume,
        exptime,
        filter,
        imagetyp: ImageType::from_str(&imagetyp),
        is_master: false,
        gain,
        offset,
        binning,
        xbinning: None,
        ybinning: None,
        ccd_temp,
        set_temp: None,
        focallen,
        xpixsz: None,
        ypixsz: None,
        naxis1: set_geometry.size.map(|s| s.0),
        naxis2: set_geometry.size.map(|s| s.1),
        ra: None,
        dec: None,
        sitelat: None,
        lat_obs: None,
        sitelong: None,
        long_obs: None,
        objctra: None,
        objctdec: None,
        override_: false,
        swcreate: None,
        bayerpat: None,
        xbayroff: None,
        ybayroff: None,
        roworder: None,
        rotation: None,
        uuid: None,
        updated_at: None,
    };

    Ok((frame, source_type))
}

/// One parameter's verdict, from the engine's own `ParameterMatch`.
fn verdict(name: &str, m: &crate::calibration::finder::ParameterMatch) -> ParameterVerdict {
    use crate::calibration::config::MatchMode;
    let status = if m.mode == MatchMode::Ignore {
        ParameterStatus::Match
    } else if m.unknown {
        ParameterStatus::Unknown
    } else if !m.matched {
        ParameterStatus::Mismatch
    } else if m.warning {
        ParameterStatus::Warning
    } else {
        ParameterStatus::Match
    };
    ParameterVerdict {
        name: name.to_string(),
        enforced: m.mode != MatchMode::Ignore,
        status,
        frame_value: m.frame_value.clone(),
        set_value: m.set_value.clone(),
        diff: m.diff,
        warning_threshold: m.warning_threshold,
        matching_threshold: m.matching_threshold,
    }
}

/// Every parameter the engine compared, in the order a card reads them:
/// identity first, then the numbers that usually decide a rejection.
pub fn verdicts_from_candidate(details: &CandidateMatchDetails) -> Vec<ParameterVerdict> {
    vec![
        verdict("instrume", &details.instrume),
        verdict("binning", &details.binning),
        verdict("geometry", &details.geometry),
        verdict("gain", &details.gain),
        verdict("offset", &details.offset),
        verdict("filter", &details.filter),
        verdict("exptime", &details.exptime),
        verdict("ccd_temp", &details.ccd_temp),
        verdict("focallen", &details.focallen),
        verdict("telescop", &details.telescop),
    ]
}

/// Map the engine's per-parameter `CandidateMatchDetails` into the legacy
/// `MatchDetails` shape consumed by the React modals.
pub fn match_details_from_candidate(details: &CandidateMatchDetails) -> MatchDetails {
    MatchDetails {
        instrume_match: details.instrume.matched,
        binning_match: details.binning.matched,
        gain_match: details.gain.matched,
        offset_match: details.offset.matched,
        exptime_match: details.exptime.matched,
        filter_match: details.filter.matched,
        temp_diff: details.temp_diff,
        date_diff_days: details.date_diff_days,
    }
}

/// Load a candidate's full `CalibrationSetDetail` via SQL and wrap it with the
/// engine's score and per-parameter details.
pub fn load_set_with_score(
    conn: &Connection,
    candidate: &CalibrationCandidate,
) -> Result<Option<CalibrationSetWithScore>> {
    let mut stmt = conn.prepare(
        "SELECT cs.id, cs.imagetyp, cs.exptime, cs.ccd_temp, cs.gain, cs.offset,
                cs.binning, cs.instrume, cs.filter, cs.date_start, cs.date_end,
                cs.temp_min, cs.temp_max, cs.frame_count, cs.focallen, cs.is_master_library,
                f.naxis1, f.naxis2, f.bayerpat, f.swcreate, f.xpixsz, fi.format,
                cs.uuid, cs.updated_at, cs.superseded_by_set_id
         FROM calibration_set cs
         LEFT JOIN calibration_set_frames csf ON csf.set_id = cs.id
         LEFT JOIN frames f ON f.id = csf.frame_id
         LEFT JOIN files fi ON fi.id = f.file_id
         WHERE cs.id = ?1
         GROUP BY cs.id",
    )?;

    let set_opt = stmt
        .query_row([candidate.set_id], |row| {
            let date_start: String = row.get::<_, Option<String>>(9)?.unwrap_or_default();
            let date_end: String = row.get::<_, Option<String>>(10)?.unwrap_or_default();
            let date_display = if date_start == date_end {
                date_start.chars().take(10).collect()
            } else {
                let s: String = date_start.chars().take(10).collect();
                let e: String = date_end.chars().take(10).collect();
                format!("{} - {}", s, e)
            };
            Ok(CalibrationSetDetail {
                id: row.get(0)?,
                imagetyp: ImageType::from_str(row.get::<_, String>(1)?.as_str())
                    .unwrap_or(ImageType::Flat),
                exptime: row.get(2)?,
                ccd_temp: row.get::<_, Option<f64>>(3)?.unwrap_or(0.0),
                gain: row.get(4)?,
                offset: row.get(5)?,
                binning: row.get(6)?,
                instrume: row.get(7)?,
                filter: row.get(8)?,
                date_start,
                date_end,
                temp_min: row.get::<_, Option<f64>>(11)?.unwrap_or(0.0),
                temp_max: row.get::<_, Option<f64>>(12)?.unwrap_or(0.0),
                frame_count: row.get::<_, Option<i64>>(13)?.unwrap_or(0),
                date_display,
                is_master: row.get::<_, i32>(15).unwrap_or(0) == 1,
                naxis1: row.get(16)?,
                naxis2: row.get(17)?,
                xorgsubf: None,
                yorgsubf: None,
                bayerpat: row.get(18)?,
                swcreate: row.get(19)?,
                xpixsz: row.get(20)?,
                format: row.get(21)?,
                focallen: row.get(14)?,
                uuid: row.get(22)?,
                updated_at: row.get(23)?,
                superseded_by_set_id: row.get(24)?,
            })
        })
        .ok();
    let set_opt = match set_opt {
        Some(mut s) => {
            crate::calibration::geometry::fill_set_origin(conn, &mut s)?;
            Some(s)
        }
        None => None,
    };

    Ok(set_opt.map(|set| CalibrationSetWithScore {
        set,
        match_score: candidate.match_score,
        compatible: candidate.passed_hard_filter,
        parameters: verdicts_from_candidate(&candidate.details),
        match_details: match_details_from_candidate(&candidate.details),
    }))
}

/// Imagetypes whose frames are SUBTRACTED from the lights (or from a flat):
/// their pedestal rides on the gain and offset they were taken at. A flat is
/// divided, not subtracted, and is not one of them.
pub fn is_subtrahend_type(imagetyp: &str) -> bool {
    matches!(
        imagetyp,
        "Dark" | "MasterDark" | "Bias" | "MasterBias" | "DarkFlat" | "MasterDarkFlat"
    )
}

/// Two gain or offset values closer than this are the same setting.
const LEVEL_TOLERANCE: f64 = 0.01;

/// What a manual link of a subtrahend set says about gain and offset
/// relative to the frames it calibrates. Built by [`level_check`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LevelCheck {
    /// The lights declare a gain and the set declares none.
    pub gain_unknown: bool,
    /// Both declare a gain and they are more than 0.01 apart.
    pub gain_differs: bool,
    /// The lights declare an offset and the set declares none.
    pub offset_unknown: bool,
    /// Both declare an offset and they are more than 0.01 apart.
    pub offset_differs: bool,
    /// The set's offset is above the lights' (its pedestal would be
    /// over-subtracted).
    pub offset_higher: bool,
}

impl LevelCheck {
    /// Anything worth saying at link time.
    pub fn is_flagged(&self) -> bool {
        self.gain_unknown || self.gain_differs || self.offset_unknown || self.offset_differs
    }
}

/// Is a manual link of a set of `imagetyp` at another or unknown gain/offset
/// relative to the lights (or the source set)? "Unknown" = the lights declare
/// one and the set declares none (a rig whose frames carry no such card at
/// all has nothing to compare); "differs" = both declare one and they are more than 0.01 apart. A
/// set that is not a subtrahend (a flat) is never flagged. Header values
/// only: no pixel is read, and nothing is refused.
pub fn level_check(
    imagetyp: &str,
    light_gain: Option<f64>,
    light_offset: Option<f64>,
    set_gain: Option<f64>,
    set_offset: Option<f64>,
) -> LevelCheck {
    if !is_subtrahend_type(imagetyp) {
        return LevelCheck::default();
    }
    let apart = |a: Option<f64>, b: Option<f64>| match (a, b) {
        (Some(a), Some(b)) => (a - b).abs() > LEVEL_TOLERANCE,
        _ => false,
    };
    LevelCheck {
        gain_unknown: light_gain.is_some() && set_gain.is_none(),
        gain_differs: apart(light_gain, set_gain),
        offset_unknown: light_offset.is_some() && set_offset.is_none(),
        offset_differs: apart(light_offset, set_offset),
        offset_higher: matches!((light_offset, set_offset), (Some(l), Some(s)) if s - l > LEVEL_TOLERANCE),
    }
}

/// The `gain` / `offset` header values of these frames, one entry per frame.
pub fn frame_levels(
    conn: &Connection,
    frame_ids: &[i64],
) -> Result<(Vec<Option<f64>>, Vec<Option<f64>>)> {
    let mut stmt = conn.prepare("SELECT gain, offset FROM frames WHERE id = ?1")?;
    let mut gains = Vec::with_capacity(frame_ids.len());
    let mut offsets = Vec::with_capacity(frame_ids.len());
    for id in frame_ids {
        let (g, o): (Option<f64>, Option<f64>) = stmt
            .query_row([id], |r| Ok((r.get(0)?, r.get(1)?)))
            .with_context(|| format!("frame {id} not found"))?;
        gains.push(g);
        offsets.push(o);
    }
    Ok((gains, offsets))
}

/// A calibration set's declared `(gain, offset)`.
pub fn set_levels(conn: &Connection, set_id: i64) -> Result<(Option<f64>, Option<f64>)> {
    conn.query_row(
        "SELECT gain, offset FROM calibration_set WHERE id = ?1",
        [set_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .with_context(|| format!("calibration set {set_id} not found"))
}

fn most_common_option(values: &[Option<String>]) -> Option<String> {
    let mut counts: HashMap<&String, usize> = HashMap::new();
    for v in values.iter().flatten() {
        *counts.entry(v).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by_key(|(_, n)| *n)
        .map(|(v, _)| v.clone())
}

/// A header card's values as text for a warning: one value, a range, or "not
/// recorded". Here, not in `api::lights`, because that module is behind the
/// `render` feature and the manual-link warning is not.
pub(crate) fn card_text(name: &str, values: &[Option<f64>]) -> String {
    let mut recorded: Vec<f64> = values
        .iter()
        .flatten()
        .copied()
        .filter(|v| v.is_finite())
        .collect();
    recorded.sort_by(f64::total_cmp);
    recorded.dedup();
    let partial = if values.iter().any(|v| v.is_none()) {
        " (not recorded on some)"
    } else {
        ""
    };
    match recorded.as_slice() {
        [] => format!("{name} not recorded"),
        [v] => format!("{name} {}{partial}", card_number(*v)),
        [lo, .., hi] => format!(
            "{name} {}\u{2013}{}{partial}",
            card_number(*lo),
            card_number(*hi)
        ),
    }
}

fn card_number(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as i64)
    } else {
        let s = format!("{v:.2}");
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

pub(crate) fn most_common_f64(values: &[Option<f64>]) -> Option<f64> {
    let mut counts: HashMap<String, (f64, usize)> = HashMap::new();
    for v in values.iter().flatten() {
        let key = format!("{:.6}", v);
        let entry = counts.entry(key).or_insert((*v, 0));
        entry.1 += 1;
    }
    counts
        .into_iter()
        .max_by_key(|(_, (_, n))| *n)
        .map(|(_, (v, _))| v)
}

#[cfg(test)]
mod geometry_tests {
    use super::*;
    use crate::calibration::geometry::test_support::{add_members, file_id_of, seed_frame, seed_set};
    use crate::db::schema::init_db;

    const FULL: (i32, i32) = (9576, 6388);
    const ROI: (i32, i32) = (6384, 4258);

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn
    }

    /// Review Focus 3: a selection that mixes sizes is judged against its
    /// most common size; the representative file is that size's lowest frame
    /// id, whose stored header supplies the origin.
    #[test]
    fn synthesized_lights_carry_the_most_common_size() {
        let conn = db();
        let a = seed_frame(&conn, "a", "Light", Some(FULL), Some((0, 0)));
        let b = seed_frame(&conn, "b", "Light", Some(FULL), None);
        let c = seed_frame(&conn, "c", "Light", Some(ROI), None);
        let frame = synthesize_frame_for_lights(&conn, &[c, b, a]).unwrap();
        assert_eq!((frame.naxis1, frame.naxis2), (Some(9576), Some(6388)));
        assert_eq!(frame.file_id, file_id_of(&conn, a));
    }

    #[test]
    fn synthesized_set_frame_carries_the_set_geometry() {
        let conn = db();
        let set = seed_set(&conn, "Flat");
        let m1 = seed_frame(&conn, "f1", "Flat", Some(ROI), Some((1584, 1064)));
        let m2 = seed_frame(&conn, "f2", "Flat", Some(ROI), None);
        add_members(&conn, set, &[m2, m1]);
        let (frame, source_type) = synthesize_frame_for_set(&conn, set).unwrap();
        assert_eq!(source_type, "flats");
        assert_eq!((frame.naxis1, frame.naxis2), (Some(6384), Some(4258)));
        assert_eq!(frame.file_id, file_id_of(&conn, m1), "the lowest frame id's file");
    }

    /// R3: a candidate's set detail carries its origin when known.
    #[test]
    fn set_detail_carries_the_origin() {
        let conn = db();
        let set = seed_set(&conn, "Dark");
        let m = seed_frame(&conn, "o", "Dark", Some(ROI), Some((1584, 1064)));
        add_members(&conn, set, &[m]);
        let candidate = crate::calibration::finder::CalibrationCandidate {
            set_id: set,
            imagetyp: ImageType::Dark,
            match_score: 0.0,
            date_diff_days: 0,
            temp_diff: None,
            date_warning: false,
            temp_warning: false,
            is_master: false,
            passed_hard_filter: false,
            details: CandidateMatchDetails::default(),
            warnings: Vec::new(),
        };
        let swc = load_set_with_score(&conn, &candidate).unwrap().unwrap();
        assert_eq!((swc.set.naxis1, swc.set.naxis2), (Some(6384), Some(4258)));
        assert_eq!((swc.set.xorgsubf, swc.set.yorgsubf), (Some(1584), Some(1064)));
    }
}

#[cfg(test)]
mod level_tests {
    use super::*;

    #[test]
    fn an_unknown_gain_or_offset_on_the_set_is_flagged() {
        let c = level_check("MasterDark", Some(100.0), Some(1.0), None, None);
        assert!(c.gain_unknown && c.offset_unknown && c.is_flagged());
        assert!(!c.gain_differs && !c.offset_differs && !c.offset_higher);
    }

    #[test]
    fn a_rig_with_no_gain_or_offset_cards_anywhere_is_not_flagged() {
        let c = level_check("MasterDark", None, None, None, None);
        assert_eq!(c, LevelCheck::default());
        assert!(!c.is_flagged());
        // One card known on the lights and missing on the set is still flagged, per card.
        let c = level_check("Dark", Some(100.0), None, None, None);
        assert!(c.gain_unknown && !c.offset_unknown && c.is_flagged());
    }

    #[test]
    fn a_unknown_value_on_the_lights_alone_is_not_flagged() {
        let c = level_check("Dark", None, None, Some(100.0), Some(30.0));
        assert_eq!(c, LevelCheck::default());
    }

    #[test]
    fn a_higher_offset_differs_and_says_so() {
        let c = level_check("Dark", Some(100.0), Some(30.0), Some(100.0), Some(200.0));
        assert!(c.offset_differs && c.offset_higher && c.is_flagged());
        assert!(!c.gain_differs);
        let lower = level_check("Dark", Some(100.0), Some(200.0), Some(100.0), Some(30.0));
        assert!(lower.offset_differs && !lower.offset_higher);
    }

    #[test]
    fn a_difference_up_to_the_tolerance_is_the_same_setting() {
        let c = level_check("Bias", Some(100.0), Some(30.0), Some(100.005), Some(30.005));
        assert_eq!(c, LevelCheck::default());
        let apart = level_check("Bias", Some(100.0), Some(30.0), Some(100.02), Some(30.0));
        assert!(apart.gain_differs && apart.is_flagged());
    }

    #[test]
    fn only_subtrahend_types_are_checked() {
        for t in ["Dark", "MasterDark", "Bias", "MasterBias", "DarkFlat"] {
            assert!(level_check(t, Some(1.0), Some(1.0), None, None).is_flagged(), "{t}");
        }
        for t in ["Flat", "MasterFlat", "Light"] {
            assert_eq!(level_check(t, Some(1.0), Some(1.0), None, Some(9.0)), LevelCheck::default(), "{t}");
        }
    }
}

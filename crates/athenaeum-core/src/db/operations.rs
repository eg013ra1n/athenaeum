// Database CRUD operations

use crate::fingerprint::compute_header_fingerprint;
use crate::models::*;
use chrono::{DateTime, Utc};
use rusqlite::{params, Connection, OptionalExtension, Result};

/// Upper bound of the byte range that matches exactly the strings with
/// `prefix` as a literal prefix: `[prefix, upper)`. Returns `None` when no
/// finite upper bound exists — the caller then filters on the lower bound
/// alone (`path >= prefix`). That happens only when:
/// - `prefix` is empty (no upper bound can express "everything");
/// - every char in `prefix` is `char::MAX` (the carry runs off the front) —
///   unreachable for a real filesystem path, but handled for defensive
///   correctness. When this fires for a non-empty prefix, it's logged via
///   `tracing::warn!` so the (lower-bound-only) fallback is observable rather
///   than silently swallowed.
///
/// All stored paths are valid UTF-8 (they come from Rust `String`s), and
/// SQLite's default `TEXT` collation (`BINARY`) compares by `memcmp` on the
/// UTF-8 bytes. For a prefix `P` ending in char `c`, replacing the last char
/// with `succ(c)` (its Unicode scalar successor, skipping the UTF-16
/// surrogate gap `D800..=DFFF` — `char` can never itself be a surrogate, so
/// skipping keeps `succ` total over all `char`s below `char::MAX`) yields a
/// string that is byte-wise greater than every valid-UTF-8 string with
/// prefix `P`, and no valid-UTF-8 string sorts strictly between them: any
/// such string would need to differ from `P` before `succ(c)`'s position
/// while still comparing above `P ++ c`, which requires an invalid
/// continuation-byte sequence. This is why the fix operates on `char`s (via
/// `prefix.chars()`), not raw bytes — incrementing the *last byte* of a
/// multi-byte UTF-8 char (the previous implementation) can land on an
/// invalid byte sequence (any char whose last encoded byte is `0xBF`, e.g.
/// `ÿ`/`¿`/Cyrillic `п`) and silently degrade to the unbounded
/// lower-bound-only fallback.
///
/// Unlike `LIKE`, this predicate is exact-case and treats every character
/// (including `%`/`_`) literally.
pub(crate) fn path_prefix_upper(prefix: &str) -> Option<String> {
    let mut chars: Vec<char> = prefix.chars().collect();
    while let Some(&last) = chars.last() {
        // Successor of the last char, skipping the surrogate gap (chars
        // themselves are never surrogates, but the scalar value right after
        // 0xD7FF is, so jump straight to 0xE000).
        let mut next = last as u32 + 1;
        if (0xD800..=0xDFFF).contains(&next) {
            next = 0xE000;
        }
        match char::from_u32(next) {
            Some(c) => {
                *chars.last_mut().unwrap() = c;
                return Some(chars.into_iter().collect());
            }
            None => {
                // last char was char::MAX — no successor; carry into the
                // previous char instead (drop this one and retry).
                chars.pop();
            }
        }
    }
    if !prefix.is_empty() {
        tracing::warn!(
            prefix = %prefix,
            "no finite upper bound for prefix (all chars are char::MAX), falling back to lower-bound-only match"
        );
    }
    None
}

/// The native separator a stored catalog path uses. Catalog paths are always
/// absolute native paths (WalkDir + canonicalized roots): POSIX ones start
/// with `/`, Windows ones with a drive letter or UNC `\\` — the leading
/// character decides, not the build OS, which keeps the predicate builders
/// testable with Windows-shaped fixtures from any host.
pub(crate) fn native_separator_of(path: &str) -> char {
    if path.starts_with('/') {
        '/'
    } else {
        '\\'
    }
}

/// Fold '/'-spelled separators in a user/tool-supplied Windows path to the
/// native '\' form before it participates in catalog-path comparisons — the
/// filesystem accepts `C:/Astro/Old` but every stored row spells it
/// `C:\Astro\Old`, so a '/'-spelled input silently updated zero rows.
/// Lossless on Windows (filenames cannot contain '/' or '\'); the identity on
/// POSIX hosts ('\' is a legal filename char there — never rewrite it).
pub fn normalize_separators(path: &str) -> String {
    if cfg!(windows) {
        path.replace('/', "\\")
    } else {
        path.to_string()
    }
}

/// Build a `(col >= ? AND (? IS NULL OR col < ?)) OR ...` SQL fragment that
/// matches any row whose `column` falls under one of `roots` as an
/// exact-case byte-range prefix, plus the values to bind (three per root, in
/// placeholder order — pass them to `rusqlite::params_from_iter`).
///
/// An empty `roots` list produces the always-false fragment `"0"` with no
/// params: "under one of zero eligible roots" matches nothing, mirroring the
/// original `EXISTS (SELECT 1 FROM scan_roots sr WHERE ...)` semantics when
/// no scan root satisfies the caller's filter.
///
/// Separator-strict, same pattern as `frame_ids_under_paths` and the three
/// destructive sites above: each per-root prefix carries a trailing native
/// separator, so a name-prefix sibling root (`/data/M31` vs `/data/M31_Ha`)
/// never falls inside another root's range. No `files.path` row is ever
/// equal to a root path (roots are directories), so requiring the separator
/// loses nothing legitimate.
///
/// `pub` for the Axum mirrors, which inline this query shape.
pub fn scan_root_prefix_predicate(
    column: &str,
    roots: &[String],
) -> (String, Vec<rusqlite::types::Value>) {
    if roots.is_empty() {
        return ("0".to_string(), Vec::new());
    }
    let mut clauses = Vec::with_capacity(roots.len());
    let mut values: Vec<rusqlite::types::Value> = Vec::with_capacity(roots.len() * 3);
    for root in roots {
        let sep = native_separator_of(root);
        let prefix = format!("{}{}", root.trim_end_matches(sep), sep);
        clauses.push(format!(
            "({col} >= ? AND (? IS NULL OR {col} < ?))",
            col = column
        ));
        values.push(rusqlite::types::Value::Text(prefix.clone()));
        let hi = path_prefix_upper(&prefix)
            .map(rusqlite::types::Value::Text)
            .unwrap_or(rusqlite::types::Value::Null);
        values.push(hi.clone());
        values.push(hi);
    }
    (clauses.join(" OR "), values)
}

/// Which identity two files must share before the Duplicates view calls them
/// copies of each other.
///
/// This replaces a `use_content_hash: bool` that had come to mean three
/// different things (which column to group on, which `duplicate_groups.hash_type`
/// to write, which files are eligible at all), and it replaced
/// `files.metadata_hash` as the cheap key — a column since dropped, because
/// nothing read it once the view stopped grouping on it.
///
/// `metadata_hash` was `xxh3(size + modified_at + filename)` — every term but
/// one is a property of the FRAME, and `modified_at` is a property of the
/// COPY. Copying is free to change it and routinely does: on the owner's
/// catalog 2 189 of 2 763 duplicate candidates carry FAT/exFAT's two-second
/// timestamp granularity on one side (a Windows capture PC to a Mac via a USB
/// volume, the normal path for astro data), and another 548 were copied
/// without `-p` so their mtime is the copy time. The measured result: the
/// Duplicates view returned ZERO groups on a 41 893-file catalog holding
/// 2 750 real ones. See `specs/2026-08-27-duplicate-detection-design.md` §2.1.
///
/// `Header` is `fits_header.header_fingerprint` — `xxh3` of the stored header
/// blob, already written at scan time for relinking, already indexed, and
/// independent of mtime by construction.
///
/// Every SQL accessor takes the caller's `files` alias, because the cache
/// rebuild runs one query aliased `f` and a second aliased `files`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize, ts_rs::TS)]
#[serde(rename_all = "lowercase")]
pub enum DuplicateKey {
    /// Header identity. RAW SUB-FRAMES ONLY — see [`Self::eligibility`].
    Header,
    /// Byte content (`files.content_hash`). Needs the content index, and is
    /// the only key masters and processed files are offered under.
    Content,
    /// Full-file hash (`files.strong_hash`) over masters and processed files.
    ///
    /// Their headers are shared by construction — the ERP propagates the
    /// integration reference's FITS keywords, so `Pane_2_Sii.xisf` states
    /// `FILTER = 'H'` — which makes the header useless as a verdict and
    /// excellent as a filter. [`crate::duplicates::backfill::fill_master_strong_hashes`]
    /// hashes only the masters the header already shortlists into a group: 61
    /// files / 7.5 GiB on the owner's catalog rather than 381 / 89.4 GiB.
    Master,
}

impl DuplicateKey {
    /// Map the `duplicates.use_content_hash` setting onto a key.
    pub fn from_setting(use_content_hash: bool) -> Self {
        if use_content_hash {
            Self::Content
        } else {
            Self::Header
        }
    }

    /// The value stored in `duplicate_groups.hash_type`. The two keys must
    /// never share one, or a cached group built under one key would be served
    /// for the other.
    pub fn hash_type(self) -> &'static str {
        match self {
            Self::Header => "header",
            Self::Content => "content",
            Self::Master => "master",
        }
    }

    /// SQL expression yielding the grouping hash.
    fn hash_expr(self, files_alias: &str) -> String {
        match self {
            Self::Header => "fh.header_fingerprint".to_string(),
            Self::Content => format!("{files_alias}.content_hash"),
            Self::Master => format!("{files_alias}.strong_hash"),
        }
    }

    /// A third grouping component beyond the hash and `files.size`, or `None`
    /// when hash and size are the whole key.
    ///
    /// The header key adds `files.filename`, because the header fingerprint
    /// does NOT separate a processed derivative from the frame it was made
    /// from. A gradient-removal- or background-extraction-processed XISF keeps `IMAGETYP = 'Light'` and
    /// `is_master = 0`, so the eligibility allowlist admits it, and it carries
    /// its source's header verbatim: the ERP writes processing history into
    /// the `comment` attribute, which our XISF parser drops (spec §2.4 cause
    /// 2), so the stored blob of `Lum.xisf` and `Lum_GradRemoved.xisf` is
    /// identical and their sizes match. Measured on the owner's production
    /// catalog, that pair was offered as a duplicate with DIFFERENT bytes on
    /// each side — the one shape this feature must never produce.
    ///
    /// The filename is the signal the header lost. A byte-identical copy keeps
    /// its name when it travels between drives — this feature's whole
    /// candidate population is same-name/same-size — while a processing step
    /// renames its output. A renamed true copy therefore becomes a MISS: the
    /// fail-safe direction, and this cycle's standing rule.
    ///
    /// `Content` and `Master` are deliberately unchanged: both decide on the
    /// bytes, so identical bytes must still group across a rename.
    fn group_extra(self, files_alias: &str) -> Option<String> {
        match self {
            Self::Header => Some(format!("{files_alias}.filename")),
            Self::Content | Self::Master => None,
        }
    }

    /// Extra joins the expression needs.
    ///
    /// Neither `fits_header` nor `frames` has a `UNIQUE(file_id)`, so these
    /// joins can fan out. Callers must aggregate with `COUNT(DISTINCT …)` and
    /// de-duplicate any concatenated id/path list — see
    /// `find_duplicate_groups`.
    fn joins(self, files_alias: &str) -> String {
        match self {
            Self::Header => format!(
                "JOIN fits_header fh ON fh.file_id = {files_alias}.id \
                 JOIN frames fr ON fr.file_id = {files_alias}.id"
            ),
            Self::Content => String::new(),
            // `fr` only — the master key reads no header, but its
            // `eligibility` clause is written entirely in terms of `fr`.
            Self::Master => format!("JOIN frames fr ON fr.file_id = {files_alias}.id"),
        }
    }

    /// Which files this key may consider at all.
    ///
    /// The header key takes raw sub-frames and nothing else. An ERP
    /// master carries the FITS keywords of whichever image was the
    /// integration REFERENCE, so `Pane_2_Sii.xisf` genuinely states
    /// `FILTER = 'H'`; and `Pane_2_Sii.xisf` / `Pane_2_Sii_f.xisf` share all
    /// 364 keywords, all 21 XISF properties, geometry and location, differing
    /// only in pixels. Measured precision on that bucket: 0 of 30. No
    /// header-level key of any completeness can separate them — do not widen
    /// this. Spec §2.4.
    ///
    /// Both conditions are needed: `is_master` alone misses the 245
    /// `MasterLight` rows that carry `is_master = 0`, and `imagetyp` alone
    /// misses the production rows that are `Dark`/`Flat` WITH `is_master = 1`.
    ///
    /// An allowlist, not a denylist: an unclassified or newly-introduced
    /// imagetyp is excluded by default, and exclusion is a miss rather than a
    /// deletion. On the owner's catalog this costs nothing measurable — zero
    /// duplicate groups involve a blank imagetyp.
    ///
    /// # The two keys partition the CLASSIFIED files, not the whole catalog
    ///
    /// `Header` and `Master` are complements over every row whose `imagetyp`
    /// is one of the five known values — but NOT over a row where it is NULL.
    /// Under SQL's three-valued logic both `imagetyp IN (…)` and
    /// `imagetyp NOT IN (…)` evaluate to NULL when the column is NULL, and a
    /// `WHERE` clause keeps only rows that evaluate TRUE. So a frame the
    /// scanner could not classify (unrecognized IMAGETYP ⇒ NULL) is rejected
    /// by BOTH keys and appears in neither.
    ///
    /// That is deliberate, and it is the allowlist rationale above applied to
    /// its own boundary: an unclassified file is a fail-safe MISS — never a
    /// wrong group, never a file offered for deletion on an identity nobody
    /// verified. It was measured to affect zero duplicate groups on the
    /// owner's production catalog, and content mode
    /// ([`Self::Content`], which has no eligibility clause at all) still
    /// covers those files for anyone who wants them.
    ///
    /// **Do not "fix" this by widening either clause** (`COALESCE(fr.imagetyp,
    /// '')`, an `OR fr.imagetyp IS NULL`, and friends). Widening `Master` would
    /// push every unparsed file into the full-file hash pass for
    /// measured-zero benefit. Pinned by
    /// `null_imagetyp_files_are_deliberately_in_neither_key`.
    fn eligibility(self) -> &'static str {
        match self {
            Self::Header => {
                "AND COALESCE(fr.is_master, 0) = 0 \
                 AND fr.imagetyp IN ('Light', 'Flat', 'Dark', 'Bias', 'DarkFlat')"
            }
            Self::Content => "",
            // The complement of `Header`'s allowlist (¬A ∨ ¬B against its
            // A ∧ B) OVER THE CLASSIFIED ROWS: nothing classified is decided
            // twice, and nothing classified falls between the two keys. A
            // NULL `imagetyp` satisfies neither clause (3VL — see the doc
            // comment above) and is deliberately in neither key. Pinned by
            // `header_and_master_keys_partition_the_catalog` and
            // `null_imagetyp_files_are_deliberately_in_neither_key`.
            Self::Master => {
                "AND (COALESCE(fr.is_master, 0) = 1 \
                      OR fr.imagetyp NOT IN ('Light', 'Flat', 'Dark', 'Bias', 'DarkFlat'))"
            }
        }
    }

    /// Rejects a hash that is present but useless. An empty blob hashes to a
    /// perfectly valid fingerprint that every other empty blob shares, so
    /// `IS NOT NULL` alone would group every header-less file together.
    ///
    /// That is why the header key guards the SOURCE BLOB as well as the
    /// fingerprint: `compute_header_fingerprint("")` is a well-formed
    /// 16-hex-character hash, so `header_fingerprint <> ''` never fires on an
    /// empty header — and sync-ingest really does insert an empty
    /// `fits_header` row. Without `fh.header <> ''` every such row would land
    /// in one large phantom group.
    fn hash_is_usable(self, files_alias: &str) -> String {
        let expr = self.hash_expr(files_alias);
        match self {
            Self::Header => format!("{expr} IS NOT NULL AND {expr} <> '' AND fh.header <> ''"),
            // `strong_hash` is a plain nullable column written only after a
            // successful full read, so there is no empty-blob analogue to
            // guard against: NULL or '' means "not hashed yet", and both are
            // rejected here as a miss rather than a group of unhashed files.
            Self::Content | Self::Master => format!("{expr} IS NOT NULL AND {expr} <> ''"),
        }
    }
}

/// The one SQL test for "this frame is the copy of its raw frame that the
/// frame set uses", for a query that aliases `frames` as `f`; `set_id_expr`
/// names the frame set (`?1`, `n.frames_set_id`, `fs.id`).
///
/// The same raw frame held twice (two disk copies, or a disk copy and a zip
/// entry) is two catalog rows, and both are members of the set. Every reader
/// that decides what gets USED or COUNTED — the stacking plan and run, the
/// export and send, the readiness count, the listing's count and hours, the
/// frame-set page's totals, analysis — splices this fragment in beside
/// [`super::FRAME_NOT_IN_BLACK_HOLE_SQL`], so one copy enters a stack, not two.
///
/// The identity is [`DuplicateKey::Header`] exactly: fingerprint + size +
/// filename, a non-empty header, raw sub-frames only. A frame outside that
/// identity is always its own used copy. Among the copies the set holds, the
/// used one is the least `(in a zip, missing, files.id)`: a disk copy before a
/// zip entry, then a present copy, then the lowest id. That order is total, so
/// exactly one copy per identity survives. A copy in the Black Hole never
/// displaces another one.
///
/// Per set, not catalog-wide: copies held by two different sets are each used
/// in their own set (the Duplicates page still shows the pair). A set without
/// duplicates loses no row, so its stack is byte-identical to before.
pub fn frame_is_used_copy_sql(set_id_expr: &str) -> String {
    let me_eligible = DuplicateKey::Header.eligibility().replace("fr.", "f.");
    let other_eligible = DuplicateKey::Header.eligibility().replace("fr.", "ucf.");
    let other_not_blackholed = super::file_not_in_black_hole_sql("uco.id");
    format!(
        "NOT EXISTS (SELECT 1 FROM files ucm \
             JOIN fits_header ucmh ON ucmh.file_id = ucm.id \
             JOIN fits_header ucoh ON ucoh.header_fingerprint = ucmh.header_fingerprint \
                 AND ucoh.file_id <> ucm.id AND ucoh.header <> '' \
             JOIN files uco ON uco.id = ucoh.file_id AND uco.size = ucm.size AND uco.filename = ucm.filename \
             JOIN frames ucf ON ucf.file_id = uco.id \
             JOIN session_members ucsm ON ucsm.frame_id = ucf.id \
             JOIN sessions ucs ON ucs.id = ucsm.session_id \
             JOIN imaging_nights ucn ON ucn.id = ucs.imaging_night_id \
             WHERE ucm.id = f.file_id AND ucn.frames_set_id = {set_id_expr} \
             AND ucmh.header_fingerprint IS NOT NULL AND ucmh.header_fingerprint <> '' AND ucmh.header <> '' \
             {me_eligible} {other_eligible} \
             AND {other_not_blackholed} \
             AND (uco.archive_zip_path IS NOT NULL, \
                  EXISTS (SELECT 1 FROM missing_files ucmo WHERE ucmo.file_id = uco.id), uco.id) \
               < (ucm.archive_zip_path IS NOT NULL, \
                  EXISTS (SELECT 1 FROM missing_files ucmm WHERE ucmm.file_id = ucm.id), ucm.id))"
    )
}

/// Max bind parameters per statement for the `IN (…)` lists in this crate whose
/// length comes from DATA rather than from a constant.
///
/// SQLite's `SQLITE_MAX_VARIABLE_NUMBER` is 32766 in the bundled amalgamation
/// (999 in older builds); 900 stays under both. Over the limit a statement does
/// not merely run slowly — it fails to PREPARE with "too many SQL variables",
/// which is how the Duplicates screen and "Remove folder" both died on a
/// catalog that mirrors one library across several drives.
pub(crate) const MAX_BIND_PARAMS: usize = 900;

/// Render `?,?,…` for a chunk.
pub(crate) fn bind_placeholders(n: usize) -> String {
    std::iter::repeat("?").take(n).collect::<Vec<_>>().join(",")
}

/// Collect the i64 first column of `build_sql` run once per chunk of `ids`.
/// `build_sql` receives that chunk's placeholder list.
pub(crate) fn select_ids_in_chunks(
    conn: &Connection,
    ids: &[i64],
    build_sql: impl Fn(&str) -> String,
) -> rusqlite::Result<Vec<i64>> {
    let mut out = Vec::new();
    for chunk in ids.chunks(MAX_BIND_PARAMS) {
        let sql = build_sql(&bind_placeholders(chunk.len()));
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(chunk.iter()), |row| row.get(0))?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

/// Run `build_sql` once per chunk of `ids`, returning the total rows affected.
pub(crate) fn exec_in_chunks(
    conn: &Connection,
    ids: &[i64],
    build_sql: impl Fn(&str) -> String,
) -> rusqlite::Result<usize> {
    let mut affected = 0;
    for chunk in ids.chunks(MAX_BIND_PARAMS) {
        let sql = build_sql(&bind_placeholders(chunk.len()));
        affected += conn.execute(&sql, rusqlite::params_from_iter(chunk.iter()))?;
    }
    Ok(affected)
}

/// Run a row-mapping `SELECT … IN (…)` once per chunk of `ids` and collect
/// every mapped row, in chunk order (the caller merges or sorts: an `ORDER BY`,
/// `LIMIT`, `GROUP BY` or aggregate of the one-statement form does not survive
/// chunking by itself).
///
/// `extra_params` are the statement's other bound values; they are bound first,
/// as `?1..?k`, and `build_sql` must place them ahead of the list it receives
/// (`"… WHERE x = ? AND id IN ({list})"`). The chunk is shrunk by their count so
/// one execution never binds more than [`MAX_BIND_PARAMS`].
///
/// `ids` is sorted and de-duplicated first, so a repeated id yields its row once,
/// as one `IN` list does, even when the repeats would land in different chunks.
/// This is for a list bound ONCE in the statement; a statement that binds the
/// list twice or more chunks by `MAX_BIND_PARAMS / times` by hand.
pub(crate) fn query_in_chunks<T>(
    conn: &Connection,
    ids: &[i64],
    extra_params: &[&dyn rusqlite::ToSql],
    build_sql: impl Fn(&str) -> String,
    mut map_row: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> rusqlite::Result<Vec<T>> {
    let chunk_len = MAX_BIND_PARAMS.saturating_sub(extra_params.len()).max(1);
    let mut unique = ids.to_vec();
    unique.sort_unstable();
    unique.dedup();
    let mut out = Vec::new();
    for chunk in unique.chunks(chunk_len) {
        let sql = build_sql(&bind_placeholders(chunk.len()));
        let mut stmt = conn.prepare(&sql)?;
        let params = extra_params
            .iter()
            .copied()
            .chain(chunk.iter().map(|id| id as &dyn rusqlite::ToSql));
        let rows = stmt.query_map(rusqlite::params_from_iter(params), &mut map_row)?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

/// Run a write once per chunk of `ids` with the statement's own bound values
/// first (`?1..?k`), returning the total rows affected. The chunk is shrunk by
/// the count of `extra_params`, so one execution never binds more than
/// [`MAX_BIND_PARAMS`]. `ids` is sorted and de-duplicated first (an `IN` list
/// touches a row once, whichever chunk a repeated id would land in).
pub(crate) fn exec_in_chunks_with(
    conn: &Connection,
    ids: &[i64],
    extra_params: &[&dyn rusqlite::ToSql],
    build_sql: impl Fn(&str) -> String,
) -> rusqlite::Result<usize> {
    let chunk_len = MAX_BIND_PARAMS.saturating_sub(extra_params.len()).max(1);
    let mut unique = ids.to_vec();
    unique.sort_unstable();
    unique.dedup();
    let mut affected = 0;
    for chunk in unique.chunks(chunk_len) {
        let sql = build_sql(&bind_placeholders(chunk.len()));
        let params = extra_params
            .iter()
            .copied()
            .chain(chunk.iter().map(|id| id as &dyn rusqlite::ToSql));
        affected += conn.execute(&sql, rusqlite::params_from_iter(params))?;
    }
    Ok(affected)
}

/// Render a list as one JSON array string, to be bound as a SINGLE parameter
/// and read back as `x IN (SELECT value FROM json_each(?N))` or
/// `x NOT IN (SELECT value FROM json_each(?N))`.
///
/// Use this instead of chunking where a chunked merge would re-implement SQL in
/// Rust: `NOT IN` (each chunk would exclude only itself), `COUNT(DISTINCT …)`,
/// `GROUP BY` + `ORDER BY` + `LIMIT`, `MIN`/`MAX` per key, `DISTINCT` +
/// `ORDER BY`. Any list length binds one parameter, so issue #29's "too many
/// SQL variables" cannot occur, and the statement keeps its meaning. A plain
/// list whose merge is a concatenation keeps [`query_in_chunks`] /
/// [`exec_in_chunks`].
///
/// `json_each`'s `value` column has no affinity, so the bound JSON's type is
/// what the comparison sees: bind numbers only against INTEGER columns and
/// strings only against TEXT columns (`'5'` does not equal `5`).
pub(crate) fn json_list<T: serde::Serialize>(items: &[T]) -> String {
    serde_json::to_string(items).expect("a slice of ids or strings serializes to JSON")
}

/// RAII savepoint: nest-safe transaction scope over a shared `&Connection`.
/// `rusqlite::Connection::savepoint()` needs `&mut Connection`, which the
/// pool only ever lends out as `&Connection` — so nest-safety here is done
/// by hand with `SAVEPOINT` / `RELEASE` / `ROLLBACK TO` (same reasoning as
/// `scanner::reparse_and_update_in_place`, see `scanner/mod.rs:619-630`).
/// Unlike raw `BEGIN`, `SAVEPOINT` nests inside an already-open transaction
/// instead of erroring with "cannot start a transaction within a
/// transaction", and behaves like a normal transaction when none is open.
///
/// Drop without calling `commit()` ⇒ `ROLLBACK TO` + `RELEASE`, so the
/// savepoint's changes are undone on any early return (`?`) or panic-unwind,
/// not just the explicit error paths.
///
/// When no transaction is open yet the guard opens its own with `BEGIN
/// IMMEDIATE` — it takes the write lock BEFORE the body's first read. Every
/// write path here reads before it writes (`delete_scan_root` resolves 26_150
/// file ids before its first DELETE), and in WAL a deferred transaction that
/// reads first and writes later gets SQLITE_BUSY the instant another connection
/// commits in between. `busy_timeout` does not help there and is not even
/// consulted — the read snapshot is stale, and only a rollback-and-retry can
/// resolve it. A "Remove folder" click died exactly this way: "database is
/// locked" after 35 ms with a 5 s busy_timeout configured. Holding the write
/// lock from the start makes the OTHER writer the one that waits.
pub(crate) struct SavepointGuard<'c> {
    conn: &'c Connection,
    name: &'static str,
    /// True when this guard opened the enclosing transaction itself, and so
    /// owns the `COMMIT`/`ROLLBACK` as well as the savepoint. False when it
    /// nested inside a caller's transaction — releasing the savepoint is then
    /// the whole job, and ending the transaction is the caller's business.
    owns_transaction: bool,
    done: bool,
}

impl<'c> SavepointGuard<'c> {
    pub(crate) fn new(conn: &'c Connection, name: &'static str) -> rusqlite::Result<Self> {
        let owns_transaction = conn.is_autocommit();
        if owns_transaction {
            conn.execute_batch("BEGIN IMMEDIATE")?;
        }
        if let Err(e) = conn.execute_batch(&format!("SAVEPOINT {name}")) {
            // Don't strand the transaction we just opened on a pooled connection.
            if owns_transaction {
                if let Err(e2) = conn.execute_batch("ROLLBACK") {
                    tracing::error!(savepoint = name, error = %e2, "rollback after SAVEPOINT failure failed");
                }
            }
            return Err(e);
        }
        Ok(Self {
            conn,
            name,
            owns_transaction,
            done: false,
        })
    }

    /// Persist the savepoint's changes (`RELEASE`, plus `COMMIT` when this
    /// guard owns the transaction). Consumes `self` so the subsequent `Drop`
    /// sees `done == true` and is a no-op.
    pub(crate) fn commit(mut self) -> rusqlite::Result<()> {
        self.conn.execute_batch(&format!("RELEASE {}", self.name))?;
        if self.owns_transaction {
            self.conn.execute_batch("COMMIT")?;
        }
        self.done = true;
        Ok(())
    }
}

impl Drop for SavepointGuard<'_> {
    fn drop(&mut self) {
        if !self.done {
            // Never swallow errors: if the rollback itself fails, log it
            // rather than silently leaving the savepoint open.
            if let Err(e) = self
                .conn
                .execute_batch(&format!("ROLLBACK TO {0}; RELEASE {0}", self.name))
            {
                tracing::error!(savepoint = self.name, error = %e, "SavepointGuard rollback failed");
            }
            // Runs even if the savepoint rollback above failed: a pooled
            // connection must never go back to the pool inside a transaction.
            if self.owns_transaction {
                if let Err(e) = self.conn.execute_batch("ROLLBACK") {
                    tracing::error!(savepoint = self.name, error = %e, "SavepointGuard transaction rollback failed");
                }
            }
        }
    }
}

/// Parse a stored RFC3339 timestamp defensively: a malformed value logs a
/// warning and falls back to the UNIX epoch instead of panicking every read
/// of that row (2026-08-03 audit I6 — `frames.date_obs` was already parsed
/// defensively; `files.modified_at`/`created_at` were not, so one bad string
/// took down every listing, search and metadata read that touched the row).
pub(crate) fn parse_stored_ts(field: &'static str, raw: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(raw)
        .map(|dt| dt.with_timezone(&Utc))
        .unwrap_or_else(|e| {
            tracing::warn!(field, raw, error = %e, "malformed stored timestamp; substituting epoch");
            DateTime::<Utc>::UNIX_EPOCH
        })
}

/// Insert a new file record
/// Uses prepare_cached() for better performance during bulk inserts
pub fn insert_file(conn: &Connection, file: &File) -> Result<i64> {
    let mut stmt = conn.prepare_cached(
        "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    stmt.execute(params![
        file.path,
        file.filename,
        file.size,
        file.modified_at.to_rfc3339(),
        format!("{:?}", file.format),
        file.created_at.to_rfc3339(),
        file.content_hash,
    ])?;
    Ok(conn.last_insert_rowid())
}

/// Insert FITS header with computed fingerprint
/// Uses prepare_cached() for better performance during bulk inserts
pub fn insert_fits_header(conn: &Connection, file_id: i64, header: &str) -> Result<i64> {
    let fingerprint = compute_header_fingerprint(header);
    let mut stmt = conn.prepare_cached(
        "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (?1, ?2, ?3)",
    )?;
    stmt.execute(params![file_id, header, fingerprint])?;
    Ok(conn.last_insert_rowid())
}

/// Fill `header_fingerprint` for any `fits_header` rows still missing it
/// (legacy rows created before fingerprinting existed). Idempotent — a no-op
/// once every row has a fingerprint. Returns the number of rows updated.
pub fn backfill_null_header_fingerprints(conn: &Connection) -> Result<usize> {
    let rows: Vec<(i64, String)> = {
        let mut stmt =
            conn.prepare("SELECT id, header FROM fits_header WHERE header_fingerprint IS NULL")?;
        let collected = stmt
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<Result<Vec<_>>>()?;
        collected
    };
    for (id, header) in &rows {
        conn.execute(
            "UPDATE fits_header SET header_fingerprint = ?1 WHERE id = ?2",
            params![compute_header_fingerprint(header), id],
        )?;
    }
    Ok(rows.len())
}

/// Insert a new frame record
/// Uses prepare_cached() for better performance during bulk inserts
pub fn insert_frame(conn: &Connection, frame: &Frame) -> Result<i64> {
    let imagetyp_str = frame.imagetyp.as_ref().map(|t| format!("{:?}", t));
    let date_obs_str = frame.date_obs.as_ref().map(|d| d.to_rfc3339());
    let override_int = if frame.override_ { 1 } else { 0 };

    tracing::debug!(
        file_id = frame.file_id,
        object = ?frame.object,
        date_obs = ?date_obs_str,
        "inserting frame"
    );

    let is_master_int = if frame.is_master { 1 } else { 0 };

    let mut stmt = conn.prepare_cached(
        "INSERT INTO frames (file_id, object, date_obs, telescop, instrume, exptime, filter, imagetyp, is_master,
         gain, offset, binning, xbinning, ybinning, ccd_temp, set_temp, focallen, xpixsz, ypixsz,
         naxis1, naxis2, ra, dec, sitelat, lat_obs, sitelong, long_obs, objctra, objctdec, override, swcreate, bayerpat, rotation,
         xbayroff, ybayroff, roworder)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19,
         ?20, ?21, ?22, ?23, ?24, ?25, ?26, ?27, ?28, ?29, ?30, ?31, ?32, ?33, ?34, ?35, ?36)",
    )?;
    stmt.execute(params![
        frame.file_id,
        frame.object,
        date_obs_str,
        frame.telescop,
        frame.instrume,
        frame.exptime,
        frame.filter,
        imagetyp_str,
        is_master_int,
        frame.gain,
        frame.offset,
        frame.binning,
        frame.xbinning,
        frame.ybinning,
        frame.ccd_temp,
        frame.set_temp,
        frame.focallen,
        frame.xpixsz,
        frame.ypixsz,
        frame.naxis1,
        frame.naxis2,
        frame.ra,
        frame.dec,
        frame.sitelat,
        frame.lat_obs,
        frame.sitelong,
        frame.long_obs,
        frame.objctra,
        frame.objctdec,
        override_int,
        frame.swcreate,
        frame.bayerpat,
        frame.rotation,
        frame.xbayroff,
        frame.ybayroff,
        frame.roworder,
    ])?;
    Ok(conn.last_insert_rowid())
}

/// Get all scan roots
pub fn get_scan_roots(conn: &Connection) -> Result<Vec<ScanRoot>> {
    let mut stmt = conn.prepare(
        "SELECT id, path, enabled, find_duplicates, unique_camera, last_scan, last_scan_errors, monitor_enabled, kind FROM scan_roots ORDER BY path"
    )?;

    let roots = stmt.query_map([], |row| {
        let last_scan_str: Option<String> = row.get(5)?;
        let last_scan = last_scan_str
            .and_then(|s| DateTime::parse_from_rfc3339(&s).ok())
            .map(|dt| dt.with_timezone(&Utc));

        let last_scan_errors_str: Option<String> = row.get(6)?;
        let last_scan_errors =
            last_scan_errors_str.and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok());

        Ok(ScanRoot {
            id: Some(row.get(0)?),
            path: row.get(1)?,
            enabled: row.get::<_, i32>(2)? == 1,
            find_duplicates: row.get::<_, i32>(3)? == 1,
            unique_camera: row.get::<_, i32>(4)? == 1,
            last_scan,
            last_scan_errors,
            monitor_enabled: row.get::<_, i32>(7)? == 1,
            kind: row.get(8)?,
        })
    })?;

    roots.collect()
}

/// Set monitor_enabled flag for a scan root
pub fn set_scan_root_monitor_enabled(conn: &Connection, id: i64, enabled: bool) -> Result<()> {
    conn.execute(
        "UPDATE scan_roots SET monitor_enabled = ?1 WHERE id = ?2",
        params![if enabled { 1 } else { 0 }, id],
    )?;
    Ok(())
}

/// Insert or update a scan root. `kind` applies only on INSERT — an existing
/// row's kind is never silently changed by re-adding the same path.
pub fn upsert_scan_root(conn: &Connection, path: &str, kind: &str) -> Result<i64> {
    conn.execute(
        "INSERT INTO scan_roots (path, enabled, find_duplicates, kind) VALUES (?1, 1, 1, ?2)
         ON CONFLICT(path) DO NOTHING",
        params![path, kind],
    )?;

    let id: i64 = conn.query_row(
        "SELECT id FROM scan_roots WHERE path = ?1",
        params![path],
        |row| row.get(0),
    )?;

    Ok(id)
}

/// Count scan roots of a given kind (uniqueness guard for calibration_library).
pub fn count_scan_roots_of_kind(conn: &Connection, kind: &str) -> Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM scan_roots WHERE kind = ?1",
        params![kind],
        |row| row.get(0),
    )
}

/// The path of the (unique) scan root of a given special `kind`, if one is
/// designated. Drives the sync receiver's live per-package landing resolver:
/// `sync_incoming` designated → land there; `None` → caller's app-data fallback.
pub fn scan_root_path_of_kind(conn: &Connection, kind: &str) -> Result<Option<String>> {
    conn.query_row(
        "SELECT path FROM scan_roots WHERE kind = ?1 LIMIT 1",
        params![kind],
        |row| row.get(0),
    )
    .optional()
}

/// Update scan root find_duplicates flag
pub fn update_scan_root_duplicates_flag(conn: &Connection, id: i64, enabled: bool) -> Result<()> {
    conn.execute(
        "UPDATE scan_roots SET find_duplicates = ?1 WHERE id = ?2",
        params![if enabled { 1 } else { 0 }, id],
    )?;
    Ok(())
}

/// Toggle unique_camera flag with cascade: updates frames.instrume, deletes affected
/// calibration sets, clears calibration links, and updates sessions in a single transaction.
/// Result of reconciling unique_camera instrume suffix state
#[derive(Debug)]
pub struct ReconcileResult {
    pub frames_renamed: usize,
    pub calibration_sets_deleted: usize,
    pub sessions_updated: usize,
}

/// Set unique_camera flag for a scan root (flag-only, no cascade)
pub fn set_unique_camera_flag(conn: &Connection, root_id: i64, enabled: bool) -> Result<()> {
    conn.execute(
        "UPDATE scan_roots SET unique_camera = ?1 WHERE id = ?2",
        params![if enabled { 1 } else { 0 }, root_id],
    )?;
    Ok(())
}

/// Delete calibration sets for frames under a scan root
pub fn delete_calibration_sets_for_root(conn: &Connection, root_id: i64) -> Result<usize> {
    // Get root path
    let root_path: String = conn.query_row(
        "SELECT path FROM scan_roots WHERE id = ?1",
        params![root_id],
        |row| row.get(0),
    )?;

    // Byte-range bounds must carry the trailing separator: without it the
    // range for /lib_old also swallows sibling /lib_old2/* (see the
    // name_prefix_sibling tests). Same pattern as frame_ids_under_paths.
    let sep = native_separator_of(&root_path);
    let root_prefix = format!("{}{}", root_path.trim_end_matches(sep), sep);
    let path_hi = path_prefix_upper(&root_prefix);

    // Find affected calibration set IDs (sets containing frames under this root).
    //
    // The lineage guard mirrors `prune_orphaned_calibration_sets` (db/schema.rs)
    // exemption-for-exemption: master shells, superseded raw sets, and
    // provenance-anchored sets are frozen lineage and must never be swept up
    // here. Both `calibration_set.superseded_by_set_id` and
    // `master_provenance.source_set_id` are NO-ACTION FKs, so deleting one end
    // while the other survives (the real-world shape: raw darks under the
    // toggled imaging root, their master in the Calibration Library root) aborts
    // with "FOREIGN KEY constraint failed" — and since this runs inside
    // `reconcile_unique_camera_instrume`'s savepoint, the instrume rename rolls
    // back too and EVERY subsequent scan of the root fails identically. Where no
    // FK fires (an imported master whose own file lives under the root),
    // `archive_operations.calibration_set_id` (ON DELETE CASCADE) would instead
    // destroy the archive audit rows silently.
    let affected_set_ids: Vec<i64> = {
        let mut stmt = conn.prepare(
            "SELECT DISTINCT csf.set_id
             FROM calibration_set_frames csf
             JOIN frames fr ON csf.frame_id = fr.id
             JOIN files f ON fr.file_id = f.id
             JOIN calibration_set cs ON cs.id = csf.set_id
             WHERE f.path >= ?1 AND (?2 IS NULL OR f.path < ?2)
               AND COALESCE(cs.is_master_library, 0) = 0
               AND cs.superseded_by_set_id IS NULL
               AND cs.id NOT IN (SELECT source_set_id FROM master_provenance
                                  WHERE source_set_id IS NOT NULL)",
        )?;
        let rows = stmt.query_map(params![root_prefix, path_hi], |row| row.get(0))?;
        rows.filter_map(|r| r.ok()).collect()
    };

    let calibration_sets_deleted = affected_set_ids.len();

    // Explicit cascade delete for affected calibration sets
    if !affected_set_ids.is_empty() {
        // Every DELETE is chunked at MAX_BIND_PARAMS (issue #29), children first,
        // inside the caller's savepoint (no transaction of its own).
        // calibration_set_frames
        exec_in_chunks(conn, &affected_set_ids, |list| {
            format!("DELETE FROM calibration_set_frames WHERE set_id IN ({list})")
        })?;

        // calibration_set_to_frames — as target (calibration_set_id)
        exec_in_chunks(conn, &affected_set_ids, |list| {
            format!("DELETE FROM calibration_set_to_frames WHERE calibration_set_id IN ({list})")
        })?;

        // calibration_set_to_frames — as source (source_type='calibration_set')
        exec_in_chunks(conn, &affected_set_ids, |list| {
            format!(
                "DELETE FROM calibration_set_to_frames WHERE source_type = 'calibration_set' AND source_id IN ({list})"
            )
        })?;

        // calibration_set_originals
        exec_in_chunks(conn, &affected_set_ids, |list| {
            format!("DELETE FROM calibration_set_originals WHERE set_id IN ({list})")
        })?;

        // calibration_set
        exec_in_chunks(conn, &affected_set_ids, |list| {
            format!("DELETE FROM calibration_set WHERE id IN ({list})")
        })?;
    }

    // Clear calibration links for affected light frames (source_type='frame')
    conn.execute(
        "DELETE FROM calibration_set_to_frames
         WHERE source_type = 'frame'
           AND source_id IN (
             SELECT fr.id FROM frames fr
             JOIN files f ON fr.file_id = f.id
             WHERE f.path >= ?1 AND (?2 IS NULL OR f.path < ?2)
           )",
        params![root_prefix, path_hi],
    )?;

    Ok(calibration_sets_deleted)
}

/// Reconcile unique_camera instrume suffix state for a scan root
/// Idempotent: if frames already match the flag, returns all zeros
pub fn reconcile_unique_camera_instrume(
    conn: &Connection,
    root_id: i64,
) -> Result<ReconcileResult> {
    // Read current flag and path
    let (unique_camera, root_path): (bool, String) = conn.query_row(
        "SELECT unique_camera, path FROM scan_roots WHERE id = ?1",
        params![root_id],
        |row| Ok((row.get::<_, i64>(0)? != 0, row.get(1)?)),
    )?;

    let suffix = format!(" N{}", root_id);
    // Byte-range bounds must carry the trailing separator: without it the
    // range for /lib_old also swallows sibling /lib_old2/* (see the
    // name_prefix_sibling tests). Same pattern as frame_ids_under_paths.
    let sep = native_separator_of(&root_path);
    let root_prefix = format!("{}{}", root_path.trim_end_matches(sep), sep);
    let path_hi = path_prefix_upper(&root_prefix);

    let sp = SavepointGuard::new(conn, "reconcile_unique_camera")?;

    // Update frames.instrume based on flag state
    // (the `instrume LIKE '%' || ?` checks below match a literal suffix, not
    // a path prefix — out of scope for this fix, left untouched)
    let frames_renamed = if unique_camera {
        // Add suffix — skip NULL instrume and already-suffixed
        conn.execute(
            "UPDATE frames SET instrume = instrume || ?1
             WHERE instrume IS NOT NULL
               AND instrume NOT LIKE '%' || ?1
               AND id IN (
                 SELECT fr.id FROM frames fr
                 JOIN files f ON fr.file_id = f.id
                 WHERE f.path >= ?2 AND (?3 IS NULL OR f.path < ?3)
               )",
            params![suffix, root_prefix, path_hi],
        )?
    } else {
        // Strip suffix — only from frames that have it
        let suffix_len = suffix.len() as i64;
        conn.execute(
            "UPDATE frames SET instrume = SUBSTR(instrume, 1, LENGTH(instrume) - ?1)
             WHERE instrume IS NOT NULL
               AND instrume LIKE '%' || ?2
               AND id IN (
                 SELECT fr.id FROM frames fr
                 JOIN files f ON fr.file_id = f.id
                 WHERE f.path >= ?3 AND (?4 IS NULL OR f.path < ?4)
               )",
            params![suffix_len, suffix, root_prefix, path_hi],
        )?
    };

    let mut calibration_sets_deleted = 0;
    let mut sessions_updated = 0;

    // Only cascade if frames were actually changed
    if frames_renamed > 0 {
        // Delete affected calibration sets
        calibration_sets_deleted = delete_calibration_sets_for_root(conn, root_id)?;

        // Update sessions.instrume to match updated frame values
        sessions_updated = conn.execute(
            "UPDATE sessions SET instrume = (
               SELECT fr.instrume FROM session_members sm
               JOIN frames fr ON sm.frame_id = fr.id
               WHERE sm.session_id = sessions.id AND fr.instrume IS NOT NULL
               LIMIT 1
             )
             WHERE id IN (
               SELECT DISTINCT sm.session_id FROM session_members sm
               JOIN frames fr ON sm.frame_id = fr.id
               JOIN files f ON fr.file_id = f.id
               WHERE f.path >= ?1 AND (?2 IS NULL OR f.path < ?2)
             )",
            params![root_prefix, path_hi],
        )?;
    }

    sp.commit()?;

    Ok(ReconcileResult {
        frames_renamed,
        calibration_sets_deleted,
        sessions_updated,
    })
}

/// Reconcile the `missing_files` table with a scan's still-missing list.
///
/// Extracted from the (formerly duplicated) Tauri/Axum command bodies so the
/// multi-statement reconcile is atomic: any failure rolls the whole pass
/// back via the savepoint instead of leaking an open raw transaction onto
/// the pooled connection (2026-08-03 audit I2). Semantics unchanged:
/// files absent from `file_ids` lose their 'missing' rows ('ignored' rows
/// are kept), present files get last_checked_at bumped or a fresh row.
pub fn sync_missing_files(conn: &Connection, root_id: i64, file_ids: &[i64]) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    let sp = SavepointGuard::new(conn, "sync_missing_files")?;

    if file_ids.is_empty() {
        // All files are present — drop every 'missing' row for this root.
        conn.execute(
            "DELETE FROM missing_files WHERE scan_root_id = ?1 AND status = 'missing'",
            [root_id],
        )?;
    } else {
        // Files that are no longer missing lose their row; 'ignored' rows stay.
        // NOT IN cannot be chunked (each chunk would spare only its own ids), so
        // the list is one JSON parameter read by json_each (issue #29).
        conn.execute(
            "DELETE FROM missing_files
             WHERE scan_root_id = ?1 AND status = 'missing'
               AND file_id NOT IN (SELECT value FROM json_each(?2))",
            params![root_id, json_list(file_ids)],
        )?;

        for file_id in file_ids {
            let exists: bool = conn
                .query_row(
                    "SELECT 1 FROM missing_files WHERE file_id = ?1",
                    [file_id],
                    |_| Ok(true),
                )
                .unwrap_or(false);
            if exists {
                // Bump the check timestamp only — an 'ignored' status stands.
                conn.execute(
                    "UPDATE missing_files SET last_checked_at = ?1 WHERE file_id = ?2",
                    params![&now, file_id],
                )?;
            } else {
                conn.execute(
                    "INSERT INTO missing_files (file_id, scan_root_id, detected_at, last_checked_at, status)
                     VALUES (?1, ?2, ?3, ?4, 'missing')",
                    params![file_id, root_id, &now, &now],
                )?;
            }
        }
    }

    sp.commit()?;
    Ok(())
}

/// Update scan root last_scan timestamp
pub fn update_scan_root_timestamp(conn: &Connection, id: i64) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "UPDATE scan_roots SET last_scan = ?1 WHERE id = ?2",
        params![now, id],
    )?;
    Ok(())
}

/// Persist scan errors for a scan root (stored as JSON, cleared if empty)
pub fn update_scan_root_errors(
    conn: &Connection,
    id: i64,
    errors: &[String],
) -> anyhow::Result<()> {
    let json_val: Option<String> = if errors.is_empty() {
        None
    } else {
        Some(serde_json::to_string(errors).map_err(|e| anyhow::anyhow!(e))?)
    };
    conn.execute(
        "UPDATE scan_roots SET last_scan_errors = ?1 WHERE id = ?2",
        params![json_val, id],
    )?;
    Ok(())
}

/// Delete a scan root and all associated files
/// Optimized: uses transaction, pre-computes IDs, deletes child tables explicitly
pub fn delete_scan_root(conn: &Connection, id: i64) -> Result<()> {
    // Get the path of the scan root
    let path: String = conn.query_row(
        "SELECT path FROM scan_roots WHERE id = ?1",
        params![id],
        |row| row.get(0),
    )?;

    // Start transaction for atomicity and performance
    let sp = SavepointGuard::new(conn, "delete_scan_root")?;

    // Pre-compute file IDs to delete (single byte-range query). The prefix
    // carries the trailing separator so name-prefix siblings (/lib_old vs
    // /lib_old2) are never swept — see the name_prefix_sibling tests.
    let file_ids: Vec<i64> = {
        let sep = native_separator_of(&path);
        let prefix = format!("{}{}", path.trim_end_matches(sep), sep);
        let path_hi = path_prefix_upper(&prefix);
        let mut stmt =
            conn.prepare("SELECT id FROM files WHERE path >= ?1 AND (?2 IS NULL OR path < ?2)")?;
        let rows = stmt.query_map(params![prefix, path_hi], |row| row.get(0))?;
        rows.filter_map(|r| r.ok()).collect()
    };

    // Both id lists are sized by the catalog, not by a constant — a real
    // library root holds 26_150 files — so every `IN (…)` below is chunked at
    // MAX_BIND_PARAMS. Unchunked, a root larger than SQLITE_MAX_VARIABLE_NUMBER
    // could not be deleted at all: the statements fail to prepare.
    if !file_ids.is_empty() {
        // Pre-compute frame IDs for these files
        let frame_ids = select_ids_in_chunks(conn, &file_ids, |p| {
            format!("SELECT id FROM frames WHERE file_id IN ({p})")
        })?;

        // Delete child tables explicitly (avoiding cascade overhead)
        if !frame_ids.is_empty() {
            // 1. session_members
            exec_in_chunks(conn, &frame_ids, |p| {
                format!("DELETE FROM session_members WHERE frame_id IN ({p})")
            })?;

            // 2. calibration_set_frames
            exec_in_chunks(conn, &frame_ids, |p| {
                format!("DELETE FROM calibration_set_frames WHERE frame_id IN ({p})")
            })?;

            // 3. frame_tags
            exec_in_chunks(conn, &frame_ids, |p| {
                format!("DELETE FROM frame_tags WHERE frame_id IN ({p})")
            })?;

            // 4. calibration_set_to_frames (source_id refers to frame_id when source_type='frame')
            exec_in_chunks(conn, &frame_ids, |p| {
                format!(
                    "DELETE FROM calibration_set_to_frames
                     WHERE source_id IN ({p}) AND source_type = 'frame'"
                )
            })?;
        }

        // 5. fits_header
        exec_in_chunks(conn, &file_ids, |p| {
            format!("DELETE FROM fits_header WHERE file_id IN ({p})")
        })?;

        // 6. black_hole
        exec_in_chunks(conn, &file_ids, |p| {
            format!("DELETE FROM black_hole WHERE file_id IN ({p})")
        })?;

        // 7. frames
        exec_in_chunks(conn, &file_ids, |p| {
            format!("DELETE FROM frames WHERE file_id IN ({p})")
        })?;

        // 8. files
        exec_in_chunks(conn, &file_ids, |p| {
            format!("DELETE FROM files WHERE id IN ({p})")
        })?;
    }

    // 9. Delete orphaned calibration sets. Guarded prune: a raw set that fed a
    // Phase-2 master build is now member-less (its frames went in step 2/7) but
    // is still referenced by the NO-ACTION FKs `master_provenance.source_set_id`
    // and `calibration_set.superseded_by_set_id`. An unguarded delete of such a
    // set aborts this whole transaction with a FOREIGN KEY failure — the shared
    // helper preserves those lineage shells (same exemptions as the trigger).
    crate::db::schema::prune_orphaned_calibration_sets(conn)?;

    // 10. Delete orphaned sessions and imaging_nights first
    conn.execute(
        "DELETE FROM sessions WHERE id NOT IN (
            SELECT DISTINCT session_id FROM session_members
        )",
        [],
    )?;

    conn.execute(
        "DELETE FROM imaging_nights WHERE id NOT IN (
            SELECT DISTINCT imaging_night_id FROM sessions
        )",
        [],
    )?;

    // 11. Delete orphaned frame sets
    conn.execute(
        "DELETE FROM frames_set WHERE id NOT IN (
            SELECT DISTINCT frames_set_id FROM imaging_nights
        )",
        [],
    )?;

    // 12. Forget the zips under the root, in the same transaction as their rows. A zip row is the catalog's
    // memory of a file that lives in the root; left behind, a re-added root would skip the unchanged zip and
    // its released entries, and the zip could never be cataloged again. The released entries and a Black Hole
    // record of the zip go by cascade; files on disk are never touched, and archive operations stay as history.
    {
        let sep = native_separator_of(&path);
        let prefix = format!("{}{}", path.trim_end_matches(sep), sep);
        let path_hi = path_prefix_upper(&prefix);
        let forgotten = conn.execute(
            "DELETE FROM zip_archives WHERE path >= ?1 AND (?2 IS NULL OR path < ?2)",
            params![prefix, path_hi],
        )?;
        if forgotten > 0 {
            tracing::info!(root_id = id, count = forgotten, "zips under the removed scan root forgotten");
        }
    }

    // 13. Delete the scan root
    conn.execute("DELETE FROM scan_roots WHERE id = ?1", params![id])?;

    // Commit transaction
    sp.commit()?;

    Ok(())
}

/// Get a file by its path
pub fn get_file_by_path(conn: &Connection, path: &str) -> Result<File> {
    conn.query_row(
        "SELECT id, path, filename, size, modified_at, format, created_at, content_hash,
                archived_in_operation, archive_zip_path, archive_path_in_zip, uuid, updated_at
         FROM files WHERE path = ?1",
        params![path],
        |row| {
            Ok(File {
                id: row.get(0)?,
                path: row.get(1)?,
                filename: row.get(2)?,
                size: row.get(3)?,
                modified_at: parse_stored_ts("files.modified_at", &row.get::<_, String>(4)?),
                format: match row.get::<_, String>(5)?.as_str() {
                    "FITS" => FileFormat::FITS,
                    "XISF" => FileFormat::XISF,
                    _ => FileFormat::FITS,
                },
                created_at: parse_stored_ts("files.created_at", &row.get::<_, String>(6)?),
                content_hash: row.get(7)?,
                archived_in_operation: row.get(8)?,
                archive_zip_path: row.get(9)?,
                archive_path_in_zip: row.get(10)?,
                uuid: row.get(11)?,
                updated_at: row.get(12)?,
            })
        },
    )
}

/// Projection shared by every `files` × `frames` row this module hands back as
/// a [`File`] + [`Frame`] pair — the two listing queries (`get_files_by_directory`,
/// `get_files_by_directory_for_camera`) and the
/// missing-metadata / excluded-frames views, which append their own columns
/// after this block.
///
/// The order is load-bearing: [`map_file_frame_row`] reads by index, and the
/// callers that append columns start at [`FILE_FRAME_COLUMNS`]. Append new
/// columns at the end (and read them at the new index) — never reorder, never
/// insert in the middle. Three of the CFA columns (`xbayroff`/`ybayroff`/
/// `roworder`) sit at the end for exactly that reason: they were appended
/// after `uuid`/`updated_at` had already claimed indices 44..47 (`bayerpat`
/// was always mid-list at index 42). Every index from `content_hash` on moved
/// down by one when the write-only `metadata_hash` column was dropped — the
/// one permitted kind of reorder, a removal, taken in a single pass.
///
/// Column list only, no `SELECT` keyword — callers prefix it themselves.
pub(crate) const FILE_FRAME_SELECT: &str =
    "f.id, f.path, f.filename, f.size, f.modified_at, f.format, f.created_at, f.content_hash,
     f.archived_in_operation, f.archive_zip_path, f.archive_path_in_zip,
     fr.id, fr.object, fr.date_obs, fr.telescop, fr.instrume, fr.exptime, fr.filter, fr.imagetyp, fr.is_master,
     fr.gain, fr.offset, fr.binning, fr.xbinning, fr.ybinning, fr.ccd_temp, fr.set_temp,
     fr.focallen, fr.xpixsz, fr.ypixsz, fr.naxis1, fr.naxis2, fr.ra, fr.dec, fr.sitelat, fr.lat_obs, fr.sitelong,
     fr.long_obs, fr.objctra, fr.objctdec, fr.override, fr.swcreate, fr.bayerpat, fr.rotation,
     f.uuid, f.updated_at, fr.uuid, fr.updated_at,
     fr.xbayroff, fr.ybayroff, fr.roworder";

/// Number of columns in [`FILE_FRAME_SELECT`], i.e. the index of the first
/// column a caller appends after the shared block. Pinned against the real
/// prepared statement by `shared_projection_column_count_matches_const`.
pub(crate) const FILE_FRAME_COLUMNS: usize = 51;

/// Index of `fr.id` inside [`FILE_FRAME_SELECT`] — `NULL` there means the
/// LEFT JOIN found no `frames` row for the file.
const FRAME_ID_COLUMN: usize = 11;

/// Decode one row of [`FILE_FRAME_SELECT`] into its [`File`] and, when the
/// join produced one, its [`Frame`].
///
/// The frame fields keep the `.ok()` decoding the four inlined copies of this
/// mapper used before consolidation: a value that fails to decode degrades to
/// `None` for that one field instead of failing the whole listing. Only the
/// file columns — which the browser cannot render without — are strict.
pub(crate) fn map_file_frame_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<(File, Option<Frame>)> {
    let file_id: i64 = row.get(0)?;
    let file = File {
        id: Some(file_id),
        path: row.get(1)?,
        filename: row.get(2)?,
        size: row.get(3)?,
        modified_at: parse_stored_ts("files.modified_at", &row.get::<_, String>(4)?),
        format: if row.get::<_, String>(5)? == "FITS" {
            FileFormat::FITS
        } else {
            FileFormat::XISF
        },
        created_at: parse_stored_ts("files.created_at", &row.get::<_, String>(6)?),
        content_hash: row.get(7)?,
        archived_in_operation: row.get(8)?,
        archive_zip_path: row.get(9)?,
        archive_path_in_zip: row.get(10)?,
        uuid: row.get(44)?,
        updated_at: row.get(45)?,
    };

    let frame = row
        .get::<_, Option<i64>>(FRAME_ID_COLUMN)?
        .map(|frame_id| Frame {
            id: Some(frame_id),
            file_id,
            object: row.get(12).ok(),
            date_obs: row
                .get::<_, Option<String>>(13)
                .ok()
                .flatten()
                .and_then(|s| {
                    DateTime::parse_from_rfc3339(&s)
                        .ok()
                        .map(|dt| dt.with_timezone(&Utc))
                }),
            telescop: row.get(14).ok(),
            instrume: row.get(15).ok(),
            exptime: row.get(16).ok(),
            filter: row.get(17).ok(),
            imagetyp: row
                .get::<_, Option<String>>(18)
                .ok()
                .flatten()
                .and_then(|s| ImageType::from_str(&s)),
            is_master: row.get::<_, i32>(19).ok().map(|v| v == 1).unwrap_or(false),
            gain: row.get(20).ok(),
            offset: row.get(21).ok(),
            binning: row.get(22).ok(),
            xbinning: row.get(23).ok(),
            ybinning: row.get(24).ok(),
            ccd_temp: row.get(25).ok(),
            set_temp: row.get(26).ok(),
            focallen: row.get(27).ok(),
            xpixsz: row.get(28).ok(),
            ypixsz: row.get(29).ok(),
            naxis1: row.get(30).ok(),
            naxis2: row.get(31).ok(),
            ra: row.get(32).ok(),
            dec: row.get(33).ok(),
            sitelat: row.get(34).ok(),
            lat_obs: row.get(35).ok(),
            sitelong: row.get(36).ok(),
            long_obs: row.get(37).ok(),
            objctra: row.get(38).ok(),
            objctdec: row.get(39).ok(),
            override_: row.get::<_, i32>(40).ok().map(|v| v == 1).unwrap_or(false),
            swcreate: row.get(41).ok(),
            bayerpat: row.get(42).ok(),
            xbayroff: row.get(48).ok(),
            ybayroff: row.get(49).ok(),
            roworder: row.get(50).ok(),
            rotation: row.get(43).ok(),
            uuid: row.get(46).ok(),
            updated_at: row.get(47).ok(),
        });

    Ok((file, frame))
}

/// The frame of a row an INNER JOIN produced. A `None` there means the query
/// lost its join (or the projection drifted) — surfaced as the same decode
/// error `row.get::<i64>` on a NULL `fr.id` used to raise, never as a
/// fabricated empty frame.
pub(crate) fn require_joined_frame(frame: Option<Frame>) -> rusqlite::Result<Frame> {
    frame.ok_or_else(|| {
        rusqlite::Error::InvalidColumnType(
            FRAME_ID_COLUMN,
            "fr.id".to_string(),
            rusqlite::types::Type::Null,
        )
    })
}

/// Get files in a specific directory
pub fn get_files_by_directory(
    conn: &Connection,
    directory_path: &str,
    limit: Option<usize>,
) -> Result<Vec<(File, Option<Frame>)>> {
    let limit_clause = match limit {
        Some(n) => format!("LIMIT {}", n),
        None => String::new(),
    };

    // Find files that are directly in this directory (not in subdirectories).
    // Data-derived separator (native_separator_of doc: the leading character
    // decides, not the build OS) + trailing-separator trim so a drive root
    // (`D:\`) or `/` still lists its direct children.
    let sep = native_separator_of(directory_path).to_string();
    let dir = directory_path.trim_end_matches(['/', '\\']);
    let path_prefix = format!("{}{}", dir, sep);
    let path_hi = path_prefix_upper(&path_prefix);
    let expected_depth = dir.matches(sep.as_str()).count() as i64 + 1;

    let query = format!(
        "SELECT {select}
         FROM files f
         LEFT JOIN frames fr ON f.id = fr.file_id
         WHERE f.path >= ?1 AND (?2 IS NULL OR f.path < ?2)
           AND (LENGTH(f.path) - LENGTH(REPLACE(f.path, ?3, ''))) = ?4
         ORDER BY f.filename
         {limit_clause}",
        select = FILE_FRAME_SELECT,
        limit_clause = limit_clause,
    );

    let mut stmt = conn.prepare(&query)?;
    let results = stmt.query_map(
        params![path_prefix, path_hi, sep, expected_depth],
        map_file_frame_row,
    )?;
    results.collect()
}

/// Get files in a specific directory filtered by camera (instrume)
pub fn get_files_by_directory_for_camera(
    conn: &Connection,
    directory_path: &str,
    instrume: &str,
    limit: Option<usize>,
) -> Result<Vec<(File, Option<Frame>)>> {
    let limit_clause = match limit {
        Some(n) => format!("LIMIT {}", n),
        None => String::new(),
    };

    // Same data-derived separator + trailing-separator trim as
    // `get_files_by_directory` above.
    let sep = native_separator_of(directory_path).to_string();
    let dir = directory_path.trim_end_matches(['/', '\\']);
    let path_prefix = format!("{}{}", dir, sep);
    let path_hi = path_prefix_upper(&path_prefix);
    let expected_depth = dir.matches(sep.as_str()).count() as i64 + 1;

    let query = format!(
        "SELECT {select}
         FROM files f
         JOIN frames fr ON f.id = fr.file_id
         WHERE f.path >= ?1 AND (?2 IS NULL OR f.path < ?2)
           AND (LENGTH(f.path) - LENGTH(REPLACE(f.path, ?3, ''))) = ?4
           AND fr.instrume = ?5
         ORDER BY f.filename
         {limit_clause}",
        select = FILE_FRAME_SELECT,
        limit_clause = limit_clause,
    );

    let mut stmt = conn.prepare(&query)?;

    // INNER JOIN + `fr.instrume = ?`: every row has a frame, so the mapper's
    // `Option` is unwrapped back into the `Some` this listing has always
    // returned — a caller of the camera-filtered variant never sees `None`.
    let results = stmt.query_map(
        params![path_prefix, path_hi, sep, expected_depth, instrume],
        |row| {
            let (file, frame) = map_file_frame_row(row)?;
            Ok((file, Some(require_joined_frame(frame)?)))
        },
    )?;

    results.collect()
}

#[cfg(test)]
mod file_frame_row_tests {
    use super::*;
    use rusqlite::Connection;

    /// One directory holding three files: an OSC light with a full CFA
    /// declaration, a mono light from a different camera, and a file with no
    /// `frames` row at all (scanned but unparsed).
    fn seed_directory(conn: &Connection) {
        for (path, filename) in [
            ("/data/OSC/light_osc.fits", "light_osc.fits"),
            ("/data/OSC/mono.fits", "mono.fits"),
            ("/data/OSC/orphan.fits", "orphan.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at)
                 VALUES (?1, ?2, 1024, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
                rusqlite::params![path, filename],
            )
            .unwrap();
        }

        let osc_id: i64 = conn
            .query_row(
                "SELECT id FROM files WHERE filename = 'light_osc.fits'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO frames
             (file_id, object, date_obs, instrume, exptime, imagetyp, is_master,
              bayerpat, xbayroff, ybayroff, roworder)
             VALUES (?1, 'M42', '2026-01-01T22:00:00+00:00', 'ASI2600MC', 300.0, 'Light', 0,
                     'RGGB', 1, 0, 'BOTTOM-UP')",
            rusqlite::params![osc_id],
        )
        .unwrap();

        let mono_id: i64 = conn
            .query_row(
                "SELECT id FROM files WHERE filename = 'mono.fits'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO frames (file_id, object, instrume, imagetyp, is_master)
             VALUES (?1, 'M42', 'ASI1600MM', 'Light', 0)",
            rusqlite::params![mono_id],
        )
        .unwrap();
    }

    /// The directory browse must return frame-less files too (frame `None`),
    /// and the frames it does return must carry the CFA columns — the browser's
    /// metadata pane shows the Bayer declaration, and a listing that reports
    /// `None` for a frame the catalog knows is `RGGB` is lying about the file.
    #[test]
    fn directory_listing_carries_cfa_and_keeps_frameless_files() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_directory(&conn);

        let rows = get_files_by_directory(&conn, "/data/OSC", None).unwrap();
        assert_eq!(
            rows.iter()
                .map(|(f, _)| f.filename.clone())
                .collect::<Vec<_>>(),
            vec![
                "light_osc.fits".to_string(),
                "mono.fits".to_string(),
                "orphan.fits".to_string()
            ],
            "LEFT JOIN listing is ordered by filename and keeps the frame-less file"
        );

        let (_, orphan_frame) = rows
            .iter()
            .find(|(f, _)| f.filename == "orphan.fits")
            .unwrap();
        assert!(
            orphan_frame.is_none(),
            "a file with no frames row must map to None, not an empty frame"
        );

        let (_, osc_frame) = rows
            .iter()
            .find(|(f, _)| f.filename == "light_osc.fits")
            .unwrap();
        let osc_frame = osc_frame.as_ref().expect("the OSC light has a frames row");
        assert_eq!(osc_frame.bayerpat.as_deref(), Some("RGGB"));
        assert_eq!(osc_frame.xbayroff, Some(1));
        assert_eq!(osc_frame.ybayroff, Some(0));
        assert_eq!(osc_frame.roworder.as_deref(), Some("BOTTOM-UP"));
        assert!(osc_frame.date_obs.is_some(), "date_obs must parse");
        assert_eq!(osc_frame.object.as_deref(), Some("M42"));

        let (_, mono_frame) = rows
            .iter()
            .find(|(f, _)| f.filename == "mono.fits")
            .unwrap();
        let mono_frame = mono_frame
            .as_ref()
            .expect("the mono light has a frames row");
        assert!(
            mono_frame.bayerpat.is_none()
                && mono_frame.xbayroff.is_none()
                && mono_frame.ybayroff.is_none()
                && mono_frame.roworder.is_none(),
            "absent CFA columns stay None — never fabricated"
        );
    }

    /// The camera-filtered variant is INNER-JOIN + `fr.instrume = ?`: only the
    /// matching camera's files come back, each with its frame present.
    #[test]
    fn directory_listing_for_camera_filters_by_instrume_and_carries_cfa() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_directory(&conn);

        let rows =
            get_files_by_directory_for_camera(&conn, "/data/OSC", "ASI2600MC", None).unwrap();
        assert_eq!(
            rows.iter()
                .map(|(f, _)| f.filename.clone())
                .collect::<Vec<_>>(),
            vec!["light_osc.fits".to_string()],
            "only the requested camera's file, and never the frame-less one"
        );

        let frame = rows[0]
            .1
            .as_ref()
            .expect("INNER JOIN always yields a frame");
        assert_eq!(frame.instrume.as_deref(), Some("ASI2600MC"));
        assert_eq!(frame.bayerpat.as_deref(), Some("RGGB"));
        assert_eq!(frame.xbayroff, Some(1));
        assert_eq!(frame.ybayroff, Some(0));
        assert_eq!(frame.roworder.as_deref(), Some("BOTTOM-UP"));
    }

    /// `FILE_FRAME_COLUMNS` is the index every appended column is measured
    /// from (`has_duplicate`, then `reason`/`excluded_at`). Adding a column to
    /// the shared projection without bumping the constant would silently shift
    /// those reads — a runtime bug, not a compile error — so the constant is
    /// pinned against the real prepared statement.
    #[test]
    fn shared_projection_column_count_matches_const() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        let stmt = conn
            .prepare(&format!(
                "SELECT {} FROM files f LEFT JOIN frames fr ON f.id = fr.file_id",
                FILE_FRAME_SELECT
            ))
            .unwrap();
        assert_eq!(
            stmt.column_count(),
            FILE_FRAME_COLUMNS,
            "FILE_FRAME_COLUMNS must equal the number of columns FILE_FRAME_SELECT projects"
        );
    }
}

/// Get frames with missing metadata
/// category: "all", "coordinates", "object", "datetime", "instrument", "frametype"
///
/// Each returned row includes a `has_duplicate` flag that is true when the
/// cached duplicate groups (`duplicate_group_files`, rebuilt after every scan)
/// place the file in a group — under whichever key built the cache — so the
/// flag agrees with what the Duplicates view shows.
/// SELECT clause for `MissingMetadataRow` rows: the shared file+frame
/// projection plus the duplicate flag. Both views that use it join `frames`
/// with an INNER JOIN, so every row carries a frame.
///
/// `has_duplicate` therefore lands at [`FILE_FRAME_COLUMNS`], and anything a
/// caller appends after this clause starts one column later — see
/// `get_excluded_frames_with_metadata`.
fn missing_metadata_select() -> String {
    format!(
        "SELECT {select},
                CASE WHEN dgf.file_id IS NOT NULL THEN 1 ELSE 0 END AS has_duplicate",
        select = FILE_FRAME_SELECT,
    )
}

/// Map a row from a SELECT that uses `missing_metadata_select()`.
fn map_missing_metadata_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<MissingMetadataRow> {
    let (file, frame) = map_file_frame_row(row)?;
    let frame = require_joined_frame(frame)?;
    let has_duplicate: i32 = row.get(FILE_FRAME_COLUMNS)?;

    Ok(MissingMetadataRow {
        file,
        frame,
        has_duplicate: has_duplicate != 0,
    })
}

/// The predicate of one Missing Metadata category on `frames fr`, and the LIGHT-only prefix some categories carry:
/// `(missing_clause, imagetyp_filter)`. `category` is `coordinates`, `object`, `datetime`, `instrument`, `frametype`;
/// anything else is the view's `all` (any of them).
///
/// "Missing coordinates" catches three sentinel patterns that FITS pipelines write instead of leaving fields NULL:
///   1. numeric ra/dec = NULL
///   2. numeric (ra, dec) = (0, 0) — literal zero, no one images at 0,0
///   3. sexagesimal objctra/objctdec that stringify to all-zero after stripping whitespace, signs, and colons —
///      e.g. "00 00 00", "+00 00 00", "00:00:00". Thousands of LIGHT frames in typical libraries have these because
///      the acquisition software wrote a placeholder rather than the real RA/Dec.
///
/// A frame counts as "missing coordinates" when BOTH the numeric side and the sexagesimal side are in one of the
/// above states. The same clause is inlined into the "all" branch.
///
/// LIGHT-only categories: coordinates and object. Darks/flats/bias legitimately have no RA/Dec and no target OBJECT —
/// surfacing them under those chips would be noise. For instrument/datetime/frametype, all frame types qualify
/// because the user may need to fix a missing camera/date/type on any kind of frame.
pub(crate) fn missing_metadata_clause(category: &str) -> (&'static str, &'static str) {
    const COORDS_MISSING: &str =
        "((fr.ra IS NULL AND fr.dec IS NULL) OR (fr.ra = 0 AND fr.dec = 0)) \
         AND (\
             fr.objctra IS NULL OR fr.objctdec IS NULL \
             OR REPLACE(REPLACE(REPLACE(REPLACE(fr.objctra, ' ', ''), '+', ''), '-', ''), ':', '') = '000000' \
             OR REPLACE(REPLACE(REPLACE(REPLACE(fr.objctdec, ' ', ''), '+', ''), '-', ''), ':', '') = '000000'\
         )";
    match category {
        "coordinates" => (COORDS_MISSING, "UPPER(fr.imagetyp) = 'LIGHT' AND"),
        "object" => ("fr.object IS NULL OR fr.object = ''", "UPPER(fr.imagetyp) = 'LIGHT' AND"),
        "datetime" => ("fr.date_obs IS NULL", ""),
        "instrument" => ("fr.instrume IS NULL OR fr.instrume = ''", ""),
        "frametype" => ("(fr.imagetyp IS NULL OR fr.imagetyp = '')", ""),
        _ => (
            "(UPPER(fr.imagetyp) = 'LIGHT' AND ((((fr.ra IS NULL AND fr.dec IS NULL) OR (fr.ra = 0 AND fr.dec = 0)) AND (fr.objctra IS NULL OR fr.objctdec IS NULL OR REPLACE(REPLACE(REPLACE(REPLACE(fr.objctra, ' ', ''), '+', ''), '-', ''), ':', '') = '000000' OR REPLACE(REPLACE(REPLACE(REPLACE(fr.objctdec, ' ', ''), '+', ''), '-', ''), ':', '') = '000000')) OR (fr.object IS NULL OR fr.object = ''))) OR fr.date_obs IS NULL OR (fr.instrume IS NULL OR fr.instrume = '') OR (fr.imagetyp IS NULL OR fr.imagetyp = '')",
            "",
        ),
    }
}

/// The Missing Metadata view: files that need a fix. A file in the Black Hole (itself, or inside a zip that is)
/// is one the user rejected, so it is not listed ([`crate::db::file_not_in_black_hole_sql`], the app's one spelling).
pub fn get_frames_with_missing_metadata(
    conn: &Connection,
    category: &str,
) -> Result<Vec<MissingMetadataRow>> {
    missing_metadata_rows(conn, category, None)
}

/// [`get_frames_with_missing_metadata`] over the frames a scope lets through: the same clause, the same ordering,
/// the scope's predicate on `fr.id` added instead of the view's Black Hole exclusion: a scope's state decides
/// Black Hole files here.
pub fn get_frames_with_missing_metadata_in(
    conn: &Connection,
    category: &str,
    filter: &crate::scope::ScopeFilter,
) -> Result<Vec<MissingMetadataRow>> {
    missing_metadata_rows(conn, category, Some(filter))
}

fn missing_metadata_rows(
    conn: &Connection,
    category: &str,
    filter: Option<&crate::scope::ScopeFilter>,
) -> Result<Vec<MissingMetadataRow>> {
    let (missing_clause, imagetyp_filter) = missing_metadata_clause(category);

    // `has_duplicate` is a LEFT JOIN against the cached `duplicate_group_files`
    // table (populated by the existing duplicate-detection pipeline). No row
    // means the file isn't in any detected duplicate group; any match means it
    // is. Uses the `idx_dup_group_files_file` index for O(1) lookups.
    let scope_clause = match filter {
        Some(f) => format!("AND ({})", f.sql),
        None => format!("AND {}", crate::db::file_not_in_black_hole_sql("f.id")),
    };
    let query = format!(
        "{select}
         FROM files f
         INNER JOIN frames fr ON f.id = fr.file_id
         LEFT JOIN duplicate_group_files dgf ON dgf.file_id = f.id
         WHERE {imagetyp_filter} ({missing_clause}) {scope_clause}
         GROUP BY f.id
         ORDER BY f.modified_at DESC",
        select = missing_metadata_select(),
        imagetyp_filter = imagetyp_filter,
        missing_clause = missing_clause,
        scope_clause = scope_clause,
    );

    let mut stmt = conn.prepare(&query)?;
    let params: &[rusqlite::types::Value] = filter.map(|f| f.params.as_slice()).unwrap_or(&[]);
    let results = stmt.query_map(rusqlite::params_from_iter(params.iter()), map_missing_metadata_row)?;
    results.collect()
}

/// Bulk-update selected metadata fields on the given frames.
///
/// Used by the Missing Metadata page's Set Camera / Set Date / Set Frame Type
/// actions. DB-only update — the underlying FITS files on disk are NOT touched.
/// Every row that gets any field updated also has `override = 1` set, matching
/// the existing pattern so re-scanners know the DB row beats the on-disk header.
///
/// Only fields that are `Some` in `edits` are written. If `edits` has no fields,
/// the call is a no-op and returns 0.
///
/// `imagetyp` is normalized via `ImageType::from_str` when recognized so the
/// stored string matches what `insert_frame` produces (the Debug form of the
/// enum variant, e.g. `"Dark"`, `"MasterDark"`). Unknown strings are stored
/// as-given.
pub fn bulk_update_frame_metadata(
    conn: &Connection,
    frame_ids: &[i64],
    edits: &FrameMetadataEdits,
) -> Result<usize> {
    if frame_ids.is_empty() {
        return Ok(0);
    }
    if edits.instrume.is_none()
        && edits.date_obs.is_none()
        && edits.imagetyp.is_none()
        && edits.is_master.is_none()
        && edits.object.is_none()
        && edits.filter.is_none()
        && edits.telescop.is_none()
        && edits.focallen.is_none()
        && edits.xpixsz.is_none()
        && edits.gain.is_none()
        && edits.offset.is_none()
        && edits.binning.is_none()
        && edits.exptime.is_none()
        && edits.ccd_temp.is_none()
        && edits.ra.is_none()
        && edits.dec.is_none()
        && edits.rotation.is_none()
    {
        return Ok(0);
    }

    // Build the SET clauses and collect parameters in order.
    use rusqlite::types::Value;
    let mut set_clauses: Vec<&str> = Vec::new();
    let mut values: Vec<Value> = Vec::new();

    // Every nullable field uses `Option<Option<T>>` so the wire format can
    // tell "no edit" (outer None — skip), "clear to NULL" (Some(None) —
    // emit `SET col = NULL`), and "set to v" (Some(Some(v))) apart. The
    // metadata-pane revert button depends on this distinction; a plain
    // `Option<T>` collapses the first two and silently no-ops the clear.
    // Helpers keep the body readable.
    fn text_value(maybe: &Option<String>) -> Value {
        match maybe {
            Some(s) => Value::Text(s.clone()),
            None => Value::Null,
        }
    }
    fn real_value(maybe: Option<f64>) -> Value {
        match maybe {
            Some(v) => Value::Real(v),
            None => Value::Null,
        }
    }

    if let Some(maybe_instrume) = &edits.instrume {
        set_clauses.push("instrume = ?");
        values.push(text_value(maybe_instrume));
    }
    if let Some(maybe_date_obs) = &edits.date_obs {
        set_clauses.push("date_obs = ?");
        values.push(text_value(maybe_date_obs));
    }
    // imagetyp + is_master are paired: setting imagetyp also writes the
    // matching is_master bool (true for any Master* variant, false for the
    // base variants). This keeps Equipment's master detection (which filters
    // on the imagetyp string) and any code that reads frames.is_master in
    // sync — no UI checkbox is needed for the toggle. Clearing imagetyp to
    // NULL leaves is_master alone (no sensible default for a typeless row).
    let mut imagetyp_set_master_flag: Option<bool> = None;
    if let Some(maybe_imagetyp) = &edits.imagetyp {
        match maybe_imagetyp {
            Some(imagetyp) => {
                let parsed = ImageType::from_str(imagetyp);
                let normalized = parsed
                    .as_ref()
                    .map(|t| format!("{:?}", t))
                    .unwrap_or_else(|| imagetyp.clone());
                set_clauses.push("imagetyp = ?");
                values.push(Value::Text(normalized));
                if let Some(t) = parsed {
                    imagetyp_set_master_flag = Some(t.is_master());
                }
            }
            None => {
                set_clauses.push("imagetyp = ?");
                values.push(Value::Null);
            }
        }
    }
    // Derived is_master from imagetyp wins over an explicit edits.is_master
    // when both are present (older callers pass them separately; the dropdown
    // never does). Otherwise honour edits.is_master, otherwise leave alone.
    let final_is_master: Option<bool> = imagetyp_set_master_flag.or(edits.is_master);
    if let Some(is_master) = final_is_master {
        set_clauses.push("is_master = ?");
        values.push(Value::Integer(if is_master { 1 } else { 0 }));
    }
    if let Some(maybe_object) = &edits.object {
        set_clauses.push("object = ?");
        values.push(text_value(maybe_object));
    }
    if let Some(maybe_filter) = &edits.filter {
        set_clauses.push("filter = ?");
        values.push(text_value(maybe_filter));
    }
    if let Some(maybe_telescop) = &edits.telescop {
        set_clauses.push("telescop = ?");
        values.push(text_value(maybe_telescop));
    }
    if let Some(maybe_focallen) = edits.focallen {
        set_clauses.push("focallen = ?");
        values.push(real_value(maybe_focallen));
    }
    if let Some(maybe_xpixsz) = edits.xpixsz {
        set_clauses.push("xpixsz = ?");
        values.push(real_value(maybe_xpixsz));
    }
    if let Some(maybe_gain) = edits.gain {
        set_clauses.push("gain = ?");
        values.push(real_value(maybe_gain));
    }
    if let Some(maybe_offset) = edits.offset {
        set_clauses.push("offset = ?");
        values.push(real_value(maybe_offset));
    }
    if let Some(maybe_binning) = &edits.binning {
        match maybe_binning {
            Some(binning) => {
                // Validate "AxB" with positive integers; store xbinning/ybinning
                // in lockstep so calibration-matching consumers see consistent
                // values.
                let parts: Vec<&str> = binning.split('x').collect();
                if parts.len() != 2 {
                    return Err(rusqlite::Error::ToSqlConversionFailure(
                        format!(
                            "binning must be in 'AxB' format (e.g. '1x1'), got '{}'",
                            binning
                        )
                        .into(),
                    ));
                }
                let xb: i64 = parts[0].parse().map_err(|_| {
                    rusqlite::Error::ToSqlConversionFailure(
                        format!("binning x component must be an integer, got '{}'", parts[0])
                            .into(),
                    )
                })?;
                let yb: i64 = parts[1].parse().map_err(|_| {
                    rusqlite::Error::ToSqlConversionFailure(
                        format!("binning y component must be an integer, got '{}'", parts[1])
                            .into(),
                    )
                })?;
                if xb < 1 || yb < 1 || xb > 16 || yb > 16 {
                    return Err(rusqlite::Error::ToSqlConversionFailure(
                        format!("binning components must be 1-16, got '{}'", binning).into(),
                    ));
                }
                set_clauses.push("binning = ?");
                values.push(Value::Text(binning.clone()));
                set_clauses.push("xbinning = ?");
                values.push(Value::Integer(xb));
                set_clauses.push("ybinning = ?");
                values.push(Value::Integer(yb));
            }
            None => {
                // Clear all three columns in lockstep — leaving xbinning/ybinning
                // populated when binning string is NULL would confuse downstream
                // consumers.
                set_clauses.push("binning = ?");
                values.push(Value::Null);
                set_clauses.push("xbinning = ?");
                values.push(Value::Null);
                set_clauses.push("ybinning = ?");
                values.push(Value::Null);
            }
        }
    }
    if let Some(maybe_exptime) = edits.exptime {
        if let Some(v) = maybe_exptime {
            if !v.is_finite() || v <= 0.0 {
                return Err(rusqlite::Error::ToSqlConversionFailure(
                    format!("exptime must be > 0 seconds, got {}", v).into(),
                ));
            }
        }
        set_clauses.push("exptime = ?");
        values.push(real_value(maybe_exptime));
    }
    if let Some(maybe_ccd_temp) = edits.ccd_temp {
        if let Some(v) = maybe_ccd_temp {
            if !v.is_finite() {
                return Err(rusqlite::Error::ToSqlConversionFailure(
                    format!("ccd_temp must be a finite number, got {}", v).into(),
                ));
            }
        }
        set_clauses.push("ccd_temp = ?");
        values.push(real_value(maybe_ccd_temp));
    }
    // RA / DEC: when set, also mirror to sexagesimal OBJCTRA/OBJCTDEC so
    // calibration-matching, sky-chart and clustering consumers stay in sync.
    // When cleared, NULL both columns in lockstep.
    if let Some(maybe_ra) = edits.ra {
        match maybe_ra {
            Some(ra) => {
                if !ra.is_finite() || !(0.0..360.0).contains(&ra) {
                    return Err(rusqlite::Error::ToSqlConversionFailure(
                        format!("ra must be in [0, 360) degrees, got {}", ra).into(),
                    ));
                }
                set_clauses.push("ra = ?");
                values.push(Value::Real(ra));
                set_clauses.push("objctra = ?");
                values.push(Value::Text(crate::coordinates::format_ra_sexagesimal(ra)));
            }
            None => {
                set_clauses.push("ra = ?");
                values.push(Value::Null);
                set_clauses.push("objctra = ?");
                values.push(Value::Null);
            }
        }
    }
    if let Some(maybe_dec) = edits.dec {
        match maybe_dec {
            Some(dec) => {
                if !dec.is_finite() || !(-90.0..=90.0).contains(&dec) {
                    return Err(rusqlite::Error::ToSqlConversionFailure(
                        format!("dec must be in [-90, 90] degrees, got {}", dec).into(),
                    ));
                }
                set_clauses.push("dec = ?");
                values.push(Value::Real(dec));
                set_clauses.push("objctdec = ?");
                values.push(Value::Text(crate::coordinates::format_dec_sexagesimal(dec)));
            }
            None => {
                set_clauses.push("dec = ?");
                values.push(Value::Null);
                set_clauses.push("objctdec = ?");
                values.push(Value::Null);
            }
        }
    }
    if let Some(maybe_rotation) = edits.rotation {
        if let Some(v) = maybe_rotation {
            if !v.is_finite() || !(-360.0..=360.0).contains(&v) {
                return Err(rusqlite::Error::ToSqlConversionFailure(
                    format!("rotation must be in [-360, 360] degrees, got {}", v).into(),
                ));
            }
        }
        set_clauses.push("rotation = ?");
        values.push(real_value(maybe_rotation));
    }
    // Always flag touched rows as override so rescans preserve the edit.
    set_clauses.push("override = 1");

    // The edited values bind first (`values`), the ids after them in chunks that
    // leave room for those values: no statement binds more than MAX_BIND_PARAMS
    // however many frames are selected (issue #29).
    let update_head = format!("UPDATE frames SET {} WHERE id IN (", set_clauses.join(", "));
    let value_params: Vec<&dyn rusqlite::ToSql> =
        values.iter().map(|v| v as &dyn rusqlite::ToSql).collect();

    // One atomic unit: the frames UPDATE (override stamp included), the
    // three cascade DELETEs, and the empty-set prune. A failure partway
    // previously left edited frames with a partial subset of their stale
    // links — silently violating the "ANY edit unlinks" invariant below
    // (audit I1).
    let sp = SavepointGuard::new(conn, "bulk_update_frame_metadata")?;

    let count = exec_in_chunks_with(conn, frame_ids, &value_params, |list| {
        format!("{update_head}{list})")
    })
    .map_err(|e| {
            tracing::error!(table = "frames", count = frame_ids.len(), error = %e, "bulk_update_frame_metadata failed");
            e
        })?;

    // ANY metadata edit invalidates the frame's existing relations to
    // calibration sets (as a member or as a consumer) and to sessions /
    // imaging nights / frame sets. The user has chosen to be conservative:
    // editing CCD-TEMP, FILTER, OBJECT, IMAGETYP — anything — unlinks. The
    // UI must warn before calling this (see CountFrameMetadataRelations).
    //
    // Calibration sets that lose their last member are pruned (otherwise a
    // single-frame "master" set would survive as a zombie pointing nowhere).
    // Sessions / imaging_nights / frames_sets are intentionally left in
    // place even when empty — same policy as elsewhere.
    {
        // The three cascade DELETEs take ids only; chunked inside the savepoint.
        // calibration_set_frames: was a member of a calibration set.
        exec_in_chunks(conn, frame_ids, |list| {
            format!("DELETE FROM calibration_set_frames WHERE frame_id IN ({list})")
        })
        .map_err(|e| {
            tracing::error!(table = "calibration_set_frames", error = %e, "bulk_update_frame_metadata cascade delete failed");
            e
        })?;

        // calibration_set_to_frames: consumer link from frame → calibration set.
        exec_in_chunks(conn, frame_ids, |list| {
            format!(
                "DELETE FROM calibration_set_to_frames WHERE source_type = 'frame' AND source_id IN ({list})"
            )
        })
        .map_err(|e| {
            tracing::error!(table = "calibration_set_to_frames", error = %e, "bulk_update_frame_metadata cascade delete failed");
            e
        })?;

        // session_members: frame's seat in a session/imaging-night/frame-set.
        exec_in_chunks(conn, frame_ids, |list| {
            format!("DELETE FROM session_members WHERE frame_id IN ({list})")
        })
        .map_err(|e| {
            tracing::error!(table = "session_members", error = %e, "bulk_update_frame_metadata cascade delete failed");
            e
        })?;

        // Prune calibration sets that now have zero member frames. The shared
        // helper garbage-collects every empty set in one guarded statement,
        // EXCEPT master-library / superseded / provenance-anchor sets — deleting
        // one of those would abort this transaction on a NO-ACTION FK
        // (`master_provenance.source_set_id` / `superseded_by_set_id`). Consumer
        // links (`calibration_set_to_frames`) are removed automatically by the
        // FK CASCADE on calibration_set_to_frames.calibration_set_id.
        crate::db::schema::prune_orphaned_calibration_sets(conn).map_err(|e| {
            tracing::error!(table = "calibration_set", error = %e, "bulk_update_frame_metadata prune of empty sets failed");
            e
        })?;
    }

    sp.commit()?;

    // After writing the edits the override flag is on for every touched
    // frame. If the user just reverted everything back to its original
    // file-header values, drop the flag so the row stops looking edited.
    // Errors here aren't fatal — the edits themselves succeeded already.
    // The header is read under the catalog's FITS keyword rules; rules that cannot be read leave the
    // flag on (the safe side: the frame keeps looking edited).
    match crate::header_fallbacks::load(conn) {
        Ok(rules) => {
            if let Err(e) = recompute_override_flag_for_frames(conn, frame_ids, &rules) {
                tracing::warn!(count = frame_ids.len(), error = %e, "recompute_override_flag_for_frames after bulk_update failed, edits already committed");
            }
        }
        Err(e) => {
            tracing::warn!(
                key = crate::settings::keys::CATALOG_HEADER_FALLBACKS,
                error = %format!("{e:#}"),
                "stored FITS keyword rules could not be read; override flags not recomputed"
            );
        }
    }

    Ok(count)
}

/// Return the distinct non-empty INSTRUME values seen in the `frames` table,
/// alphabetically sorted. Used by the Set Camera modal to populate its dropdown.
pub fn get_distinct_instrumes(conn: &Connection) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT instrume FROM frames \
         WHERE instrume IS NOT NULL AND TRIM(instrume) != '' \
         ORDER BY instrume COLLATE NOCASE",
    )?;
    let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
    rows.collect()
}

/// Group files that are duplicates of each other under `key`.
///
/// The grouping key is `(hash, files.size)` plus whatever
/// [`DuplicateKey::group_extra`] adds — `files.filename` for the header key,
/// nothing for the two byte-decided keys.
///
/// Both keys apply the same two gates the original query did: a file in the
/// Black Hole is excluded, and a file must sit under a `scan_roots` row with
/// `find_duplicates = 1`.
///
/// Fan-out safety: the header key joins `fits_header` and `frames`, neither of
/// which has a `UNIQUE(file_id)` (see [`DuplicateKey::joins`]). The count is
/// therefore `COUNT(DISTINCT f.id)` and the concatenated lists are
/// de-duplicated below — SQLite's `GROUP_CONCAT` cannot take both `DISTINCT`
/// and a separator, so the de-duplication happens in Rust. Without it a single
/// file with two header rows would present itself as a group of two and be
/// offered for deletion.
pub fn find_duplicate_groups(conn: &Connection, key: DuplicateKey) -> Result<Vec<DuplicateGroup>> {
    // Scan roots eligible for duplicate detection, fetched once in Rust so
    // the path predicate can be bound as byte-range params per root instead
    // of a per-row SQL-side `LIKE .. || '%'` concat.
    let roots: Vec<String> = {
        let mut stmt = conn.prepare("SELECT path FROM scan_roots WHERE find_duplicates = 1")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        rows.filter_map(|r| r.ok()).collect()
    };
    let (root_predicate, root_values) = scan_root_prefix_predicate("f.path", &roots);

    // Column 5 is the key's third grouping component (`files.filename` for the
    // header key), selected as a literal NULL for the keys that have none so
    // the row shape stays the same for every key. It is what lets this
    // function return the SAME `content_hash` the cache stores — see the
    // comment on that field below.
    let group_extra_col = key.group_extra("f");
    let query = format!(
        "SELECT {hash}, f.size, COUNT(DISTINCT f.id) as count,
                GROUP_CONCAT(f.path, '|') as paths, GROUP_CONCAT(f.id, '|') as ids,
                {extra_select}
         FROM files f
         {joins}
         WHERE {usable}
         AND {not_black_holed}
         {eligibility}
         AND ({roots})
         GROUP BY {hash}, f.size{group_extra}
         HAVING count > 1
         ORDER BY count DESC, f.size DESC",
        hash = key.hash_expr("f"),
        joins = key.joins("f"),
        usable = key.hash_is_usable("f"),
        not_black_holed = super::file_not_in_black_hole_sql("f.id"),
        eligibility = key.eligibility(),
        roots = root_predicate,
        extra_select = group_extra_col.clone().unwrap_or_else(|| "NULL".to_string()),
        group_extra = group_extra_col
            .as_ref()
            .map(|col| format!(", {col}"))
            .unwrap_or_default(),
    );

    let mut stmt = conn.prepare(&query)?;

    let mut groups: Vec<DuplicateGroup> = stmt
        .query_map(rusqlite::params_from_iter(root_values.iter()), |row| {
            let ids_str: String = row.get(4)?;
            let paths_str: String = row.get(3)?;

            // Zip ids with paths and keep the first occurrence of each id, so
            // a fanned-out join contributes each file exactly once and the
            // two vectors stay index-aligned.
            let mut seen: std::collections::HashSet<i64> = std::collections::HashSet::new();
            let mut file_ids: Vec<i64> = Vec::new();
            let mut file_paths: Vec<String> = Vec::new();
            for (id, path) in ids_str.split('|').zip(paths_str.split('|')) {
                let Ok(id) = id.parse::<i64>() else { continue };
                if seen.insert(id) {
                    file_ids.push(id);
                    file_paths.push(path.to_string());
                }
            }

            // For a key with a third grouping component this is the SAME
            // composite `rebuild_duplicate_groups_cache` writes —
            // `fingerprint || '|' || filename`. It has to be: a group served
            // from this path has `id: None`, and the frontend then identifies
            // it as `hash:${content_hash}:${size}`
            // (`src/components/duplicates/keepRules.ts::groupKey`). With the
            // bare fingerprint, two header name-groups sharing one
            // (fingerprint, size) collapse onto one key — one group's keep
            // plan overwrites the other's, the deletion count under-reports
            // and React sees duplicate keys. Guaranteed reachable: the
            // cache-table migration drops the cache, so the first Duplicates
            // open after an upgrade runs THIS query, not the cached one.
            let hash: String = row.get(0)?;
            let group_extra: Option<String> = row.get(5)?;
            let content_hash = match group_extra.as_deref() {
                Some(extra) => format!("{hash}|{extra}"),
                None => hash,
            };

            Ok(DuplicateGroup {
                id: None,
                size: row.get(1)?,
                // Field name predates the enum: it carries whichever hash
                // `key` selected — a header fingerprint (composite, above) or
                // a content hash. Left as `content_hash` deliberately: it is a
                // serde/ts-rs contract field
                // (`src/types/models.ts::DuplicateGroup`), read by
                // `keepRules.ts::groupKey` as the group identity when there is
                // no DB id and displayed truncated to 8 characters by
                // `DuplicateGroupCard.tsx` — so renaming it would churn the TS
                // contract for no user-visible gain.
                content_hash,
                file_count: row.get(2)?,
                file_paths,
                file_ids,
                files: Vec::new(),
                key: None,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    tracing::debug!(key = ?key, groups = groups.len(), "duplicate groups computed");

    enrich_duplicate_groups(conn, &mut groups)?;
    Ok(groups)
}

/// Fetch per-file metadata (modified_at, scan-root assignment) for every file
/// in `groups` and fill in each group's `files` field. Scan-root assignment is
/// a longest-prefix match against `scan_roots.path` computed in Rust so the
/// caller doesn't need to add a join per row.
fn enrich_duplicate_groups(conn: &Connection, groups: &mut [DuplicateGroup]) -> Result<()> {
    if groups.is_empty() {
        return Ok(());
    }

    // Load scan roots once. Small table; a fresh read every call is cheaper
    // than caching and getting stale.
    let mut sr_stmt = conn.prepare("SELECT id, path FROM scan_roots ORDER BY length(path) DESC")?;
    let scan_roots: Vec<(i64, String)> = sr_stmt
        .query_map([], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?))
        })?
        .filter_map(|r| r.ok())
        .collect();

    // Every file id across every group, deduped, then read back in chunks
    // (see below). Pulls the frame row (imagetyp, date_obs, filename) via
    // LEFT JOIN so files without an extracted frame still come through with
    // None-y frame fields.
    let mut all_ids: Vec<i64> = groups
        .iter()
        .flat_map(|g| g.file_ids.iter().copied())
        .collect();
    all_ids.sort_unstable();
    all_ids.dedup();
    if all_ids.is_empty() {
        return Ok(());
    }
    struct Row {
        path: String,
        filename: String,
        modified_at: chrono::DateTime<chrono::Utc>,
        imagetyp: Option<String>,
        date_obs: Option<String>,
    }
    let mut by_id: std::collections::HashMap<i64, Row> =
        std::collections::HashMap::with_capacity(all_ids.len());

    // The id list is unbounded — a catalog mirroring one library across
    // several drives puts six figures of ids in here — so the `IN (…)` is
    // chunked at MAX_BIND_PARAMS. Unchunked it exceeds
    // SQLITE_MAX_VARIABLE_NUMBER and the SELECT fails to prepare at all
    // ("too many SQL variables"), taking the whole Duplicates screen with it.
    // `files.id` is the rowid, so each chunk is a primary-key lookup.
    for chunk in all_ids.chunks(MAX_BIND_PARAMS) {
        let placeholders: String = bind_placeholders(chunk.len());
        let query = format!(
            "SELECT f.id, f.path, f.filename, f.modified_at, fr.imagetyp, fr.date_obs
             FROM files f
             LEFT JOIN frames fr ON fr.file_id = f.id
             WHERE f.id IN ({})",
            placeholders
        );
        let mut stmt = conn.prepare(&query)?;
        let rows = stmt.query_map(rusqlite::params_from_iter(chunk.iter()), |row| {
            let id: i64 = row.get(0)?;
            let path: String = row.get(1)?;
            let filename: String = row.get(2)?;
            let modified_at_str: String = row.get(3)?;
            let imagetyp: Option<String> = row.get(4)?;
            let date_obs: Option<String> = row.get(5)?;
            Ok((id, path, filename, modified_at_str, imagetyp, date_obs))
        })?;

        for row in rows {
            let (id, path, filename, modified_at_str, imagetyp, date_obs) = row?;
            let modified_at = chrono::DateTime::parse_from_rfc3339(&modified_at_str)
                .map(|dt| dt.with_timezone(&chrono::Utc))
                .unwrap_or_else(|_| chrono::Utc::now());
            by_id.insert(
                id,
                Row {
                    path,
                    filename,
                    modified_at,
                    imagetyp,
                    date_obs,
                },
            );
        }
    }

    for group in groups.iter_mut() {
        let mut files: Vec<crate::models::DuplicateFile> = Vec::with_capacity(group.file_ids.len());
        for file_id in &group.file_ids {
            let Some(r) = by_id.get(file_id) else {
                continue;
            };
            let (scan_root_id, scan_root_path) = scan_roots
                .iter()
                // Separator-boundary-safe (scanner helper): with roots /data
                // and /data/M31x, the file /data/M31xyz/a.fits belongs to
                // /data, not /data/M31x — a bare starts_with mis-attributed it.
                .find(|(_, sr_path)| crate::scanner::path_has_root_prefix(&r.path, sr_path))
                .map(|(id, sr_path)| (Some(*id), Some(sr_path.clone())))
                .unwrap_or((None, None));
            files.push(crate::models::DuplicateFile {
                file_id: *file_id,
                path: r.path.clone(),
                filename: r.filename.clone(),
                modified_at: r.modified_at,
                scan_root_id,
                scan_root_path,
                imagetyp: r.imagetyp.clone(),
                date_obs: r.date_obs.clone(),
            });
        }
        group.files = files;
    }

    Ok(())
}

/// Rebuild the duplicate groups cache tables for one key.
///
/// Clears the cached groups of `key`'s `hash_type` and recomputes them; the
/// other key's rows are left alone, so the two caches coexist.
///
/// Both queries below mirror [`find_duplicate_groups`] exactly — same joins,
/// same eligibility, same usability guard, same grouping components — because
/// a cache that disagreed with the live computation would serve groups the
/// recompute never finds.
///
/// One thing the cache does differently: for a key with a third grouping
/// component ([`DuplicateKey::group_extra`]) the stored `duplicate_groups.hash`
/// is composite, `fingerprint || '|' || filename`. `UNIQUE(hash, hash_type,
/// size)` cannot hold two same-(fingerprint, size) name-groups otherwise, and
/// on the owner's catalog four fingerprints already span two sizes each.
pub fn rebuild_duplicate_groups_cache(conn: &Connection, key: DuplicateKey) -> Result<usize> {
    let hash_type = key.hash_type();

    // Start transaction
    let sp = SavepointGuard::new(conn, "rebuild_dup_groups_cache")?;

    // Clear existing cache for this hash type
    conn.execute(
        "DELETE FROM duplicate_group_files WHERE group_id IN (SELECT id FROM duplicate_groups WHERE hash_type = ?1)",
        params![hash_type],
    )?;
    conn.execute(
        "DELETE FROM duplicate_groups WHERE hash_type = ?1",
        params![hash_type],
    )?;

    // Scan roots eligible for duplicate detection, fetched once in Rust
    // (shared by both queries below) so path matching becomes byte-range
    // binds per root instead of a per-row SQL-side `LIKE .. || '%'` concat.
    let roots: Vec<String> = {
        let mut stmt = conn.prepare("SELECT path FROM scan_roots WHERE find_duplicates = 1")?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        rows.filter_map(|r| r.ok()).collect()
    };
    let (root_predicate, root_values) = scan_root_prefix_predicate("f.path", &roots);

    // Find duplicate files (groups with count > 1). `COUNT(DISTINCT f.id)`,
    // not `COUNT(*)`: the header key's joins can fan out (neither fits_header
    // nor frames has a `UNIQUE(file_id)`), and a fanned-out row would make a
    // single file look like a group of two.
    // Column 3 is the key's third grouping component (`files.filename` for the
    // header key), selected as a literal NULL for the keys that have none so
    // the row shape stays the same for every key.
    let group_extra_col = key.group_extra("f");
    let query = format!(
        "SELECT {hash}, f.size, COUNT(DISTINCT f.id) as count, {extra_select}
         FROM files f
         {joins}
         WHERE {usable}
         AND {not_black_holed}
         {eligibility}
         AND ({roots})
         GROUP BY {hash}, f.size{group_extra}
         HAVING count > 1",
        hash = key.hash_expr("f"),
        joins = key.joins("f"),
        usable = key.hash_is_usable("f"),
        not_black_holed = super::file_not_in_black_hole_sql("f.id"),
        eligibility = key.eligibility(),
        roots = root_predicate,
        extra_select = group_extra_col.clone().unwrap_or_else(|| "NULL".to_string()),
        group_extra = group_extra_col
            .as_ref()
            .map(|col| format!(", {col}"))
            .unwrap_or_default(),
    );

    let mut stmt = conn.prepare(&query)?;
    let rows: Vec<(String, i64, i64, Option<String>)> = stmt
        .query_map(rusqlite::params_from_iter(root_values.iter()), |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .filter_map(|r| r.ok())
        .collect();

    let now = chrono::Utc::now().to_rfc3339();
    let mut groups_created = 0;

    // Same root list, rebound against `files.path` (the loop body's table
    // alias) — the predicate text and its values are loop-invariant, so
    // build them once and just prepend the per-group hash/size each pass.
    // All-unnumbered placeholders throughout this statement (deliberately —
    // mixing `?1`/`?2` with the predicate's unnumbered `?`s would rely on
    // SQLite's left-to-right auto-numbering continuing past the explicit
    // indices, which is correct but easy to get subtly wrong; one scheme
    // keeps every bind position unambiguous by construction).
    let (files_root_predicate, files_root_values) =
        scan_root_prefix_predicate("files.path", &roots);
    // `SELECT DISTINCT` is the fan-out guard: fits_header has no
    // `UNIQUE(file_id)`, and a duplicated row would otherwise yield the same
    // file id twice and trip `duplicate_group_files`' `UNIQUE(group_id,
    // file_id)` — turning a benign schema quirk into a failed scan.
    //
    // The `{extra_predicate}` binds the key's third grouping component, so the
    // member query selects exactly the group the aggregate above counted. Miss
    // it and a header group would collect every file sharing the fingerprint
    // and the size regardless of name — the very merge `group_extra` exists to
    // prevent, re-introduced through the cache.
    let files_query = format!(
        "SELECT DISTINCT files.id
         FROM files
         {joins}
         WHERE {hash} = ? AND files.size = ?{extra_predicate}
         AND {not_black_holed}
         {eligibility}
         AND ({roots})",
        hash = key.hash_expr("files"),
        joins = key.joins("files"),
        not_black_holed = super::file_not_in_black_hole_sql("files.id"),
        eligibility = key.eligibility(),
        roots = files_root_predicate,
        extra_predicate = key
            .group_extra("files")
            .map(|col| format!(" AND {col} = ?"))
            .unwrap_or_default(),
    );

    for (hash, size, file_count, group_extra) in rows {
        // What goes into `duplicate_groups.hash`. For a key with a third
        // grouping component the stored value is composite — `fingerprint |
        // filename` — because two name-groups can share a (fingerprint, size)
        // and `UNIQUE(hash, hash_type, size)` would reject the second one.
        // The column is opaque: nothing reads it back as a hash, and
        // `get_cached_duplicates` only hands it to the frontend, which does
        // not use it. The raw `hash` below still drives the member query.
        let stored_hash = match group_extra.as_deref() {
            Some(extra) => format!("{hash}|{extra}"),
            None => hash.clone(),
        };

        // Insert the group
        conn.execute(
            "INSERT INTO duplicate_groups (hash, hash_type, size, file_count, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            params![stored_hash, hash_type, size, file_count, now],
        )?;
        let group_id = conn.last_insert_rowid();

        // Find and insert all files in this group
        let mut files_stmt = conn.prepare(&files_query)?;
        let mut bind_values: Vec<rusqlite::types::Value> = vec![
            rusqlite::types::Value::Text(hash.clone()),
            rusqlite::types::Value::Integer(size),
        ];
        if let Some(extra) = group_extra {
            bind_values.push(rusqlite::types::Value::Text(extra));
        }
        bind_values.extend(files_root_values.iter().cloned());
        let file_ids: Vec<i64> = files_stmt
            .query_map(rusqlite::params_from_iter(bind_values.iter()), |row| {
                row.get(0)
            })?
            .filter_map(|r| r.ok())
            .collect();

        for file_id in file_ids {
            conn.execute(
                "INSERT OR IGNORE INTO duplicate_group_files (group_id, file_id) VALUES (?1, ?2)",
                params![group_id, file_id],
            )?;
        }

        groups_created += 1;
    }

    sp.commit()?;
    Ok(groups_created)
}

/// Get duplicate groups from cache
/// Returns cached duplicate groups with file paths and IDs
pub fn get_cached_duplicates(conn: &Connection, key: DuplicateKey) -> Result<Vec<DuplicateGroup>> {
    let hash_type = key.hash_type();

    let mut stmt = conn.prepare(
        "SELECT dg.id, dg.hash, dg.size, dg.file_count
         FROM duplicate_groups dg
         WHERE dg.hash_type = ?1
         ORDER BY dg.file_count DESC, dg.size DESC",
    )?;

    let groups: Vec<(i64, String, i64, i64)> = stmt
        .query_map(params![hash_type], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .filter_map(|r| r.ok())
        .collect();

    let mut result = Vec::with_capacity(groups.len());

    for (group_id, hash, size, _file_count) in groups {
        // Get files for this group, excluding files in black_hole
        let mut files_stmt = conn.prepare(&format!(
            "SELECT f.id, f.path
             FROM duplicate_group_files dgf
             JOIN files f ON f.id = dgf.file_id
             WHERE dgf.group_id = ?1
             AND {not_black_holed}
             ORDER BY f.path",
            not_black_holed = super::file_not_in_black_hole_sql("f.id"),
        ))?;

        let files: Vec<(i64, String)> = files_stmt
            .query_map(params![group_id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .filter_map(|r| r.ok())
            .collect();

        // Skip if fewer than 2 files (no longer duplicates after black_hole filtering)
        if files.len() < 2 {
            continue;
        }

        let file_ids: Vec<i64> = files.iter().map(|(id, _)| *id).collect();
        let file_paths: Vec<String> = files.iter().map(|(_, path)| path.clone()).collect();

        result.push(DuplicateGroup {
            id: Some(group_id),
            size,
            content_hash: hash,
            file_count: files.len() as i32, // Use actual count after filtering
            file_paths,
            file_ids,
            files: Vec::new(),
            key: None,
        });
    }

    enrich_duplicate_groups(conn, &mut result)?;
    Ok(result)
}

/// Check if duplicate cache exists and has data
pub fn has_duplicate_cache(conn: &Connection, key: DuplicateKey) -> Result<bool> {
    let hash_type = key.hash_type();
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM duplicate_groups WHERE hash_type = ?1",
        params![hash_type],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Check if file already exists in database
pub fn file_exists(conn: &Connection, path: &str) -> Result<bool> {
    let count: i32 = conn.query_row(
        "SELECT COUNT(*) FROM files WHERE path = ?1",
        params![path],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

// ============================================================================
// Settings Operations
// ============================================================================

/// Get a setting value by key
pub fn get_setting(conn: &Connection, key: &str) -> Result<Option<String>> {
    let result: Result<String> = conn.query_row(
        "SELECT value FROM settings WHERE key = ?1",
        params![key],
        |row| row.get(0),
    );

    match result {
        Ok(value) => Ok(Some(value)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(e),
    }
}

/// Set a setting value (insert or update)
pub fn set_setting(conn: &Connection, key: &str, value: &str) -> Result<()> {
    let now = Utc::now().to_rfc3339();
    conn.execute(
        "INSERT INTO settings (key, value, updated_at) VALUES (?1, ?2, ?3)
         ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
        params![key, value, now],
    )?;
    Ok(())
}

/// Delete a setting by key
pub fn delete_setting(conn: &Connection, key: &str) -> Result<()> {
    conn.execute("DELETE FROM settings WHERE key = ?1", params![key])?;
    Ok(())
}

// ============================================================================
// Frames Set Operations
// ============================================================================

/// Create a new frames_set and return its ID
pub fn create_frames_set(
    conn: &Connection,
    name: Option<&str>,
    is_custom: bool,
    date_obs_start: Option<&str>,
    date_obs_end: Option<&str>,
    objctra: Option<&str>,
    objctdec: Option<&str>,
    total_exp_time: Option<f64>,
    avg_rotation: Option<f64>,
    min_rotation: Option<f64>,
    max_rotation: Option<f64>,
) -> Result<i64> {
    let is_custom_int = if is_custom { 1 } else { 0 };
    conn.execute(
        "INSERT INTO frames_set (name, is_custom, date_obs_start, date_obs_end, objctra, objctdec, total_exp_time, avg_rotation, min_rotation, max_rotation)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![name, is_custom_int, date_obs_start, date_obs_end, objctra, objctdec, total_exp_time, avg_rotation, min_rotation, max_rotation],
    )?;
    Ok(conn.last_insert_rowid())
}

/// A frame set's total exposure (seconds), summed over its member frames at
/// read time — for a query that aliases `frames_set` as `fs`. NULL for a set
/// with no members, like `frames_set_metadata` stores it.
///
/// The stored `frames_set.total_exp_time` is written by the merge / re-derive
/// paths only, so a set that loses members any other way (its frames were
/// re-ingested under new ids after a scan root was removed and re-added)
/// kept its old hours: the Objects page showed "LDN 621" and "Unlocated
/// Frames M4" with 0 frames and 1.7 h / 2.5 h (2026-10-25). Reading the sum
/// from the same membership the frame count reads means the two can never
/// disagree.
///
/// A light in the Black Hole is a rejected light: it is neither counted nor
/// summed here ([`super::FRAME_NOT_IN_BLACK_HOLE_SQL`]), so the hours agree
/// with what stacking and export use. Restoring the file brings it back. A
/// second copy of a frame the set already holds is summed once
/// ([`frame_is_used_copy_sql`]).
pub(crate) fn frame_set_member_exposure_sql() -> String {
    format!(
        "(SELECT SUM(f.exptime) FROM frames f
          WHERE f.id IN (SELECT msm.frame_id FROM session_members msm
                         JOIN sessions ms ON ms.id = msm.session_id
                         JOIN imaging_nights mn ON mn.id = ms.imaging_night_id
                         WHERE mn.frames_set_id = fs.id)
            AND {not_blackholed}
            AND {used_copy})",
        not_blackholed = super::FRAME_NOT_IN_BLACK_HOLE_SQL,
        used_copy = frame_is_used_copy_sql("fs.id"),
    )
}

/// Get all frames sets with member counts. The count and `total_exp_time`
/// cover the members outside the Black Hole only — the lights stacking and
/// export use ([`super::FRAME_NOT_IN_BLACK_HOLE_SQL`]) — and count a frame
/// held twice once ([`frame_is_used_copy_sql`]); the exposure is the
/// members' live sum ([`frame_set_member_exposure_sql`]), not the stored
/// aggregate.
pub fn get_frames_sets_by_project(
    conn: &Connection,
    _project_id: i64, // Kept for backwards compatibility, but ignored
) -> Result<Vec<(crate::models::FramesSet, usize)>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT fs.id, fs.name, fs.is_custom, fs.date_obs_start, fs.date_obs_end, fs.objctra, fs.objctdec, {exposure}, fs.flat_pattern,
                COUNT(DISTINCT f.id) as member_count, fs.avg_rotation, fs.min_rotation, fs.max_rotation, fs.is_archived,
                fs.archived_at, fs.archive_operation_id, fs.uuid, fs.updated_at, fs.calibrated_externally, fs.attested_at
         FROM frames_set fs
         LEFT JOIN imaging_nights in_tbl ON fs.id = in_tbl.frames_set_id
         LEFT JOIN sessions s ON in_tbl.id = s.imaging_night_id
         LEFT JOIN session_members sm ON s.id = sm.session_id
         LEFT JOIN frames f ON f.id = sm.frame_id AND {not_blackholed} AND {used_copy}
         GROUP BY fs.id
         ORDER BY fs.date_obs_start DESC, fs.name ASC",
        exposure = frame_set_member_exposure_sql(),
        not_blackholed = super::FRAME_NOT_IN_BLACK_HOLE_SQL,
        used_copy = frame_is_used_copy_sql("fs.id"),
    ))?;

    let sets = stmt.query_map(params![], |row| {
        let set = crate::models::FramesSet {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            is_custom: row.get::<_, i32>(2)? == 1,
            date_obs_start: row.get(3)?,
            date_obs_end: row.get(4)?,
            objctra: row.get(5)?,
            objctdec: row.get(6)?,
            total_exp_time: row.get(7)?,
            flat_pattern: row.get(8)?,
            avg_rotation: row.get(10)?,
            min_rotation: row.get(11)?,
            max_rotation: row.get(12)?,
            is_archived: row.get::<_, i32>(13).unwrap_or(0) == 1,
            archived_at: row.get(14)?,
            archive_operation_id: row.get(15)?,
            uuid: row.get(16)?,
            updated_at: row.get(17)?,
            calibrated_externally: row.get::<_, i64>(18)? != 0,
            attested_at: row.get(19)?,
        };
        let member_count: i32 = row.get(9)?;
        Ok((set, member_count as usize))
    })?;

    sets.collect()
}

/// Per frames set: how many of the members counted by [`get_frames_sets_by_project`] live inside a zip
/// (`files.archive_zip_path` set, ours or foreign). Sets with none are absent from the map.
pub fn get_frames_set_zip_member_counts(conn: &Connection) -> Result<std::collections::HashMap<i64, usize>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT in_tbl.frames_set_id, COUNT(DISTINCT f.id)
         FROM imaging_nights in_tbl
         JOIN sessions s ON in_tbl.id = s.imaging_night_id
         JOIN session_members sm ON s.id = sm.session_id
         JOIN frames f ON f.id = sm.frame_id AND {not_blackholed} AND {used_copy}
         JOIN files zf ON zf.id = f.file_id AND zf.archive_zip_path IS NOT NULL
         GROUP BY in_tbl.frames_set_id",
        not_blackholed = super::FRAME_NOT_IN_BLACK_HOLE_SQL,
        used_copy = frame_is_used_copy_sql("in_tbl.frames_set_id"),
    ))?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)? as usize)))?;
    rows.collect()
}

/// Per frames set: how many members outside the Black Hole are a second copy of a frame the set already
/// holds — the copies [`frame_is_used_copy_sql`] leaves out of every count and every use. Sets with none
/// are absent from the map.
pub fn get_frames_set_duplicate_counts(conn: &Connection) -> Result<std::collections::HashMap<i64, usize>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT in_tbl.frames_set_id, COUNT(DISTINCT f.id)
         FROM imaging_nights in_tbl
         JOIN sessions s ON in_tbl.id = s.imaging_night_id
         JOIN session_members sm ON s.id = sm.session_id
         JOIN frames f ON f.id = sm.frame_id AND {not_blackholed} AND NOT ({used_copy})
         GROUP BY in_tbl.frames_set_id",
        not_blackholed = super::FRAME_NOT_IN_BLACK_HOLE_SQL,
        used_copy = frame_is_used_copy_sql("in_tbl.frames_set_id"),
    ))?;
    let rows = stmt.query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)? as usize)))?;
    rows.collect()
}

/// Get all frame IDs that are already members of any frames_set
pub fn get_all_frames_set_member_ids(conn: &Connection) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT sm.frame_id
         FROM session_members sm
         JOIN sessions s ON sm.session_id = s.id
         JOIN imaging_nights in_tbl ON s.imaging_night_id = in_tbl.id
         ORDER BY sm.frame_id",
    )?;

    let frame_ids = stmt.query_map(params![], |row| row.get(0))?;

    frame_ids.collect()
}

/// Delete a frames_set (cascade will delete members)
pub fn delete_frames_set(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM frames_set WHERE id = ?1", params![id])?;
    Ok(())
}

/// Delete all auto-generated frames_sets (where is_custom = 0)
pub fn delete_auto_generated_frame_sets(conn: &Connection) -> Result<usize> {
    let count = conn.execute("DELETE FROM frames_set WHERE is_custom = 0", params![])?;
    Ok(count)
}

/// Update frames_set name
pub fn update_frames_set_name(conn: &Connection, id: i64, name: &str) -> Result<()> {
    conn.execute(
        "UPDATE frames_set SET name = ?1 WHERE id = ?2",
        params![name, id],
    )?;
    Ok(())
}

/// Update frames_set metadata
pub fn update_frames_set_metadata(
    conn: &Connection,
    id: i64,
    date_obs_start: Option<&str>,
    date_obs_end: Option<&str>,
    objctra: Option<&str>,
    objctdec: Option<&str>,
    total_exp_time: Option<f64>,
    is_custom: bool,
    avg_rotation: Option<f64>,
    min_rotation: Option<f64>,
    max_rotation: Option<f64>,
) -> Result<()> {
    let is_custom_int = if is_custom { 1 } else { 0 };
    conn.execute(
        "UPDATE frames_set
         SET date_obs_start = ?1, date_obs_end = ?2, objctra = ?3, objctdec = ?4,
             total_exp_time = ?5, is_custom = ?6, avg_rotation = ?7, min_rotation = ?8, max_rotation = ?9
         WHERE id = ?10",
        params![date_obs_start, date_obs_end, objctra, objctdec, total_exp_time, is_custom_int, avg_rotation, min_rotation, max_rotation, id],
    )?;
    Ok(())
}

/// Write only a frame set's center and rotation (the "refresh coordinates"
/// action); dates, hours and the custom flag stay as they are. Returns the
/// rows updated (0 for an unknown set).
pub fn update_frames_set_pointing(
    conn: &Connection,
    id: i64,
    objctra: Option<&str>,
    objctdec: Option<&str>,
    avg_rotation: Option<f64>,
    min_rotation: Option<f64>,
    max_rotation: Option<f64>,
) -> Result<usize> {
    conn.execute(
        "UPDATE frames_set
         SET objctra = ?1, objctdec = ?2, avg_rotation = ?3, min_rotation = ?4, max_rotation = ?5
         WHERE id = ?6",
        params![objctra, objctdec, avg_rotation, min_rotation, max_rotation, id],
    )
}

/// Set the archived status of a frames_set
pub fn set_frame_set_archived(conn: &Connection, id: i64, archived: bool) -> Result<()> {
    let archived_int = if archived { 1 } else { 0 };
    conn.execute(
        "UPDATE frames_set SET is_archived = ?1 WHERE id = ?2",
        params![archived_int, id],
    )?;
    Ok(())
}

/// Get all LIGHT frames for a project (for clustering)
pub fn get_light_frames_for_project(
    conn: &Connection,
    _project_id: i64,
) -> Result<Vec<(i64, crate::models::Frame)>> {
    // For now, we'll get all LIGHT frames regardless of project
    // In the future, we can add project filtering at the frame level
    let query = format!(
        "SELECT {select}
         FROM files f
         INNER JOIN frames fr ON f.id = fr.file_id
         WHERE fr.imagetyp = 'Light' OR fr.imagetyp IS NULL
         ORDER BY f.id",
        select = FILE_FRAME_SELECT,
    );
    let mut stmt = conn.prepare(&query)?;
    let results = stmt.query_map([], |row| {
        let file_id: i64 = row.get(0)?;
        let (_file, frame) = map_file_frame_row(row)?;
        Ok((file_id, require_joined_frame(frame)?))
    })?;
    results.collect()
}

// ============================================================================
// Imaging Nights and Sessions Operations
// ============================================================================

/// Create a new imaging night
pub fn create_imaging_night(
    conn: &Connection,
    frames_set_id: i64,
    start_time: &str,
    end_time: &str,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
         VALUES (?1, ?2, ?3)",
        params![frames_set_id, start_time, end_time],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Create a new session within an imaging night
pub fn create_session(
    conn: &Connection,
    imaging_night_id: i64,
    instrume: &str,
    frame_count: i32,
    total_exp_time: Option<f64>,
) -> Result<i64> {
    conn.execute(
        "INSERT INTO sessions (imaging_night_id, instrume, frame_count, total_exp_time)
         VALUES (?1, ?2, ?3, ?4)",
        params![imaging_night_id, instrume, frame_count, total_exp_time],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Insert session members (bulk insert).
///
/// Tolerates being called either standalone (caller passes a fresh `&conn`)
/// or from inside an outer transaction (caller passes `&tx`, which derefs to
/// `&Connection`). Standalone callers get a local batch transaction for
/// fsync amortization; in-transaction callers join the existing tx so we
/// don't trigger SQLite's "cannot start a transaction within a transaction".
pub fn insert_session_members(conn: &Connection, session_id: i64, frame_ids: &[i64]) -> Result<()> {
    if conn.is_autocommit() {
        let tx = conn.unchecked_transaction()?;
        for frame_id in frame_ids {
            tx.execute(
                "INSERT OR IGNORE INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
                params![session_id, frame_id],
            )?;
        }
        tx.commit()?;
    } else {
        for frame_id in frame_ids {
            conn.execute(
                "INSERT OR IGNORE INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
                params![session_id, frame_id],
            )?;
        }
    }
    Ok(())
}

/// Check if sessions exist for a frame set
pub fn sessions_exist_for_frame_set(conn: &Connection, frames_set_id: i64) -> Result<bool> {
    let count: i64 = conn.query_row(
        "SELECT COUNT(*) FROM imaging_nights WHERE frames_set_id = ?1",
        params![frames_set_id],
        |row| row.get(0),
    )?;
    Ok(count > 0)
}

/// Reassign an imaging night to a different frame set
/// Every frame that is a member of any session of any night of this frame
/// set — the set's membership, distinct.
pub fn get_frame_ids_for_frame_set(conn: &Connection, frames_set_id: i64) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare(
        "SELECT DISTINCT sm.frame_id
         FROM session_members sm
         JOIN sessions s ON s.id = sm.session_id
         JOIN imaging_nights n ON n.id = s.imaging_night_id
         WHERE n.frames_set_id = ?1
         ORDER BY sm.frame_id",
    )?;
    let ids = stmt
        .query_map(params![frames_set_id], |row| row.get(0))?
        .collect::<std::result::Result<Vec<i64>, _>>()?;
    Ok(ids)
}

/// Delete every night of this frame set; sessions and their members cascade
/// (`PRAGMA foreign_keys = ON` on every app connection).
pub fn delete_imaging_nights_for_frame_set(conn: &Connection, frames_set_id: i64) -> Result<usize> {
    let n = conn.execute(
        "DELETE FROM imaging_nights WHERE frames_set_id = ?1",
        params![frames_set_id],
    )?;
    Ok(n)
}

pub fn reassign_imaging_night_to_frame_set(
    conn: &Connection,
    night_id: i64,
    new_frames_set_id: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE imaging_nights SET frames_set_id = ?1 WHERE id = ?2",
        params![new_frames_set_id, night_id],
    )?;
    Ok(())
}

/// Move sessions from one night to another.
///
/// Tolerates outer-transaction callers (see `insert_session_members` above
/// for the same pattern and rationale).
pub fn move_sessions_to_night(
    conn: &Connection,
    session_ids: &[i64],
    target_night_id: i64,
) -> Result<()> {
    if conn.is_autocommit() {
        let tx = conn.unchecked_transaction()?;
        for session_id in session_ids {
            tx.execute(
                "UPDATE sessions SET imaging_night_id = ?1 WHERE id = ?2",
                params![target_night_id, session_id],
            )?;
        }
        tx.commit()?;
    } else {
        for session_id in session_ids {
            conn.execute(
                "UPDATE sessions SET imaging_night_id = ?1 WHERE id = ?2",
                params![target_night_id, session_id],
            )?;
        }
    }
    Ok(())
}

/// Update imaging night time range
pub fn update_imaging_night_time_range(
    conn: &Connection,
    night_id: i64,
    start_time: &str,
    end_time: &str,
) -> Result<()> {
    conn.execute(
        "UPDATE imaging_nights SET start_time = ?1, end_time = ?2 WHERE id = ?3",
        params![start_time, end_time, night_id],
    )?;
    Ok(())
}

/// Deduplicate session members within a frame set
/// Three phases:
/// 1. Per-session: remove identical frame_id duplicates within a single session
/// 2. Cross-session: remove different frame_ids that reference the same physical file (same files.path)
/// 3. Session consolidation: merge sessions with the same instrume within the same imaging night
pub fn deduplicate_session_members_in_set(conn: &Connection, frames_set_id: i64) -> Result<usize> {
    let mut total_removed = 0;

    // All three phases plus the trailing count refresh are one unit: Phase 1
    // deletes-then-reinserts session_members rows, so a failure part-way
    // through used to leave members dropped and counts stale (audit M1).
    // A savepoint nests, so an outer-transaction caller keeps working.
    let sp = SavepointGuard::new(conn, "dedup_session_members")?;

    // --- Phase 1: Per-session frame_id dedup (original logic) ---
    let session_ids: Vec<i64> = conn
        .prepare(
            "SELECT s.id
             FROM sessions s
             JOIN imaging_nights in_tbl ON s.imaging_night_id = in_tbl.id
             WHERE in_tbl.frames_set_id = ?1",
        )?
        .query_map(params![frames_set_id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    for session_id in &session_ids {
        let duplicates: Vec<(i64, i32)> = conn
            .prepare(
                "SELECT frame_id, COUNT(*) as count
                 FROM session_members
                 WHERE session_id = ?1
                 GROUP BY frame_id
                 HAVING count > 1",
            )?
            .query_map(params![session_id], |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;

        for (frame_id, count) in duplicates {
            conn.execute(
                "DELETE FROM session_members WHERE session_id = ?1 AND frame_id = ?2",
                params![session_id, frame_id],
            )?;
            conn.execute(
                "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
                params![session_id, frame_id],
            )?;
            total_removed += (count - 1) as usize;
        }
    }

    // --- Phase 2: Cross-session dedup by file path ---
    // Different frame_ids can reference the same physical file (same files.path)
    // after a scan root is removed and re-added. Keep the lowest frame_id, remove others.
    let path_members: Vec<(i64, i64, String)> = conn
        .prepare(
            "SELECT sm.frame_id, sm.session_id, f.path
             FROM session_members sm
             JOIN sessions s ON sm.session_id = s.id
             JOIN imaging_nights n ON s.imaging_night_id = n.id
             JOIN frames fr ON sm.frame_id = fr.id
             JOIN files f ON fr.file_id = f.id
             WHERE n.frames_set_id = ?1
             ORDER BY f.path, sm.frame_id",
        )?
        .query_map(params![frames_set_id], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?
        .collect::<Result<Vec<_>, _>>()?;

    let mut seen_paths: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
    for (frame_id, session_id, path) in &path_members {
        if let Some(&kept_id) = seen_paths.get(path) {
            if *frame_id != kept_id {
                conn.execute(
                    "DELETE FROM session_members WHERE session_id = ?1 AND frame_id = ?2",
                    params![session_id, frame_id],
                )?;
                total_removed += 1;
            }
        } else {
            seen_paths.insert(path.clone(), *frame_id);
        }
    }

    // --- Phase 3: Session consolidation ---
    // Merge sessions with the same instrume within the same imaging night.
    let night_ids: Vec<i64> = conn
        .prepare("SELECT id FROM imaging_nights WHERE frames_set_id = ?1")?
        .query_map(params![frames_set_id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    for night_id in &night_ids {
        // Get sessions ordered by instrume then by member count descending (keep largest)
        let sessions: Vec<(i64, String, i64)> = conn
            .prepare(
                "SELECT s.id, COALESCE(s.instrume, ''), COUNT(sm.frame_id) as cnt
                 FROM sessions s
                 LEFT JOIN session_members sm ON s.id = sm.session_id
                 WHERE s.imaging_night_id = ?1
                 GROUP BY s.id, s.instrume
                 ORDER BY COALESCE(s.instrume, ''), cnt DESC",
            )?
            .query_map(params![night_id], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })?
            .collect::<Result<Vec<_>, _>>()?;

        let mut instrume_primary: std::collections::HashMap<String, i64> =
            std::collections::HashMap::new();
        for (session_id, instrume, _count) in &sessions {
            if let Some(&primary_id) = instrume_primary.get(instrume) {
                // Move members from duplicate session to primary (ignore conflicts from PK)
                conn.execute(
                    "UPDATE OR IGNORE session_members SET session_id = ?1 WHERE session_id = ?2",
                    params![primary_id, session_id],
                )?;
                // Delete any that couldn't be moved (already exist in primary)
                conn.execute(
                    "DELETE FROM session_members WHERE session_id = ?1",
                    params![session_id],
                )?;
                // Delete the now-empty session
                conn.execute("DELETE FROM sessions WHERE id = ?1", params![session_id])?;
            } else {
                instrume_primary.insert(instrume.clone(), *session_id);
            }
        }
    }

    // --- Update frame_count and total_exp_time on surviving sessions ---
    let surviving_sessions: Vec<i64> = conn
        .prepare(
            "SELECT s.id
             FROM sessions s
             JOIN imaging_nights n ON s.imaging_night_id = n.id
             WHERE n.frames_set_id = ?1",
        )?
        .query_map(params![frames_set_id], |row| row.get(0))?
        .collect::<Result<Vec<_>, _>>()?;

    for session_id in &surviving_sessions {
        conn.execute(
            "UPDATE sessions SET
                frame_count = (SELECT COUNT(*) FROM session_members WHERE session_id = ?1),
                total_exp_time = COALESCE(
                    (SELECT SUM(fr.exptime) FROM session_members sm
                     JOIN frames fr ON sm.frame_id = fr.id
                     WHERE sm.session_id = ?1), 0.0)
             WHERE id = ?1",
            params![session_id],
        )?;
    }

    sp.commit()?;
    Ok(total_removed)
}

/// Get all imaging nights for a frame set (simplified, just nights without sessions)
pub fn get_imaging_nights_for_set(
    conn: &Connection,
    frames_set_id: i64,
) -> Result<Vec<crate::models::ImagingNight>> {
    let mut stmt = conn.prepare(
        "SELECT id, frames_set_id, start_time, end_time, created_at
         FROM imaging_nights
         WHERE frames_set_id = ?1
         ORDER BY start_time ASC",
    )?;

    let nights = stmt.query_map(params![frames_set_id], |row| {
        let created_at_str: Option<String> = row.get(4)?;
        let created_at = created_at_str
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc));

        Ok(crate::models::ImagingNight {
            id: Some(row.get(0)?),
            frames_set_id: row.get(1)?,
            start_time: row.get(2)?,
            end_time: row.get(3)?,
            created_at,
        })
    })?;

    nights.collect()
}

/// Get all sessions for an imaging night
pub fn get_sessions_for_night(
    conn: &Connection,
    night_id: i64,
) -> Result<Vec<crate::models::Session>> {
    let mut stmt = conn.prepare(
        "SELECT id, imaging_night_id, instrume, frame_count, total_exp_time, created_at, uuid, updated_at
         FROM sessions
         WHERE imaging_night_id = ?1
         ORDER BY created_at ASC"
    )?;

    let sessions = stmt.query_map(params![night_id], |row| {
        let created_at_str: Option<String> = row.get(5)?;
        let created_at = created_at_str
            .and_then(|s| chrono::DateTime::parse_from_rfc3339(&s).ok())
            .map(|dt| dt.with_timezone(&chrono::Utc));

        Ok(crate::models::Session {
            id: Some(row.get(0)?),
            imaging_night_id: row.get(1)?,
            instrume: row.get(2)?,
            frame_count: row.get(3)?,
            total_exp_time: row.get(4)?,
            created_at,
            uuid: row.get(6)?,
            updated_at: row.get(7)?,
        })
    })?;

    sessions.collect()
}

/// Get frames with their files by frame IDs (for session generation during auto-clustering)
pub fn get_frames_with_files_by_ids(
    conn: &Connection,
    frame_ids: &[i64],
) -> Result<Vec<(i64, crate::models::File, crate::models::Frame)>> {
    if frame_ids.is_empty() {
        return Ok(Vec::new());
    }

    // Chunked under the bound-parameter limit (issue #29). The `ORDER BY` of the
    // one-statement form does not survive chunking, so every row carries its raw
    // `fr.date_obs` text and the merged rows are sorted by the same key (SQLite
    // text order, NULLs first as in `ASC`) with the frame id as the tie-break.
    let mut rows: Vec<(Option<String>, i64, (i64, crate::models::File, crate::models::Frame))> =
        query_in_chunks(
            conn,
            frame_ids,
            &[],
            |placeholders| {
                format!(
                    "SELECT {select}
                     FROM frames fr
                     JOIN files f ON fr.file_id = f.id
                     WHERE fr.id IN ({placeholders})",
                    select = FILE_FRAME_SELECT,
                    placeholders = placeholders,
                )
            },
            |row| {
                let raw_date_obs: Option<String> = row.get(13)?;
                let file_id: i64 = row.get(0)?;
                let (file, frame) = map_file_frame_row(row)?;
                let frame = require_joined_frame(frame)?;
                let frame_id = frame.id.unwrap_or(0);
                Ok((raw_date_obs, frame_id, (file_id, file, frame)))
            },
        )?;
    rows.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    Ok(rows.into_iter().map(|(_, _, row)| row).collect())
}

/// Load a `Frame` and its on-disk path from the DB for a given `frame_id`.
///
/// Shared by registration, and both Tauri/web plate-solve batch loaders
/// (previously three near-identical copies).
///
/// Returns `Ok(None)` when no frame with that id exists — callers map the
/// not-found case to their own shape (skip-and-log, `StatusCode::NOT_FOUND`,
/// etc). A real query/parse failure is `Err` instead.
pub fn load_frame_with_path(
    conn: &Connection,
    frame_id: i64,
) -> anyhow::Result<Option<(Frame, String)>> {
    let mut stmt = conn
        .prepare(
            "SELECT f.*, fl.path
             FROM frames f
             JOIN files fl ON fl.id = f.file_id
             WHERE f.id = ?1",
        )
        .map_err(|e| anyhow::anyhow!("prepare: {e}"))?;

    let result = stmt.query_row([frame_id], |row| {
        let frame = Frame {
            id: row.get("id")?,
            file_id: row.get("file_id")?,
            object: row.get("object")?,
            date_obs: row
                .get::<_, Option<String>>("date_obs")
                .ok()
                .flatten()
                .and_then(|s| {
                    chrono::DateTime::parse_from_rfc3339(&s)
                        .ok()
                        .or_else(|| {
                            chrono::NaiveDateTime::parse_from_str(&s, "%Y-%m-%d %H:%M:%S")
                                .ok()
                                .map(|ndt| ndt.and_utc().fixed_offset())
                        })
                        .map(|dt| dt.with_timezone(&chrono::Utc))
                }),
            telescop: row.get("telescop")?,
            instrume: row.get("instrume")?,
            exptime: row.get("exptime")?,
            filter: row.get("filter")?,
            // Not in this loader's projection — plate-solve/registration never
            // read it. Extend the SELECT before consuming `imagetyp` here.
            imagetyp: None,
            is_master: row.get::<_, i32>("is_master").unwrap_or(0) != 0,
            gain: row.get("gain")?,
            offset: row.get("offset")?,
            binning: row.get("binning")?,
            xbinning: row.get("xbinning")?,
            ybinning: row.get("ybinning")?,
            ccd_temp: row.get("ccd_temp")?,
            set_temp: row.get("set_temp")?,
            focallen: row.get("focallen")?,
            xpixsz: row.get("xpixsz")?,
            ypixsz: row.get("ypixsz")?,
            naxis1: row.get("naxis1")?,
            naxis2: row.get("naxis2")?,
            ra: row.get("ra")?,
            dec: row.get("dec")?,
            sitelat: row.get("sitelat")?,
            lat_obs: row.get("lat_obs")?,
            sitelong: row.get("sitelong")?,
            long_obs: row.get("long_obs")?,
            objctra: row.get("objctra")?,
            objctdec: row.get("objctdec")?,
            override_: row.get::<_, i32>("override").unwrap_or(0) != 0,
            swcreate: row.get("swcreate")?,
            bayerpat: row.get("bayerpat")?,
            xbayroff: row.get("xbayroff")?,
            ybayroff: row.get("ybayroff")?,
            roworder: row.get("roworder")?,
            rotation: row.get("rotation")?,
            uuid: row.get("uuid")?,
            updated_at: row.get("updated_at")?,
        };
        let path: String = row.get("path")?;
        Ok((frame, path))
    });

    match result {
        Ok(pair) => Ok(Some(pair)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(anyhow::anyhow!("failed to load frame {frame_id}: {e}")),
    }
}

/// Get imaging nights with sessions for a frame set
pub fn get_imaging_nights_with_sessions(
    conn: &Connection,
    frames_set_id: i64,
) -> Result<Vec<crate::models::ImagingNightWithSessions>> {
    // Get all imaging nights for this frame set
    let mut nights_stmt = conn.prepare(
        "SELECT id, frames_set_id, start_time, end_time, created_at
         FROM imaging_nights
         WHERE frames_set_id = ?1
         ORDER BY start_time ASC",
    )?;

    let nights = nights_stmt.query_map(params![frames_set_id], |row| {
        Ok(crate::models::ImagingNight {
            id: row.get(0)?,
            frames_set_id: row.get(1)?,
            start_time: row.get(2)?,
            end_time: row.get(3)?,
            created_at: row.get::<_, Option<String>>(4)?.and_then(|s| {
                DateTime::parse_from_rfc3339(&s)
                    .ok()
                    .map(|dt| dt.with_timezone(&Utc))
            }),
        })
    })?;

    let mut result = Vec::new();

    for night in nights {
        let night = night?;
        let night_id = night.id.unwrap();

        // Get sessions for this night
        let mut sessions_stmt = conn.prepare(
            "SELECT id, imaging_night_id, instrume, frame_count, total_exp_time, created_at, uuid, updated_at
             FROM sessions
             WHERE imaging_night_id = ?1
             ORDER BY instrume ASC",
        )?;

        let sessions = sessions_stmt.query_map(params![night_id], |row| {
            Ok(crate::models::Session {
                id: row.get(0)?,
                imaging_night_id: row.get(1)?,
                instrume: row.get(2)?,
                frame_count: row.get(3)?,
                total_exp_time: row.get(4)?,
                created_at: row.get::<_, Option<String>>(5)?.and_then(|s| {
                    DateTime::parse_from_rfc3339(&s)
                        .ok()
                        .map(|dt| dt.with_timezone(&Utc))
                }),
                uuid: row.get(6)?,
                updated_at: row.get(7)?,
            })
        })?;

        let mut sessions_with_frames = Vec::new();

        for session in sessions {
            let session = session?;
            let session_id = session.id.unwrap();

            // Get frames for this session
            let frames_query = format!(
                "SELECT {select}
                 FROM session_members sm
                 JOIN frames fr ON sm.frame_id = fr.id
                 JOIN files f ON fr.file_id = f.id
                 WHERE sm.session_id = ?1
                 ORDER BY fr.date_obs ASC",
                select = FILE_FRAME_SELECT,
            );
            let mut frames_stmt = conn.prepare(&frames_query)?;

            let frames = frames_stmt.query_map(params![session_id], |row| {
                let (file, frame) = map_file_frame_row(row)?;
                let frame = require_joined_frame(frame)?;
                Ok(crate::models::SessionFrameRow {
                    file,
                    frame: Some(frame),
                    transparency: crate::models::Transparency::unmeasured(),
                })
            })?;

            let frames_vec: Result<Vec<_>> = frames.collect();
            sessions_with_frames.push(crate::models::SessionWithFrames {
                session,
                frames: frames_vec?,
            });
        }

        result.push(crate::models::ImagingNightWithSessions {
            imaging_night: night,
            sessions: sessions_with_frames,
        });
    }

    Ok(result)
}

#[cfg(test)]
mod cfa_projection_tests {
    use rusqlite::Connection;

    /// One OSC light wired into a frames_set/night/session so every family
    /// projection sees it. CFA + provenance columns all populated — the four
    /// mappers used to erase exactly these six fields (the `420bde27` family).
    fn osc_fixture() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format)
             VALUES (1, '/data/M31/L_001.fits', 'L_001.fits', 7, '2026-01-01T00:00:00+00:00', 'FITS')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames (id, file_id, object, date_obs, instrume, imagetyp, is_master,
                                 swcreate, bayerpat, xbayroff, ybayroff, roworder, rotation, uuid)
             VALUES (1, 1, 'M31', '2026-01-01T00:00:00+00:00', 'ASI2600MC', 'Light', 0,
                     'CaptureApp', 'RGGB', 1, 0, 'BOTTOM-UP', 12.5, 'frame-uuid-1')",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO frames_set (id, name) VALUES (1, 'M31')", [])
            .unwrap();
        conn.execute(
            "INSERT INTO imaging_nights (id, frames_set_id, start_time, end_time)
             VALUES (10, 1, '2026-01-01', '2026-01-02')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO sessions (id, imaging_night_id, instrume) VALUES (100, 10, 'ASI2600MC')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (100, 1)",
            [],
        )
        .unwrap();
        conn
    }

    fn assert_cfa_complete(frame: &crate::models::Frame, ctx: &str) {
        assert_eq!(frame.bayerpat.as_deref(), Some("RGGB"), "{ctx}: bayerpat");
        assert_eq!(frame.xbayroff, Some(1), "{ctx}: xbayroff");
        assert_eq!(frame.ybayroff, Some(0), "{ctx}: ybayroff");
        assert_eq!(
            frame.roworder.as_deref(),
            Some("BOTTOM-UP"),
            "{ctx}: roworder"
        );
        assert_eq!(
            frame.swcreate.as_deref(),
            Some("CaptureApp"),
            "{ctx}: swcreate"
        );
        assert_eq!(frame.rotation, Some(12.5), "{ctx}: rotation");
    }

    #[test]
    fn light_frames_for_project_carries_cfa_columns() {
        let conn = osc_fixture();
        let rows = super::get_light_frames_for_project(&conn, 0).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].0, 1);
        assert_cfa_complete(&rows[0].1, "get_light_frames_for_project");
    }

    #[test]
    fn frames_with_files_by_ids_carries_cfa_columns() {
        let conn = osc_fixture();
        let rows = super::get_frames_with_files_by_ids(&conn, &[1]).unwrap();
        assert_eq!(rows.len(), 1);
        let (file_id, file, frame) = &rows[0];
        assert_eq!(*file_id, 1);
        assert_eq!(file.id, Some(1));
        assert_cfa_complete(frame, "get_frames_with_files_by_ids");
    }

    #[test]
    fn imaging_nights_with_sessions_carries_cfa_columns() {
        let conn = osc_fixture();
        let nights = super::get_imaging_nights_with_sessions(&conn, 1).unwrap();
        assert_eq!(nights.len(), 1);
        let frames = &nights[0].sessions[0].frames;
        assert_eq!(frames.len(), 1);
        let frame = frames[0].frame.as_ref().expect("joined frame");
        assert_cfa_complete(frame, "get_imaging_nights_with_sessions");
    }
}

// ============================================================================
// Custom Frames Set Operations
// ============================================================================

/// Get frame IDs for a given session
pub fn get_frame_ids_for_session(conn: &Connection, session_id: i64) -> Result<Vec<i64>> {
    let mut stmt = conn.prepare("SELECT frame_id FROM session_members WHERE session_id = ?1")?;

    let frame_ids = stmt.query_map(params![session_id], |row| row.get(0))?;
    frame_ids.collect()
}

// ============================================================================
// Excluded Frames Operations
// ============================================================================

/// Clear all excluded frames
pub fn clear_excluded_frames(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM excluded_frames", [])?;
    Ok(())
}

/// Insert excluded frames in batch
///
/// Tolerates outer-transaction callers: the local batch transaction is only
/// opened when the connection is in autocommit, same pattern (and reason) as
/// `insert_session_members` above — an unconditional `unchecked_transaction`
/// here would commit the CALLER's transaction early (audit M2).
pub fn insert_excluded_frames(conn: &Connection, entries: &[(i64, String)]) -> Result<()> {
    let tx = if conn.is_autocommit() {
        Some(conn.unchecked_transaction()?)
    } else {
        None
    };
    let mut stmt =
        conn.prepare_cached("INSERT INTO excluded_frames (file_id, reason) VALUES (?1, ?2)")?;
    for (file_id, reason) in entries {
        stmt.execute(params![file_id, reason])?;
    }
    if let Some(tx) = tx {
        tx.commit()?;
    }
    Ok(())
}

/// Get count of excluded frames
pub fn get_excluded_frames_count(conn: &Connection) -> Result<i64> {
    conn.query_row("SELECT COUNT(*) FROM excluded_frames", [], |row| row.get(0))
}

/// Map a set of selected paths (files and/or folders) to the catalog frame
/// ids they cover. For each `path`, a frame qualifies when its file is either
/// an exact `files.path` match (the path names a file) or lives under
/// `"<path>"` + the path's native separator (the path names a folder —
/// matched recursively at any depth).
///
/// Results are DISTINCT and returned in ascending, stable order: a
/// `BTreeSet` dedupes across paths, so an overlapping file + parent-folder
/// selection yields each frame once. Empty input or non-cataloged paths yield
/// an empty vec.
///
/// Path form: matches the STORED `files.path` verbatim — same contract as
/// `get_file_by_path`. No macOS `/Volumes` ↔ `/private/Volumes` normalization
/// is applied here; the dual-pane browser selects the same path form the
/// scanner recorded, so an exact/prefix compare against the stored string is
/// correct. The folder branch uses an exact-case, wildcard-safe byte-range
/// prefix (`path >= "<path>" + native separator AND path < upper`, via
/// `path_prefix_upper`) —
/// the same compare `rename_files_path_prefix` uses. Unlike the
/// ASCII-case-insensitive `LIKE` it replaced, `>=`/`<` on TEXT are
/// case-SENSITIVE (so a `/M31` select never sweeps a `/m31` sibling on a
/// case-sensitive FS — Linux desktop + Docker/web) and treat `_`/`%` in the
/// folder's own name literally (so `/M31_L` never sweeps a `/M31xL` sibling).
/// The trailing `/` still stops a name-prefix sibling like `/M31extra` from
/// matching `/M31`, and this now agrees with the case-sensitive exact-file
/// branch.
pub fn frame_ids_under_paths(conn: &Connection, paths: &[String]) -> Result<Vec<i64>> {
    use std::collections::BTreeSet;

    let mut ids: BTreeSet<i64> = BTreeSet::new();
    let mut stmt = conn.prepare(
        "SELECT DISTINCT fr.id
           FROM files f
           JOIN frames fr ON fr.file_id = f.id
          WHERE f.path = ?1
             OR (f.path >= ?2 AND (?3 IS NULL OR f.path < ?3))",
    )?;
    for path in paths {
        // Descendants of a selected FOLDER: `[prefix, upper)` byte-range where
        // `prefix` carries the trailing separator and `upper` is its exclusive
        // upper bound (NULL only when the prefix is all `char::MAX` — then the
        // guard falls back to a lower-bound-only match).
        let sep = native_separator_of(path);
        let prefix = format!("{}{}", path.trim_end_matches(sep), sep);
        let upper = path_prefix_upper(&prefix);
        let rows = stmt.query_map(params![path, prefix, upper], |row| row.get::<_, i64>(0))?;
        for r in rows {
            ids.insert(r?);
        }
    }
    Ok(ids.into_iter().collect())
}

/// Delete excluded frames by file IDs
pub fn delete_excluded_frames_by_file_ids(conn: &Connection, file_ids: &[i64]) -> Result<usize> {
    if file_ids.is_empty() {
        return Ok(0);
    }
    // Chunked at MAX_BIND_PARAMS (issue #29). It was ONE statement, atomic by
    // itself; the savepoint keeps the chunks atomic together, so a busy error
    // between two chunks cannot leave a partial delete.
    let sp = SavepointGuard::new(conn, "delete_excluded_frames_by_file_ids")?;
    let deleted = exec_in_chunks(conn, file_ids, |list| {
        format!("DELETE FROM excluded_frames WHERE file_id IN ({list})")
    })?;
    sp.commit()?;
    Ok(deleted)
}

/// Per-frame-set entry in a memberships summary.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameSetMembership {
    pub frame_set_id: i64,
    pub name: Option<String>,
    /// How many of the queried `frame_ids` are members of this frame set.
    pub selected_count: i64,
}

/// Per-calibration-set entry in a memberships summary, used for both
/// "member of" (the frame is a Dark/Flat/Bias/DarkFlat in this set) and
/// "consumer of" (the frame is a LIGHT/etc that *uses* this set's
/// calibrations) listings. `calibration_type` is set only for the
/// consumer case.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CalibrationSetMembership {
    pub calibration_set_id: i64,
    pub imagetyp: String,
    pub calibration_type: Option<String>,
    pub instrume: Option<String>,
    pub gain: Option<f64>,
    pub binning: Option<String>,
    pub exptime: Option<f64>,
    pub filter: Option<String>,
    pub ccd_temp: Option<f64>,
    pub date: String,
    pub selected_count: i64,
}

/// "Used in frame set" — for the calibration sets the queried frames are
/// MEMBERS of, this resolves the chain calibration_set_to_frames →
/// session_members → sessions → imaging_nights → frames_set so the user
/// sees which Objects ultimately get calibrated by these frames.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UsedInFrameSetMembership {
    pub frame_set_id: i64,
    pub name: Option<String>,
    /// Calibration role the selection's calibration set fills for this
    /// frame_set (Dark / Flat / Bias / DarkFlat).
    pub calibration_type: String,
    /// Distinct consumer frames (lights/etc.) in `frame_set_id` that
    /// reference one of the queried frames' calibration sets.
    pub used_for_frame_count: i64,
}

#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameMembershipsSummary {
    pub frame_sets: Vec<FrameSetMembership>,
    pub calibration_set_member: Vec<CalibrationSetMembership>,
    pub calibration_set_consumer: Vec<CalibrationSetMembership>,
    pub used_in_frame_sets: Vec<UsedInFrameSetMembership>,
    pub frame_count_total: i64,
    pub frame_count_unaffiliated: i64,
}

/// Aggregate the framesets a list of frames is a part of: the top-level
/// frame_set ("Object") via session_members, the calibration sets the
/// frames are members OF, and the calibration sets the frames CONSUME.
/// Counts are deduped per (frame_id, set_id) so a frame that appears in
/// multiple sessions of the same frame_set still counts once.
pub fn get_frame_memberships_summary(
    conn: &Connection,
    frame_ids: &[i64],
) -> Result<FrameMembershipsSummary> {
    let mut summary = FrameMembershipsSummary {
        frame_count_total: frame_ids.len() as i64,
        ..Default::default()
    };
    if frame_ids.is_empty() {
        return Ok(summary);
    }

    // The whole selection is ONE bound parameter (a JSON array read by json_each):
    // every statement below has a GROUP BY / COUNT(DISTINCT) / ORDER BY that a
    // chunked merge would have to redo in Rust, and a selection can pass SQLite's
    // variable limit (issue #29).
    let ids_json = json_list(frame_ids);

    // Frame sets (Objects) — distinct frame_id within each frame_set.
    let sql = "SELECT fs.id, fs.name, COUNT(DISTINCT sm.frame_id) AS selected_count
         FROM frames_set fs
         JOIN imaging_nights inight ON inight.frames_set_id = fs.id
         JOIN sessions s ON s.imaging_night_id = inight.id
         JOIN session_members sm ON sm.session_id = s.id
         WHERE sm.frame_id IN (SELECT value FROM json_each(?1))
         GROUP BY fs.id, fs.name
         ORDER BY selected_count DESC, fs.name";
    let mut stmt = conn.prepare(sql)?;
    let rows = stmt.query_map(rusqlite::params![ids_json], |row| {
        Ok(FrameSetMembership {
            frame_set_id: row.get(0)?,
            name: row.get(1)?,
            selected_count: row.get(2)?,
        })
    })?;
    for r in rows {
        summary.frame_sets.push(r?);
    }

    // Calibration set MEMBER (frame is a calibration frame in this set).
    let sql_member = "SELECT cs.id, cs.imagetyp, cs.instrume, cs.gain, cs.binning, cs.exptime,
                cs.filter, cs.ccd_temp, cs.date,
                COUNT(DISTINCT csf.frame_id) AS selected_count
         FROM calibration_set cs
         JOIN calibration_set_frames csf ON csf.set_id = cs.id
         WHERE csf.frame_id IN (SELECT value FROM json_each(?1))
         GROUP BY cs.id
         ORDER BY selected_count DESC, cs.date DESC";
    let mut stmt = conn.prepare(sql_member)?;
    let rows = stmt.query_map(rusqlite::params![ids_json], |row| {
        Ok(CalibrationSetMembership {
            calibration_set_id: row.get(0)?,
            imagetyp: row.get(1)?,
            calibration_type: None,
            instrume: row.get(2)?,
            gain: row.get(3)?,
            binning: row.get(4)?,
            exptime: row.get(5)?,
            filter: row.get(6)?,
            ccd_temp: row.get(7)?,
            date: row.get(8)?,
            selected_count: row.get(9)?,
        })
    })?;
    for r in rows {
        summary.calibration_set_member.push(r?);
    }

    // Calibration set CONSUMER (frame uses this set as Dark/Flat/Bias/DarkFlat).
    let sql_consumer = "SELECT cs.id, cs.imagetyp, cstf.calibration_type, cs.instrume, cs.gain,
                cs.binning, cs.exptime, cs.filter, cs.ccd_temp, cs.date,
                COUNT(DISTINCT cstf.source_id) AS selected_count
         FROM calibration_set_to_frames cstf
         JOIN calibration_set cs ON cs.id = cstf.calibration_set_id
         WHERE cstf.source_type = 'frame' AND cstf.source_id IN (SELECT value FROM json_each(?1))
         GROUP BY cs.id, cstf.calibration_type
         ORDER BY cstf.calibration_type, selected_count DESC";
    let mut stmt = conn.prepare(sql_consumer)?;
    let rows = stmt.query_map(rusqlite::params![ids_json], |row| {
        Ok(CalibrationSetMembership {
            calibration_set_id: row.get(0)?,
            imagetyp: row.get(1)?,
            calibration_type: row.get(2)?,
            instrume: row.get(3)?,
            gain: row.get(4)?,
            binning: row.get(5)?,
            exptime: row.get(6)?,
            filter: row.get(7)?,
            ccd_temp: row.get(8)?,
            date: row.get(9)?,
            selected_count: row.get(10)?,
        })
    })?;
    for r in rows {
        summary.calibration_set_consumer.push(r?);
    }

    // "Used in frame set" — for each calibration set the queried frames are
    // members of, find the LIGHTs that consume that cal set and roll them up
    // to their frame_set ("Object"). Group by (frame_set, calibration_type)
    // so a Dark whose set is shared between two Objects shows two rows.
    let sql_used_in = "SELECT fs.id, fs.name, cstf.calibration_type,
                COUNT(DISTINCT cstf.source_id) AS used_count
         FROM calibration_set_frames csf
         JOIN calibration_set_to_frames cstf
              ON cstf.calibration_set_id = csf.set_id AND cstf.source_type = 'frame'
         JOIN session_members sm   ON sm.frame_id = cstf.source_id
         JOIN sessions s           ON s.id = sm.session_id
         JOIN imaging_nights inight ON inight.id = s.imaging_night_id
         JOIN frames_set fs        ON fs.id = inight.frames_set_id
         WHERE csf.frame_id IN (SELECT value FROM json_each(?1))
         GROUP BY fs.id, fs.name, cstf.calibration_type
         ORDER BY used_count DESC, fs.name";
    let mut stmt = conn.prepare(sql_used_in)?;
    let rows = stmt.query_map(rusqlite::params![ids_json], |row| {
        Ok(UsedInFrameSetMembership {
            frame_set_id: row.get(0)?,
            name: row.get(1)?,
            calibration_type: row.get(2)?,
            used_for_frame_count: row.get(3)?,
        })
    })?;
    for r in rows {
        summary.used_in_frame_sets.push(r?);
    }

    // Frames that are not in ANY frame set (orphan lights, calibration frames, etc).
    let sql_unaffiliated = "SELECT COUNT(*) FROM frames f
         WHERE f.id IN (SELECT value FROM json_each(?1)) AND NOT EXISTS (
             SELECT 1 FROM session_members sm WHERE sm.frame_id = f.id
         )";
    summary.frame_count_unaffiliated = conn.query_row(
        sql_unaffiliated,
        rusqlite::params![ids_json],
        |r| r.get(0),
    )?;

    Ok(summary)
}

/// The one choice of a file's stored header: `fits_header.file_id` is not unique, so the newest row
/// (highest id) is the header. The metadata pane's snapshot, the override recompute and the keyword
/// rules' preview and Apply all read it through this subquery, so they judge the same text.
/// `file_id_expr` is the SQL expression of the file id (`fr.file_id`, `files.id`).
pub(crate) fn latest_header_subquery(file_id_expr: &str) -> String {
    format!("(SELECT header FROM fits_header WHERE file_id = {file_id_expr} ORDER BY id DESC LIMIT 1)")
}

/// Re-evaluate the `override` flag for each given frame: if every editable
/// field on the frame now equals what the original FITS header said, drop
/// the flag back to 0. Otherwise leave it alone (`bulk_update_frame_metadata`
/// already sets it to 1 when it writes anything, so this is the inverse).
///
/// Used to make per-field revert "stick" — once a user has reverted every
/// field that was ever changed, the frame visually returns to its
/// "untouched" appearance (no pencil indicator in the file browser).
///
/// Only frames currently flagged `override = 1` are inspected; clean rows
/// are skipped so the cost is proportional to actual edits.
pub fn recompute_override_flag_for_frames(
    conn: &Connection,
    frame_ids: &[i64],
    rules: &crate::header_fallbacks::HeaderFallbackConfig,
) -> Result<usize> {
    use crate::fits_parser::header_keys::stored_header_key_map;
    use crate::fits_parser::stored_header::snapshot_from_keys;
    use crate::models::FileFormat;

    if frame_ids.is_empty() {
        return Ok(0);
    }
    let build_sql = |placeholders: &str| {
        format!(
        "SELECT fr.id, fr.object, fr.filter, fr.imagetyp, fr.instrume, fr.telescop,
                fr.focallen, fr.gain, fr.offset, fr.binning, fr.exptime, fr.ccd_temp,
                fr.date_obs, fr.ra, fr.dec, files.format, {header}
         FROM frames fr
         JOIN files ON files.id = fr.file_id
         WHERE fr.id IN ({placeholders}) AND fr.override = 1",
        header = latest_header_subquery("fr.file_id"),
        )
    };

    type FrameRow = (
        i64,
        Option<String>, // object
        Option<String>, // filter
        Option<String>, // imagetyp
        Option<String>, // instrume
        Option<String>, // telescop
        Option<f64>,    // focallen
        Option<f64>,    // gain
        Option<f64>,    // offset
        Option<String>, // binning
        Option<f64>,    // exptime
        Option<f64>,    // ccd_temp
        Option<String>, // date_obs
        Option<f64>,    // ra
        Option<f64>,    // dec
        String,         // files.format
        Option<String>, // header
    );

    // Chunked at MAX_BIND_PARAMS (issue #29); no ORDER BY, so the rows concatenate.
    let rows: Vec<FrameRow> = query_in_chunks(conn, frame_ids, &[], build_sql, |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
                row.get(8)?,
                row.get(9)?,
                row.get(10)?,
                row.get(11)?,
                row.get(12)?,
                row.get(13)?,
                row.get(14)?,
                row.get(15)?,
                row.get(16)?,
            ))
        })?;

    let mut cleared = 0usize;
    for r in rows {
        let (
            frame_id,
            object,
            filter,
            imagetyp,
            instrume,
            telescop,
            focallen,
            gain,
            offset,
            binning,
            exptime,
            ccd_temp,
            date_obs,
            ra,
            dec,
            format_str,
            header,
        ) = r;

        let format = match format_str.as_str() {
            "FITS" => FileFormat::FITS,
            "XISF" => FileFormat::XISF,
            _ => continue,
        };
        let header_text = match header {
            Some(h) if !h.is_empty() => h,
            // No stored header → can't safely conclude "matches original",
            // so leave override = 1.
            _ => continue,
        };
        let keys = stored_header_key_map(format, &header_text);
        let snap = snapshot_from_keys(frame_id, &keys, rules);

        let all_match = opt_str_eq(&object, &snap.object)
            && opt_str_eq(&filter, &snap.filter)
            && opt_str_eq(&imagetyp, &snap.imagetyp)
            && opt_str_eq(&instrume, &snap.instrume)
            && opt_str_eq(&telescop, &snap.telescop)
            && opt_f64_eq(&focallen, &snap.focallen)
            && opt_f64_eq(&gain, &snap.gain)
            && opt_f64_eq(&offset, &snap.offset)
            && opt_str_eq(&binning, &snap.binning)
            && opt_f64_eq(&exptime, &snap.exptime)
            && opt_f64_eq(&ccd_temp, &snap.ccd_temp)
            && opt_date_eq(&date_obs, &snap.date_obs)
            && opt_f64_eq(&ra, &snap.ra)
            && opt_f64_eq(&dec, &snap.dec);

        if all_match {
            conn.execute("UPDATE frames SET override = 0 WHERE id = ?1", [frame_id])?;
            cleared += 1;
        }
    }
    Ok(cleared)
}

fn opt_str_eq(a: &Option<String>, b: &Option<String>) -> bool {
    let an = a.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty());
    let bn = b.as_ref().map(|s| s.trim()).filter(|s| !s.is_empty());
    match (an, bn) {
        (None, None) => true,
        (Some(av), Some(bv)) => av == bv,
        _ => false,
    }
}

fn opt_f64_eq(a: &Option<f64>, b: &Option<f64>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(av), Some(bv)) => (!av.is_finite() && !bv.is_finite()) || (av - bv).abs() <= 1e-6,
        _ => false,
    }
}

/// Compare two ISO-ish datetime strings as instants. Handles the "FITS
/// header has no timezone marker, catalog stores RFC3339 with Z" mismatch
/// by treating naive timestamps as UTC (FITS DATE-OBS convention).
fn opt_date_eq(a: &Option<String>, b: &Option<String>) -> bool {
    use chrono::{DateTime, NaiveDateTime, Utc};
    fn parse_to_utc(s: &str) -> Option<DateTime<Utc>> {
        let s = s.trim();
        if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
            return Some(dt.with_timezone(&Utc));
        }
        for fmt in &["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M:%S"] {
            if let Ok(ndt) = NaiveDateTime::parse_from_str(s, fmt) {
                return Some(DateTime::<Utc>::from_naive_utc_and_offset(ndt, Utc));
            }
        }
        None
    }
    match (a, b) {
        (None, None) => true,
        (Some(av), Some(bv)) => match (parse_to_utc(av), parse_to_utc(bv)) {
            (Some(da), Some(db)) => da == db,
            _ => av.trim() == bv.trim(),
        },
        _ => false,
    }
}

/// Pull the original (last-scanned) header values for the given frames out
/// of `fits_header` and decode them into canonical fields. Used by the
/// metadata pane to show "what the file said before you edited it" and
/// to support per-field revert.
pub fn get_frame_metadata_originals(
    conn: &Connection,
    frame_ids: &[i64],
    rules: &crate::header_fallbacks::HeaderFallbackConfig,
) -> Result<Vec<crate::fits_parser::stored_header::FrameOriginalSnapshot>> {
    use crate::fits_parser::header_keys::stored_header_key_map;
    use crate::fits_parser::stored_header::{snapshot_from_keys, FrameOriginalSnapshot};
    use crate::models::FileFormat;

    if frame_ids.is_empty() {
        return Ok(Vec::new());
    }
    // Chunked at MAX_BIND_PARAMS (issue #29). No ORDER BY in the statement: the
    // merged rows are sorted by frame id so the snapshots come back stable.
    let mut rows = query_in_chunks(
        conn,
        frame_ids,
        &[],
        |placeholders| {
            format!(
                "SELECT fr.id, files.format, {header}
         FROM frames fr
         JOIN files ON files.id = fr.file_id
         WHERE fr.id IN ({placeholders})",
                header = latest_header_subquery("fr.file_id"),
            )
        },
        |row| {
            let frame_id: i64 = row.get(0)?;
            let format_str: String = row.get(1)?;
            let header: Option<String> = row.get(2)?;
            Ok((frame_id, format_str, header))
        },
    )?;
    rows.sort_by_key(|r| r.0);

    let mut out: Vec<FrameOriginalSnapshot> = Vec::new();
    for r in rows {
        let (frame_id, format_str, header) = r;
        let format = match format_str.as_str() {
            "FITS" => FileFormat::FITS,
            "XISF" => FileFormat::XISF,
            _ => continue, // Unknown format — skip rather than guess.
        };
        match header {
            Some(text) if !text.is_empty() => {
                let keys = stored_header_key_map(format, &text);
                out.push(snapshot_from_keys(frame_id, &keys, rules));
            }
            // No stored header (rare — may pre-date the fits_header table or
            // a DB without re-scan after the migration). Emit an empty snapshot
            // so the UI can still show "no original recorded".
            _ => out.push(FrameOriginalSnapshot {
                frame_id,
                ..Default::default()
            }),
        }
    }
    Ok(out)
}

/// Counts of the relation rows that would be removed if `bulk_update_frame_metadata`
/// were called for the given frame_ids. Drives the pre-save unlink warning.
#[derive(Debug, Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameMetadataRelations {
    /// Frames that are *members* of a calibration set.
    pub calibration_set_member_count: i64,
    /// Frames that *consume* a calibration set (linked as a calibration consumer).
    pub calibration_set_consumer_count: i64,
    /// Frames that are in a session (and therefore in an imaging night / frame set).
    pub session_member_count: i64,
    /// Total distinct frames affected (deduped across the three buckets).
    pub affected_frame_count: i64,
}

/// Count how many of `frame_ids` have rows in `calibration_set_frames`,
/// `calibration_set_to_frames`, and `session_members`. Used by the dual-pane
/// metadata editor to warn the user before applying edits that will unlink
/// the affected frames.
pub fn count_frame_metadata_relations(
    conn: &Connection,
    frame_ids: &[i64],
) -> Result<FrameMetadataRelations> {
    if frame_ids.is_empty() {
        return Ok(FrameMetadataRelations::default());
    }
    // The selection is ONE bound parameter (a JSON array read by json_each): the
    // statements are COUNT(DISTINCT …) and a UNION count, which a chunked merge
    // would have to redo in Rust, and a selection can pass SQLite's variable
    // limit (issue #29). The fourth statement used to bind the list three times.
    let ids_json = json_list(frame_ids);

    let csf_count: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT frame_id) FROM calibration_set_frames
         WHERE frame_id IN (SELECT value FROM json_each(?1))",
        rusqlite::params![ids_json],
        |r| r.get(0),
    )?;
    let cstf_count: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT source_id) FROM calibration_set_to_frames
         WHERE source_type = 'frame' AND source_id IN (SELECT value FROM json_each(?1))",
        rusqlite::params![ids_json],
        |r| r.get(0),
    )?;
    let sm_count: i64 = conn.query_row(
        "SELECT COUNT(DISTINCT frame_id) FROM session_members
         WHERE frame_id IN (SELECT value FROM json_each(?1))",
        rusqlite::params![ids_json],
        |r| r.get(0),
    )?;

    // Deduped affected-frame count across all three junctions.
    let affected: i64 = conn.query_row(
        "SELECT COUNT(*) FROM (
            SELECT frame_id AS fid FROM calibration_set_frames
              WHERE frame_id IN (SELECT value FROM json_each(?1))
            UNION
            SELECT source_id AS fid FROM calibration_set_to_frames
              WHERE source_type = 'frame' AND source_id IN (SELECT value FROM json_each(?1))
            UNION
            SELECT frame_id AS fid FROM session_members
              WHERE frame_id IN (SELECT value FROM json_each(?1))
        )",
        rusqlite::params![ids_json],
        |r| r.get(0),
    )?;

    Ok(FrameMetadataRelations {
        calibration_set_member_count: csf_count,
        calibration_set_consumer_count: cstf_count,
        session_member_count: sm_count,
        affected_frame_count: affected,
    })
}

/// Rewire `files.path` for every catalog row whose path begins with
/// `old_prefix`, replacing only the leading prefix with `new_prefix`.
/// Returns the number of rows updated.
///
/// The naive approach `REPLACE(path, old, new)` is wrong: it substitutes
/// EVERY occurrence of the prefix in the path. If a path happens to repeat
/// the old segment elsewhere (e.g. user has `/data/2025/data/foo.fits` and
/// renames `/data/2025`), REPLACE mangles the inner segments. SUBSTR-based
/// prefix swap only touches the leading prefix and is safe regardless of
/// repetition.
///
/// Both `old_prefix` and `new_prefix` MUST end with a path separator so the
/// `[old_prefix, upper)` byte-range predicate only matches descendants and
/// not sibling folders sharing the same name root. The range predicate is
/// also exact-case and treats `old_prefix` literally — unlike `LIKE`, it
/// can't cross-match a differently-cased sibling or one containing `%`/`_`.
pub fn rename_files_path_prefix(
    conn: &Connection,
    old_prefix: &str,
    new_prefix: &str,
) -> Result<usize> {
    let old_hi = path_prefix_upper(old_prefix);
    let n = conn.execute(
        "UPDATE files
         SET path = ?1 || SUBSTR(path, LENGTH(?2) + 1)
         WHERE path >= ?2 AND (?3 IS NULL OR path < ?3)",
        rusqlite::params![new_prefix, old_prefix, old_hi],
    )?;
    Ok(n)
}

/// Get all excluded frames with full file + frame metadata, the exclusion
/// reason, and the duplicate-group flag — the shape the Excluded Frames page
/// needs to drive its Missing-Metadata-style repair toolbar.
///
/// Reuses `missing_metadata_select()` and `map_missing_metadata_row` so the
/// row shape stays in lock-step with the missing-metadata view; adds two
/// trailing columns for `reason` and `excluded_at`. Sorted newest-first by
/// `excluded_at`.
pub fn get_excluded_frames_with_metadata(
    conn: &Connection,
) -> Result<Vec<crate::models::ExcludedFrameRow>> {
    let query = format!(
        "{select}, ef.reason, ef.excluded_at
         FROM excluded_frames ef
         INNER JOIN files f ON ef.file_id = f.id
         INNER JOIN frames fr ON fr.file_id = f.id
         LEFT JOIN duplicate_group_files dgf ON dgf.file_id = f.id
         GROUP BY f.id
         ORDER BY ef.excluded_at DESC",
        select = missing_metadata_select(),
    );

    let mut stmt = conn.prepare(&query)?;
    let rows = stmt.query_map([], |row| {
        let base = map_missing_metadata_row(row)?;
        // Trailing two columns, appended after the shared file+frame block
        // (indices 0..FILE_FRAME_COLUMNS) and its `has_duplicate` flag.
        let reason: String = row.get(FILE_FRAME_COLUMNS + 1)?;
        let excluded_at: String = row.get(FILE_FRAME_COLUMNS + 2)?;
        Ok(crate::models::ExcludedFrameRow {
            file: base.file,
            frame: base.frame,
            has_duplicate: base.has_duplicate,
            reason,
            excluded_at,
        })
    })?;

    rows.collect()
}

#[cfg(test)]
mod bulk_metadata_tests {
    use super::*;
    use crate::db::schema::init_db;
    use crate::models::FrameMetadataEdits;
    use rusqlite::Connection;

    /// Insert a `files` + `frames` row pair and return the frame_id.
    fn insert_frame(conn: &Connection, path: &str, imagetyp: Option<&str>) -> i64 {
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES (?1, 'a.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [path],
        )
        .unwrap();
        let file_id: i64 = conn
            .query_row("SELECT id FROM files WHERE path = ?1", [path], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO frames (file_id, imagetyp) VALUES (?1, ?2)",
            rusqlite::params![file_id, imagetyp],
        )
        .unwrap();
        conn.query_row("SELECT id FROM frames WHERE file_id = ?1", [file_id], |r| {
            r.get(0)
        })
        .unwrap()
    }

    /// Build a frames_set + imaging_night + session chain so a session row
    /// can satisfy its NOT NULL imaging_night_id FK. Returns the session_id.
    fn make_session(conn: &Connection) -> i64 {
        conn.execute(
            "INSERT INTO frames_set (name, date_obs_start, date_obs_end)
             VALUES ('test', '2026-01-01T00:00:00Z', '2026-01-01T01:00:00Z')",
            [],
        )
        .unwrap();
        let frames_set_id: i64 = conn
            .query_row(
                "SELECT id FROM frames_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
             VALUES (?1, '2026-01-01T00:00:00Z', '2026-01-01T01:00:00Z')",
            [frames_set_id],
        )
        .unwrap();
        let imaging_night_id: i64 = conn
            .query_row(
                "SELECT id FROM imaging_nights ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'CamA')",
            [imaging_night_id],
        )
        .unwrap();
        conn.query_row(
            "SELECT id FROM sessions ORDER BY id DESC LIMIT 1",
            [],
            |r| r.get(0),
        )
        .unwrap()
    }

    #[test]
    fn bulk_update_spares_superseded_source_set_when_last_member_reclassified() {
        // A user reclassifies the raw calibration frames whose set already fed
        // a master build (superseded + provenance-anchored). Unlinking empties
        // the raw set — but the bulk_update cascade's prune must SPARE it (its
        // NO-ACTION FKs would otherwise abort the whole edit with a FOREIGN KEY
        // failure), exactly like the trigger and startup sweep do.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let dark_id = insert_frame(&conn, "/data/darks/d.fits", Some("Dark"));

        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date) VALUES (700, 'Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date, is_master_library)
             VALUES (701, 'MasterDark', '2026-01-01', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (700, ?1)",
            [dark_id],
        )
        .unwrap();
        conn.execute(
            "UPDATE calibration_set SET superseded_by_set_id = 701 WHERE id = 700",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO master_provenance
                (master_set_id, source_set_id, recipe_json, member_frame_uuids, member_hash, created_at)
             VALUES (701, 700, '{}', '[]', 'h', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("LIGHT".into())),
            ..Default::default()
        };
        // Pre-fix this aborted with "FOREIGN KEY constraint failed".
        bulk_update_frame_metadata(&conn, &[dark_id], &edits)
            .expect("reclassifying a master-source frame must not FK-fail");

        // Membership cleared, but the lineage shell + provenance survive.
        let member_after: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_frames WHERE set_id = 700",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            member_after, 0,
            "the frame must be unlinked from the raw set"
        );
        let raw_set: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set WHERE id = 700",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            raw_set, 1,
            "the superseded raw set shell must survive the cascade prune"
        );
        let prov: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM master_provenance WHERE source_set_id = 700",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(prov, 1, "provenance must be preserved");
    }

    #[test]
    fn frame_ids_under_paths_matches_file_and_folder() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Build a temp catalog with files+frames at known paths (reusing the
        // module's `insert_frame` helper, which returns the generated frame_id).
        let l1 = insert_frame(
            &conn,
            "/data/astro/M31/2026-07-12/L_0001.fits",
            Some("Light"),
        );
        let l2 = insert_frame(
            &conn,
            "/data/astro/M31/2026-07-12/L_0002.fits",
            Some("Light"),
        );
        let f1 = insert_frame(&conn, "/data/astro/M31/flats/F_0001.fits", Some("Flat"));
        // A real subfolder directly under M31 — a folder select must still
        // sweep descendants at any depth after the LIKE→range-compare fix.
        let c1 = insert_frame(&conn, "/data/astro/M31/2026/c.fits", Some("Light"));
        let _other = insert_frame(&conn, "/data/other/x.fits", Some("Light"));

        // exact file → its frame
        assert_eq!(
            frame_ids_under_paths(&conn, &["/data/astro/M31/2026-07-12/L_0001.fits".into()])
                .unwrap(),
            vec![l1]
        );

        // folder → all frames under it (recursive), sorted/deduped
        let mut got = frame_ids_under_paths(&conn, &["/data/astro/M31".into()]).unwrap();
        got.sort();
        let mut expect = vec![l1, l2, f1, c1];
        expect.sort();
        assert_eq!(got, expect);

        // a file + an overlapping folder → deduped
        let mut both = frame_ids_under_paths(
            &conn,
            &[
                "/data/astro/M31/2026-07-12/L_0001.fits".into(),
                "/data/astro/M31".into(),
            ],
        )
        .unwrap();
        both.sort();
        assert_eq!(both, expect);

        // a sibling folder sharing a name prefix must NOT be swept in by the
        // LIKE (the trailing `/` in the prefix guards against `/M31extra/…`).
        let m31_extra = insert_frame(&conn, "/data/astro/M31extra/z.fits", Some("Light"));
        let mut only_m31 = frame_ids_under_paths(&conn, &["/data/astro/M31".into()]).unwrap();
        only_m31.sort();
        assert_eq!(
            only_m31, expect,
            "M31extra sibling must not match /data/astro/M31"
        );
        assert!(!only_m31.contains(&m31_extra));

        // OVER-MATCH GUARD 1 (wildcard chars): `_`/`%` in the selected folder's
        // own name must be matched LITERALLY, not as SQL `LIKE` wildcards.
        // Selecting `/data/astro/M31_L` must not sweep the sibling
        // `/data/astro/M31xL` (underscores are pervasive in astro paths).
        let wc_target = insert_frame(&conn, "/data/astro/M31_L/a.fits", Some("Light"));
        let wc_sibling = insert_frame(&conn, "/data/astro/M31xL/b.fits", Some("Light"));
        let got_wc = frame_ids_under_paths(&conn, &["/data/astro/M31_L".into()]).unwrap();
        assert_eq!(
            got_wc,
            vec![wc_target],
            "underscore in the folder name must be literal, not a LIKE wildcard"
        );
        assert!(!got_wc.contains(&wc_sibling));

        // OVER-MATCH GUARD 2 (case): the folder branch must be case-SENSITIVE,
        // agreeing with the exact-file branch. On a case-sensitive FS
        // (Linux desktop + Docker/web) selecting `/data/astro/M31` must not
        // sweep the sibling `/data/astro/m31`.
        let case_sibling = insert_frame(&conn, "/data/astro/m31/b.fits", Some("Light"));
        let mut got_case = frame_ids_under_paths(&conn, &["/data/astro/M31".into()]).unwrap();
        got_case.sort();
        assert_eq!(
            got_case, expect,
            "lowercase m31 sibling must not match /data/astro/M31 (case-sensitive)"
        );
        assert!(!got_case.contains(&case_sibling));

        // non-cataloged path → empty
        assert!(frame_ids_under_paths(&conn, &["/nope".into()])
            .unwrap()
            .is_empty());

        // empty input → empty
        assert!(frame_ids_under_paths(&conn, &[]).unwrap().is_empty());
    }

    #[test]
    fn frame_ids_under_paths_windows_backslash_paths() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let a = insert_frame(&conn, r"C:\Astro\M31\L_0001.fits", Some("Light"));
        let b = insert_frame(&conn, r"C:\Astro\M31\sub\L_0002.fits", Some("Light"));
        let sib = insert_frame(&conn, r"C:\Astro\M31extra\L_0003.fits", Some("Light"));

        // Folder select sweeps descendants at any depth — the reported Windows
        // bug returned an empty list here (hardcoded '/' prefix).
        let mut got = frame_ids_under_paths(&conn, &[r"C:\Astro\M31".into()]).unwrap();
        got.sort();
        let mut expect = vec![a, b];
        expect.sort();
        assert_eq!(got, expect);

        // Trailing backslash tolerated (trim_end_matches('/') was a no-op).
        let mut got = frame_ids_under_paths(&conn, &[r"C:\Astro\M31\".into()]).unwrap();
        got.sort();
        assert_eq!(got, expect);

        // Sibling folder sharing a name prefix must not be swept in.
        assert!(!got.contains(&sib));

        // Exact-file branch unchanged.
        assert_eq!(
            frame_ids_under_paths(&conn, &[r"C:\Astro\M31extra\L_0003.fits".into()]).unwrap(),
            vec![sib]
        );
    }

    #[test]
    fn imagetyp_change_unlinks_calibration_set_membership_and_sessions() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let dark_id = insert_frame(&conn, "/x/dark1.fits", Some("Dark"));

        // Create a calibration set and put the frame in it as a member.
        conn.execute(
            "INSERT INTO calibration_set (imagetyp, date) VALUES ('Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        let set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![set_id, dark_id],
        )
        .unwrap();

        // Create a session (with parent imaging_night + frames_set) and put
        // the frame in it.
        let session_id = make_session(&conn);
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![session_id, dark_id],
        )
        .unwrap();

        // Also link as a consumer to a calibration set.
        conn.execute(
            "INSERT INTO calibration_set_to_frames (source_id, source_type, calibration_set_id, calibration_type)
             VALUES (?1, 'frame', ?2, 'Dark')",
            rusqlite::params![dark_id, set_id],
        ).unwrap();

        // Sanity: links exist before edit.
        let csf_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_frames WHERE frame_id = ?1",
                [dark_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(csf_count, 1);

        // Reclassify the frame: Dark → Light.
        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("LIGHT".into())),
            ..Default::default()
        };
        let changed = bulk_update_frame_metadata(&conn, &[dark_id], &edits).unwrap();
        assert_eq!(changed, 1);

        // imagetyp updated.
        let new_type: String = conn
            .query_row(
                "SELECT imagetyp FROM frames WHERE id = ?1",
                [dark_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(new_type, "Light");

        // All three junction tables should no longer reference this frame.
        let csf_after: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_frames WHERE frame_id = ?1",
                [dark_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(csf_after, 0, "calibration_set_frames should be cleared");

        let cstf_after: i64 = conn.query_row(
            "SELECT COUNT(*) FROM calibration_set_to_frames WHERE source_type='frame' AND source_id = ?1",
            [dark_id], |r| r.get(0),
        ).unwrap();
        assert_eq!(cstf_after, 0, "calibration_set_to_frames should be cleared");

        let sm_after: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM session_members WHERE frame_id = ?1",
                [dark_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(sm_after, 0, "session_members should be cleared");

        // calibration_set with no surviving members IS pruned (master sets
        // and last-frame regular sets — see
        // `changing_imagetyp_prunes_now_empty_master_calibration_set`).
        let set_still_there: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set WHERE id = ?1",
                [set_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            set_still_there, 0,
            "now-empty calibration_set should be pruned"
        );
        // Sessions / imaging_nights / frames_set are still left intact —
        // their pruning policy is unchanged.
        let session_still_there: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sessions WHERE id = ?1",
                [session_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(session_still_there, 1);
    }

    #[test]
    fn any_edit_unlinks_relations_not_just_imagetyp() {
        // Per design decision: any metadata edit invalidates the frame's
        // relations. Even editing OBJECT alone should unlink.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/light1.fits", Some("Light"));

        let session_id = make_session(&conn);
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![session_id, frame_id],
        )
        .unwrap();

        let edits = FrameMetadataEdits {
            object: Some(Some("M31".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();

        let sm_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM session_members WHERE frame_id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(sm_count, 0, "OBJECT edit must unlink session membership");
    }

    #[test]
    fn bulk_update_frame_metadata_nests_inside_an_outer_transaction() {
        // The write section runs inside a SAVEPOINT, which nests. A raw
        // `BEGIN` would fail here with "cannot start a transaction within a
        // transaction", and an outer rollback must still take the edit with
        // it — callers that wrap this in their own transaction keep
        // all-or-nothing semantics.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/nested.fits", Some("Light"));

        let tx = conn.unchecked_transaction().unwrap();
        let edits = FrameMetadataEdits {
            object: Some(Some("M31".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();
        drop(tx); // rollback — the edit must vanish with it

        let obj: Option<String> = conn
            .query_row("SELECT object FROM frames WHERE id = ?1", [frame_id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(obj, None, "outer rollback must undo the savepointed edit");
    }

    #[test]
    fn bulk_update_frame_metadata_rolls_back_the_edit_when_a_cascade_fails() {
        // audit I1: the frames UPDATE (override stamp included), the three
        // cascade DELETEs and the empty-set prune are ONE unit. Before the
        // savepoint each was its own autocommit, so a failure partway left
        // the frame edited-and-flagged with only part of its now-stale links
        // removed — silently violating the "ANY edit unlinks" invariant.
        //
        // The abort is injected with a trigger on the LAST cascade table
        // (session_members): deterministic, and the same shape as the real
        // constraint failures this path can hit.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/atomic.fits", Some("Dark"));

        conn.execute(
            "INSERT INTO calibration_set (imagetyp, date) VALUES ('Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        let set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![set_id, frame_id],
        )
        .unwrap();

        let session_id = make_session(&conn);
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![session_id, frame_id],
        )
        .unwrap();

        conn.execute_batch(
            "CREATE TRIGGER injected_session_members_failure
             BEFORE DELETE ON session_members
             BEGIN SELECT RAISE(ABORT, 'injected cascade failure'); END",
        )
        .unwrap();

        let edits = FrameMetadataEdits {
            object: Some(Some("M31".into())),
            ..Default::default()
        };
        let err = bulk_update_frame_metadata(&conn, &[frame_id], &edits);
        assert!(
            err.is_err(),
            "injected cascade failure must surface as an error"
        );

        // Everything the call had already written is gone: the edit itself,
        // the override stamp, and the earlier cascade DELETE.
        let (obj, override_flag): (Option<String>, i64) = conn
            .query_row(
                "SELECT object, override FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(obj, None, "failed cascade must roll back the metadata edit");
        assert_eq!(
            override_flag, 0,
            "failed cascade must roll back the override stamp"
        );

        let csf_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_frames WHERE frame_id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            csf_count, 1,
            "the cascade DELETE that did run must be rolled back too"
        );

        let sm_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM session_members WHERE frame_id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(sm_count, 1, "the aborted DELETE must have changed nothing");
    }

    #[test]
    fn empty_edits_do_not_cascade() {
        // If no fields are set in the edits payload, the function early-returns
        // 0 and must not touch junction tables.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        let session_id = make_session(&conn);
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![session_id, frame_id],
        )
        .unwrap();

        let edits = FrameMetadataEdits::default();
        let n = bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();
        assert_eq!(n, 0);

        let sm_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM session_members WHERE frame_id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(sm_count, 1, "empty-edit calls must not cascade");
    }

    #[test]
    fn binning_edit_updates_x_and_y_components() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));

        let edits = FrameMetadataEdits {
            binning: Some(Some("2x2".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();

        let (b, xb, yb): (String, i64, i64) = conn
            .query_row(
                "SELECT binning, xbinning, ybinning FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();
        assert_eq!(b, "2x2");
        assert_eq!(xb, 2);
        assert_eq!(yb, 2);
    }

    #[test]
    fn binning_invalid_format_rejected() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        for bad in ["foo", "1", "x1", "0x1", "20x20", ""] {
            let edits = FrameMetadataEdits {
                binning: Some(Some(bad.into())),
                ..Default::default()
            };
            let r = bulk_update_frame_metadata(&conn, &[frame_id], &edits);
            assert!(r.is_err(), "binning '{}' should have been rejected", bad);
        }
    }

    #[test]
    fn exptime_zero_or_negative_rejected() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            let edits = FrameMetadataEdits {
                exptime: Some(Some(bad)),
                ..Default::default()
            };
            let r = bulk_update_frame_metadata(&conn, &[frame_id], &edits);
            assert!(r.is_err(), "exptime {} should have been rejected", bad);
        }
    }

    #[test]
    fn rename_files_path_prefix_only_swaps_leading_segment() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Insert a few rows under /old/A/, including one whose path repeats
        // the old prefix in a non-leading segment — this is the case where
        // SQL REPLACE() would mangle paths.
        let rows = [
            "/old/A/foo.fits",
            "/old/A/sub/bar.fits",
            "/old/A/sub/old/A/baz.fits",     // ← repeated segment inside
            "/old/Acme/leave_me_alone.fits", // ← prefix-of-prefix, must not match
            "/other/quux.fits",              // ← unrelated
        ];
        for p in rows {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at)
                 VALUES (?1, 'x.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
                [p],
            )
            .unwrap();
        }

        let n = rename_files_path_prefix(&conn, "/old/A/", "/new/A/").unwrap();
        assert_eq!(n, 3, "should update exactly the three rows under /old/A/");

        let collect = |sql: &str| -> Vec<String> {
            let mut stmt = conn.prepare(sql).unwrap();
            stmt.query_map([], |r| r.get::<_, String>(0))
                .unwrap()
                .filter_map(|r| r.ok())
                .collect()
        };
        let paths = collect("SELECT path FROM files ORDER BY path");
        assert_eq!(
            paths,
            vec![
                "/new/A/foo.fits".to_string(),
                "/new/A/sub/bar.fits".to_string(),
                // The inner '/old/A/' segment is preserved — only the leading
                // prefix was swapped. (REPLACE would have produced /new/A/sub/new/A/baz.fits.)
                "/new/A/sub/old/A/baz.fits".to_string(),
                "/old/Acme/leave_me_alone.fits".to_string(),
                "/other/quux.fits".to_string(),
            ]
        );
    }

    #[test]
    fn rename_files_path_prefix_windows_backslash() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        insert_frame(&conn, r"C:\data\Old\a.fits", Some("Light"));
        insert_frame(&conn, r"C:\data\Old\sub\b.fits", Some("Light"));
        insert_frame(&conn, r"C:\data\Oldextra\c.fits", Some("Light"));

        let n = rename_files_path_prefix(&conn, r"C:\data\Old\", r"C:\data\New\").unwrap();
        assert_eq!(
            n, 2,
            "both descendants rewired, sibling-prefix folder untouched"
        );

        let moved: i64 = conn
            .query_row(
                r"SELECT COUNT(*) FROM files WHERE path LIKE 'C:\data\New\%'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(moved, 2);
    }

    /// Stash a believable FITS header text for a frame so the override
    /// recomputation has something to compare against.
    fn insert_fits_header_for_file(conn: &Connection, file_id: i64, header_text: &str) {
        conn.execute(
            "INSERT INTO fits_header (file_id, header) VALUES (?1, ?2)",
            rusqlite::params![file_id, header_text],
        )
        .unwrap();
    }

    #[test]
    fn override_clears_after_revert_to_original_values() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Insert a file + frame with object="M42" (matches the FITS header
        // we'll attach below).
        let frame_id = insert_frame(&conn, "/x/m42.fits", Some("Light"));
        let file_id: i64 = conn
            .query_row(
                "SELECT file_id FROM frames WHERE id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute("UPDATE frames SET object = 'M42' WHERE id = ?1", [frame_id])
            .unwrap();

        // Pretend the FITS header was scanned with OBJECT="M42" and
        // IMAGETYP="Light" — matching the frame's stored fields, so any
        // post-revert mismatch isolates to OBJECT.
        let cards = format!(
            "{}\n{}",
            format!("{:<80}", "OBJECT  = 'M42                 '"),
            format!("{:<80}", "IMAGETYP= 'Light               '"),
        );
        insert_fits_header_for_file(&conn, file_id, &cards);

        // Step 1: user edits OBJECT to "M 42" — bulk_update sets override = 1.
        let edits = FrameMetadataEdits {
            object: Some(Some("M 42".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();
        let override_flag: i64 = conn
            .query_row(
                "SELECT override FROM frames WHERE id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(override_flag, 1, "edit should set override = 1");

        // Step 2: user reverts OBJECT to the FITS-header original ("M42").
        let revert = FrameMetadataEdits {
            object: Some(Some("M42".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &revert).unwrap();
        let override_flag_after: i64 = conn
            .query_row(
                "SELECT override FROM frames WHERE id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            override_flag_after, 0,
            "reverting all changes back to the FITS header should clear override"
        );
    }

    #[test]
    fn override_persists_when_some_field_still_differs_from_original() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let frame_id = insert_frame(&conn, "/x/m42.fits", Some("Light"));
        let file_id: i64 = conn
            .query_row(
                "SELECT file_id FROM frames WHERE id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "UPDATE frames SET object = 'M42', filter = 'L' WHERE id = ?1",
            [frame_id],
        )
        .unwrap();

        let cards = format!(
            "{}\n{}\n{}",
            format!("{:<80}", "OBJECT  = 'M42                 '"),
            format!("{:<80}", "FILTER  = 'L                   '"),
            format!("{:<80}", "IMAGETYP= 'Light               '"),
        );
        insert_fits_header_for_file(&conn, file_id, &cards);

        // Edit OBJECT and FILTER both. Then revert OBJECT only.
        let edits1 = FrameMetadataEdits {
            object: Some(Some("OTHER".into())),
            filter: Some(Some("R".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits1).unwrap();

        let edits2 = FrameMetadataEdits {
            object: Some(Some("M42".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits2).unwrap();

        let override_flag: i64 = conn
            .query_row(
                "SELECT override FROM frames WHERE id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            override_flag, 1,
            "FILTER still differs from original ('R' vs 'L'), override must stay"
        );
    }

    /// `MY-TEMP` first, then the standard keywords.
    fn my_temp_rules() -> crate::header_fallbacks::HeaderFallbackConfig {
        use crate::header_fallbacks::{FieldRule, HeaderField, HeaderFallbackConfig};
        let mut cfg = HeaderFallbackConfig::default();
        cfg.fields.insert(
            HeaderField::CcdTemp,
            FieldRule {
                order: vec!["MY-TEMP".into(), "CCD-TEMP".into(), "DET-TEMP".into()],
                retired: Vec::new(),
            },
        );
        cfg
    }

    fn card80(s: &str) -> String {
        format!("{s:<80}")
    }

    fn file_id_of(conn: &Connection, frame_id: i64) -> i64 {
        conn.query_row("SELECT file_id FROM frames WHERE id = ?1", [frame_id], |r| r.get(0)).unwrap()
    }

    #[test]
    fn metadata_originals_follow_the_catalog_rules() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        let header = format!(
            "{}\n{}",
            card80("CCD-TEMP=                -10.0"),
            card80("MY-TEMP =                 -3.0")
        );
        insert_fits_header_for_file(&conn, file_id_of(&conn, frame_id), &header);

        let custom = get_frame_metadata_originals(&conn, &[frame_id], &my_temp_rules()).unwrap();
        assert_eq!(custom[0].ccd_temp, Some(-3.0));
        let default =
            get_frame_metadata_originals(&conn, &[frame_id], &crate::header_fallbacks::HeaderFallbackConfig::default())
                .unwrap();
        assert_eq!(default[0].ccd_temp, Some(-10.0));
    }

    #[test]
    fn snapshot_override_recompute_and_apply_read_the_same_header_row() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        let file_id = file_id_of(&conn, frame_id);
        // `file_id` is not unique in fits_header: the older row says -10, the newer one -3.
        insert_fits_header_for_file(
            &conn,
            file_id,
            &format!("{}\n{}", card80("CCD-TEMP=                -10.0"), card80("IMAGETYP= 'Light'")),
        );
        insert_fits_header_for_file(
            &conn,
            file_id,
            &format!("{}\n{}", card80("CCD-TEMP=                 -3.0"), card80("IMAGETYP= 'Light'")),
        );
        let rules = crate::header_fallbacks::HeaderFallbackConfig::default();

        let snap = get_frame_metadata_originals(&conn, &[frame_id], &rules).unwrap();
        assert_eq!(snap[0].ccd_temp, Some(-3.0), "the newest header row is the original");

        // A frame holding the newest row's value is back to its original: the flag clears.
        conn.execute("UPDATE frames SET override = 1, ccd_temp = -3.0 WHERE id = ?1", [frame_id]).unwrap();
        assert_eq!(recompute_override_flag_for_frames(&conn, &[frame_id], &rules).unwrap(), 1);
        // A frame holding the older row's value is not.
        conn.execute("UPDATE frames SET override = 1, ccd_temp = -10.0 WHERE id = ?1", [frame_id]).unwrap();
        assert_eq!(recompute_override_flag_for_frames(&conn, &[frame_id], &rules).unwrap(), 0);

        let sql = format!("SELECT {}", latest_header_subquery("?1"));
        let latest: String = conn.query_row(&sql, [file_id], |r| r.get(0)).unwrap();
        assert!(latest.contains("-3.0"), "{latest}");
    }

    #[test]
    fn override_recompute_reads_under_the_catalog_rules() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        let header = format!(
            "{}\n{}\n{}",
            card80("CCD-TEMP=                -10.0"),
            card80("MY-TEMP =                 -3.0"),
            card80("IMAGETYP= 'Light'")
        );
        insert_fits_header_for_file(&conn, file_id_of(&conn, frame_id), &header);
        // Every field equals what the header says under the custom rules.
        conn.execute("UPDATE frames SET override = 1, ccd_temp = -3.0 WHERE id = ?1", [frame_id]).unwrap();

        let default = crate::header_fallbacks::HeaderFallbackConfig::default();
        assert_eq!(recompute_override_flag_for_frames(&conn, &[frame_id], &default).unwrap(), 0);
        let flag = |conn: &Connection| -> i64 {
            conn.query_row("SELECT override FROM frames WHERE id = ?1", [frame_id], |r| r.get(0)).unwrap()
        };
        assert_eq!(flag(&conn), 1, "under the standard keywords the frame still differs");
        assert_eq!(recompute_override_flag_for_frames(&conn, &[frame_id], &my_temp_rules()).unwrap(), 1);
        assert_eq!(flag(&conn), 0, "under the catalog's rules it matches its header");
    }

    #[test]
    fn bulk_update_judges_the_revert_under_the_stored_rules() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        crate::header_fallbacks::store(&conn, &my_temp_rules()).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        let header = format!(
            "{}\n{}\n{}",
            card80("CCD-TEMP=                -10.0"),
            card80("MY-TEMP =                 -3.0"),
            card80("IMAGETYP= 'Light'")
        );
        insert_fits_header_for_file(&conn, file_id_of(&conn, frame_id), &header);
        conn.execute("UPDATE frames SET ccd_temp = -3.0 WHERE id = ?1", [frame_id]).unwrap();

        // Any edit sets the flag; the recompute afterwards sees every field equal to the header
        // as the stored rules read it.
        let edits = FrameMetadataEdits { object: Some(None), ..Default::default() };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();
        let flag: i64 =
            conn.query_row("SELECT override FROM frames WHERE id = ?1", [frame_id], |r| r.get(0)).unwrap();
        assert_eq!(flag, 0);
    }

    #[test]
    fn bulk_update_keeps_the_override_flag_when_the_stored_rules_cannot_be_read() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/a.fits", Some("Light"));
        conn.execute("UPDATE frames SET object = 'M42' WHERE id = ?1", [frame_id]).unwrap();
        insert_fits_header_for_file(
            &conn,
            file_id_of(&conn, frame_id),
            &format!("{}\n{}", card80("OBJECT  = 'M42'"), card80("IMAGETYP= 'Light'")),
        );
        let edit = |object: &str| FrameMetadataEdits { object: Some(Some(object.into())), ..Default::default() };
        let flag = |conn: &Connection| -> i64 {
            conn.query_row("SELECT override FROM frames WHERE id = ?1", [frame_id], |r| r.get(0)).unwrap()
        };
        let object = |conn: &Connection| -> Option<String> {
            conn.query_row("SELECT object FROM frames WHERE id = ?1", [frame_id], |r| r.get(0)).unwrap()
        };

        bulk_update_frame_metadata(&conn, &[frame_id], &edit("OTHER")).unwrap();
        assert_eq!(flag(&conn), 1);

        // The revert would clear the flag, but the stored rules cannot be read: the edit is
        // committed and the flag stays on (the safe side).
        crate::db::set_setting(&conn, crate::settings::keys::CATALOG_HEADER_FALLBACKS, "not json").unwrap();
        bulk_update_frame_metadata(&conn, &[frame_id], &edit("M42")).unwrap();
        assert_eq!(object(&conn).as_deref(), Some("M42"), "the edit is committed");
        assert_eq!(flag(&conn), 1, "the flag is not recomputed");
    }

    #[test]
    fn changing_imagetyp_prunes_now_empty_master_calibration_set() {
        // A MasterFlat is a calibration_set with exactly one member frame.
        // When the frame is reclassified to LIGHT, that set is meaningless
        // and must be deleted (along with any consumer references via FK
        // cascade), not left as a zombie.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let masterflat_id = insert_frame(&conn, "/x/master.fits", Some("MasterFlat"));

        // Build the master calibration set + member link + a consumer link.
        conn.execute(
            "INSERT INTO calibration_set (imagetyp, instrume, gain, binning, date)
             VALUES ('MasterFlat', 'CamA', 100.0, '1x1', '2026-01-01')",
            [],
        )
        .unwrap();
        let cal_set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![cal_set_id, masterflat_id],
        )
        .unwrap();

        // A LIGHT in another frame consumes this MasterFlat — the FK cascade
        // on calibration_set_to_frames.calibration_set_id should clean this
        // up automatically when the calibration_set itself is deleted.
        let consumer_light = insert_frame(&conn, "/x/light.fits", Some("Light"));
        conn.execute(
            "INSERT INTO calibration_set_to_frames (source_id, source_type, calibration_set_id, calibration_type)
             VALUES (?1, 'frame', ?2, 'Flat')",
            rusqlite::params![consumer_light, cal_set_id],
        ).unwrap();

        // Reclassify the MasterFlat → LIGHT.
        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("LIGHT".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[masterflat_id], &edits).unwrap();

        // Calibration set is gone.
        let set_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set WHERE id = ?1",
                [cal_set_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            set_count, 0,
            "the empty MasterFlat calibration_set should have been pruned"
        );

        // Membership row gone.
        let member_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_frames WHERE set_id = ?1",
                [cal_set_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(member_count, 0);

        // Consumer link gone too (via FK cascade).
        let consumer_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_to_frames WHERE calibration_set_id = ?1",
                [cal_set_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            consumer_count, 0,
            "consumer references should cascade-delete with the set"
        );
    }

    #[test]
    fn changing_one_frame_in_multi_member_set_keeps_set_alive() {
        // Non-master calibration set with two darks. Reclassifying ONE of
        // them should remove the membership row but leave the set (and its
        // other member) intact.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let dark_a = insert_frame(&conn, "/x/dark_a.fits", Some("Dark"));
        let dark_b = insert_frame(&conn, "/x/dark_b.fits", Some("Dark"));

        conn.execute(
            "INSERT INTO calibration_set (imagetyp, instrume, gain, binning, exptime, ccd_temp, date)
             VALUES ('Dark', 'CamA', 100.0, '1x1', 60.0, -10.0, '2026-01-01')",
            [],
        ).unwrap();
        let cal_set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        for fid in [dark_a, dark_b] {
            conn.execute(
                "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
                rusqlite::params![cal_set_id, fid],
            )
            .unwrap();
        }

        // Reclassify dark_a → LIGHT.
        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("LIGHT".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[dark_a], &edits).unwrap();

        // Set still exists.
        let set_count: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set WHERE id = ?1",
                [cal_set_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            set_count, 1,
            "set with surviving members must NOT be pruned"
        );

        // dark_b membership intact.
        let surviving_member: i64 = conn
            .query_row(
                "SELECT frame_id FROM calibration_set_frames WHERE set_id = ?1",
                [cal_set_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(surviving_member, dark_b);
    }

    #[test]
    fn imagetyp_master_variant_sets_is_master_flag() {
        // Picking "MasterDark" (or any of its case-insensitive aliases) in
        // the dropdown must store imagetyp='MasterDark' AND is_master=1
        // without the caller having to set is_master separately.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/d.fits", Some("Dark"));

        for input in ["MASTERDARK", "Master Dark", "MasterDark"] {
            // Clear flag between attempts so each iteration has a meaningful
            // before/after.
            conn.execute("UPDATE frames SET is_master = 0 WHERE id = ?1", [frame_id])
                .unwrap();
            let edits = FrameMetadataEdits {
                imagetyp: Some(Some(input.into())),
                ..Default::default()
            };
            bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();

            let (typ, is_master): (String, i64) = conn
                .query_row(
                    "SELECT imagetyp, is_master FROM frames WHERE id = ?1",
                    [frame_id],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .unwrap();
            assert_eq!(
                typ, "MasterDark",
                "input '{}' should normalize to MasterDark",
                input
            );
            assert_eq!(is_master, 1, "input '{}' should set is_master=1", input);
        }
    }

    #[test]
    fn imagetyp_base_variant_clears_is_master_flag() {
        // Picking "Dark" must store is_master=0 even if the row was a master
        // before (demotion via dropdown).
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/d.fits", Some("MasterDark"));
        conn.execute("UPDATE frames SET is_master = 1 WHERE id = ?1", [frame_id])
            .unwrap();

        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("DARK".into())),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();

        let (typ, is_master): (String, i64) = conn
            .query_row(
                "SELECT imagetyp, is_master FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(typ, "Dark");
        assert_eq!(is_master, 0, "is_master must be demoted to 0");
    }

    #[test]
    fn plain_type_text_wins_over_an_explicit_master_flag() {
        // The Set Frame Type dialog once sent `{imagetyp: "DARK", is_master: true}` for a master dark; the type
        // text's derived flag wins, so the row came out a raw dark. Pinned: a caller names a master by its
        // `Master*` type text, never by the flag next to a plain type.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/d.fits", Some("MasterDark"));
        conn.execute("UPDATE frames SET is_master = 1 WHERE id = ?1", [frame_id])
            .unwrap();

        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("DARK".into())),
            is_master: Some(true),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();

        let (typ, is_master): (String, i64) = conn
            .query_row(
                "SELECT imagetyp, is_master FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(typ, "Dark");
        assert_eq!(is_master, 0, "the plain type text decides, not the explicit flag");
    }

    #[test]
    fn imagetyp_derived_master_flag_overrides_explicit_edit() {
        // If a caller passes both imagetyp=MASTERDARK and is_master=false,
        // the imagetyp-derived flag wins so the row stays consistent.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let frame_id = insert_frame(&conn, "/x/d.fits", Some("Dark"));

        let edits = FrameMetadataEdits {
            imagetyp: Some(Some("MasterDark".into())),
            is_master: Some(false),
            ..Default::default()
        };
        bulk_update_frame_metadata(&conn, &[frame_id], &edits).unwrap();

        let (typ, is_master): (String, i64) = conn
            .query_row(
                "SELECT imagetyp, is_master FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!(typ, "MasterDark");
        assert_eq!(is_master, 1, "imagetyp=MasterDark must force is_master=1");
    }

    #[test]
    fn frame_memberships_summary_aggregates_all_three_relations() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let light = insert_frame(&conn, "/x/l.fits", Some("Light"));
        let dark = insert_frame(&conn, "/x/d.fits", Some("Dark"));
        let lonely = insert_frame(&conn, "/x/o.fits", Some("Light"));

        // light → frame_set "M42"
        let session_id = make_session(&conn);
        conn.execute(
            "UPDATE frames_set SET name = 'M42' WHERE id = (SELECT MIN(id) FROM frames_set)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![session_id, light],
        )
        .unwrap();

        // dark → calibration_set member
        conn.execute(
            "INSERT INTO calibration_set (imagetyp, instrume, gain, binning, exptime, ccd_temp, date)
             VALUES ('Dark', 'CamA', 100.0, '1x1', 60.0, -10.0, '2026-01-01')",
            [],
        ).unwrap();
        let cal_set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![cal_set_id, dark],
        )
        .unwrap();

        // light → consumer of cal_set_id (as Dark)
        conn.execute(
            "INSERT INTO calibration_set_to_frames (source_id, source_type, calibration_set_id, calibration_type)
             VALUES (?1, 'frame', ?2, 'Dark')",
            rusqlite::params![light, cal_set_id],
        ).unwrap();

        let summary = get_frame_memberships_summary(&conn, &[light, dark, lonely]).unwrap();

        assert_eq!(summary.frame_count_total, 3);
        // 2 of 3 frames are not in any frame_set (dark, lonely).
        assert_eq!(summary.frame_count_unaffiliated, 2);

        assert_eq!(summary.frame_sets.len(), 1);
        assert_eq!(summary.frame_sets[0].name.as_deref(), Some("M42"));
        assert_eq!(summary.frame_sets[0].selected_count, 1);

        assert_eq!(summary.calibration_set_member.len(), 1);
        assert_eq!(summary.calibration_set_member[0].imagetyp, "Dark");
        assert_eq!(summary.calibration_set_member[0].selected_count, 1);

        assert_eq!(summary.calibration_set_consumer.len(), 1);
        assert_eq!(
            summary.calibration_set_consumer[0]
                .calibration_type
                .as_deref(),
            Some("Dark")
        );
        assert_eq!(summary.calibration_set_consumer[0].selected_count, 1);

        // The dark is a member of the cal set, the light consumes it, and
        // the light belongs to frame_set "M42". So selecting the dark
        // should report "Used in M42 (Dark)".
        assert_eq!(summary.used_in_frame_sets.len(), 1);
        assert_eq!(summary.used_in_frame_sets[0].name.as_deref(), Some("M42"));
        assert_eq!(summary.used_in_frame_sets[0].calibration_type, "Dark");
        assert_eq!(summary.used_in_frame_sets[0].used_for_frame_count, 1);
    }

    #[test]
    fn count_frame_metadata_relations_reports_each_bucket() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let f1 = insert_frame(&conn, "/x/f1.fits", Some("Light"));
        let f2 = insert_frame(&conn, "/x/f2.fits", Some("Dark"));

        // f1: in a session.
        let session_id = make_session(&conn);
        conn.execute(
            "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![session_id, f1],
        )
        .unwrap();

        // f2: member of a calibration set + consumer of one.
        conn.execute(
            "INSERT INTO calibration_set (imagetyp, date) VALUES ('Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        let set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
            rusqlite::params![set_id, f2],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_to_frames (source_id, source_type, calibration_set_id, calibration_type)
             VALUES (?1, 'frame', ?2, 'Dark')",
            rusqlite::params![f2, set_id],
        ).unwrap();

        let rel = count_frame_metadata_relations(&conn, &[f1, f2]).unwrap();
        assert_eq!(rel.calibration_set_member_count, 1);
        assert_eq!(rel.calibration_set_consumer_count, 1);
        assert_eq!(rel.session_member_count, 1);
        assert_eq!(
            rel.affected_frame_count, 2,
            "f1 and f2 are both linked somewhere"
        );
    }

    /// The metadata pane's revert button must be able to clear a user-typed
    /// XPIXSZ back to NULL on frames whose FITS header had no XPIXSZ. This
    /// only works because `FrameMetadataEdits.xpixsz` is `Option<Option<f64>>`
    /// with a custom serde deserializer — a plain `Option<f64>` would collapse
    /// "no edit" and "set to NULL" into the same `None` and silently drop the
    /// clear (no SET clause emitted).
    #[test]
    fn xpixsz_revert_to_null_clears_column() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let id = insert_frame(&conn, "/x/a.fits", Some("Light"));

        // Seed a user-typed value.
        let set_edits = FrameMetadataEdits {
            xpixsz: Some(Some(3.76)),
            ..Default::default()
        };
        let n = bulk_update_frame_metadata(&conn, &[id], &set_edits).unwrap();
        assert_eq!(n, 1, "set xpixsz should update 1 row");
        let stored: Option<f64> = conn
            .query_row("SELECT xpixsz FROM frames WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(stored, Some(3.76), "xpixsz must be set after the edit");

        // Now revert to NULL via Some(None) — the wire JSON {xpixsz: null}.
        let clear_edits = FrameMetadataEdits {
            xpixsz: Some(None),
            ..Default::default()
        };
        let n = bulk_update_frame_metadata(&conn, &[id], &clear_edits).unwrap();
        assert_eq!(n, 1, "clear xpixsz should update 1 row");
        let stored: Option<f64> = conn
            .query_row("SELECT xpixsz FROM frames WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap();
        assert!(stored.is_none(), "xpixsz must be NULL after the revert");

        // Counter-test: `xpixsz: None` (no edit, all other fields also None)
        // must be a no-op — distinguishable from the clear above.
        let conn2 = Connection::open_in_memory().unwrap();
        init_db(&conn2).unwrap();
        let id2 = insert_frame(&conn2, "/x/b.fits", Some("Light"));
        bulk_update_frame_metadata(
            &conn2,
            &[id2],
            &FrameMetadataEdits {
                xpixsz: Some(Some(2.5)),
                ..Default::default()
            },
        )
        .unwrap();
        let no_edit = FrameMetadataEdits::default(); // every field is the outer None
        let n = bulk_update_frame_metadata(&conn2, &[id2], &no_edit).unwrap();
        assert_eq!(n, 0, "default edits (all outer None) must be a no-op");
        let stored: Option<f64> = conn2
            .query_row("SELECT xpixsz FROM frames WHERE id = ?1", [id2], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(
            stored,
            Some(2.5),
            "no-edit must NOT clear the previously-set value"
        );
    }

    /// Wire-format check: confirm the custom serde deserializer distinguishes
    /// the three input shapes the metadata pane round-trips through JSON.
    #[test]
    fn xpixsz_serde_distinguishes_absent_null_value() {
        // Absent: outer None → "no edit".
        let edits: FrameMetadataEdits = serde_json::from_str(r#"{}"#).unwrap();
        assert!(edits.xpixsz.is_none(), "absent key → outer None");
        // null: Some(None) → "clear to NULL".
        let edits: FrameMetadataEdits = serde_json::from_str(r#"{"xpixsz": null}"#).unwrap();
        assert_eq!(edits.xpixsz, Some(None), "null → Some(None)");
        // value: Some(Some(v)) → "set to v".
        let edits: FrameMetadataEdits = serde_json::from_str(r#"{"xpixsz": 3.76}"#).unwrap();
        assert_eq!(edits.xpixsz, Some(Some(3.76)), "value → Some(Some(v))");
    }

    /// The Missing Metadata view leaves out a file the user rejected into the Black Hole: the file itself, and a
    /// file inside a zip that sits in the Black Hole. A scope-filtered read decides Black Hole files by its state.
    #[test]
    fn missing_metadata_view_leaves_out_black_hole_files() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let file_of = |frame_id: i64| -> i64 {
            conn.query_row("SELECT file_id FROM frames WHERE id = ?1", [frame_id], |r| r.get(0))
                .unwrap()
        };

        // Three lights with no OBJECT: one in the catalog, one in the Black Hole, one inside a Black Hole zip.
        let kept = insert_frame(&conn, "/x/kept.fits", Some("Light"));
        let rejected = insert_frame(&conn, "/x/rejected.fits", Some("Light"));
        let zipped = insert_frame(&conn, "/x/pack.zip#entry.fits", Some("Light"));
        conn.execute(
            "INSERT INTO black_hole (file_id, from_where, moved_at, original_path) VALUES (?1, 'test', 'now', 'x')",
            [file_of(rejected)],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO zip_archives (path, size, modified_at, scanned_at)
             VALUES ('/x/pack.zip', 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        let zip_id: i64 = conn
            .query_row("SELECT id FROM zip_archives WHERE path = '/x/pack.zip'", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "UPDATE files SET archive_zip_path = '/x/pack.zip' WHERE id = ?1",
            [file_of(zipped)],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO black_hole_zips (zip_id, from_where, moved_at, original_path) VALUES (?1, 'test', 'now', 'x')",
            [zip_id],
        )
        .unwrap();

        for category in ["object", "all"] {
            let rows = get_frames_with_missing_metadata(&conn, category).unwrap();
            let ids: Vec<Option<i64>> = rows.iter().map(|r| r.frame.id).collect();
            assert_eq!(ids, vec![Some(kept)], "{category}: only the catalog file is listed");
        }
    }

    /// Regression test for the column indices in `missing_metadata_select()` /
    /// `map_missing_metadata_row` / `get_excluded_frames_with_metadata`.
    /// Appending `uuid`/`updated_at` to the shared projection once shifted
    /// `has_duplicate` (45→49) and the trailing `reason`/`excluded_at` columns
    /// (46,47→50,51); appending the three CFA columns shifted them again
    /// (→52 and 53,54). They are now derived from `FILE_FRAME_COLUMNS` rather
    /// than hand-typed, but a mismatch would still be a silent runtime bug,
    /// not a compile error.
    #[test]
    fn missing_metadata_and_excluded_frames_carry_uuid_and_shifted_indices() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // insert_frame leaves `object` NULL, which the "object" category treats
        // as missing metadata for LIGHT frames.
        let frame_id = insert_frame(&conn, "/x/missing_obj.fits", Some("Light"));
        let file_id: i64 = conn
            .query_row(
                "SELECT file_id FROM frames WHERE id = ?1",
                [frame_id],
                |r| r.get(0),
            )
            .unwrap();

        let rows = get_frames_with_missing_metadata(&conn, "object").unwrap();
        assert_eq!(rows.len(), 1, "expected exactly one missing-object row");
        let row = &rows[0];
        assert!(
            row.file.uuid.is_some(),
            "file.uuid must be populated by the identity trigger"
        );
        assert!(
            row.file.updated_at.is_some(),
            "file.updated_at must be populated by the identity trigger"
        );
        assert!(
            row.frame.uuid.is_some(),
            "frame.uuid must be populated by the identity trigger"
        );
        assert!(
            row.frame.updated_at.is_some(),
            "frame.updated_at must be populated by the identity trigger"
        );
        assert!(
            !row.has_duplicate,
            "no duplicate_group_files row exists for this file"
        );
        assert_eq!(row.file.id, Some(file_id));
        assert_eq!(row.frame.id, Some(frame_id));

        // Now exclude the frame and check get_excluded_frames_with_metadata's
        // trailing reason/excluded_at columns land correctly after the shift.
        insert_excluded_frames(&conn, &[(file_id, "test-reason".to_string())]).unwrap();

        let excluded = get_excluded_frames_with_metadata(&conn).unwrap();
        assert_eq!(excluded.len(), 1);
        let ex = &excluded[0];
        assert_eq!(
            ex.reason, "test-reason",
            "reason must read from its shifted index"
        );
        assert!(
            !ex.excluded_at.is_empty(),
            "excluded_at must read from its shifted index"
        );
        assert!(ex.file.uuid.is_some());
        assert!(ex.frame.uuid.is_some());
        assert!(!ex.has_duplicate);
    }
}

/// W2-T11: byte-range path-prefix matching (replaces `LIKE`). Covers the
/// `path_prefix_upper` helper directly, plus the case-exactness and
/// literal-wildcard semantics it's meant to fix at the query call sites.
#[cfg(test)]
mod path_prefix_range_tests {
    use super::*;
    use crate::db::schema::init_db;
    use rusqlite::Connection;

    // -- path_prefix_upper -------------------------------------------------

    #[test]
    fn upper_bound_of_ascii_prefix_is_unchanged_behaviour() {
        // 'x' (U+0078) successor is 'y' (U+0079) — same result the old
        // byte-increment algorithm gave for plain ASCII.
        assert_eq!(path_prefix_upper("/data/x"), Some("/data/y".to_string()));
    }

    #[test]
    fn upper_bound_of_0xbf_terminated_prefix_is_some() {
        // 'ÿ' = U+00FF encodes as bytes [0xC3, 0xBF]. The OLD byte-increment
        // algorithm incremented the trailing 0xBF to 0xC0, a bare
        // continuation byte — invalid UTF-8 — and returned None, silently
        // degrading every one of these queries to an unbounded
        // lower-bound-only match. The char-successor algorithm instead
        // advances the whole scalar value: succ('\u{FF}') = '\u{100}'.
        assert_eq!(
            path_prefix_upper("/data/test\u{ff}"),
            Some("/data/test\u{100}".to_string()),
            "0xBF-class trailing byte must no longer fall back to None"
        );
    }

    #[test]
    fn upper_bound_of_other_0xbf_class_prefixes_is_some_and_byte_ordered() {
        // '¿' = U+00BF (bytes [0xC2, 0xBF]) and Cyrillic 'п' = U+043F (bytes
        // [0xD0, 0xBF]) both end in a 0xBF byte — the same failure class as
        // 'ÿ' above, exercised on two more codepoints named in the finding.
        for prefix in ["\u{bf}", "\u{43f}"] {
            let upper = path_prefix_upper(prefix)
                .unwrap_or_else(|| panic!("expected Some upper bound for {:?}", prefix));
            assert!(
                upper.as_bytes() > prefix.as_bytes(),
                "upper bound {:?} must sort after prefix {:?} under BINARY/memcmp collation",
                upper,
                prefix
            );
        }
    }

    #[test]
    fn upper_bound_skips_the_utf16_surrogate_gap() {
        // U+D7FF is the last scalar value before the surrogate gap
        // (D800..=DFFF, which are not valid `char`s). The successor must
        // jump straight to U+E000, the first scalar value after the gap.
        let prefix = "/data/x\u{d7ff}";
        assert_eq!(
            path_prefix_upper(prefix),
            Some("/data/x\u{e000}".to_string())
        );
    }

    #[test]
    fn upper_bound_carries_into_previous_char_when_last_is_char_max() {
        // char::MAX (U+10FFFF) has no successor scalar value, so the
        // algorithm must drop it and increment the char before it instead —
        // the same "carry" idiom the old byte-based version used for
        // trailing 0xFF bytes.
        let prefix = format!("/data/x{}", char::MAX);
        assert_eq!(
            path_prefix_upper(&prefix),
            Some("/data/y".to_string()),
            "trailing char::MAX must carry into the previous char"
        );
    }

    #[test]
    fn upper_bound_of_empty_prefix_is_none() {
        assert_eq!(path_prefix_upper(""), None);
    }

    #[test]
    fn upper_bound_of_all_char_max_prefix_is_none() {
        // Every char is char::MAX, so the carry runs off the front of the
        // string with nothing left to increment — the one remaining `None`
        // case for a non-empty prefix, unreachable for a real filesystem
        // path but handled defensively (and logged via tracing::warn! at the
        // call site, per the never-swallow-errors rule).
        let prefix: String = std::iter::repeat(char::MAX).take(2).collect();
        assert_eq!(path_prefix_upper(&prefix), None);
    }

    // -- query-level regression: the 0xBF fallback-gap scenario ------------

    #[test]
    fn rename_prefix_ending_in_0xbf_class_char_does_not_unbound_match() {
        // The reviewer's exact scenario. `/data/x\u{ff}` ('ÿ', bytes
        // [0xC3, 0xBF]) is the failure class from the finding: under the OLD
        // byte-increment algorithm, incrementing the trailing 0xBF produced
        // invalid UTF-8 → `path_prefix_upper` returned `None` → the caller
        // fell back to a lower-bound-only filter (`path >= prefix`), which
        // matches every path sorting after the prefix — including sibling
        // directory `/data/x\u{450}` ('ѐ', bytes [0xD1, 0x90], which sorts
        // after 'ÿ' byte-wise since 0xD1 > 0xC3). That would make an
        // unrelated sibling get swept into the rename/delete cascade.
        //
        // With the fixed char-successor algorithm, the upper bound is
        // `/data/x\u{100}` (bytes [..., 0xC4, 0x80]), which correctly
        // excludes the 'ѐ' sibling (0xD1 > 0xC4) while still including
        // everything actually nested under `/data/x\u{ff}`.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        insert_file(&conn, "/data/x\u{ff}/f.fits");
        insert_file(&conn, "/data/x\u{450}/g.fits");

        let n = rename_files_path_prefix(&conn, "/data/x\u{ff}", "/data/RENAMED").unwrap();
        assert_eq!(
            n, 1,
            "only the file under the /data/x\\u{{ff}} prefix should be renamed"
        );

        let mut paths = all_paths(&conn);
        paths.sort();
        assert_eq!(
            paths,
            vec![
                "/data/RENAMED/f.fits".to_string(),
                "/data/x\u{450}/g.fits".to_string(),
            ],
            "the \\u{{450}} sibling must be left untouched, not swept in by an unbounded fallback"
        );
    }

    // -- semantic scenarios (Step 3 of the brief) ---------------------------

    fn insert_file(conn: &Connection, path: &str) {
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES (?1, 'x.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [path],
        )
        .unwrap();
    }

    fn all_paths(conn: &Connection) -> Vec<String> {
        let mut stmt = conn
            .prepare("SELECT path FROM files ORDER BY path")
            .unwrap();
        stmt.query_map([], |r| r.get::<_, String>(0))
            .unwrap()
            .filter_map(|r| r.ok())
            .collect()
    }

    #[test]
    fn dir_rename_prefix_is_case_exact() {
        // Old LIKE was ASCII-case-insensitive by default: `/data/Astro%`
        // would have also matched `/data/astro/y.fits`. The byte-range
        // predicate must not.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        insert_file(&conn, "/data/Astro/x.fits");
        insert_file(&conn, "/data/astro/y.fits");

        let n = rename_files_path_prefix(&conn, "/data/Astro/", "/data/AstroRenamed/").unwrap();
        assert_eq!(n, 1, "only the exact-case row should be renamed");

        assert_eq!(
            all_paths(&conn),
            vec![
                "/data/AstroRenamed/x.fits".to_string(),
                "/data/astro/y.fits".to_string(),
            ]
        );
    }

    #[test]
    fn dir_rename_prefix_treats_underscore_literally() {
        // Old LIKE treats '_' as a single-char wildcard, so the pattern
        // `/data/M31_Ha%` would have also matched `/data/M31XHa/...`. The
        // byte-range predicate must treat '_' as a literal character.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        insert_file(&conn, "/data/M31_Ha/a.fits");
        insert_file(&conn, "/data/M31XHa/b.fits");

        let n = rename_files_path_prefix(&conn, "/data/M31_Ha/", "/data/M31_Ha_renamed/").unwrap();
        assert_eq!(n, 1, "only the literal-underscore row should be renamed");

        assert_eq!(
            all_paths(&conn),
            vec![
                "/data/M31XHa/b.fits".to_string(),
                "/data/M31_Ha_renamed/a.fits".to_string(),
            ]
        );
    }

    #[test]
    fn delete_scan_root_cascade_does_not_cross_match_wildcard_siblings() {
        // Same literal-wildcard hazard as above, exercised through the
        // scan-root delete cascade (site 404) instead of the dir-rename.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/M31_Ha')", [])
            .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        insert_file(&conn, "/data/M31_Ha/a.fits");
        insert_file(&conn, "/data/M31XHa/b.fits");

        delete_scan_root(&conn, root_id).unwrap();

        assert_eq!(
            all_paths(&conn),
            vec!["/data/M31XHa/b.fits".to_string()],
            "only the row under the literal /data/M31_Ha prefix should be deleted"
        );
    }

    // -- separator strictness on the three destructive byte-range sites -----
    // `add_scan_root`'s overlap guard is component-wise (`Path::starts_with`),
    // so two roots sharing a NAME prefix (`/data/M31` + `/data/M31_Ha`) are an
    // ordinary, legal configuration. A range built from the bare root path
    // spans them both, because every character that can follow the name sorts
    // above the separator.

    #[test]
    fn delete_scan_root_does_not_purge_name_prefix_sibling_root() {
        // Without a trailing separator the byte range for /data/M31 is
        // ["/data/M31", "/data/M32"), which CONTAINS the sibling root
        // /data/M31_Ha ('_' 0x5F sorts above '/' 0x2F). The predicate must
        // require the separator so only true descendants are swept.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/M31')", [])
            .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        insert_file(&conn, "/data/M31/a.fits");
        insert_file(&conn, "/data/M31_Ha/b.fits");

        delete_scan_root(&conn, root_id).unwrap();

        assert_eq!(
            all_paths(&conn),
            vec!["/data/M31_Ha/b.fits".to_string()],
            "sibling root sharing the name prefix must survive the cascade"
        );
    }

    #[test]
    fn delete_scan_root_forgets_the_zips_under_it_and_only_those() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/M31')", []).unwrap();
        let root_id: i64 = conn.query_row("SELECT id FROM scan_roots", [], |r| r.get(0)).unwrap();
        for (id, path) in [(1, "/data/M31/a.zip"), (2, "/data/M31/sub/b.zip"), (3, "/data/M31_Ha/c.zip")] {
            conn.execute(
                "INSERT INTO zip_archives (id, path, size, modified_at, frame_entries, scanned_at)
                 VALUES (?1, ?2, 10, 'x', 1, 'x')",
                params![id, path],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO zip_released_entries (zip_id, entry_path) VALUES (?1, 'L.fits')",
                params![id],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO black_hole_zips (zip_id, from_where, moved_at, original_path) VALUES (1, 'files', 'x', '/data/M31/a.zip')",
            [],
        )
        .unwrap();

        delete_scan_root(&conn, root_id).unwrap();

        let zips: Vec<String> = conn
            .prepare("SELECT path FROM zip_archives")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(zips, vec!["/data/M31_Ha/c.zip".to_string()], "the sibling root's zip survives");
        let releases: i64 = conn.query_row("SELECT COUNT(*) FROM zip_released_entries", [], |r| r.get(0)).unwrap();
        assert_eq!(releases, 1, "releases go with their zip");
        let black: i64 = conn.query_row("SELECT COUNT(*) FROM black_hole_zips", [], |r| r.get(0)).unwrap();
        assert_eq!(black, 0);
    }

    #[test]
    fn delete_scan_root_does_not_purge_name_prefix_sibling_root_windows() {
        // Windows arm: range for C:\Astro without separator is
        // ["C:\Astro", "C:\Astrp") — contains C:\Astro_backup. With the
        // separator it is ["C:\Astro\", "C:\Astro]") — excludes it.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('C:\\Astro')", [])
            .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        insert_file(&conn, "C:\\Astro\\a.fits");
        insert_file(&conn, "C:\\Astro_backup\\b.fits");

        delete_scan_root(&conn, root_id).unwrap();

        assert_eq!(
            all_paths(&conn),
            vec!["C:\\Astro_backup\\b.fits".to_string()]
        );
    }

    #[test]
    fn reconcile_unique_camera_leaves_name_prefix_sibling_untouched() {
        // reconcile runs on EVERY scan — pre-fix it suffixes the SIBLING
        // root's frames.instrume and then deletes the sibling's calibration
        // sets via the same broken range.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO scan_roots (path, unique_camera) VALUES ('/data/M31', 1)",
            [],
        )
        .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        insert_file(&conn, "/data/M31/a.fits");
        insert_file(&conn, "/data/M31_Ha/b.fits");
        conn.execute(
            "INSERT INTO frames (file_id, instrume) SELECT id, 'CAM' FROM files",
            [],
        )
        .unwrap();

        reconcile_unique_camera_instrume(&conn, root_id).unwrap();

        let own: String = conn
            .query_row(
                "SELECT fr.instrume FROM frames fr JOIN files f ON fr.file_id = f.id WHERE f.path = '/data/M31/a.fits'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(own, format!("CAM N{root_id}"));
        let sibling: String = conn
            .query_row(
                "SELECT fr.instrume FROM frames fr JOIN files f ON fr.file_id = f.id WHERE f.path = '/data/M31_Ha/b.fits'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            sibling, "CAM",
            "sibling root's frames must not receive the suffix"
        );
    }

    #[test]
    fn delete_calibration_sets_for_root_spares_name_prefix_sibling_sets() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/M31')", [])
            .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        insert_file(&conn, "/data/M31_Ha/dark.fits");
        conn.execute(
            "INSERT INTO frames (file_id) SELECT id FROM files WHERE path = '/data/M31_Ha/dark.fits'",
            [],
        )
        .unwrap();
        let frame_id: i64 = conn
            .query_row("SELECT id FROM frames ORDER BY id DESC LIMIT 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        // Column set mirrors `delete_scan_root_preserves_master_source_lineage`:
        // `imagetyp` + `date` are the table's two NOT NULL columns.
        conn.execute(
            "INSERT INTO calibration_set (imagetyp, date) VALUES ('Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        let set_id: i64 = conn
            .query_row(
                "SELECT id FROM calibration_set ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
            params![set_id, frame_id],
        )
        .unwrap();

        let deleted = delete_calibration_sets_for_root(&conn, root_id).unwrap();

        assert_eq!(deleted, 0, "no set lives under /data/M31");
        let sets: i64 = conn
            .query_row("SELECT COUNT(*) FROM calibration_set", [], |r| r.get(0))
            .unwrap();
        assert_eq!(sets, 1, "sibling's calibration set must survive");
    }

    #[test]
    fn unique_camera_recluster_spares_master_source_lineage() {
        // Regression: `reconcile_unique_camera_instrume` runs on EVERY scan and
        // cascades into `delete_calibration_sets_for_root`. Pre-fix that delete
        // swept in every set holding a frame under the root, master lineage
        // included. Real-world shape: the raw darks sit under the imaging root
        // being toggled, their master sits in the Calibration Library root — so
        // deleting the raw set leaves `master_provenance.source_set_id`
        // (NO ACTION) dangling and the statement aborts with "FOREIGN KEY
        // constraint failed". The whole reconcile runs inside a SavepointGuard,
        // so the instrume rename rolled back with it and EVERY subsequent scan
        // of the root failed identically. An imported master whose own file
        // lives under the root (set 705) had no FK to abort on — it was silently
        // deleted, taking `archive_operations.calibration_set_id`
        // (ON DELETE CASCADE) audit rows with it.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute(
            "INSERT INTO scan_roots (path, unique_camera) VALUES ('/data/lib', 1)",
            [],
        )
        .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();

        // Four files under the root (all get their instrume suffixed) plus the
        // master's own file and a bias member, both OUTSIDE the root.
        for (file_id, frame_id, path) in [
            (900i64, 901i64, "/data/lib/dark_raw.fits"),
            (920, 921, "/data/lib/bias_raw.fits"),
            (930, 931, "/data/lib/light.fits"),
            (950, 951, "/data/lib/imported_master.fits"),
            (910, 911, "/library/master_dark.fits"),
            (940, 941, "/other/bias.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (id, path, filename, size, modified_at, format, created_at)
                 VALUES (?1, ?2, 'x.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
                params![file_id, path],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO frames (id, file_id, instrume) VALUES (?1, ?2, 'CAM')",
                params![frame_id, file_id],
            )
            .unwrap();
        }

        // 700 = raw dark set under the root, superseded by master 701 (outside);
        // 702 = plain raw bias set (no lineage, must still be deleted);
        // 703 = a bias set 705 links to as a sub-calibration, member outside;
        // 705 = an imported master whose own file lives under the root.
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date) VALUES (700, 'Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date, is_master_library)
             VALUES (701, 'MasterDark', '2026-01-01', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date) VALUES (702, 'Bias', '2026-01-01')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date) VALUES (703, 'Bias', '2026-01-01')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date, is_master_library)
             VALUES (705, 'MasterFlat', '2026-01-01', 1)",
            [],
        )
        .unwrap();
        for (set_id, frame_id) in [
            (700i64, 901i64),
            (701, 911),
            (702, 921),
            (703, 941),
            (705, 951),
        ] {
            conn.execute(
                "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
                params![set_id, frame_id],
            )
            .unwrap();
        }
        conn.execute(
            "UPDATE calibration_set SET superseded_by_set_id = 701 WHERE id = 700",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO master_provenance
                (master_set_id, source_set_id, recipe_json, member_frame_uuids, member_hash, created_at)
             VALUES (701, 700, '{}', '[]', 'h', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        // The under-the-root master's own sub-calibration link.
        conn.execute(
            "INSERT INTO calibration_set_to_frames
                (source_id, source_type, calibration_set_id, calibration_type, matched_at)
             VALUES (705, 'calibration_set', 703, 'Bias', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        // A light under the root consuming the master.
        conn.execute(
            "INSERT INTO calibration_set_to_frames
                (source_id, source_type, calibration_set_id, calibration_type, matched_at)
             VALUES (931, 'frame', 701, 'Dark', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        // Archive audit row for the under-the-root master (archive-of-originals).
        conn.execute(
            "INSERT INTO archive_operations
                (id, calibration_set_id, archive_root_path, compression, status, started_at)
             VALUES (800, 705, '/archive', 'stored', 'completed', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        // Pre-fix this returned Err("FOREIGN KEY constraint failed").
        let result = reconcile_unique_camera_instrume(&conn, root_id)
            .expect("reconcile must not trip over master provenance references");

        // The rename committed — the savepoint was not rolled back.
        assert_eq!(
            result.frames_renamed, 4,
            "every frame under the root is renamed"
        );
        let renamed: String = conn
            .query_row("SELECT instrume FROM frames WHERE id = 901", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(renamed, format!("CAM N{root_id}"));

        // Lineage survives; the plain raw set is the only casualty.
        assert_eq!(
            result.calibration_sets_deleted, 1,
            "only the lineage-free set is deleted"
        );
        let surviving: Vec<i64> = {
            let mut stmt = conn
                .prepare("SELECT id FROM calibration_set ORDER BY id")
                .unwrap();
            let rows = stmt.query_map([], |r| r.get(0)).unwrap();
            rows.map(|r| r.unwrap()).collect()
        };
        assert_eq!(
            surviving,
            vec![700, 701, 703, 705],
            "superseded raw set, both masters and the sub-calibration target survive; 702 is deleted"
        );

        // Members of the spared sets are untouched (the cascade never saw them).
        let members: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_frames WHERE set_id IN (700, 705)",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(members, 2, "spared sets keep their member frames");

        // Provenance + archive audit rows survive.
        let prov: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM master_provenance WHERE master_set_id = 701",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(prov, 1, "the provenance row must survive");
        let ops: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM archive_operations WHERE id = 800",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(ops, 1, "the archive audit row must not be CASCADE-dropped");

        // The under-the-root master's sub-calibration link survives — it is only
        // deleted when the master's own id lands in the affected set, which it
        // no longer can.
        let sub_link: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_to_frames
                  WHERE source_type = 'calibration_set' AND source_id = 705",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            sub_link, 1,
            "the master's sub-calibration link must survive"
        );

        // BY DESIGN, unchanged by this fix: the trailing per-frame link cleanup
        // is unconditional on the target set, so a light under the root loses
        // its link to the surviving master too. The reconcile rewrote every
        // frames.instrume under the root, which invalidates every parameter
        // match — the links are re-established by auto-find
        // (`calibration::processor::process_frame_set`), not by the scan's
        // set rebuild, which only re-creates sets.
        let light_link: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set_to_frames
                  WHERE source_type = 'frame' AND source_id = 931",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            light_link, 0,
            "per-frame links under the root are cleared wholesale"
        );
    }

    #[test]
    fn delete_scan_root_preserves_master_source_lineage() {
        // Regression: a scan root holding raw calibration frames that fed a
        // Phase-2 master build must delete cleanly. Once step 2/7 remove the
        // raw frames, the raw set is member-less but still referenced by
        // `master_provenance.source_set_id` (NO ACTION) and its own
        // `superseded_by_set_id` (NO ACTION). The step-9 prune must SPARE it
        // instead of aborting the whole delete with a FOREIGN KEY failure.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Scan root + one raw dark file/frame under it.
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/darks')", [])
            .unwrap();
        let root_id: i64 = conn
            .query_row(
                "SELECT id FROM scan_roots ORDER BY id DESC LIMIT 1",
                [],
                |r| r.get(0),
            )
            .unwrap();
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format, created_at)
             VALUES (900, '/data/darks/dark_0001.fits', 'dark_0001.fits', 0,
                     '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        conn.execute("INSERT INTO frames (id, file_id) VALUES (901, 900)", [])
            .unwrap();

        // Raw set 600 holds that frame; master set 601 (is_master_library=1)
        // supersedes it and carries the provenance anchor back to 600. Note 601
        // is deliberately member-less: without the is_master_library exemption
        // the prune would also try to delete it, which the NO-ACTION
        // `600.superseded_by_set_id → 601` FK would reject too.
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date) VALUES (600, 'Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set (id, imagetyp, date, is_master_library)
             VALUES (601, 'MasterDark', '2026-01-01', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (600, 901)",
            [],
        )
        .unwrap();
        conn.execute(
            "UPDATE calibration_set SET superseded_by_set_id = 601 WHERE id = 600",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO master_provenance
                (master_set_id, source_set_id, recipe_json, member_frame_uuids, member_hash, created_at)
             VALUES (601, 600, '{}', '[]', 'h', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        // Pre-fix this aborted at step 9 with "FOREIGN KEY constraint failed".
        delete_scan_root(&conn, root_id)
            .expect("scan-root delete must not trip over master provenance references");

        // The root's file + frame are gone.
        let files_left: i64 = conn
            .query_row("SELECT COUNT(*) FROM files WHERE id = 900", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(files_left, 0, "the root's file must be deleted");
        let frames_left: i64 = conn
            .query_row("SELECT COUNT(*) FROM frames WHERE id = 901", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(frames_left, 0, "the root's frame must be deleted");

        // Lineage survives as empty shells, provenance intact.
        let raw: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set WHERE id = 600",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(raw, 1, "the superseded raw set shell must survive");
        let master: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM calibration_set WHERE id = 601",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(master, 1, "the master set must survive");
        let prov: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM master_provenance WHERE master_set_id = 601",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(prov, 1, "the provenance row must survive");
    }

    /// The three scan-root-join sites (`find_duplicate_groups` and the two
    /// queries inside `rebuild_duplicate_groups_cache`) were restructured
    /// from a per-row SQL-side `LIKE sr.path || '%'` join into: fetch
    /// eligible roots in Rust, then OR together per-root `[lo, hi)` binds.
    /// Assert result parity against a hand-computed expectation: a duplicate
    /// pair under an eligible root is found; an equally-duplicated pair
    /// under a `find_duplicates = 0` root is not.
    #[test]
    fn scan_root_restructured_queries_match_only_eligible_roots() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data/RootA', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data/RootB', 0)",
            [],
        )
        .unwrap();

        // Duplicate pair under the eligible root.
        for (p, fname) in [
            ("/data/RootA/dup1.fits", "dup1.fits"),
            ("/data/RootA/dup2.fits", "dup2.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                 VALUES (?1, ?2, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', 'HASH1')",
                rusqlite::params![p, fname],
            ).unwrap();
        }
        // Equally-duplicated pair under the non-eligible root — must be excluded.
        for (p, fname) in [
            ("/data/RootB/dup1.fits", "dup1.fits"),
            ("/data/RootB/dup2.fits", "dup2.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                 VALUES (?1, ?2, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', 'HASH2')",
                rusqlite::params![p, fname],
            ).unwrap();
        }

        // Site 1427 (find_duplicate_groups).
        let groups = find_duplicate_groups(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(
            groups.len(),
            1,
            "only the RootA duplicate pair should be found"
        );
        assert_eq!(groups[0].content_hash, "HASH1");
        let mut found_paths = groups[0].file_paths.clone();
        found_paths.sort();
        assert_eq!(
            found_paths,
            vec![
                "/data/RootA/dup1.fits".to_string(),
                "/data/RootA/dup2.fits".to_string()
            ]
        );

        // Sites 1580 + 1614 (rebuild_duplicate_groups_cache, main query + per-group files query).
        let created = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(
            created, 1,
            "cache rebuild should also find exactly the RootA group"
        );
        let cached = get_cached_duplicates(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(cached.len(), 1);
        let mut cached_paths = cached[0].file_paths.clone();
        cached_paths.sort();
        assert_eq!(
            cached_paths,
            vec![
                "/data/RootA/dup1.fits".to_string(),
                "/data/RootA/dup2.fits".to_string()
            ]
        );
    }

    #[test]
    fn scan_root_prefix_predicate_with_no_roots_is_always_false() {
        // Pure-function check: zero roots must produce the always-false
        // fragment with no bind values, not an empty OR-chain (which would
        // be a SQL syntax error) or a fragment that accidentally matches
        // everything.
        let (predicate, values) = scan_root_prefix_predicate("f.path", &[]);
        assert_eq!(predicate, "0");
        assert!(values.is_empty());
    }

    // Step 5 decision (task-1-brief §5): nothing pinned the lax (no-separator)
    // behavior, so `scan_root_prefix_predicate` was made separator-strict —
    // same pattern as the three destructive sites above. Consequence of the
    // old behavior was over-inclusion, not destruction: a name-prefix sibling
    // root with `find_duplicates = 0` used to leak into duplicate detection
    // through the eligible root's byte range.
    #[test]
    fn find_duplicate_groups_excludes_name_prefix_sibling_root() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // /data/M31 is eligible; /data/M31_Ha is NOT (find_duplicates = 0)
        // but shares the name prefix ('_' 0x5F sorts above '/' 0x2F).
        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data/M31', 1)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data/M31_Ha', 0)",
            [],
        )
        .unwrap();

        for (p, fname) in [
            ("/data/M31/dup1.fits", "dup1.fits"),
            ("/data/M31_Ha/dup2.fits", "dup2.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                 VALUES (?1, ?2, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', 'HASH1')",
                rusqlite::params![p, fname],
            ).unwrap();
        }

        let groups = find_duplicate_groups(&conn, DuplicateKey::Content).unwrap();
        assert!(
            groups.is_empty(),
            "the M31_Ha file must not be pulled in through M31's range, so no pair forms"
        );

        let created = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(created, 0, "cache rebuild must likewise find no groups");
    }

    #[test]
    fn scan_root_restructured_queries_match_nothing_when_no_root_is_eligible() {
        // Same duplicate pair as above, but with zero scan_roots rows at
        // all (not even a `find_duplicates = 0` one) — mirrors the original
        // `EXISTS (SELECT 1 FROM scan_roots sr WHERE ...)` being
        // unconditionally false when the table has nothing to match.
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        for (p, fname) in [
            ("/data/Orphan/dup1.fits", "dup1.fits"),
            ("/data/Orphan/dup2.fits", "dup2.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                 VALUES (?1, ?2, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', 'HASH1')",
                rusqlite::params![p, fname],
            ).unwrap();
        }

        let groups = find_duplicate_groups(&conn, DuplicateKey::Content).unwrap();
        assert!(
            groups.is_empty(),
            "no scan root is eligible, so nothing should match"
        );

        let created = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(created, 0, "cache rebuild should likewise find no groups");
    }

    // -- Finding 2: coverage for the two untested migrated sites -----------
    // (`get_files_by_directory` old site 659, `get_files_by_directory_for_camera`
    // old site 766) — same case-exactness / literal-wildcard hazards as the
    // `LIKE`-based sites above, exercised through the user-visible listing
    // queries directly.

    fn insert_file_with_instrume(conn: &Connection, path: &str, instrume: &str) {
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES (?1, 'x.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [path],
        )
        .unwrap();
        let file_id: i64 = conn
            .query_row("SELECT id FROM files WHERE path = ?1", [path], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO frames (file_id, instrume) VALUES (?1, ?2)",
            rusqlite::params![file_id, instrume],
        )
        .unwrap();
    }

    #[test]
    fn get_files_by_directory_is_case_exact_and_wildcard_literal() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        insert_file(&conn, "/data/Astro/a.fits");
        insert_file(&conn, "/data/astro/b.fits");
        insert_file(&conn, "/data/M31_Ha/c.fits");
        insert_file(&conn, "/data/M31XHa/d.fits");

        let astro = get_files_by_directory(&conn, "/data/Astro", None).unwrap();
        assert_eq!(
            astro
                .iter()
                .map(|(f, _)| f.path.clone())
                .collect::<Vec<_>>(),
            vec!["/data/Astro/a.fits".to_string()],
            "case-differing sibling /data/astro must not be swept in"
        );

        let m31 = get_files_by_directory(&conn, "/data/M31_Ha", None).unwrap();
        assert_eq!(
            m31.iter().map(|(f, _)| f.path.clone()).collect::<Vec<_>>(),
            vec!["/data/M31_Ha/c.fits".to_string()],
            "'_' must be treated literally, not as a single-char LIKE wildcard"
        );
    }

    #[test]
    fn get_files_by_directory_for_camera_is_case_exact_and_wildcard_literal() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        insert_file_with_instrume(&conn, "/data/Astro/a.fits", "CamA");
        insert_file_with_instrume(&conn, "/data/astro/b.fits", "CamA");
        insert_file_with_instrume(&conn, "/data/M31_Ha/c.fits", "CamA");
        insert_file_with_instrume(&conn, "/data/M31XHa/d.fits", "CamA");

        let astro = get_files_by_directory_for_camera(&conn, "/data/Astro", "CamA", None).unwrap();
        assert_eq!(
            astro
                .iter()
                .map(|(f, _)| f.path.clone())
                .collect::<Vec<_>>(),
            vec!["/data/Astro/a.fits".to_string()],
            "case-differing sibling /data/astro must not be swept in"
        );

        let m31 = get_files_by_directory_for_camera(&conn, "/data/M31_Ha", "CamA", None).unwrap();
        assert_eq!(
            m31.iter().map(|(f, _)| f.path.clone()).collect::<Vec<_>>(),
            vec!["/data/M31_Ha/c.fits".to_string()],
            "'_' must be treated literally, not as a single-char LIKE wildcard"
        );
    }

    /// Windows-shaped rows listed from a POSIX host: the separator must come
    /// from the DATA (`native_separator_of`), not from the build OS, and the
    /// directory must be trimmed so a drive root (`C:\`) still lists its
    /// direct children instead of building a `C:\\` prefix.
    #[test]
    fn get_files_by_directory_uses_data_separator_and_handles_drive_root() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        for (path, name) in [
            (r"C:\Astro\a.fits", "a.fits"),
            (r"C:\Astro\sub\b.fits", "b.fits"),
            (r"C:\root_level.fits", "root_level.fits"),
        ] {
            // `created_at` is supplied explicitly (like `insert_file_with_instrume`
            // above): the column's SQLite default is not RFC3339, and the row
            // mapper parses it strictly.
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at)
                 VALUES (?1, ?2, 1, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
                rusqlite::params![path, name],
            )
            .unwrap();
        }
        // Direct children only, keyed off the DATA's separator (not the build OS's):
        let in_astro = get_files_by_directory(&conn, r"C:\Astro", None).unwrap();
        assert_eq!(in_astro.len(), 1, "only the direct child, not sub\\b.fits");
        assert_eq!(in_astro[0].0.filename, "a.fits");
        // Drive root with its trailing separator:
        let at_root = get_files_by_directory(&conn, r"C:\", None).unwrap();
        assert_eq!(at_root.len(), 1);
        assert_eq!(at_root[0].0.filename, "root_level.fits");
    }

    /// Duplicate-group scan-root attribution must respect the separator
    /// boundary. `enrich_duplicate_groups` walks the roots longest-first, so
    /// with roots `/data` and `/data/M31x` the bare `starts_with` it used to
    /// do matched `/data/M31x` against `/data/M31xyz/a.fits` and reported the
    /// wrong owning root in the duplicates UI. Driven through
    /// `enrich_duplicate_groups` directly rather than `find_duplicate_groups`
    /// — the latter needs real content hashes, and the helper's own boundary
    /// cases are already pinned in the scanner tests.
    #[test]
    fn duplicate_group_attribution_respects_separator_boundary() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        for root in ["/data", "/data/M31x"] {
            conn.execute(
                "INSERT INTO scan_roots (path, enabled) VALUES (?1, 1)",
                [root],
            )
            .unwrap();
        }
        // The trap file (name-prefix sibling of the deeper root) plus a file
        // genuinely under `/data/M31x`, so the assert proves the boundary is
        // enforced without simply defeating the deeper root everywhere.
        let mut file_ids = Vec::new();
        for path in ["/data/M31xyz/a.fits", "/data/M31x/b.fits"] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at)
                 VALUES (?1, 'dup.fits', 1, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
                [path],
            )
            .unwrap();
            file_ids.push(conn.last_insert_rowid());
        }

        let mut groups = vec![DuplicateGroup {
            id: None,
            size: 1,
            content_hash: "deadbeef".to_string(),
            file_count: 2,
            file_paths: vec![
                "/data/M31xyz/a.fits".to_string(),
                "/data/M31x/b.fits".to_string(),
            ],
            file_ids: file_ids.clone(),
            files: Vec::new(),
            key: None,
        }];
        enrich_duplicate_groups(&conn, &mut groups).unwrap();

        let trap = groups[0]
            .files
            .iter()
            .find(|f| f.path == "/data/M31xyz/a.fits")
            .expect("trap file must be enriched");
        assert_eq!(
            trap.scan_root_path.as_deref(),
            Some("/data"),
            "name-prefix sibling root /data/M31x must not claim /data/M31xyz/a.fits"
        );

        let genuine = groups[0]
            .files
            .iter()
            .find(|f| f.path == "/data/M31x/b.fits")
            .expect("genuine child must be enriched");
        assert_eq!(
            genuine.scan_root_path.as_deref(),
            Some("/data/M31x"),
            "longest-prefix attribution must still win for a true descendant"
        );
    }

    /// A scan root holding more files than SQLITE_MAX_VARIABLE_NUMBER must
    /// still be removable. The delete resolves every file id and every frame id
    /// up front and feeds them to eight `IN (…)` statements; unchunked, such a
    /// root could not be deleted at all ("too many SQL variables"). A real
    /// library root measured 26_150 files — 80% of the 32_766 ceiling.
    #[test]
    fn delete_scan_root_handles_more_files_than_the_sqlite_variable_limit() {
        const FILES: i64 = 33_000;

        let mut conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO scan_roots (id, path) VALUES (1, '/data/Big')",
            [],
        )
        .unwrap();

        let tx = conn.transaction().unwrap();
        {
            let mut file_stmt = tx
                .prepare(
                    "INSERT INTO files (id, path, filename, size, modified_at, format)
                     VALUES (?1, ?2, 'x.fits', 1, '2026-01-01T00:00:00Z', 'FITS')",
                )
                .unwrap();
            let mut frame_stmt = tx
                .prepare("INSERT INTO frames (file_id) VALUES (?1)")
                .unwrap();
            for i in 1..=FILES {
                file_stmt
                    .execute(rusqlite::params![i, format!("/data/Big/f{i}.fits")])
                    .unwrap();
                frame_stmt.execute(rusqlite::params![i]).unwrap();
            }
        }
        tx.commit().unwrap();

        delete_scan_root(&conn, 1).unwrap();

        for (table, label) in [
            ("files", "files"),
            ("frames", "frames"),
            ("scan_roots", "the root row"),
        ] {
            let left: i64 = conn
                .query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
                .unwrap();
            assert_eq!(left, 0, "{label} must be gone after the root is deleted");
        }
    }

    /// A catalog that mirrors the same library across several drives puts far
    /// more than SQLITE_MAX_VARIABLE_NUMBER file ids into one duplicate scan
    /// (a real 114k-file catalog produced 39_366 groups / 111_514 ids). The
    /// enrichment SELECT binds one parameter per id, so an unchunked
    /// `IN (?,?,…)` fails to even prepare with "too many SQL variables" and
    /// the whole Duplicates screen errors out. 34_000 files clears the
    /// bundled 32_766 limit (and the historic 999 one).
    #[test]
    fn enrich_duplicate_groups_chunks_past_the_sqlite_variable_limit() {
        const PAIRS: usize = 17_000;

        let mut conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data', 1)",
            [],
        )
        .unwrap();

        let tx = conn.transaction().unwrap();
        {
            let mut stmt = tx
                .prepare(
                    "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                     VALUES (?1, ?2, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', ?3)",
                )
                .unwrap();
            for i in 0..PAIRS {
                for copy in ["a", "b"] {
                    let filename = format!("dup_{i}.fits");
                    stmt.execute(rusqlite::params![
                        format!("/data/{copy}/{filename}"),
                        filename,
                        format!("HASH{i}"),
                    ])
                    .unwrap();
                }
            }
        }
        tx.commit().unwrap();

        let groups = find_duplicate_groups(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(groups.len(), PAIRS, "every hash must form its own group");
        assert!(
            groups.iter().all(|g| g.files.len() == 2),
            "no group may lose a member at a chunk boundary"
        );
        assert!(
            groups.iter().all(|g| g
                .files
                .iter()
                .all(|f| f.scan_root_path.as_deref() == Some("/data"))),
            "every enriched file keeps its scan-root attribution across chunks"
        );
    }
}

#[cfg(test)]
mod fingerprint_backfill_tests {
    use super::backfill_null_header_fingerprints;
    use crate::db::schema::init_db;
    use crate::fingerprint::compute_header_fingerprint;
    use rusqlite::Connection;

    #[test]
    fn backfill_fills_null_fingerprints_and_is_idempotent() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Seed a files row + a legacy fits_header row with a NULL fingerprint.
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES ('/x/a.fits', 'a.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        let file_id: i64 = conn
            .query_row("SELECT id FROM files LIMIT 1", [], |r| r.get(0))
            .unwrap();
        let header = r#"{"SIMPLE":true,"OBJECT":"M42"}"#;
        conn.execute(
            "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (?1, ?2, NULL)",
            rusqlite::params![file_id, header],
        )
        .unwrap();

        // First pass heals the one NULL row with the canonical fingerprint.
        let n = backfill_null_header_fingerprints(&conn).unwrap();
        assert_eq!(n, 1, "one legacy row should be backfilled");
        let fp: Option<String> = conn
            .query_row(
                "SELECT header_fingerprint FROM fits_header WHERE file_id = ?1",
                [file_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            fp.as_deref(),
            Some(compute_header_fingerprint(header).as_str()),
            "backfilled value must match compute_header_fingerprint",
        );

        // Second pass is a no-op (idempotent).
        let n2 = backfill_null_header_fingerprints(&conn).unwrap();
        assert_eq!(n2, 0, "idempotent: nothing left to backfill");
    }

    #[test]
    fn init_db_self_heals_null_fingerprints_on_relaunch() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        // Seed a legacy NULL-fingerprint header row (as a pre-fingerprint DB would have).
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES ('/x/b.fits', 'b.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        let file_id: i64 = conn
            .query_row("SELECT id FROM files LIMIT 1", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (?1, ?2, NULL)",
            rusqlite::params![file_id, r#"{"SIMPLE":true}"#],
        )
        .unwrap();

        // A subsequent init_db (app relaunch) must self-heal the legacy NULL row.
        init_db(&conn).unwrap();
        let nulls: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM fits_header WHERE header_fingerprint IS NULL",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            nulls, 0,
            "init_db self-heal should leave no NULL fingerprints"
        );
    }
}

/// Coverage for W2-T7 (v0.2.2 hygiene): the three raw `BEGIN`/`COMMIT` sites
/// migrated to `SavepointGuard` — `reconcile_unique_camera_instrume`,
/// `delete_scan_root`, `rebuild_duplicate_groups_cache`. Raw `BEGIN` errors
/// with "cannot start a transaction within a transaction" whenever a
/// transaction is already open on the connection; `SAVEPOINT` doesn't.
#[cfg(test)]
mod savepoint_migration_tests {
    use super::*;
    use crate::db::schema::init_db;
    use rusqlite::Connection;

    // -- category 1: each migrated function nests inside an outer transaction ---

    #[test]
    fn reconcile_unique_camera_instrume_nests_inside_outer_transaction() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute(
            "INSERT INTO scan_roots (path, unique_camera) VALUES ('/data/Root', 1)",
            [],
        )
        .unwrap();
        let root_id: i64 = conn
            .query_row("SELECT id FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES ('/data/Root/a.fits', 'a.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();
        let file_id: i64 = conn
            .query_row("SELECT id FROM files", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO frames (file_id, instrume) VALUES (?1, 'CamA')",
            [file_id],
        )
        .unwrap();

        // Mirrors the real call pattern: scan_directory_parallel (and friends)
        // hold an outer transaction open while calling into per-row helpers.
        let outer = conn.unchecked_transaction().unwrap();
        let result = reconcile_unique_camera_instrume(&conn, root_id);
        result
            .as_ref()
            .expect("SAVEPOINT must nest inside an already-open outer transaction, not error with 'cannot start a transaction within a transaction'");
        outer.commit().unwrap();

        let instrume: String = conn
            .query_row(
                "SELECT instrume FROM frames WHERE file_id = ?1",
                [file_id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            instrume,
            format!("CamA N{}", root_id),
            "the unique-camera suffix must have landed"
        );
    }

    #[test]
    fn delete_scan_root_nests_inside_outer_transaction() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/Root')", [])
            .unwrap();
        let root_id: i64 = conn
            .query_row("SELECT id FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES ('/data/Root/a.fits', 'a.fits', 0, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        let outer = conn.unchecked_transaction().unwrap();
        let result = delete_scan_root(&conn, root_id);
        result
            .as_ref()
            .expect("SAVEPOINT must nest inside an already-open outer transaction, not error with 'cannot start a transaction within a transaction'");
        outer.commit().unwrap();

        let root_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(root_count, 0, "the scan root row must have been deleted");
        let file_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM files", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            file_count, 0,
            "files under the deleted root must have cascaded away"
        );
    }

    #[test]
    fn rebuild_duplicate_groups_cache_nests_inside_outer_transaction() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data/Root', 1)",
            [],
        )
        .unwrap();
        for (p, fname) in [
            ("/data/Root/a.fits", "a.fits"),
            ("/data/Root/b.fits", "b.fits"),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                 VALUES (?1, ?2, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', 'HASH1')",
                rusqlite::params![p, fname],
            )
            .unwrap();
        }

        let outer = conn.unchecked_transaction().unwrap();
        let result = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Content);
        result
            .as_ref()
            .expect("SAVEPOINT must nest inside an already-open outer transaction, not error with 'cannot start a transaction within a transaction'");
        outer.commit().unwrap();

        assert_eq!(
            result.unwrap(),
            1,
            "the one duplicate pair should have produced one cached group"
        );
        let cached = get_cached_duplicates(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(cached.len(), 1);
    }

    // -- category 2: rollback-on-error leaves DB state unchanged ---------------

    /// One hash across two sizes is TWO cached groups, not a constraint
    /// violation.
    ///
    /// Every key groups on `(hash, size)`, so the size is part of the group's
    /// identity — and on the owner's production catalog four header
    /// fingerprints already span two sizes each. Under the shipped
    /// `UNIQUE(hash, hash_type)` the second group's INSERT failed and took the
    /// whole rebuild down with it, leaving the Duplicates view to recompute
    /// from scratch on every open. Pins `UNIQUE(hash, hash_type, size)`.
    #[test]
    fn rebuild_duplicate_groups_cache_keeps_one_hash_across_two_sizes() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/data/Root', 1)",
            [],
        )
        .unwrap();

        // Two duplicate pairs sharing the SAME content_hash but different
        // sizes — two groups by the key's own definition.
        for (p, fname, size) in [
            ("/data/Root/a.fits", "a.fits", 100),
            ("/data/Root/b.fits", "b.fits", 100),
            ("/data/Root/c.fits", "c.fits", 200),
            ("/data/Root/d.fits", "d.fits", 200),
        ] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, created_at, content_hash)
                 VALUES (?1, ?2, ?3, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z', 'SAMEHASH')",
                rusqlite::params![p, fname, size],
            )
            .unwrap();
        }

        let created = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Content)
            .expect("one hash over two sizes must cache as two groups, not violate a constraint");
        assert_eq!(created, 2);

        let mut sizes: Vec<i64> = get_cached_duplicates(&conn, DuplicateKey::Content)
            .unwrap()
            .iter()
            .map(|g| g.size)
            .collect();
        sizes.sort_unstable();
        assert_eq!(sizes, vec![100, 200]);
    }

    #[test]
    fn rebuild_duplicate_groups_cache_rolls_back_partial_writes_on_constraint_violation() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES ('/vol', 1)",
            [],
        )
        .unwrap();

        // Pre-existing cache row (same hash_type the call below will target)
        // so we can prove the guard's rollback restores it after the
        // function's own DELETE-then-INSERT sequence fails partway through.
        conn.execute(
            "INSERT INTO duplicate_groups (hash, hash_type, size, file_count, created_at, updated_at)
             VALUES ('PREEXISTING', 'header', 999, 2, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        // Two header groups whose COMPOSITE cache hashes collide. The header
        // key stores `fingerprint || '|' || filename`, so a fingerprint that
        // itself contains the delimiter can be re-split at the wrong place:
        // ('FP|x', 'y.fits') and ('FP', 'x|y.fits') both render as
        // 'FP|x|y.fits' at the same size, and the second INSERT violates
        // `UNIQUE(hash, hash_type, size)` — failing the function mid-loop,
        // after the savepoint has already performed a real DELETE plus one
        // successful INSERT.
        //
        // Unreachable in production (`compute_header_fingerprint` yields 16
        // hex characters and nothing else), which is why the fingerprints
        // below are hand-written rather than computed. What the test is
        // actually here for is the rollback path: ANY failing INSERT mid-loop
        // must leave the cache exactly as it was.
        for (id, path, fingerprint) in [
            (1i64, "/vol/a/y.fits", "FP|x"),
            (2, "/vol/b/y.fits", "FP|x"),
            (3, "/vol/a/x|y.fits", "FP"),
            (4, "/vol/b/x|y.fits", "FP"),
        ] {
            let filename = path.rsplit('/').next().unwrap();
            conn.execute(
                "INSERT INTO files (id, path, filename, size, modified_at, format, created_at)
                 VALUES (?1, ?2, ?3, 100, '2026-01-01T00:00:00Z', 'FITS', '2026-01-01T00:00:00Z')",
                rusqlite::params![id, path, filename],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO frames (id, file_id, imagetyp, is_master) VALUES (?1, ?1, 'Light', 0)",
                rusqlite::params![id],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO fits_header (file_id, header, header_fingerprint)
                 VALUES (?1, 'HDR', ?2)",
                rusqlite::params![id, fingerprint],
            )
            .unwrap();
        }

        let result = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Header);
        assert!(
            result.is_err(),
            "the crafted composite-hash collision must surface as an Err, not silently succeed"
        );

        let groups: Vec<(String, i64)> = {
            let mut stmt = conn
                .prepare("SELECT hash, size FROM duplicate_groups")
                .unwrap();
            stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))
                .unwrap()
                .filter_map(|r| r.ok())
                .collect()
        };
        assert_eq!(
            groups,
            vec![("PREEXISTING".to_string(), 999)],
            "savepoint rollback must undo the DELETE + partial INSERTs and restore the prior cache state exactly"
        );

        let link_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM duplicate_group_files", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(
            link_count, 0,
            "no duplicate_group_files rows from the failed pass should remain"
        );
    }

    // -- category 3: guard unit test — drop-without-commit vs. commit ----------

    #[test]
    fn savepoint_guard_drop_without_commit_rolls_back() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/Root')", [])
            .unwrap();

        {
            let sp = SavepointGuard::new(&conn, "test_guard_drop").unwrap();
            conn.execute("DELETE FROM scan_roots", []).unwrap();
            let count: i64 = conn
                .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
                .unwrap();
            assert_eq!(
                count, 0,
                "the delete should be visible inside the open savepoint"
            );
            drop(sp); // no commit() — Drop must ROLLBACK TO + RELEASE
        }

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            count, 1,
            "dropping the guard without commit() must roll back the delete"
        );
    }

    #[test]
    fn savepoint_guard_commit_persists() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/Root')", [])
            .unwrap();

        let sp = SavepointGuard::new(&conn, "test_guard_commit").unwrap();
        conn.execute("DELETE FROM scan_roots", []).unwrap();
        sp.commit().unwrap();

        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            count, 0,
            "commit() must persist the delete past the savepoint"
        );
    }

    /// Open a file-backed connection with the same PRAGMAs the app's pool sets.
    /// WAL needs a real file, and the whole point of this test is WAL's
    /// snapshot rules. `busy_timeout` is the caller's choice so the intruder
    /// can fail fast instead of parking the test for five seconds.
    fn open_wal(path: &std::path::Path, busy_ms: u32) -> Connection {
        let conn = Connection::open(path).unwrap();
        conn.execute_batch(&format!(
            "PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = {busy_ms};
             PRAGMA journal_mode = WAL;"
        ))
        .unwrap();
        conn
    }

    /// A guard that opens its own transaction must take the WRITE lock up
    /// front, not on the first write.
    ///
    /// Every big write path here reads before it writes (`delete_scan_root`
    /// resolves 26_150 file ids before its first DELETE). In WAL, a deferred
    /// transaction that reads first and writes later gets SQLITE_BUSY the
    /// instant any other connection commits in between — and `busy_timeout` is
    /// deliberately NOT consulted, because the read snapshot is already stale
    /// and waiting can never fix it. That is how a real "Remove folder" click
    /// died with "database is locked" after 35 ms with a 5 s busy_timeout
    /// configured: the loser of the race must be the OTHER writer, never the
    /// transaction that is already in flight.
    #[test]
    fn guard_takes_the_write_lock_before_the_first_read() {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("guard.db");

        let ours = open_wal(&db_path, 5_000);
        init_db(&ours).unwrap();
        ours.execute("INSERT INTO scan_roots (path) VALUES ('/data/Root')", [])
            .unwrap();
        let intruder = open_wal(&db_path, 100);

        let sp = SavepointGuard::new(&ours, "concurrent_writer").unwrap();
        // Read first — exactly the shape of every delete_* path in this module.
        let _: i64 = ours
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();

        let stolen = intruder.execute("INSERT INTO scan_roots (path) VALUES ('/data/Other')", []);
        assert!(
            stolen.is_err(),
            "the second writer must be the one that backs off; if it commits here \
             our own transaction is left holding a stale snapshot"
        );

        // The write half of our own transaction must go through.
        ours.execute("DELETE FROM scan_roots", []).unwrap();
        sp.commit().unwrap();

        let count: i64 = ours
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0, "our committed delete must be the one that landed");
    }

    /// A nested guard must stay a plain SAVEPOINT: opening a second transaction
    /// on the same connection is an error, and the inner guard's rollback must
    /// not take the outer guard's writes with it. The connection also has to
    /// come back to autocommit, or a pooled connection is returned to the pool
    /// still inside a transaction.
    #[test]
    fn nested_guard_does_not_open_a_second_transaction() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        let outer = SavepointGuard::new(&conn, "outer_guard").unwrap();
        conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/Outer')", [])
            .unwrap();
        {
            let inner = SavepointGuard::new(&conn, "inner_guard").unwrap();
            conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/Inner')", [])
                .unwrap();
            drop(inner);
        }
        let after_inner: i64 = conn
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(
            after_inner, 1,
            "the inner rollback must drop only its own row"
        );

        outer.commit().unwrap();
        assert!(
            conn.is_autocommit(),
            "committing the outermost guard must end the transaction"
        );

        let final_count: i64 = conn
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(final_count, 1);
    }

    /// The rollback path has the same obligation: a guard that is dropped
    /// without `commit()` must leave the connection in autocommit, since it
    /// goes straight back into the pool.
    #[test]
    fn dropped_guard_returns_the_connection_to_autocommit() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();

        {
            let sp = SavepointGuard::new(&conn, "dropped_guard").unwrap();
            conn.execute("INSERT INTO scan_roots (path) VALUES ('/data/Gone')", [])
                .unwrap();
            drop(sp);
        }

        assert!(
            conn.is_autocommit(),
            "a rolled-back guard must not strand an open transaction"
        );
        let count: i64 = conn
            .query_row("SELECT COUNT(*) FROM scan_roots", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0, "the insert must have been rolled back");
    }
}

/// One catalog file matched by its SAMPLING hash — what the transfer dedup
/// responder needs to decide a candidate: the path to (re-)hash, the row's
/// `(size, modified_at)` so the staleness contract
/// ([`crate::duplicates::backfill::disk_matches_row`]) can say whether the row
/// still describes the bytes on disk, and any full hash already banked, so a
/// current row that was confirmed once never has to be read again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SamplingHashMatch {
    pub file_id: i64,
    pub content_hash: String,
    pub path: String,
    pub size: i64,
    /// The stored RFC 3339 text, uncompared — `disk_matches_row` takes it as is.
    pub modified_at: String,
    pub strong_hash: Option<String>,
}

/// Files whose `content_hash` (the SAMPLING xxh3 stored by the scanner) is one
/// of `hashes`. Backs the P2P dedup responder's membership probe: an offered
/// sampling hash present here is a *candidate* duplicate that still needs
/// full-hash confirmation — and the row carries what that confirmation needs
/// (see [`SamplingHashMatch`]).
///
/// The `IN (…)` list is chunked at [`MAX_BIND_PARAMS`] and the per-chunk
/// results are unioned. An empty `hashes` slice runs no
/// query and returns an empty vec. `content_hash` and `path` are both indexed
/// (`idx_files_content_hash`, `idx_files_path`), so each chunk is an index scan.
pub fn find_files_by_content_hashes(
    conn: &Connection,
    hashes: &[String],
) -> Result<Vec<SamplingHashMatch>> {
    let mut out = Vec::new();
    if hashes.is_empty() {
        return Ok(out);
    }
    for chunk in hashes.chunks(MAX_BIND_PARAMS) {
        let placeholders = std::iter::repeat("?")
            .take(chunk.len())
            .collect::<Vec<_>>()
            .join(",");
        let sql = format!(
            "SELECT id, content_hash, path, size, modified_at, strong_hash
             FROM files WHERE content_hash IN ({placeholders})"
        );
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(
            rusqlite::params_from_iter(chunk.iter().map(|s| s.as_str())),
            |row| {
                Ok(SamplingHashMatch {
                    file_id: row.get(0)?,
                    content_hash: row.get(1)?,
                    path: row.get(2)?,
                    size: row.get(3)?,
                    modified_at: row.get(4)?,
                    strong_hash: row.get(5)?,
                })
            },
        )?;
        for r in rows {
            out.push(r?);
        }
    }
    Ok(out)
}

/// Record a file's full-content xxh3 (`package::xxh3_full_file` format) as
/// `files.strong_hash`.
///
/// The one write every full-hash producer shares — the master-hash pass, deep
/// verify, and the three places sync already reads a whole file (manifest
/// build, dedup confirm, ingest). The caller owns the staleness check: bank
/// only into a row `disk_matches_row` accepts (or a row written from the very
/// bytes just hashed), because a fresh-content digest on a stale row would let
/// a later reader trust a hash the scanner never vouched for. Returns the
/// number of rows updated (0 = no such id).
pub fn bank_strong_hash(conn: &Connection, file_id: i64, hash: &str) -> Result<usize> {
    conn.execute(
        "UPDATE files SET strong_hash = ?2 WHERE id = ?1",
        params![file_id, hash],
    )
}

/// Record a file's three-part sampled xxh3 (`duplicates::compute_xxhash`) as
/// `files.content_hash`, only over the row that still describes the sampled
/// bytes.
///
/// The row is checked in the statement's own `WHERE`: its `path`, `size` and
/// `modified_at` must still be the ones the caller saw on the file before AND
/// after the read (a relocate that changed the path refuses the sample), its `content_hash` must be NULL (a value is never
/// overwritten), and it must not be a zip row (a zip entry's identity is its
/// CRC, never a sample of the zip). A scan re-parse that lands between the
/// read and this call changes `modified_at` and nothing is written. Readers
/// take `content_hash` to mean "these bytes": a wrong value would let
/// Duplicates offer a unique file for deletion and sync skip a file. Returns
/// whether a row was written.
pub fn bank_content_hash(
    conn: &Connection,
    file_id: i64,
    path: &str,
    size: i64,
    modified_at: &str,
    hash: &str,
) -> Result<bool> {
    let n = conn.execute(
        "UPDATE files SET content_hash = ?5
          WHERE id = ?1 AND path = ?2 AND size = ?3 AND modified_at = ?4
            AND content_hash IS NULL AND archive_zip_path IS NULL",
        params![file_id, path, size, modified_at, hash],
    )?;
    Ok(n > 0)
}

/// Task 9 (calibration_library scan-root kind) — DB-level coverage for
/// `upsert_scan_root`'s INSERT-only kind semantics and the
/// `count_scan_roots_of_kind` uniqueness-guard helper. The code-level
/// single-library-root enforcement lives in `api::scan_roots::add_scan_root`
/// (no `#[cfg(test)] mod tests` there to append to — see Task 9 brief).
#[cfg(test)]
mod scan_root_kind_tests {
    use crate::db::schema::init_db;
    use rusqlite::Connection;

    #[test]
    fn upsert_scan_root_stores_kind() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        let id =
            crate::db::upsert_scan_root(&conn, "/data/library", "calibration_library").unwrap();
        let kind: String = conn
            .query_row("SELECT kind FROM scan_roots WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(kind, "calibration_library");
        // Upserting an existing path must NOT silently flip its kind.
        let id2 = crate::db::upsert_scan_root(&conn, "/data/library", "normal").unwrap();
        assert_eq!(id, id2);
        let kind: String = conn
            .query_row("SELECT kind FROM scan_roots WHERE id=?1", [id], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(kind, "calibration_library");
    }

    #[test]
    fn only_one_calibration_library_root() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        crate::db::upsert_scan_root(&conn, "/lib/a", "calibration_library").unwrap();
        // The uniqueness check is code-level in api::add_scan_root; expose the
        // count helper it uses and pin it here:
        let n = crate::db::count_scan_roots_of_kind(&conn, "calibration_library").unwrap();
        assert_eq!(n, 1);
    }
}

/// Task 10 (cross-platform path fixes) — `normalize_separators` boundary fold.
#[cfg(test)]
mod normalize_separators_tests {
    use super::normalize_separators;

    #[test]
    fn normalize_separators_is_identity_on_posix() {
        if !cfg!(windows) {
            assert_eq!(
                normalize_separators(r"/data/weird\name/x.fits"),
                r"/data/weird\name/x.fits"
            );
        }
    }

    #[cfg(windows)]
    #[test]
    fn normalize_separators_folds_forward_slashes() {
        assert_eq!(normalize_separators("C:/Astro/Old"), r"C:\Astro\Old");
    }
}

/// OSC/CFA hardening Task 1 — the CFA phase offsets and row order survive a
/// write/read round-trip through the `frames` table.
#[cfg(test)]
mod bayer_column_tests {
    use crate::db::schema::init_db;
    use crate::models::Frame;
    use rusqlite::Connection;

    fn conn_with_file() -> (Connection, i64) {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO files (path, filename, size, format, modified_at)
             VALUES ('/astro/osc_001.fits', 'osc_001.fits', 100, 'FITS', '2026-08-02T00:00:00Z')",
            [],
        )
        .unwrap();
        let file_id = conn.last_insert_rowid();
        (conn, file_id)
    }

    #[test]
    fn insert_frame_round_trips_bayer_offsets_and_roworder() {
        let (conn, file_id) = conn_with_file();

        let frame = Frame {
            file_id,
            bayerpat: Some("RGGB".to_string()),
            xbayroff: Some(1),
            ybayroff: Some(0),
            roworder: Some("TOP-DOWN".to_string()),
            ..Default::default()
        };
        let frame_id = super::insert_frame(&conn, &frame).unwrap();

        let (bayerpat, xbayroff, ybayroff, roworder): (
            Option<String>,
            Option<i64>,
            Option<i64>,
            Option<String>,
        ) = conn
            .query_row(
                "SELECT bayerpat, xbayroff, ybayroff, roworder FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
            )
            .unwrap();

        assert_eq!(bayerpat.as_deref(), Some("RGGB"));
        assert_eq!(xbayroff, Some(1));
        assert_eq!(ybayroff, Some(0));
        assert_eq!(roworder.as_deref(), Some("TOP-DOWN"));
    }

    /// A frame whose header declared no offsets stores SQL NULL, not 0 — the
    /// "unknown phase" state has to survive into the catalog.
    #[test]
    fn insert_frame_keeps_absent_offsets_null() {
        let (conn, file_id) = conn_with_file();

        let frame = Frame {
            file_id,
            bayerpat: Some("RGGB".to_string()),
            ..Default::default()
        };
        let frame_id = super::insert_frame(&conn, &frame).unwrap();

        let (xbayroff, ybayroff, roworder): (Option<i64>, Option<i64>, Option<String>) = conn
            .query_row(
                "SELECT xbayroff, ybayroff, roworder FROM frames WHERE id = ?1",
                [frame_id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .unwrap();

        assert_eq!(xbayroff, None, "absent XBAYROFF must store NULL, not 0");
        assert_eq!(ybayroff, None, "absent YBAYROFF must store NULL, not 0");
        assert_eq!(roworder, None);
    }
}

/// DB-hygiene Task 9 (audit I2) — `sync_missing_files` moved here out of the
/// two duplicated command bodies, where it ran on a raw `BEGIN`/`COMMIT` pair
/// that leaked an open transaction onto the pooled connection whenever a
/// statement mid-pass failed.
#[cfg(test)]
mod sync_missing_files_tests {
    use super::*;
    use rusqlite::Connection;

    fn conn_with_three_files() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        conn.execute("INSERT INTO scan_roots (id, path) VALUES (7, '/t')", [])
            .unwrap();
        for name in ["a", "b", "c"] {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format)
                 VALUES (?1, ?2, 1, '2026-01-01T00:00:00Z', 'FITS')",
                rusqlite::params![format!("/t/{name}.fits"), format!("{name}.fits")],
            )
            .unwrap();
        }
        conn
    }

    #[test]
    fn sync_missing_files_reconciles_and_preserves_ignored() {
        let conn = conn_with_three_files();
        let ids: Vec<i64> = (1..=3).collect();

        // First sync: all three missing.
        sync_missing_files(&conn, 7, &ids).unwrap();
        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM missing_files", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 3);

        // User ignores file 2; file 3 reappears on disk (drops out of the list).
        conn.execute(
            "UPDATE missing_files SET status = 'ignored' WHERE file_id = 2",
            [],
        )
        .unwrap();
        sync_missing_files(&conn, 7, &[1]).unwrap();

        let still: Vec<(i64, String)> = {
            let mut stmt = conn
                .prepare("SELECT file_id, status FROM missing_files ORDER BY file_id")
                .unwrap();
            stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap()
        };
        // 1 stays missing, 2 stays ignored, 3 is gone.
        assert_eq!(
            still,
            vec![(1, "missing".to_string()), (2, "ignored".to_string())]
        );
    }

    /// The point of the move: the reconcile now nests. A raw `BEGIN` (what
    /// both command bodies used to run) errors with "cannot start a
    /// transaction within a transaction" here.
    #[test]
    fn sync_missing_files_nests_inside_outer_transaction() {
        let conn = conn_with_three_files();

        let outer = conn.unchecked_transaction().unwrap();
        sync_missing_files(&conn, 7, &[1, 2])
            .expect("SAVEPOINT must nest inside an already-open outer transaction");
        outer.commit().unwrap();

        let n: i64 = conn
            .query_row("SELECT COUNT(*) FROM missing_files", [], |r| r.get(0))
            .unwrap();
        assert_eq!(n, 2, "the reconcile's writes must survive the outer commit");
    }
}

/// DB-hygiene Task 13 (2026-08-03 audit I6) — a malformed
/// `files.modified_at`/`files.created_at` string must degrade to the UNIX
/// epoch with a `warn!`, not panic every read of that row. `frames.date_obs`
/// was already parsed defensively; these two columns were not.
#[cfg(test)]
mod stored_timestamp_tests {
    use super::parse_stored_ts;
    use chrono::{DateTime, TimeZone, Utc};
    use rusqlite::Connection;

    fn conn_with_malformed_file() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO files (path, filename, size, modified_at, format, created_at)
             VALUES ('/t/x.fits','x.fits',1,'not-a-timestamp','FITS','also-bad')",
            [],
        )
        .unwrap();
        conn
    }

    #[test]
    fn parse_stored_ts_round_trips_valid_and_falls_back_on_garbage() {
        assert_eq!(
            parse_stored_ts("files.modified_at", "2026-01-02T03:04:05Z"),
            Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap()
        );
        // A non-UTC offset still normalizes to UTC, as the old code did.
        assert_eq!(
            parse_stored_ts("files.modified_at", "2026-01-02T05:04:05+02:00"),
            Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap()
        );
        assert_eq!(
            parse_stored_ts("files.modified_at", "not-a-timestamp"),
            DateTime::<Utc>::UNIX_EPOCH
        );
        assert_eq!(
            parse_stored_ts("files.created_at", ""),
            DateTime::<Utc>::UNIX_EPOCH
        );
    }

    #[test]
    fn malformed_stored_timestamp_does_not_panic_reads() {
        let conn = conn_with_malformed_file();

        // Previously: thread panic on DateTime::parse_from_rfc3339(...).unwrap().
        let f = crate::db::get_file_by_path(&conn, "/t/x.fits").unwrap();
        assert_eq!(f.path, "/t/x.fits");
        assert_eq!(f.modified_at, DateTime::<Utc>::UNIX_EPOCH);
        assert_eq!(f.created_at, DateTime::<Utc>::UNIX_EPOCH);
    }

    #[test]
    fn malformed_stored_timestamp_does_not_panic_listings() {
        let conn = conn_with_malformed_file();

        let listed = crate::db::get_files_by_directory(&conn, "/t", None).unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].0.modified_at, DateTime::<Utc>::UNIX_EPOCH);
        assert_eq!(listed[0].0.created_at, DateTime::<Utc>::UNIX_EPOCH);
    }
}

/// Duplicate-detection identity tests (`DuplicateKey`, `find_duplicate_groups`).
#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    /// files + frames + fits_header rows for one duplicate-detection test file.
    /// `header` becomes the stored blob AND drives the fingerprint, so two files
    /// sharing a `header` string share a fingerprint — which is exactly the
    /// production relation between two copies of one exposure.
    fn seed_dup_file(
        conn: &Connection,
        id: i64,
        path: &str,
        modified_at: &str,
        header: &str,
        imagetyp: &str,
        is_master: i64,
    ) {
        let filename = path.rsplit('/').next().unwrap();
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format)
             VALUES (?1, ?2, ?3, 100, ?4, 'FITS')",
            params![id, path, filename, modified_at],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames (id, file_id, imagetyp, is_master) VALUES (?1, ?1, ?2, ?3)",
            params![id, imagetyp, is_master],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (?1, ?2, ?3)",
            params![
                id,
                header,
                crate::fingerprint::compute_header_fingerprint(header)
            ],
        )
        .unwrap();
    }

    /// A scan root that opts into duplicate detection. Every test below needs one:
    /// the query gates on `find_duplicates = 1`.
    fn seed_dup_root(conn: &Connection, path: &str, find_duplicates: i64) {
        conn.execute(
            "INSERT INTO scan_roots (path, find_duplicates) VALUES (?1, ?2)",
            params![path, find_duplicates],
        )
        .unwrap();
    }

    /// Two byte-identical copies of one frame whose mtimes drifted — the shape of
    /// production calibration set 628, where an exFAT hop rounded one copy's mtime
    /// up to the next even whole second. The header key must see one group.
    #[test]
    fn header_key_groups_copies_whose_mtime_drifted() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/flat_0000.fits",
            "2024-10-05T04:21:46+00:00",
            "HDR-A",
            "Flat",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/flat_0000.fits",
            "2024-10-05T04:21:44.307+00:00",
            "HDR-A",
            "Flat",
            0,
        );

        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(groups.len(), 1, "one group expected, got {groups:#?}");
        assert_eq!(groups[0].file_count, 2);
        let mut ids = groups[0].file_ids.clone();
        ids.sort_unstable();
        assert_eq!(ids, vec![1, 2]);
    }

    /// Masters never come back from the header key. Measured 0/30 precision:
    /// `Pane_2_Sii.xisf` and `Pane_2_Ha.xisf` carry byte-identical FITS keywords
    /// (spec §2.4), so grouping them would offer one filter as a copy of another.
    #[test]
    fn header_key_excludes_masters_and_processed_frames() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        // is_master = 1 with a raw imagetyp — the shape a bare imagetyp check
        // would let through (production holds 2 such Darks and 1 Flat).
        seed_dup_file(
            &conn,
            1,
            "/vol/a/m.xisf",
            "2024-01-01T00:00:00+00:00",
            "HDR-M",
            "Dark",
            1,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/m.xisf",
            "2024-01-01T00:00:01+00:00",
            "HDR-M",
            "Dark",
            1,
        );
        // A processed imagetyp with is_master = 0 — the shape a bare is_master
        // check would let through (production holds 245 MasterLight rows).
        seed_dup_file(
            &conn,
            3,
            "/vol/a/p.xisf",
            "2024-01-01T00:00:00+00:00",
            "HDR-P",
            "MasterLight",
            0,
        );
        seed_dup_file(
            &conn,
            4,
            "/vol/b/p.xisf",
            "2024-01-01T00:00:01+00:00",
            "HDR-P",
            "MasterLight",
            0,
        );

        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert!(
            groups.is_empty(),
            "masters must not be offered, got {groups:#?}"
        );
    }

    /// A file the scanner gave no header row, or gave an empty one, is simply not
    /// grouped — a miss, never a false positive. Covers the three scanner branches
    /// that insert no `fits_header` row and sync-ingest's empty row. Without the
    /// `<> ''` guard every header-less file shares one fingerprint (the hash of
    /// the empty string) and they would all group together.
    #[test]
    fn header_key_skips_files_without_a_usable_header() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/x.fits",
            "2024-01-01T00:00:00+00:00",
            "",
            "Light",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/x.fits",
            "2024-01-01T00:00:01+00:00",
            "",
            "Light",
            0,
        );
        // id 3 gets files + frames rows but no fits_header row at all.
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format)
             VALUES (3, '/vol/c/x.fits', 'x.fits', 100, '2024-01-01T00:00:02+00:00', 'FITS')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames (id, file_id, imagetyp, is_master) VALUES (3, 3, 'Light', 0)",
            [],
        )
        .unwrap();

        // The empty-blob rows must not group with each other, and the row with no
        // header at all must not appear.
        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert!(
            groups.is_empty(),
            "unusable headers must not group, got {groups:#?}"
        );
    }

    /// `frames` and `fits_header` have no `UNIQUE(file_id)` — `scanner/mod.rs:1423`
    /// says so and works around it, while three other call sites do a bare INSERT.
    /// A duplicated child row must not fan the join out into a phantom group: ONE
    /// file is never a duplicate of itself.
    #[test]
    fn header_key_survives_a_duplicated_child_row() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/only.fits",
            "2024-01-01T00:00:00+00:00",
            "HDR-A",
            "Light",
            0,
        );
        // A second header row for the same file — permitted by the schema.
        conn.execute(
            "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (1, ?1, ?2)",
            params![
                "HDR-A",
                crate::fingerprint::compute_header_fingerprint("HDR-A")
            ],
        )
        .unwrap();

        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert!(
            groups.is_empty(),
            "a single file must never be its own duplicate, got {groups:#?}"
        );

        // And with a genuine second file, the group is still exactly two files.
        seed_dup_file(
            &conn,
            2,
            "/vol/b/only.fits",
            "2024-01-01T00:00:05+00:00",
            "HDR-A",
            "Light",
            0,
        );
        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(groups.len(), 1);
        assert_eq!(
            groups[0].file_count, 2,
            "fan-out must not inflate the count"
        );
        assert_eq!(groups[0].file_ids.len(), 2);
        assert_eq!(groups[0].file_paths.len(), 2);
    }

    /// The two gates the old key already applied still apply: a black-holed file
    /// leaves its group, and a file outside every `find_duplicates = 1` root is
    /// never considered.
    #[test]
    fn header_key_still_honours_black_hole_and_scan_root_gating() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);
        seed_dup_root(&conn, "/other", 0);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/f.fits",
            "2024-01-01T00:00:00+00:00",
            "HDR-A",
            "Flat",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/f.fits",
            "2024-01-01T00:00:01+00:00",
            "HDR-A",
            "Flat",
            0,
        );
        seed_dup_file(
            &conn,
            3,
            "/other/f.fits",
            "2024-01-01T00:00:02+00:00",
            "HDR-A",
            "Flat",
            0,
        );

        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(groups.len(), 1, "the /other root has find_duplicates = 0");
        assert_eq!(groups[0].file_count, 2);

        conn.execute(
            "INSERT INTO black_hole (file_id, from_where, moved_at, original_path)
             VALUES (2, 'test', '2024-01-01T00:00:00+00:00', '/vol/b/f.fits')",
            [],
        )
        .unwrap();
        assert!(
            find_duplicate_groups(&conn, DuplicateKey::Header)
                .unwrap()
                .is_empty(),
            "one survivor is not a duplicate group"
        );
    }

    /// Owner ruling A (2026-10-28): the files of a zip in the Black Hole are treated like Black Hole files
    /// by every duplicate query, so the group dissolves and a surviving copy is never offered for
    /// deletion against a copy that is only "present". Restoring the zip brings the group back.
    #[test]
    fn duplicate_groups_leave_out_the_files_of_a_black_hole_zip() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);
        seed_dup_file(&conn, 1, "/vol/a/f.fits", "2024-01-01T00:00:00+00:00", "HDR-A", "Flat", 0);
        seed_dup_file(&conn, 2, "/vol/b/f.fits", "2024-01-01T00:00:01+00:00", "HDR-A", "Flat", 0);
        assert_eq!(find_duplicate_groups(&conn, DuplicateKey::Header).unwrap().len(), 1);

        conn.execute(
            "INSERT INTO zip_archives (id, path, size, modified_at, frame_entries, scanned_at)
             VALUES (1, '/vol/b.zip', 10, 'x', 1, 'x')",
            [],
        )
        .unwrap();
        conn.execute("UPDATE files SET archive_zip_path = '/vol/b.zip' WHERE id = 2", []).unwrap();
        let bh = crate::db::add_zip_to_black_hole(&conn, "/vol/b.zip", "files").unwrap();
        assert!(
            find_duplicate_groups(&conn, DuplicateKey::Header).unwrap().is_empty(),
            "one usable copy is not a duplicate group"
        );

        crate::db::restore_zip_from_black_hole(&conn, bh).unwrap();
        assert_eq!(find_duplicate_groups(&conn, DuplicateKey::Header).unwrap().len(), 1);
    }

    /// The cache rebuild and the cached read use the same Black Hole fragment as the live query (r3 spliced
    /// it into both): a rebuild never counts or lists a file of a Black Hole zip, and a cache built BEFORE
    /// the zip was rejected stops serving that file at once, without a rebuild. Restore brings it back.
    #[test]
    fn duplicate_cache_leaves_out_the_files_of_a_black_hole_zip() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);
        seed_dup_file(&conn, 1, "/vol/a/f.fits", "2024-01-01T00:00:00+00:00", "HDR-A", "Flat", 0);
        seed_dup_file(&conn, 2, "/vol/b/f.fits", "2024-01-01T00:00:01+00:00", "HDR-A", "Flat", 0);
        seed_dup_file(&conn, 3, "/vol/c/f.fits", "2024-01-01T00:00:02+00:00", "HDR-A", "Flat", 0);
        conn.execute(
            "INSERT INTO zip_archives (id, path, size, modified_at, frame_entries, scanned_at)
             VALUES (1, '/vol/c.zip', 10, 'x', 1, 'x')",
            [],
        )
        .unwrap();
        conn.execute("UPDATE files SET archive_zip_path = '/vol/c.zip' WHERE id = 3", []).unwrap();
        let key = DuplicateKey::Header;
        let sizes = |conn: &Connection| -> Vec<usize> {
            get_cached_duplicates(conn, key).unwrap().iter().map(|g| g.file_paths.len()).collect()
        };

        // Cache built while nothing is rejected: one group of three.
        assert_eq!(rebuild_duplicate_groups_cache(&conn, key).unwrap(), 1);
        assert_eq!(sizes(&conn), vec![3]);

        // The zip goes to the Black Hole: the stale cache stops serving its file straight away...
        let bh = crate::db::add_zip_to_black_hole(&conn, "/vol/c.zip", "files").unwrap();
        assert_eq!(sizes(&conn), vec![2], "the cached read leaves the zip's file out");
        // ...and a rebuild under the same condition lists two, not three.
        assert_eq!(rebuild_duplicate_groups_cache(&conn, key).unwrap(), 1);
        assert_eq!(sizes(&conn), vec![2], "the rebuild leaves it out too");

        // Only one usable copy of a pair: no group at all, in the rebuild and in the read.
        conn.execute("DELETE FROM files WHERE id = 2", []).unwrap();
        assert_eq!(rebuild_duplicate_groups_cache(&conn, key).unwrap(), 0);
        assert!(get_cached_duplicates(&conn, key).unwrap().is_empty());

        crate::db::restore_zip_from_black_hole(&conn, bh).unwrap();
        assert_eq!(rebuild_duplicate_groups_cache(&conn, key).unwrap(), 1);
        assert_eq!(sizes(&conn), vec![2], "restored: both copies are listed again");
    }

    /// `strong_hash` for one file — what `fill_master_strong_hashes` would have
    /// written after reading the bytes.
    fn set_strong_hash(conn: &Connection, id: i64, hash: &str) {
        conn.execute(
            "UPDATE files SET strong_hash = ?2 WHERE id = ?1",
            params![id, hash],
        )
        .unwrap();
    }

    /// Two masters with the same header (the ERP copies the reference image's
    /// keywords) but different bytes must NOT group; two with the same bytes must.
    /// This is the whole point of the Master key: the header shortlists, the bytes
    /// decide.
    #[test]
    fn master_key_decides_by_bytes_not_by_header() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        // Sii / Ha: identical header, different pixels — must stay apart.
        seed_dup_file(
            &conn,
            1,
            "/vol/a/Pane_2_Sii.xisf",
            "2024-01-01T00:00:00+00:00",
            "HDR-SHARED",
            "MasterLight",
            1,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/a/Pane_2_Ha.xisf",
            "2024-01-01T00:00:01+00:00",
            "HDR-SHARED",
            "MasterLight",
            1,
        );
        set_strong_hash(&conn, 1, "bytes-sii");
        set_strong_hash(&conn, 2, "bytes-ha");

        // A genuine copy of one master in two places — must group.
        seed_dup_file(
            &conn,
            3,
            "/vol/a/masterDark.xisf",
            "2024-01-01T00:00:02+00:00",
            "HDR-DARK",
            "MasterDark",
            1,
        );
        seed_dup_file(
            &conn,
            4,
            "/vol/b/masterDark.xisf",
            "2024-01-01T00:00:03+00:00",
            "HDR-DARK",
            "MasterDark",
            1,
        );
        set_strong_hash(&conn, 3, "bytes-dark");
        set_strong_hash(&conn, 4, "bytes-dark");

        let groups = find_duplicate_groups(&conn, DuplicateKey::Master).unwrap();
        assert_eq!(
            groups.len(),
            1,
            "only the byte-identical pair groups, got {groups:#?}"
        );
        let mut ids = groups[0].file_ids.clone();
        ids.sort_unstable();
        assert_eq!(ids, vec![3, 4]);
    }

    /// A master whose bytes have not been hashed yet simply does not appear. A
    /// missing hash is a miss, never a false positive — and never a NULL-groups-
    /// with-NULL collapse.
    #[test]
    fn master_key_skips_files_with_no_strong_hash() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/m.xisf",
            "2024-01-01T00:00:00+00:00",
            "HDR-M",
            "MasterDark",
            1,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/m.xisf",
            "2024-01-01T00:00:01+00:00",
            "HDR-M",
            "MasterDark",
            1,
        );
        // Neither has a strong_hash; one gets an empty string, which must be
        // rejected just like NULL.
        set_strong_hash(&conn, 2, "");

        assert!(find_duplicate_groups(&conn, DuplicateKey::Master)
            .unwrap()
            .is_empty());
    }

    /// The two keys partition the CLASSIFIED files: a raw sub-frame never
    /// reaches the Master key, and a master never reaches the Header key.
    /// Nothing classified is decided twice, and nothing classified falls
    /// between them.
    ///
    /// Every frame here carries a known `imagetyp`. The unclassified case —
    /// `imagetyp IS NULL`, which under 3VL is rejected by both keys — is the
    /// separate, deliberate gap pinned by
    /// `null_imagetyp_files_are_deliberately_in_neither_key`.
    #[test]
    fn header_and_master_keys_partition_the_catalog() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/raw.fits",
            "2024-01-01T00:00:00+00:00",
            "HDR-R",
            "Light",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/raw.fits",
            "2024-01-01T00:00:01+00:00",
            "HDR-R",
            "Light",
            0,
        );
        set_strong_hash(&conn, 1, "same");
        set_strong_hash(&conn, 2, "same");

        seed_dup_file(
            &conn,
            3,
            "/vol/a/m.xisf",
            "2024-01-01T00:00:02+00:00",
            "HDR-M",
            "MasterDark",
            1,
        );
        seed_dup_file(
            &conn,
            4,
            "/vol/b/m.xisf",
            "2024-01-01T00:00:03+00:00",
            "HDR-M",
            "MasterDark",
            1,
        );
        set_strong_hash(&conn, 3, "same-master");
        set_strong_hash(&conn, 4, "same-master");

        let header = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(header.len(), 1);
        assert_eq!(header[0].file_ids.len(), 2);
        assert!(
            header[0].file_ids.contains(&1),
            "header key owns the raw frames"
        );

        let master = find_duplicate_groups(&conn, DuplicateKey::Master).unwrap();
        assert_eq!(master.len(), 1);
        assert!(
            master[0].file_ids.contains(&3),
            "master key owns the masters"
        );
        assert!(
            !master[0].file_ids.contains(&1),
            "a raw frame must not be decided twice"
        );
    }

    /// A frame the scanner could not classify (`imagetyp IS NULL`) is in
    /// NEITHER key — not the header key, not the master key — even when it is
    /// a perfect duplicate by both identities.
    ///
    /// The mechanism is SQL's three-valued logic: `imagetyp IN (…)` and
    /// `imagetyp NOT IN (…)` BOTH evaluate to NULL against a NULL column, and
    /// `WHERE` keeps only TRUE. So the Header allowlist and the Master
    /// complement reject the row alike, and the two keys partition the
    /// classified files rather than the whole catalog.
    ///
    /// This is the deliberate ruling, not an oversight: excluding an
    /// unclassified file is a fail-safe MISS — never a wrong group, never a
    /// deletion offered on an identity nobody verified. Measured impact on the
    /// owner's production catalog: zero duplicate groups. Content mode has no
    /// eligibility clause at all and still covers these files. Widening either
    /// clause would send every unparsed file into the full-file hash pass for
    /// no measured gain — so this test exists to make such a "fix" fail loudly.
    #[test]
    fn null_imagetyp_files_are_deliberately_in_neither_key() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        // Two byte-identical copies of one unclassified file: same header
        // fingerprint (so the header key WOULD group them) and the same
        // strong hash (so the master key WOULD too), differing only in path.
        seed_dup_file(
            &conn,
            1,
            "/vol/a/mystery.fits",
            "2024-01-01T00:00:00+00:00",
            "HDR-N",
            "Light",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/mystery.fits",
            "2024-01-01T00:00:01+00:00",
            "HDR-N",
            "Light",
            0,
        );
        set_strong_hash(&conn, 1, "same-bytes");
        set_strong_hash(&conn, 2, "same-bytes");

        // Now make them unclassified, exactly as the scanner stores an
        // unrecognized IMAGETYP. `is_master` stays 0, so neither the
        // `is_master = 1` half of the Master clause nor anything else can
        // rescue the row — only the imagetyp comparison is left, and it is
        // NULL on both sides.
        conn.execute("UPDATE frames SET imagetyp = NULL WHERE id IN (1, 2)", [])
            .unwrap();

        // Sanity: the rows really are duplicates by both identities, so an
        // empty result below is the eligibility clause talking and not a
        // broken fixture.
        let paired: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM files f
                 JOIN fits_header fh ON fh.file_id = f.id
                 WHERE f.strong_hash = 'same-bytes'
                   AND fh.header_fingerprint = (
                       SELECT header_fingerprint FROM fits_header WHERE file_id = 1
                   )",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(paired, 2, "fixture: both copies share both identities");

        assert!(
            find_duplicate_groups(&conn, DuplicateKey::Header)
                .unwrap()
                .is_empty(),
            "the header allowlist rejects a NULL imagetyp (3VL)"
        );
        assert!(
            find_duplicate_groups(&conn, DuplicateKey::Master)
                .unwrap()
                .is_empty(),
            "the master complement rejects it too — NOT IN is NULL against NULL"
        );

        // Content mode has no eligibility clause, so it is the escape hatch
        // for anyone who does want these files considered.
        conn.execute(
            "UPDATE files SET content_hash = 'same-bytes' WHERE id IN (1, 2)",
            [],
        )
        .unwrap();
        let content = find_duplicate_groups(&conn, DuplicateKey::Content).unwrap();
        assert_eq!(
            content.len(),
            1,
            "content mode still covers unclassified files"
        );
    }

    /// The scanner rebuilds the master cache on every scan, so `'master'` must
    /// actually survive `duplicate_groups.hash_type`'s CHECK and read back as
    /// the same group the live query finds. It must also leave the header
    /// cache alone — both halves of the default view are cached side by side.
    #[test]
    fn master_cache_round_trips_and_leaves_the_header_cache_alone() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        seed_dup_file(
            &conn,
            1,
            "/vol/a/raw.fits",
            "2024-01-01T00:00:00+00:00",
            "HDR-R",
            "Light",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/b/raw.fits",
            "2024-01-01T00:00:01+00:00",
            "HDR-R",
            "Light",
            0,
        );
        seed_dup_file(
            &conn,
            3,
            "/vol/a/m.xisf",
            "2024-01-01T00:00:02+00:00",
            "HDR-M",
            "MasterDark",
            1,
        );
        seed_dup_file(
            &conn,
            4,
            "/vol/b/m.xisf",
            "2024-01-01T00:00:03+00:00",
            "HDR-M",
            "MasterDark",
            1,
        );
        set_strong_hash(&conn, 3, "bytes-dark");
        set_strong_hash(&conn, 4, "bytes-dark");

        assert_eq!(
            rebuild_duplicate_groups_cache(&conn, DuplicateKey::Header).unwrap(),
            1
        );
        assert_eq!(
            rebuild_duplicate_groups_cache(&conn, DuplicateKey::Master).unwrap(),
            1,
            "'master' must be an accepted hash_type"
        );

        assert!(has_duplicate_cache(&conn, DuplicateKey::Header).unwrap());
        assert!(has_duplicate_cache(&conn, DuplicateKey::Master).unwrap());

        let cached_master = get_cached_duplicates(&conn, DuplicateKey::Master).unwrap();
        assert_eq!(cached_master.len(), 1);
        let mut ids = cached_master[0].file_ids.clone();
        ids.sort_unstable();
        assert_eq!(
            ids,
            vec![3, 4],
            "the cache serves what the live query finds"
        );

        let cached_header = get_cached_duplicates(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(
            cached_header.len(),
            1,
            "the header cache survived untouched"
        );
        assert!(cached_header[0].file_ids.contains(&1));
    }

    /// A processed derivative is NOT a copy of the frame it was made from.
    ///
    /// Verified on the owner's production catalog: a gradient-removal/background-extraction output keeps
    /// `IMAGETYP = 'Light'` and `is_master = 0`, so the eligibility allowlist
    /// admits it, and it carries its source's header verbatim — the ERP
    /// writes processing history into the XISF `comment` attribute and our
    /// parser drops it (spec §2.4 cause 2), so `Lum.xisf` and
    /// `Lum_GradRemoved.xisf` share a fingerprint AND a size while their bytes
    /// differ. Before the filename joined the key, the view offered that pair
    /// for deletion.
    ///
    /// The filename is the signal the header lost, and the cost is stated
    /// plainly by the second half of this test: a renamed true copy is a MISS.
    #[test]
    fn header_key_does_not_group_a_processed_derivative_with_its_source() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        // Source and its gradient-removed output: same header blob, same size,
        // different bytes on disk. Only the name says so.
        seed_dup_file(
            &conn,
            1,
            "/vol/a/Lum.xisf",
            "2024-01-01T00:00:00+00:00",
            "HDR-LUM",
            "Light",
            0,
        );
        seed_dup_file(
            &conn,
            2,
            "/vol/a/Lum_GradRemoved.xisf",
            "2024-01-01T00:10:00+00:00",
            "HDR-LUM",
            "Light",
            0,
        );

        assert!(
            find_duplicate_groups(&conn, DuplicateKey::Header)
                .unwrap()
                .is_empty(),
            "a processed derivative must never be offered as a copy of its source"
        );

        // A real copy of the SOURCE, under its own name, still groups — the
        // derivative stays out of it.
        seed_dup_file(
            &conn,
            3,
            "/vol/b/Lum.xisf",
            "2024-01-01T00:00:02+00:00",
            "HDR-LUM",
            "Light",
            0,
        );
        let groups = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(groups.len(), 1, "the true copy still groups, got {groups:#?}");
        let mut ids = groups[0].file_ids.clone();
        ids.sort_unstable();
        assert_eq!(ids, vec![1, 3], "the derivative must not join the group");
    }

    /// Two name-groups sharing one (fingerprint, size) must round-trip through
    /// the cache as two distinct groups.
    ///
    /// `duplicate_groups` is unique on `(hash, hash_type, size)`, so the
    /// rebuild stores a composite `fingerprint || '|' || filename` for the
    /// header key. Without it the second group's INSERT collides and the whole
    /// rebuild fails; with a shared row, the two name-groups would be served
    /// merged — the very pair `group_extra` exists to keep apart.
    #[test]
    fn header_cache_keeps_two_name_groups_of_one_fingerprint_apart() {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        seed_dup_root(&conn, "/vol", 1);

        for (id, path) in [
            (1i64, "/vol/a/Lum.xisf"),
            (2, "/vol/b/Lum.xisf"),
            (3, "/vol/a/Lum_GradRemoved.xisf"),
            (4, "/vol/b/Lum_GradRemoved.xisf"),
        ] {
            seed_dup_file(
                &conn,
                id,
                path,
                "2024-01-01T00:00:00+00:00",
                "HDR-LUM",
                "Light",
                0,
            );
        }

        let created = rebuild_duplicate_groups_cache(&conn, DuplicateKey::Header)
            .expect("two name-groups of one fingerprint must both cache");
        assert_eq!(created, 2);

        let cached = get_cached_duplicates(&conn, DuplicateKey::Header).unwrap();
        assert_eq!(cached.len(), 2, "got {cached:#?}");
        let mut members: Vec<Vec<i64>> = cached
            .iter()
            .map(|g| {
                let mut ids = g.file_ids.clone();
                ids.sort_unstable();
                ids
            })
            .collect();
        members.sort();
        assert_eq!(
            members,
            vec![vec![1, 2], vec![3, 4]],
            "each cached group holds only its own name"
        );
        assert_eq!(
            cached.iter().filter(|g| g.file_count == 2).count(),
            2,
            "neither group may collect the other's files"
        );

        // The live path must report the SAME `content_hash` as the cache. A
        // live group has `id: None`, so the frontend identifies it by
        // `hash:${content_hash}:${size}` (`keepRules.ts::groupKey`): a bare
        // fingerprint here would collapse these two name-groups onto one key
        // and let one group's keep plan overwrite the other's. This is the
        // path the FIRST Duplicates open after an upgrade takes — the cache
        // migration has just dropped the tables.
        let live = find_duplicate_groups(&conn, DuplicateKey::Header).unwrap();
        let fingerprint = crate::fingerprint::compute_header_fingerprint("HDR-LUM");
        let identity = |groups: &[DuplicateGroup]| {
            let mut rows: Vec<(String, Vec<i64>)> = groups
                .iter()
                .map(|g| {
                    let mut ids = g.file_ids.clone();
                    ids.sort_unstable();
                    (g.content_hash.clone(), ids)
                })
                .collect();
            rows.sort();
            rows
        };
        assert_eq!(
            identity(&live),
            identity(&cached),
            "live and cached groups must agree on (content_hash, file_ids)"
        );
        assert_eq!(
            identity(&live),
            vec![
                (format!("{fingerprint}|Lum.xisf"), vec![1, 2]),
                (format!("{fingerprint}|Lum_GradRemoved.xisf"), vec![3, 4]),
            ],
            "the header key's content_hash is the composite fingerprint|filename"
        );
        assert_ne!(
            live[0].content_hash, live[1].content_hash,
            "the two name-groups must carry DISTINCT content_hash values"
        );
    }
}

#[cfg(test)]
mod frames_set_listing_tests {
    use super::*;
    use crate::db::schema::init_db;
    use rusqlite::Connection;

    /// A set whose members are gone shows 0 frames AND no exposure: the
    /// listing sums the members it counts, never the stored aggregate a
    /// removal path did not refresh. Real case 2026-10-25: "LDN 621" and
    /// "Unlocated Frames M4" kept 6120 s / 8820 s after their frames were
    /// re-ingested under new ids into another set.
    #[test]
    fn listing_exposure_follows_the_members_not_the_stored_aggregate() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO frames_set (id, name, total_exp_time) VALUES (1, 'emptied', 6120.0)",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames_set (id, name, total_exp_time) VALUES (2, 'live', 6120.0)",
            [],
        )
        .unwrap();
        for set in [1, 2] {
            conn.execute(
                "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
                 VALUES (?1, '2025-06-28T23:00:00Z', '2025-06-29T02:00:00Z')",
                [set],
            )
            .unwrap();
            let night = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'Cam')",
                [night],
            )
            .unwrap();
        }
        // Set 2 keeps two 180 s lights; set 1's session is empty.
        let session_2: i64 = conn
            .query_row(
                "SELECT s.id FROM sessions s JOIN imaging_nights n ON n.id = s.imaging_night_id
                 WHERE n.frames_set_id = 2",
                [],
                |r| r.get(0),
            )
            .unwrap();
        for i in 0..2 {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format)
                 VALUES (?1, 'l.fits', 0, '2025-06-29T00:00:00Z', 'FITS')",
                [format!("/l/{i}.fits")],
            )
            .unwrap();
            let file_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO frames (file_id, imagetyp, exptime) VALUES (?1, 'Light', 180.0)",
                [file_id],
            )
            .unwrap();
            let frame_id = conn.last_insert_rowid();
            conn.execute(
                "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
                [session_2, frame_id],
            )
            .unwrap();
        }

        let sets = get_frames_sets_by_project(&conn, 1).unwrap();
        let by_id = |id: i64| sets.iter().find(|(s, _)| s.id == Some(id)).unwrap();
        let (emptied, emptied_count) = by_id(1);
        assert_eq!(*emptied_count, 0);
        assert_eq!(emptied.total_exp_time, None, "no members, no exposure");
        let (live, live_count) = by_id(2);
        assert_eq!(*live_count, 2);
        assert_eq!(live.total_exp_time, Some(360.0), "the members' sum, not the stored 6120");
    }

    /// The zip chip of the Objects page: a member counts when its file row has a zip marker; a zip frame
    /// the Black Hole excludes is not counted (the same rule as the member count beside it).
    #[test]
    fn zip_member_counts_cover_zip_resident_members_outside_the_black_hole() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO frames_set (id, name) VALUES (1, 'set')", []).unwrap();
        conn.execute(
            "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
             VALUES (1, '2025-06-28T23:00:00Z', '2025-06-29T02:00:00Z')",
            [],
        )
        .unwrap();
        let night = conn.last_insert_rowid();
        conn.execute("INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'Cam')", [night]).unwrap();
        let session = conn.last_insert_rowid();
        // Three lights: one on disk, two in a zip; one of the zip lights is in the Black Hole.
        let mut file_ids = Vec::new();
        for i in 0..3 {
            let zip = if i == 0 { None } else { Some("/z/night.zip") };
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format, archive_zip_path, archive_path_in_zip)
                 VALUES (?1, 'l.fits', 0, '2025-06-29T00:00:00Z', 'FITS', ?2, ?3)",
                rusqlite::params![format!("/z/{i}.fits"), zip, zip.map(|_| format!("L/{i}.fits"))],
            )
            .unwrap();
            let file_id = conn.last_insert_rowid();
            conn.execute("INSERT INTO frames (file_id, imagetyp, exptime) VALUES (?1, 'Light', 180.0)", [file_id])
                .unwrap();
            let frame_id = conn.last_insert_rowid();
            conn.execute("INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)", [session, frame_id])
                .unwrap();
            file_ids.push(file_id);
        }
        let counts = get_frames_set_zip_member_counts(&conn).unwrap();
        assert_eq!(counts.get(&1), Some(&2));
        conn.execute(
            "INSERT INTO black_hole (file_id, from_where, moved_at, original_path) VALUES (?1, 'test', '2025-06-30T00:00:00Z', '/z/2.fits')",
            [file_ids[2]],
        )
        .unwrap();
        let counts = get_frames_set_zip_member_counts(&conn).unwrap();
        assert_eq!(counts.get(&1), Some(&1), "a Black Hole frame is not counted");
        let sets = get_frames_sets_by_project(&conn, 1).unwrap();
        assert_eq!(sets[0].1, 2, "the member count agrees: one disk frame + one zip frame");
    }

    /// A light in the Black Hole is a rejected light: the frame-set listing neither counts it nor sums its
    /// hours, like stacking and export. Restoring it brings it back.
    #[test]
    fn a_blackholed_light_is_not_counted_or_summed_by_the_listing() {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn.execute("INSERT INTO frames_set (id, name) VALUES (1, 'set')", []).unwrap();
        conn.execute(
            "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
             VALUES (1, '2025-06-28T23:00:00Z', '2025-06-29T02:00:00Z')",
            [],
        )
        .unwrap();
        let night = conn.last_insert_rowid();
        conn.execute("INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'Cam')", [night]).unwrap();
        let session = conn.last_insert_rowid();
        let mut file_ids = Vec::new();
        for i in 0..3 {
            conn.execute(
                "INSERT INTO files (path, filename, size, modified_at, format)
                 VALUES (?1, 'l.fits', 0, '2025-06-29T00:00:00Z', 'FITS')",
                [format!("/l/{i}.fits")],
            )
            .unwrap();
            let file_id = conn.last_insert_rowid();
            conn.execute("INSERT INTO frames (file_id, imagetyp, exptime) VALUES (?1, 'Light', 300.0)", [file_id])
                .unwrap();
            let frame_id = conn.last_insert_rowid();
            conn.execute("INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)", [session, frame_id])
                .unwrap();
            file_ids.push(file_id);
        }
        for file_id in &file_ids[1..] {
            conn.execute(
                "INSERT INTO black_hole (file_id, from_where, moved_at, original_path)
                 VALUES (?1, 'test', '2025-06-30T00:00:00Z', '/test')",
                [file_id],
            )
            .unwrap();
        }
        let (set, count) = &get_frames_sets_by_project(&conn, 1).unwrap()[0];
        assert_eq!(*count, 1);
        assert_eq!(set.total_exp_time, Some(300.0));

        conn.execute("DELETE FROM black_hole", []).unwrap();
        let (set, count) = &get_frames_sets_by_project(&conn, 1).unwrap()[0];
        assert_eq!((*count, set.total_exp_time), (3, Some(900.0)));
    }
}

/// [`frame_is_used_copy_sql`]: one used copy per raw frame within a set.
#[cfg(test)]
mod used_copy_tests {
    use super::*;
    use crate::db::init_db;

    /// A set with one night and one session; returns the session id.
    fn set(conn: &Connection, id: i64) -> i64 {
        conn.execute("INSERT INTO frames_set (id, name) VALUES (?1, 'set')", [id]).unwrap();
        conn.execute(
            "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
             VALUES (?1, '2025-06-28T23:00:00Z', '2025-06-29T02:00:00Z')",
            [id],
        )
        .unwrap();
        let night = conn.last_insert_rowid();
        conn.execute("INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'Cam')", [night]).unwrap();
        conn.last_insert_rowid()
    }

    /// A 180 s light (file id = frame id = `id`) in `session` with the given header identity.
    fn light(conn: &Connection, session: i64, id: i64, filename: &str, fingerprint: &str, zip: bool) {
        let zip_path = zip.then_some("/z/night.zip");
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format, archive_zip_path, archive_path_in_zip)
             VALUES (?1, ?2, ?3, 100, '2025-06-29T00:00:00Z', 'FITS', ?4, ?5)",
            params![id, format!("/l/{id}/{filename}"), filename, zip_path, zip_path.map(|_| filename.to_string())],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO frames (id, file_id, imagetyp, exptime) VALUES (?1, ?1, 'Light', 180.0)",
            [id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (?1, 'SIMPLE = T', ?2)",
            params![id, fingerprint],
        )
        .unwrap();
        conn.execute("INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)", [session, id]).unwrap();
    }

    /// The set's members the fragment keeps, by frame id.
    fn used(conn: &Connection, set_id: i64) -> Vec<i64> {
        let mut stmt = conn
            .prepare(&format!(
                "SELECT DISTINCT f.id FROM frames f
                 JOIN session_members sm ON sm.frame_id = f.id
                 JOIN sessions s ON s.id = sm.session_id
                 JOIN imaging_nights n ON n.id = s.imaging_night_id
                 WHERE n.frames_set_id = ?1 AND {}
                 ORDER BY f.id",
                frame_is_used_copy_sql("n.frames_set_id")
            ))
            .unwrap();
        stmt.query_map([set_id], |r| r.get(0)).unwrap().collect::<rusqlite::Result<Vec<i64>>>().unwrap()
    }

    fn mark_missing(conn: &Connection, file_id: i64) {
        conn.execute(
            "INSERT OR IGNORE INTO scan_roots (id, path) VALUES (1, '/l')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO missing_files (file_id, scan_root_id, detected_at, last_checked_at)
             VALUES (?1, 1, '2025-07-01T00:00:00Z', '2025-07-01T00:00:00Z')",
            [file_id],
        )
        .unwrap();
    }

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        conn
    }

    /// Set 271 on the dev catalog: every frame once on disk and once in a zip. The set counts each
    /// frame once, sums its hours once, reports the zip copies as duplicates and none as "in zip".
    #[test]
    fn a_disk_copy_and_a_zip_copy_count_once_and_the_disk_copy_is_used() {
        let conn = db();
        let s = set(&conn, 1);
        light(&conn, s, 1, "a.fit", "fpa", false);
        light(&conn, s, 2, "b.fit", "fpb", false);
        light(&conn, s, 3, "a.fit", "fpa", true);
        light(&conn, s, 4, "b.fit", "fpb", true);
        assert_eq!(used(&conn, 1), vec![1, 2]);

        let sets = get_frames_sets_by_project(&conn, 1).unwrap();
        assert_eq!(sets[0].1, 2, "two frames, not four");
        assert_eq!(sets[0].0.total_exp_time, Some(360.0), "hours summed once");
        assert_eq!(get_frames_set_duplicate_counts(&conn).unwrap().get(&1), Some(&2));
        assert_eq!(get_frames_set_zip_member_counts(&conn).unwrap().get(&1), None, "the used copies are on disk");
    }

    /// Disk before zip, then present before missing, then the lowest id.
    #[test]
    fn the_used_copy_is_disk_then_present_then_lowest_id() {
        let conn = db();
        let s = set(&conn, 1);
        // Two disk copies: the lower id.
        light(&conn, s, 10, "a.fit", "fpa", false);
        light(&conn, s, 11, "a.fit", "fpa", false);
        // Two disk copies, the lower id missing: the present one.
        light(&conn, s, 20, "b.fit", "fpb", false);
        light(&conn, s, 21, "b.fit", "fpb", false);
        mark_missing(&conn, 20);
        // A missing disk copy and a present zip copy: still the disk copy.
        light(&conn, s, 30, "c.fit", "fpc", true);
        light(&conn, s, 31, "c.fit", "fpc", false);
        mark_missing(&conn, 31);
        assert_eq!(used(&conn, 1), vec![10, 21, 31]);
    }

    /// A copy in the Black Hole never displaces the other copy; restoring it takes its place back.
    #[test]
    fn a_blackholed_copy_does_not_displace_the_other_one() {
        let conn = db();
        let s = set(&conn, 1);
        light(&conn, s, 1, "a.fit", "fpa", false);
        light(&conn, s, 2, "a.fit", "fpa", true);
        crate::db::add_to_black_hole(&conn, 1, "light", "/l/1/a.fit").unwrap();
        assert_eq!(used(&conn, 1), vec![1, 2], "the zip copy is used; the blackholed one is left to its own rule");
        let sets = get_frames_sets_by_project(&conn, 1).unwrap();
        assert_eq!(sets[0].1, 1);
        assert_eq!(get_frames_set_duplicate_counts(&conn).unwrap().get(&1), None);
        crate::db::remove_from_black_hole(&conn, 1).unwrap();
        assert_eq!(used(&conn, 1), vec![1]);
    }

    /// Only the Duplicates page's header identity pairs two rows: another filename (a processed
    /// derivative keeps its source's header), a master, or an empty header is a frame of its own.
    #[test]
    fn only_the_header_identity_pairs_two_rows() {
        let conn = db();
        let s = set(&conn, 1);
        light(&conn, s, 1, "a.fit", "fpa", false);
        light(&conn, s, 2, "a_processed.fit", "fpa", false);
        light(&conn, s, 3, "m.fit", "fpm", false);
        light(&conn, s, 4, "m.fit", "fpm", false);
        conn.execute("UPDATE frames SET is_master = 1 WHERE id IN (3, 4)", []).unwrap();
        light(&conn, s, 5, "e.fit", "fpe", false);
        light(&conn, s, 6, "e.fit", "fpe", false);
        conn.execute("UPDATE fits_header SET header = '' WHERE file_id IN (5, 6)", []).unwrap();
        light(&conn, s, 7, "z.fit", "fpz", false);
        light(&conn, s, 8, "z.fit", "fpz", false);
        conn.execute("UPDATE files SET size = 200 WHERE id = 8", []).unwrap();
        assert_eq!(used(&conn, 1), vec![1, 2, 3, 4, 5, 6, 7, 8]);
    }

    /// Copies held by two different sets are each used in their own set.
    #[test]
    fn copies_in_two_sets_are_each_used_in_their_own_set() {
        let conn = db();
        let s1 = set(&conn, 1);
        let s2 = set(&conn, 2);
        light(&conn, s1, 1, "a.fit", "fpa", false);
        light(&conn, s2, 2, "a.fit", "fpa", true);
        assert_eq!(used(&conn, 1), vec![1]);
        assert_eq!(used(&conn, 2), vec![2]);
        assert!(get_frames_set_duplicate_counts(&conn).unwrap().is_empty());
    }
}

#[cfg(test)]
mod bank_content_hash_tests {
    use super::bank_content_hash;
    use rusqlite::Connection;

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        crate::db::schema::init_db(&conn).unwrap();
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format)
             VALUES (1, '/t/a.fits', 'a.fits', 100, '2026-01-01T00:00:00+00:00', 'FITS')",
            [],
        )
        .unwrap();
        conn
    }

    fn hash_of(conn: &Connection, id: i64) -> Option<String> {
        conn.query_row("SELECT content_hash FROM files WHERE id = ?1", [id], |r| r.get(0))
            .unwrap()
    }

    #[test]
    fn bank_content_hash_writes_only_over_a_matching_null_row() {
        let conn = db();
        let t = "2026-01-01T00:00:00+00:00";
        const P: &str = "/t/a.fits";

        // A size or a time that is not the row's writes nothing.
        assert!(!bank_content_hash(&conn, 1, P, 101, t, "h0").unwrap());
        assert!(!bank_content_hash(&conn, 1, P, 100, "2026-01-01T00:00:01+00:00", "h0").unwrap());
        assert_eq!(hash_of(&conn, 1), None);

        // The matching NULL row takes it, once.
        assert!(bank_content_hash(&conn, 1, P, 100, t, "h1").unwrap());
        assert_eq!(hash_of(&conn, 1).as_deref(), Some("h1"));

        // Never over a value.
        assert!(!bank_content_hash(&conn, 1, P, 100, t, "h2").unwrap());
        assert_eq!(hash_of(&conn, 1).as_deref(), Some("h1"));

        // A re-parse-like UPDATE of the time (and a cleared hash) refuses the
        // sample read under the old time.
        conn.execute(
            "UPDATE files SET modified_at = '2026-01-02T00:00:00+00:00', content_hash = NULL WHERE id = 1",
            [],
        )
        .unwrap();
        assert!(!bank_content_hash(&conn, 1, P, 100, t, "h3").unwrap());
        assert_eq!(hash_of(&conn, 1), None);
        assert!(bank_content_hash(&conn, 1, P, 100, "2026-01-02T00:00:00+00:00", "h4").unwrap());

        // Not after a relocate that changed the path.
        conn.execute(
            "UPDATE files SET path = '/t/moved/a.fits', content_hash = NULL WHERE id = 1",
            [],
        )
        .unwrap();
        assert!(!bank_content_hash(&conn, 1, P, 100, "2026-01-02T00:00:00+00:00", "h4b").unwrap());
        assert_eq!(hash_of(&conn, 1), None);
        assert!(bank_content_hash(&conn, 1, "/t/moved/a.fits", 100, "2026-01-02T00:00:00+00:00", "h4c").unwrap());

        // Not a zip row.
        conn.execute(
            "INSERT INTO files (id, path, filename, size, modified_at, format, archive_zip_path, archive_path_in_zip)
             VALUES (2, '/t/z/b.fits', 'b.fits', 50, '2026-01-01T00:00:00+00:00', 'FITS', '/t/z.zip', 'b.fits')",
            [],
        )
        .unwrap();
        assert!(!bank_content_hash(&conn, 2, "/t/z/b.fits", 50, t, "h5").unwrap());
        assert_eq!(hash_of(&conn, 2), None);

        // No such id.
        assert!(!bank_content_hash(&conn, 99, P, 100, t, "h6").unwrap());
    }
}

/// Issue #29: every function here takes a list that grows with the catalog.
/// Each test runs on a connection whose bound-parameter limit is lowered to 999
/// (`test_support::lower_variable_limit`), seeds more rows than that, and
/// asserts the exact answer the one-statement form would give. Unchunked, each
/// fails with "too many SQL variables".
#[cfg(test)]
mod variable_limit_tests {
    use super::*;
    use crate::db::schema::init_db;
    use crate::db::test_support::{lower_variable_limit, seed_frames};
    use crate::models::FrameMetadataEdits;
    use rusqlite::Connection;

    /// More ids than the lowered limit (999), not a multiple of the chunk (900).
    const N: usize = 1_500;

    fn limited_conn() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        init_db(&conn).unwrap();
        lower_variable_limit(&conn);
        conn
    }

    fn count(conn: &Connection, sql: &str) -> i64 {
        conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    /// One frame set / night / session; returns the session id.
    fn session(conn: &Connection, name: &str) -> i64 {
        conn.execute(
            "INSERT INTO frames_set (name, date_obs_start, date_obs_end)
             VALUES (?1, '2026-01-01T00:00:00Z', '2026-01-01T01:00:00Z')",
            [name],
        )
        .unwrap();
        let fs = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO imaging_nights (frames_set_id, start_time, end_time)
             VALUES (?1, '2026-01-01T00:00:00Z', '2026-01-01T01:00:00Z')",
            [fs],
        )
        .unwrap();
        let night = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO sessions (imaging_night_id, instrume) VALUES (?1, 'CamA')",
            [night],
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    /// `N` lights all in ONE session / frame set / calibration set (as member and
    /// as consumer), plus 100 orphan frames outside any set. So every group has
    /// members in both chunks: a chunked GROUP BY would return it twice.
    struct Seed {
        in_set: Vec<i64>,
        orphans: Vec<i64>,
        all: Vec<i64>,
        cal_set: i64,
    }

    fn seed_linked(conn: &Connection) -> Seed {
        let frames = seed_frames(conn, "/lim/", N + 100);
        let ids: Vec<i64> = frames.iter().map(|f| f.1).collect();
        let in_set = ids[..N].to_vec();
        let orphans = ids[N..].to_vec();
        let sess = session(conn, "Object");
        conn.execute(
            "INSERT INTO calibration_set (imagetyp, date) VALUES ('Dark', '2026-01-01')",
            [],
        )
        .unwrap();
        let cal_set = conn.last_insert_rowid();
        let tx = conn.unchecked_transaction().unwrap();
        for id in &in_set {
            tx.execute(
                "INSERT INTO session_members (session_id, frame_id) VALUES (?1, ?2)",
                rusqlite::params![sess, id],
            )
            .unwrap();
            tx.execute(
                "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
                rusqlite::params![cal_set, id],
            )
            .unwrap();
            tx.execute(
                "INSERT INTO calibration_set_to_frames
                   (source_id, source_type, calibration_set_id, calibration_type)
                 VALUES (?1, 'frame', ?2, 'Dark')",
                rusqlite::params![id, cal_set],
            )
            .unwrap();
        }
        tx.commit().unwrap();
        Seed { in_set, orphans, all: ids, cal_set }
    }

    /// The bounded statement really is refused here (the guard is live).
    #[test]
    fn the_guard_refuses_an_unchunked_list() {
        let conn = limited_conn();
        let ids: Vec<i64> = (1..=1_000).collect();
        let sql = format!("SELECT COUNT(*) FROM frames WHERE id IN ({})", bind_placeholders(ids.len()));
        let err = conn
            .query_row(&sql, rusqlite::params_from_iter(ids.iter()), |r| r.get::<_, i64>(0))
            .unwrap_err();
        assert!(err.to_string().contains("too many SQL variables"), "{err}");
    }

    // C3
    #[test]
    fn bulk_update_frame_metadata_chunks_the_update_and_the_cascade_deletes() {
        let conn = limited_conn();
        let s = seed_linked(&conn);
        // Many edited values: they bind before the ids and shrink the chunk.
        let edits = FrameMetadataEdits {
            instrume: Some(Some("NewCam".to_string())),
            object: Some(Some("M31".to_string())),
            filter: Some(Some("L".to_string())),
            gain: Some(Some(100.0)),
            exptime: Some(Some(30.0)),
            ..Default::default()
        };
        let n = bulk_update_frame_metadata(&conn, &s.all, &edits).unwrap();
        assert_eq!(n, N + 100, "every selected frame is updated once");
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM frames WHERE instrume = 'NewCam' AND object = 'M31' AND override = 1"), (N + 100) as i64);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM session_members"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM calibration_set_frames"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM calibration_set_to_frames"), 0);
    }

    // C4
    #[test]
    fn recompute_override_flag_for_frames_chunks_the_read() {
        let conn = limited_conn();
        let frames = seed_frames(&conn, "/ovr/", N);
        let ids: Vec<i64> = frames.iter().map(|f| f.1).collect();
        {
            let tx = conn.unchecked_transaction().unwrap();
            for (file_id, _) in &frames {
                tx.execute(
                    "INSERT INTO fits_header (file_id, header, header_fingerprint) VALUES (?1, ?2, 'h')",
                    rusqlite::params![file_id, format!("{:<80}", "IMAGETYP= 'Light'")],
                )
                .unwrap();
            }
            tx.execute("UPDATE frames SET override = 1", []).unwrap();
            tx.commit().unwrap();
        }
        let rules = crate::header_fallbacks::HeaderFallbackConfig::default();
        let cleared = recompute_override_flag_for_frames(&conn, &ids, &rules).unwrap();
        assert_eq!(cleared, N, "every frame equals its header again");
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM frames WHERE override = 1"), 0);
    }

    // C5
    #[test]
    fn get_frame_metadata_originals_chunks_and_sorts_by_frame_id() {
        let conn = limited_conn();
        let frames = seed_frames(&conn, "/org/", N);
        let mut ids: Vec<i64> = frames.iter().map(|f| f.1).collect();
        ids.reverse(); // the caller's order is not the id order
        let rules = crate::header_fallbacks::HeaderFallbackConfig::default();
        let snaps = get_frame_metadata_originals(&conn, &ids, &rules).unwrap();
        assert_eq!(snaps.len(), N);
        let got: Vec<i64> = snaps.iter().map(|s| s.frame_id).collect();
        let mut want = ids.clone();
        want.sort_unstable();
        assert_eq!(got, want);
    }

    // C6
    #[test]
    fn get_frame_memberships_summary_counts_groups_that_span_chunks() {
        let conn = limited_conn();
        let s = seed_linked(&conn);
        let sum = get_frame_memberships_summary(&conn, &s.all).unwrap();
        assert_eq!(sum.frame_count_total, (N + 100) as i64);
        assert_eq!(sum.frame_count_unaffiliated, 100);
        assert_eq!(sum.frame_sets.len(), 1, "one group, not one per chunk");
        assert_eq!(sum.frame_sets[0].selected_count, N as i64);
        assert_eq!(sum.calibration_set_member.len(), 1);
        assert_eq!(sum.calibration_set_member[0].calibration_set_id, s.cal_set);
        assert_eq!(sum.calibration_set_member[0].selected_count, N as i64);
        assert_eq!(sum.calibration_set_consumer.len(), 1);
        assert_eq!(sum.calibration_set_consumer[0].selected_count, N as i64);
        assert_eq!(sum.used_in_frame_sets.len(), 1);
        assert_eq!(sum.used_in_frame_sets[0].used_for_frame_count, N as i64);
        // Only the orphans: nothing but the unaffiliated count.
        let orphans = get_frame_memberships_summary(&conn, &s.orphans).unwrap();
        assert_eq!(orphans.frame_count_unaffiliated, 100);
        assert!(orphans.frame_sets.is_empty());
        let _ = &s.in_set;
    }

    // C7
    #[test]
    fn count_frame_metadata_relations_counts_distinct_frames_across_chunks() {
        let conn = limited_conn();
        let s = seed_linked(&conn);
        let rel = count_frame_metadata_relations(&conn, &s.all).unwrap();
        assert_eq!(rel.calibration_set_member_count, N as i64);
        assert_eq!(rel.calibration_set_consumer_count, N as i64);
        assert_eq!(rel.session_member_count, N as i64);
        assert_eq!(rel.affected_frame_count, N as i64, "the same frames in all three: counted once");
        // A repeated id is still one frame.
        let mut twice = s.in_set.clone();
        twice.extend_from_slice(&s.in_set);
        assert_eq!(
            count_frame_metadata_relations(&conn, &twice).unwrap().affected_frame_count,
            N as i64
        );
    }

    // C8
    #[test]
    fn delete_excluded_frames_by_file_ids_chunks_the_delete() {
        let conn = limited_conn();
        let frames = seed_frames(&conn, "/exc/", N);
        let file_ids: Vec<i64> = frames.iter().map(|f| f.0).collect();
        {
            let tx = conn.unchecked_transaction().unwrap();
            for id in &file_ids {
                tx.execute(
                    "INSERT INTO excluded_frames (file_id, reason) VALUES (?1, 'test')",
                    [id],
                )
                .unwrap();
            }
            tx.commit().unwrap();
        }
        let deleted = delete_excluded_frames_by_file_ids(&conn, &file_ids[..1_200]).unwrap();
        assert_eq!(deleted, 1_200);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM excluded_frames"), (N - 1_200) as i64);
    }

    /// The `ORDER BY fr.date_obs ASC` of the one-statement form does not survive
    /// chunking, so the merged rows are sorted again. Dates FALL as the id rises
    /// (a merge that kept chunk order or id order would be wrong), a few frames
    /// have no date (NULL sorts first), and a run of equal dates spans the chunk
    /// boundary (ties by id).
    #[test]
    fn get_frames_with_files_by_ids_sorts_across_chunks() {
        let conn = limited_conn();
        let frames = seed_frames(&conn, "/sort/", N);
        let null_idx = [5usize, 1_200, 1_499];
        let mut expected: Vec<(Option<String>, i64)> = Vec::new();
        {
            let tx = conn.unchecked_transaction().unwrap();
            for (i, (_, frame_id)) in frames.iter().enumerate() {
                let date: Option<String> = if null_idx.contains(&i) {
                    None
                } else {
                    // Groups of five equal dates; group 180 is i = 898..=902,
                    // across the chunk boundary at 900. Falls as `i` rises.
                    let secs = 10_000 - (i + 2) / 5;
                    Some(format!(
                        "2026-01-01T{:02}:{:02}:{:02}+00:00",
                        secs / 3600,
                        (secs / 60) % 60,
                        secs % 60
                    ))
                };
                tx.execute(
                    "UPDATE frames SET date_obs = ?1 WHERE id = ?2",
                    rusqlite::params![date, frame_id],
                )
                .unwrap();
                expected.push((date, *frame_id));
            }
            tx.commit().unwrap();
        }
        // NULL first, then the date text ascending, ties by frame id.
        expected.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
        assert!(expected[..3].iter().all(|e| e.0.is_none()));
        let expected_ids: Vec<i64> = expected.iter().map(|e| e.1).collect();

        // Asked in reverse id order, so the chunks do not coincide with the result order.
        let mut ask: Vec<i64> = frames.iter().map(|f| f.1).collect();
        ask.reverse();
        let got = get_frames_with_files_by_ids(&conn, &ask).unwrap();
        let got_ids: Vec<i64> = got.iter().map(|(_, _, fr)| fr.id.unwrap()).collect();
        assert_eq!(got_ids.len(), N);
        assert_eq!(got_ids, expected_ids);
    }

    // C9
    #[test]
    fn sync_missing_files_not_in_keeps_exactly_the_still_missing_files() {
        let conn = limited_conn();
        conn.execute("INSERT INTO scan_roots (id, path) VALUES (7, '/t')", []).unwrap();
        let frames = seed_frames(&conn, "/t/", N);
        let file_ids: Vec<i64> = frames.iter().map(|f| f.0).collect();
        sync_missing_files(&conn, 7, &file_ids).unwrap();
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM missing_files WHERE status = 'missing'"), N as i64);

        // The last 300 reappear on disk, one of them was ignored by the user
        // beforehand; the first 1 200 are still missing (more than one chunk).
        conn.execute("UPDATE missing_files SET status = 'ignored' WHERE file_id = ?1", [file_ids[N - 1]]).unwrap();
        sync_missing_files(&conn, 7, &file_ids[..1_200]).unwrap();
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM missing_files WHERE status = 'missing'"), 1_200);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM missing_files WHERE status = 'ignored'"), 1);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM missing_files"), 1_201);
    }

    // C10
    #[test]
    fn delete_calibration_sets_for_root_chunks_the_cascade() {
        let conn = limited_conn();
        conn.execute("INSERT INTO scan_roots (id, path) VALUES (3, '/cr')", []).unwrap();
        let frames = seed_frames(&conn, "/cr/", 1_000);
        {
            let tx = conn.unchecked_transaction().unwrap();
            for (i, (_, frame_id)) in frames.iter().enumerate() {
                tx.execute(
                    "INSERT INTO calibration_set (imagetyp, date) VALUES ('Dark', ?1)",
                    [format!("2026-01-01-{i}")],
                )
                .unwrap();
                let set_id = tx.last_insert_rowid();
                tx.execute(
                    "INSERT INTO calibration_set_frames (set_id, frame_id) VALUES (?1, ?2)",
                    rusqlite::params![set_id, frame_id],
                )
                .unwrap();
            }
            tx.commit().unwrap();
        }
        let deleted = delete_calibration_sets_for_root(&conn, 3).unwrap();
        assert_eq!(deleted, 1_000);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM calibration_set"), 0);
        assert_eq!(count(&conn, "SELECT COUNT(*) FROM calibration_set_frames"), 0);
    }

    #[test]
    fn json_list_binds_as_one_parameter_and_matches_in_and_not_in() {
        let conn = limited_conn();
        let ids: Vec<i64> = (1..=5_000).collect();
        let list = json_list(&ids);
        let inside: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM (WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 6000)
                   SELECT i FROM n) WHERE i IN (SELECT value FROM json_each(?1))",
                [&list],
                |r| r.get(0),
            )
            .unwrap();
        let outside: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM (WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 6000)
                   SELECT i FROM n) WHERE i NOT IN (SELECT value FROM json_each(?1))",
                [&list],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!((inside, outside), (5_000, 1_000));
    }
}

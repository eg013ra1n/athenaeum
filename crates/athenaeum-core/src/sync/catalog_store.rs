//! [`CatalogSyncStore`]: the sync store over the **app catalog** SQLite file (task A7).
//!
//! It is the catalog half of the history store: the trait, the DDL and the shared SQL helpers live
//! in `athenaeum_transfer::store` (the `models` and `store` modules of `athenaeum-transfer`, which core
//! re-exports at `crate::sync::{models, store}`); this file adds the connection into the catalog file
//! and the two catalog reads the dedup responder makes (`db::find_files_by_content_hashes`,
//! `db::bank_strong_hash`). `super::store` re-exports it at its old path.

use std::path::Path;
use std::sync::Mutex;

use anyhow::{Context, Result};
use rusqlite::{params, Connection};

use crate::sharing::types::{
    node_id_hex, AnnounceFileEntry, FrameReceipt, NodeId, PackageId, PackageLayout,
};

use athenaeum_transfer::models::{
    now_iso, Direction, HistoryQuery, HistoryRow, OutboundFileRow, OutboundFileState, OutboundRow,
    OutboundState,
};
use athenaeum_transfer::store::{
    DDL_HISTORY,
    DDL_INBOUND,
    DDL_INBOUND_FILES,
    DDL_INDEXES,
    DDL_OUTBOUND,
    DDL_OUTBOUND_FILES,
    DDL_RECEIPTS,
    DDL_SYNC_EVENTS,
    DDL_SYNC_SOURCES,
    OUTBOUND_COLS,
    OutboundRaw,
    SyncStore,
    all_outbound_rows,
    append_sync_event,
    confirmed_outbound_rows,
    count_receipts,
    count_satisfied_receipts,
    ensure_history_columns,
    ensure_inbound_columns,
    ensure_outbound_columns,
    insert_history_row,
    insert_outbound_with_files,
    insert_outbound_with_files_in_state,
    list_outbound_files,
    load_receipts,
    outbound_raw_from_row,
    outbound_row_by_id,
    replace_outbound_files,
    reset_outbound_for_resend,
    search_history_rows,
    set_outbound_file_state,
    set_outbound_state_if,
    settle_outbound_files_terminal,
    to_outbound,
    update_outbound_file_size,
    wipe_transfer_bookkeeping_on_upgrade,
};

/// [`SyncStore`] backed by the **app catalog** SQLite file (task A7).
///
/// Same trait, same DDL as [`StandaloneSyncStore`] — the difference is only
/// *which* database file the sync tables live in. The app catalog already runs
/// [`init_db`](crate::db::schema::init_db) (which now creates the sync tables),
/// so `open` just attaches a WAL connection and idempotently ensures the tables
/// exist; it never touches the catalog's own tables. This is a **second
/// connection** into the same file the r2d2 pool serves — safe under WAL, the
/// established pattern (Perseus's `SeenStore` does the same).
///
/// The receiver uses it for the ack-replay guard ([`count_receipts`](Self::count_receipts)
/// / [`load_receipts`](Self::load_receipts)) and borrows its connection
/// ([`lock_conn`](Self::lock_conn)) to run the per-frame ingest transaction on
/// the very same connection that writes the receipt + history rows.
pub struct CatalogSyncStore {
    conn: Mutex<Connection>,
}

impl CatalogSyncStore {
    /// Open a WAL connection to the catalog at `path` and idempotently ensure the
    /// sync tables/indexes exist. Assumes the catalog schema itself is already
    /// initialised by [`init_db`](crate::db::schema::init_db).
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let conn = Connection::open(path)
            .with_context(|| format!("open catalog sync store {}", path.display()))?;
        conn.execute_batch(
            "PRAGMA busy_timeout = 5000;
             PRAGMA journal_mode = WAL;
             PRAGMA synchronous = NORMAL;",
        )
        .context("configure catalog sync store pragmas")?;
        // Transfers Batch Model reset (spec §Migration): MUST run before any DDL
        // below — see the standalone `open` for the detector-placement rationale
        // (checking table/column presence after `CREATE TABLE IF NOT EXISTS` has
        // run can no longer tell "fresh" from "legacy"). Here all eight transfer
        // tables may already exist on a legacy catalog, so the wipe reaches
        // receipts/sources too. (`init_db` normally runs this same guard first on
        // the pooled connection; this is defense-in-depth for this store's own
        // second connection.)
        wipe_transfer_bookkeeping_on_upgrade(&conn)?;
        conn.execute(DDL_OUTBOUND, [])
            .context("create sync_outbound")?;
        ensure_outbound_columns(&conn)?;
        conn.execute(DDL_HISTORY, [])
            .context("create sync_history")?;
        ensure_history_columns(&conn)?;
        conn.execute(DDL_RECEIPTS, [])
            .context("create sync_receipts")?;
        conn.execute(DDL_SYNC_SOURCES, [])
            .context("create sync_sources")?;
        conn.execute(DDL_INBOUND, [])
            .context("create sync_inbound")?;
        ensure_inbound_columns(&conn)?;
        conn.execute(DDL_OUTBOUND_FILES, [])
            .context("create sync_outbound_files")?;
        conn.execute(DDL_INBOUND_FILES, [])
            .context("create sync_inbound_files")?;
        conn.execute(DDL_SYNC_EVENTS, [])
            .context("create sync_events")?;
        for idx in DDL_INDEXES {
            conn.execute(idx, []).context("create sync index")?;
        }
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    /// Borrow the underlying connection for a synchronous unit of work (the
    /// receiver's per-frame ingest transaction). The guard must never be held
    /// across an `.await` — ingest is fully synchronous, so it isn't.
    ///
    /// It must also never be held across a whole *package*: ingest takes it
    /// **per frame** via [`IngestConn::Shared`](crate::sync::ingest::IngestConn)
    /// (W2 T2.1), so every other user of this connection — a concurrent
    /// transfer's fetch-sink state writes, its own ingest, the receiver's
    /// bookkeeping — waits at most one frame's hash + copy + transaction rather
    /// than the minutes a multi-GB package takes.
    pub fn lock_conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn.lock().expect("catalog sync store mutex poisoned")
    }

    /// Test seam: take the connection only if nobody holds it right now —
    /// `None` when it is held (by any thread), never blocks. Lets the W2 T2.1
    /// pin observe from another thread whether ingest left the guard released
    /// at a frame boundary, without a race or a deadlock when it did not.
    #[cfg(test)]
    pub(crate) fn try_lock_conn(&self) -> Option<std::sync::MutexGuard<'_, Connection>> {
        match self.conn.try_lock() {
            Ok(guard) => Some(guard),
            Err(std::sync::TryLockError::WouldBlock) => None,
            Err(std::sync::TryLockError::Poisoned(_)) => {
                panic!("catalog sync store mutex poisoned")
            }
        }
    }

    /// Total receipts recorded for `package_id`, any outcome. See
    /// [`count_satisfied_receipts`](Self::count_satisfied_receipts) for the
    /// actual ack-replay guard.
    pub fn count_receipts(&self, package_id: &PackageId) -> Result<u32> {
        let conn = self.lock_conn();
        count_receipts(&conn, &package_id.0)
    }

    /// Number of non-`Rejected` receipts recorded for `package_id` — the
    /// ack-replay guard. A package is only "fully receipted" when this equals
    /// the announced `frame_count`; a pending `Rejected` receipt must never be
    /// counted as satisfied (it needs a redelivery, not a replay).
    pub fn count_satisfied_receipts(&self, package_id: &PackageId) -> Result<u32> {
        let conn = self.lock_conn();
        count_satisfied_receipts(&conn, &package_id.0)
    }

    /// Every receipt recorded for `package_id`, ready to replay in an ack.
    pub fn load_receipts(&self, package_id: &PackageId) -> Result<Vec<FrameReceipt>> {
        let conn = self.lock_conn();
        load_receipts(&conn, &package_id.0)
    }

    /// Catalog files whose SAMPLING hash (`files.content_hash`) is one of
    /// `hashes` — the membership probe the P2P dedup responder
    /// ([`CatalogDedupResponder`](super::responder::CatalogDedupResponder))
    /// uses to split an incoming offer into definite-wants vs. sampling-hash
    /// candidates, each row carrying what the full-hash confirm then needs.
    /// Thin wrapper over
    /// [`find_files_by_content_hashes`](crate::db::find_files_by_content_hashes).
    pub fn files_by_sampling_hashes(
        &self,
        hashes: &[String],
    ) -> Result<Vec<crate::db::SamplingHashMatch>> {
        let conn = self.lock_conn();
        crate::db::find_files_by_content_hashes(&conn, hashes)
            .map_err(|e| anyhow::anyhow!("look up files by sampling hash: {e}"))
    }

    /// Bank a full-content hash the dedup confirm just read into
    /// `files.strong_hash`. The responder owns the staleness check; this is
    /// the locked write. Thin wrapper over
    /// [`bank_strong_hash`](crate::db::bank_strong_hash).
    pub fn bank_strong_hash(&self, file_id: i64, hash: &str) -> Result<()> {
        let conn = self.lock_conn();
        crate::db::bank_strong_hash(&conn, file_id, hash)
            .map(|_| ())
            .map_err(|e| anyhow::anyhow!("bank strong_hash for file {file_id}: {e}"))
    }

    /// Every outbound row, newest-first, capped at `limit`. Twin of
    /// [`StandaloneSyncStore::all_outbound`] for symmetry — see
    /// [`all_outbound_rows`].
    pub fn all_outbound(&self, limit: u32) -> Result<Vec<OutboundRow>> {
        let conn = self.lock_conn();
        all_outbound_rows(&conn, limit)
    }

    /// Insert the transfer's row in [`Preparing`](OutboundState::Preparing) with
    /// its full manifest, BEFORE any payload is staged (transfer-prepare spec
    /// §3) — the send's first durable write, so the Transfers list shows the
    /// transfer from the click instead of after the copy.
    ///
    /// Deliberately NOT [`SyncStore::enqueue`]: that trait method is the
    /// engine's "here is a ready package" seam, and a `preparing` row is
    /// explicitly not ready. The preparation worker hands the same row to the
    /// engine itself once the dir is staged.
    pub fn enqueue_preparing(
        &self,
        package_ref: &str,
        peer: NodeId,
        display_name: Option<&str>,
        files: &[AnnounceFileEntry],
        layout: PackageLayout,
    ) -> Result<i64> {
        let conn = self.lock_conn();
        insert_outbound_with_files_in_state(
            &conn,
            package_ref,
            &node_id_hex(&peer),
            display_name,
            files,
            layout,
            OutboundState::Preparing,
        )
    }

    /// Correct one generated payload's `byte_size` after preparation wrote it —
    /// see [`update_outbound_file_size`] for why only that one producer may.
    /// Inherent (not on [`SyncStore`]): only the preparation worker calls it.
    pub fn update_outbound_file_size(
        &self,
        outbound_id: i64,
        rel_path: &str,
        byte_size: u64,
    ) -> Result<()> {
        let conn = self.lock_conn();
        update_outbound_file_size(&conn, outbound_id, rel_path, byte_size)
    }

    /// Close every unfinished per-file row of a batch the engine never got —
    /// see [`settle_outbound_files_terminal`] for the exact rule.
    pub fn settle_files_terminal(
        &self,
        id: i64,
        outcome: &str,
        culprit: Option<(&str, &str)>,
    ) -> Result<()> {
        let conn = self.lock_conn();
        settle_outbound_files_terminal(&conn, id, outcome, culprit)
    }
}

impl SyncStore for CatalogSyncStore {
    fn enqueue(
        &self,
        package_ref: &str,
        peer: NodeId,
        display_name: Option<&str>,
        files: &[AnnounceFileEntry],
        layout: PackageLayout,
    ) -> Result<i64> {
        let conn = self.lock_conn();
        let peer_hex = node_id_hex(&peer);
        insert_outbound_with_files(&conn, package_ref, &peer_hex, display_name, files, layout)
    }

    fn replace_outbound_files(&self, outbound_id: i64, files: &[OutboundFileRow]) -> Result<()> {
        let conn = self.lock_conn();
        replace_outbound_files(&conn, outbound_id, files)
    }

    fn list_outbound_files(&self, outbound_id: i64) -> Result<Vec<OutboundFileRow>> {
        let conn = self.lock_conn();
        list_outbound_files(&conn, outbound_id)
    }

    fn set_outbound_file_state(
        &self,
        outbound_id: i64,
        rel_path: &str,
        state: OutboundFileState,
        bytes_done: u64,
        outcome: Option<&str>,
        error: Option<&str>,
    ) -> Result<()> {
        let conn = self.lock_conn();
        set_outbound_file_state(
            &conn,
            outbound_id,
            rel_path,
            state,
            bytes_done,
            outcome,
            error,
        )
    }

    fn append_sync_event(
        &self,
        direction: Direction,
        batch_key: &str,
        kind: &str,
        detail: Option<&str>,
    ) -> Result<()> {
        let conn = self.lock_conn();
        append_sync_event(&conn, direction, batch_key, kind, detail)
    }

    fn set_state(&self, id: i64, s: OutboundState) -> Result<()> {
        let conn = self.lock_conn();
        // Defense-in-depth (Task 2 M1): a terminal state has no pending retry,
        // so clear any persisted countdown in the same write — a future
        // non-engine caller can't leave a stale `next_retry_at` behind. The
        // engine also clears it explicitly; that duplicate is harmless.
        if s.is_terminal() {
            conn.execute(
                "UPDATE sync_outbound SET state = ?1, next_retry_at = NULL WHERE id = ?2",
                params![s.as_str(), id],
            )
        } else {
            conn.execute(
                "UPDATE sync_outbound SET state = ?1 WHERE id = ?2",
                params![s.as_str(), id],
            )
        }
        .with_context(|| format!("set state {} for outbound {id}", s.as_str()))?;
        Ok(())
    }

    fn set_state_if(&self, id: i64, expect: OutboundState, new: OutboundState) -> Result<bool> {
        let conn = self.lock_conn();
        set_outbound_state_if(&conn, id, expect, new)
    }

    fn set_last_error(&self, id: i64, err: Option<&str>) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "UPDATE sync_outbound SET last_error = ?1 WHERE id = ?2",
            params![err, id],
        )
        .with_context(|| format!("set last_error for outbound {id}"))?;
        Ok(())
    }

    fn set_next_retry_at(&self, id: i64, at: Option<&str>) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "UPDATE sync_outbound SET next_retry_at = ?1 WHERE id = ?2",
            params![at, id],
        )
        .with_context(|| format!("set next_retry_at for outbound {id}"))?;
        Ok(())
    }

    fn set_wire_package_id(&self, id: i64, wire_id: &str) -> Result<()> {
        let conn = self.lock_conn();
        conn.execute(
            "UPDATE sync_outbound SET wire_package_id = ?1 WHERE id = ?2",
            params![wire_id, id],
        )
        .with_context(|| format!("set wire_package_id for outbound {id}"))?;
        Ok(())
    }

    fn bump_attempts(&self, id: i64) -> Result<u32> {
        let conn = self.lock_conn();
        conn.execute(
            "UPDATE sync_outbound SET attempts = attempts + 1 WHERE id = ?1",
            params![id],
        )
        .with_context(|| format!("bump attempts for outbound {id}"))?;
        let attempts: i64 = conn
            .query_row(
                "SELECT attempts FROM sync_outbound WHERE id = ?1",
                params![id],
                |r| r.get(0),
            )
            .with_context(|| format!("read attempts for outbound {id}"))?;
        Ok(attempts.max(0) as u32)
    }

    fn non_terminal(&self) -> Result<Vec<OutboundRow>> {
        let conn = self.lock_conn();
        let mut stmt = conn
            .prepare(&format!(
                "SELECT {OUTBOUND_COLS} FROM sync_outbound
                 WHERE state NOT IN ('confirmed', 'failed', 'cancelled')
                 ORDER BY id ASC"
            ))
            .context("prepare non_terminal")?;
        let raws = stmt
            .query_map([], outbound_raw_from_row)
            .context("query non_terminal")?
            .collect::<rusqlite::Result<Vec<OutboundRaw>>>()
            .context("collect non_terminal")?;
        raws.into_iter().map(to_outbound).collect()
    }

    fn get_outbound(&self, id: i64) -> Result<Option<OutboundRow>> {
        let conn = self.lock_conn();
        outbound_row_by_id(&conn, id)
    }

    fn confirmed(&self) -> Result<Vec<OutboundRow>> {
        let conn = self.lock_conn();
        confirmed_outbound_rows(&conn)
    }

    fn confirm(&self, id: i64, receipts: &[FrameReceipt]) -> Result<()> {
        // Task 4.1 (candidate (b)): time the confirm write — see the standalone
        // store's `confirm` for the contention rationale. No behavior change.
        let write_started = std::time::Instant::now();
        let conn = self.lock_conn();
        let changed = conn
            .execute(
                "UPDATE sync_outbound SET state = ?1, confirmed_at = ?2, last_error = NULL, next_retry_at = NULL
                 WHERE id = ?3 AND state <> ?1",
                params![OutboundState::Confirmed.as_str(), now_iso(), id],
            )
            .with_context(|| format!("confirm outbound {id}"))?;
        let write_ms = write_started.elapsed().as_millis();
        if write_ms > super::models::SLOW_STORE_WRITE_MS {
            tracing::warn!(
                op = "confirm",
                duration_ms = write_ms as u64,
                "sync store write slow"
            );
        }
        tracing::debug!(
            package_id = id,
            receipts = receipts.len(),
            changed,
            "catalog sync store confirm"
        );
        Ok(())
    }

    fn reset_outbound_for_resend(&self, id: i64, new_wire_id: &str) -> Result<()> {
        let conn = self.lock_conn();
        reset_outbound_for_resend(&conn, id, new_wire_id)
    }

    fn append_history(&self, h: HistoryRow) -> Result<()> {
        let conn = self.lock_conn();
        insert_history_row(&conn, &h)
    }

    fn search_history(&self, q: HistoryQuery) -> Result<Vec<HistoryRow>> {
        let conn = self.lock_conn();
        search_history_rows(&conn, &q)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::collections::HashSet;
    use std::path::PathBuf;
    use std::sync::Arc;
    use std::time::Duration;

    use tempfile::tempdir;
    use tokio::time::Instant;

    use crate::package::{self, write_package, ManifestRecord, PayloadKind, MANIFEST_VERSION};
    use crate::sharing::loopback::LoopbackNetwork;
    use crate::sharing::types::TransportEvent;
    use crate::sharing::SharingTransport;
    use crate::sync::{SyncEngine, SyncStore};
    use crate::sync::store::{outbound_file_counts, set_outbound_display_name};

    const PEER: NodeId = [7u8; 32];

    /// Transfer-prepare §3: the pre-copy enqueue lands a REAL row — state
    /// `preparing`, its whole manifest already as per-file rows — so the
    /// Transfers list shows the transfer (with its byte total) from the click,
    /// before a single byte has been staged. Non-terminal, so crash-resume sees
    /// it.
    #[test]
    fn enqueue_preparing_inserts_row_and_files_in_preparing() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CatalogSyncStore::open(tmp.path().join("catalog.db")).unwrap();
        let files = vec![
            AnnounceFileEntry {
                rel_path: "a.fits".into(),
                byte_size: 10,
                frame_uuid: "ua".into(),
            },
            AnnounceFileEntry {
                rel_path: "b.fits".into(),
                byte_size: 30,
                frame_uuid: "ub".into(),
            },
        ];
        let id = store
            .enqueue_preparing("/pkg/x", PEER, Some("Batch"), &files, PackageLayout::Batch)
            .unwrap();

        let row = store.get_outbound(id).unwrap().unwrap();
        assert_eq!(row.state, OutboundState::Preparing);
        assert_eq!(row.display_name.as_deref(), Some("Batch"));
        assert!(
            store.non_terminal().unwrap().iter().any(|r| r.id == id),
            "a preparing row is live work the resume path must see"
        );

        let conn = store.lock_conn();
        let counts = outbound_file_counts(&conn, &[id]).unwrap();
        assert_eq!(counts[&id].total, 2);
        assert_eq!(
            counts[&id].total_bytes, 40,
            "the manifest-free byte total the summary falls back to"
        );
    }

    /// The size correction a generated payload needs: the row was written from
    /// the plan's ESTIMATE (a calibrated light does not exist when the row is
    /// enqueued), and preparation rewrites it to what landed. Only the named
    /// file moves, and only its size — a wrong column or a loose `WHERE` here
    /// would silently mis-report every transfer's per-file picture.
    #[test]
    fn update_outbound_file_size_corrects_one_row() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CatalogSyncStore::open(tmp.path().join("catalog.db")).unwrap();
        let files = vec![
            AnnounceFileEntry {
                rel_path: "lights/c_a.fits".into(),
                byte_size: 10,
                frame_uuid: "ua".into(),
            },
            AnnounceFileEntry {
                rel_path: "lights/c_b.fits".into(),
                byte_size: 20,
                frame_uuid: "ub".into(),
            },
        ];
        let id = store
            .enqueue_preparing("/pkg/x", PEER, None, &files, PackageLayout::Batch)
            .unwrap();

        store
            .update_outbound_file_size(id, "lights/c_a.fits", 4096)
            .unwrap();

        let rows = list_outbound_files(&store.lock_conn(), id).unwrap();
        assert_eq!(rows[0].byte_size, 4096, "the named file was corrected");
        assert_eq!(rows[0].state, OutboundFileState::Pending, "state untouched");
        assert_eq!(rows[1].byte_size, 20, "its sibling was not");

        // An unknown rel_path is a no-op, not an error — the package-shape tests
        // stage without a row at all.
        store
            .update_outbound_file_size(id, "lights/nope.fits", 1)
            .unwrap();
    }

    /// The compare-and-set the preparation worker promotes with: it moves the
    /// row only while the state it read is still the state on disk. Without it,
    /// a verdict written between the worker's ownership check and its promotion
    /// (a cancel, a restart heal) would be flipped back to `queued` and the
    /// package the user stopped would be announced anyway.
    #[test]
    fn set_state_if_moves_the_row_only_while_the_expected_state_still_holds() {
        let tmp = tempfile::tempdir().unwrap();
        let store = CatalogSyncStore::open(tmp.path().join("catalog.db")).unwrap();
        let files = vec![AnnounceFileEntry {
            rel_path: "a.fits".into(),
            byte_size: 10,
            frame_uuid: "ua".into(),
        }];
        let id = store
            .enqueue_preparing("/pkg/x", PEER, None, &files, PackageLayout::Batch)
            .unwrap();

        assert!(
            store
                .set_state_if(id, OutboundState::Preparing, OutboundState::Queued)
                .unwrap(),
            "the expected state held, so the row moved"
        );
        assert_eq!(
            store.get_outbound(id).unwrap().unwrap().state,
            OutboundState::Queued
        );

        assert!(
            !store
                .set_state_if(id, OutboundState::Preparing, OutboundState::Cancelled)
                .unwrap(),
            "the expected state no longer holds, so nothing moved"
        );
        assert_eq!(
            store.get_outbound(id).unwrap().unwrap().state,
            OutboundState::Queued,
            "a failed CAS leaves the row exactly as it found it"
        );
    }

    // ---- `announce_carries_batch_name_and_file_manifest` (moved from `engine_tests`) ----
    // The test opens a `CatalogSyncStore`, so it lives with it; the helpers below are local copies
    // of the ones in `engine_tests` (private to that module).

    /// Build a package with N frames under `src_root` and return its dir. Each
    /// `(uuid, filename, object, size)` writes a real payload + a manifest record.
    fn build_package_multi(
        src_root: &Path,
        pkg_name: &str,
        frames: &[(&str, &str, &str, usize)],
    ) -> PathBuf {
        std::fs::create_dir_all(src_root).unwrap();
        let mut items = Vec::new();
        for (frame_uuid, filename, object, size) in frames {
            let payload = src_root.join(filename);
            // `filename` doubles as the manifest `rel_path`, so a nested rel_path
            // (`camera_c/lights/L_001.fits`) needs its parent dirs on disk before write.
            if let Some(parent) = payload.parent() {
                std::fs::create_dir_all(parent).unwrap();
            }
            let bytes: Vec<u8> = (0..*size).map(|i| (i % 251) as u8).collect();
            std::fs::write(&payload, &bytes).unwrap();
            let byte_size = std::fs::metadata(&payload).unwrap().len();
            let xxh3 = package::xxh3_full_file(&payload).unwrap();
            let record = ManifestRecord {
                v: MANIFEST_VERSION,
                frame_uuid: frame_uuid.to_string(),
                origin_catalog_uuid: "catalog-uuid".to_string(),
                origin_device: "origin-device".to_string(),
                payload_kind: PayloadKind::RawFrame,
                rel_path: filename.to_string(),
                byte_size,
                xxh3,
                frame_meta: serde_json::json!({ "filename": filename, "object": object }),
                analysis: None,
                app_version: "test".to_string(),
                project: None,
            };
            items.push((payload, record));
        }
        let pkg_dir = src_root.parent().unwrap().join(format!("pkg-{pkg_name}"));
        write_package(&pkg_dir, items).unwrap();
        pkg_dir
    }

    /// Poll `pred` every 10ms until true, panicking after `timeout`.
    async fn wait_until<F: FnMut() -> bool>(mut pred: F, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        loop {
            if pred() {
                return;
            }
            if Instant::now() >= deadline {
                panic!("wait_until timed out after {timeout:?}");
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    }

    const WAIT: Duration = Duration::from_secs(5);

    /// T3: the personal-sync announce carries the batch's REAL name (the outbound
    /// row's `display_name`) and the REAL file manifest (one `AnnounceFileEntry` per
    /// manifest record), not the T1 empty placeholder. Pre-seeds a NAMED `Queued`
    /// row so crash-resume drives it deterministically — sidestepping the
    /// enqueue→announce race for the name read.
    #[tokio::test]
    async fn announce_carries_batch_name_and_file_manifest() {
        let tmp = tempdir().unwrap();
        let net = LoopbackNetwork::new();

        // Started receiver that captures the FIRST announce it sees.
        let receiver = Arc::new(net.endpoint());
        let receiver_id = receiver.start().await.unwrap().node_id;
        type Captured = (Option<String>, Option<Vec<AnnounceFileEntry>>);
        let captured: Arc<std::sync::Mutex<Option<Captured>>> = Arc::new(std::sync::Mutex::new(None));
        {
            let receiver = receiver.clone();
            let captured = captured.clone();
            tokio::spawn(async move {
                let mut events = receiver.events().await;
                while let Some(event) = events.recv().await {
                    if let TransportEvent::AnnounceReceived {
                        batch_name, files, ..
                    } = event
                    {
                        *captured.lock().unwrap() = Some((batch_name, files));
                        break;
                    }
                }
            });
        }

        // A two-file package + a pre-seeded, NAMED Queued row over the same store.
        let pkg = build_package_multi(
            &tmp.path().join("src"),
            "named",
            &[
                ("uuid-a", "a.fits", "M42", 2048),
                ("uuid-b", "b.fits", "M42", 4096),
            ],
        );
        // `CatalogSyncStore` (over a fresh db) exposes `lock_conn`, so the pre-seed
        // can set the row's `display_name` directly. Its `open` materialises the same
        // sync tables the standalone store does.
        let store = Arc::new(CatalogSyncStore::open(tmp.path().join("sync.db")).unwrap());
        let id = store
            .enqueue(
                &pkg.to_string_lossy(),
                receiver_id,
                None,
                &[],
                PackageLayout::Batch,
            )
            .unwrap();
        set_outbound_display_name(&store.lock_conn(), id, Some("Orion Nebula"))
            .unwrap();

        // Spawn the engine over the SAME store — crash-resume drives the named row.
        let _engine = SyncEngine::spawn(
            store.clone() as Arc<dyn SyncStore>,
            Arc::new(net.endpoint()) as Arc<dyn SharingTransport>,
            receiver_id,
        );

        wait_until(|| captured.lock().unwrap().is_some(), WAIT).await;
        let (batch_name, files) = captured
            .lock()
            .unwrap()
            .clone()
            .expect("an announce was captured");

        assert_eq!(
            batch_name.as_deref(),
            Some("Orion Nebula"),
            "announce carries the row's display_name"
        );
        let files = files.expect("v2 announce carries a file manifest");
        let expected = package::read_manifest(&pkg).unwrap();
        assert_eq!(files.len(), expected.len(), "one entry per manifest record");
        let got: HashSet<(String, u64, String)> = files
            .into_iter()
            .map(|f| (f.rel_path, f.byte_size, f.frame_uuid))
            .collect();
        let want: HashSet<(String, u64, String)> = expected
            .into_iter()
            .map(|r| (r.rel_path, r.byte_size, r.frame_uuid))
            .collect();
        assert_eq!(got, want, "announce files mirror the package manifest");
    }
}

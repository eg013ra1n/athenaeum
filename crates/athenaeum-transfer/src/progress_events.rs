//! The three `sync-*` progress payloads both transfer halves emit (`sync-progress`,
//! `sync-file-progress`, `sync-finished`). Names and serde shapes are the frontend's contract.
//! They live in their own module so the send engine and the receiver share them without the
//! engine reaching into the receiver.

use serde::Serialize;

/// `sync-progress` payload: a per-package stage tick (never per-frame — discrete
/// stages only, per the plan's "notify on outcomes, don't spam progress" rule).
///
/// Shared by both transfer halves (task M3): `direction` discriminates a
/// receive-side tick (`received`/`fetching`/`ingesting`) from a send-side tick
/// (`queued`/`transferring`), so the Transfers UI can route one event stream to
/// the right pane without a second channel.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SyncProgressEvent {
    pub package_id: String,
    /// Which half emitted this tick (`received` = inbound, `sent` = outbound).
    pub direction: super::models::Direction,
    /// Coarse stage: receiver `received`/`fetching`/`ingesting`, or sender
    /// `queued`/`transferring`.
    pub stage: String,
    /// The other peer's node id (hex): the sending peer for a receive tick, the
    /// destination peer for a send tick.
    pub peer_device: String,
    pub frame_count: u32,
    /// Cumulative fetched bytes at this tick (Task 11). Present only on the
    /// `fetching`-stage ticks driven by the transport's batch progress; `None` on
    /// the coarse stage ticks (`received`/`ingesting`/sender stages) that carry no
    /// byte figure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_done: Option<u64>,
    /// Total package bytes for the fetch (the announce's `byte_size`), paired with
    /// [`bytes_done`](Self::bytes_done) on `fetching` ticks; `None` elsewhere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bytes_total: Option<u64>,
}

/// `sync-file-progress` payload: per-file fetch progress for one collection entry
/// (Task 11), emitted from the receiver's [`FetchSink`](athenaeum_net::sharing::FetchSink)
/// as the transport streams a package's files. Distinct from the per-package
/// `sync-progress` stage tick so the Transfers UI can show a live per-file bar
/// without overloading the stage channel. Progress is UI data — never a log.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SyncFileProgressEvent {
    pub package_id: String,
    /// Sending peer's node id (hex).
    pub peer_device: String,
    /// The entry's forward-slash `rel_path` within the package.
    pub file: String,
    pub bytes_done: u64,
    pub bytes_total: u64,
}

/// `sync-finished` payload: emitted once per package at the end of processing.
#[derive(Debug, Clone, Serialize)]
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[serde(rename_all = "camelCase")]
pub struct SyncFinishedEvent {
    pub package_id: String,
    /// Which half finished (`received` = inbound, `sent` = outbound), so the UI
    /// can raise the right notification ("frames arrived" vs "package delivered").
    pub direction: super::models::Direction,
    /// Receiver: `ingested` (all accepted), `partial` (some rejected), `failed`
    /// (all rejected), or `replayed` (re-acked from the receipt log, no ingest).
    /// Sender: `confirmed`, `failed[: …]`, or `cancelled`.
    pub outcome: String,
    /// The other peer's node id (hex).
    pub peer_device: String,
    pub ok_count: u32,
    /// Frame uuids the receiver rejected (integrity failure).
    pub failed: Vec<String>,
    /// Sender-only dedup outcome (Sync Phase 3): frames actually sent (`new`) vs.
    /// dropped as the peer's duplicates by the pre-announce handshake. Always `0`
    /// on the receiver-side emits — the receiver reports ingest/duplicate per
    /// frame in [`ok_count`](Self::ok_count) / its receipts, not this split.
    pub new_count: u32,
    pub duplicate_count: u32,
}

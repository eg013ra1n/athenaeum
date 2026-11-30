//! Aggregated status snapshot for the Transfers UI (task M3).
//!
//! [`SyncStatus`] is the single payload the `get_sync_status` command returns —
//! it rolls up the send-side engine's live picture and the receive-side runtime
//! into one poll. It is built by [`crate::api::sync::get_status`], which is the
//! only place that reads the sender/receiver runtimes and the catalog together.

use serde::Serialize;

use super::models::{InboundState, OutboundState};
pub use crate::sharing::health::TransportHealth;
pub use super::display_state::{outbound_display_state, peer_looks_absent};
pub use super::models::TransferFileCounts;

/// One in-flight outbound package for the Active tab (never a terminal row —
/// those are summarized by the counts and live in history).
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct OutboundSummary {
    /// Durable `sync_outbound` row id (stable across the package's lifecycle;
    /// the sender's `sync-progress`/`sync-finished` events key on it too).
    pub id: i64,
    /// Short, human-readable package handle (basename of the package dir).
    pub package_short: String,
    pub state: OutboundState,
    pub attempts: u32,
    /// User-facing "attempt N" generation counter (Transfers Batch Model §D5),
    /// bumped ONLY by a resend — NOT by the engine's internal announce-retries
    /// (which bump [`attempts`](Self::attempts)). The UI shows "attempt
    /// {generation}".
    pub generation: u32,
    /// The durable per-transfer batch identity (Transfers Batch Model §D1) — the
    /// package-dir basename, which B3 aligned to equal the wire `batch_uuid`. The
    /// stable key across resend attempts, and (== `sync_history.package_id` for
    /// sent rows) the `package_key` `delete_transfer_history` takes.
    pub batch_uuid: String,
    pub created_at: String,
    /// Destination peer node id (hex), shortened for display.
    pub peer_short: String,
    /// The most recent failed-attempt reason (Task 9), or `None` when the package
    /// has never failed / was cleared on a successful announce or confirm.
    pub last_error: Option<String>,
    /// Wall-clock deadline (RFC3339 UTC) of the next scheduled retry (Task 2), or
    /// `None` when the package is not currently waiting out a backoff window (it is
    /// awaiting an ack or terminal). Drives the Transfers UI's live countdown.
    pub next_retry_at: Option<String>,
    /// Total payload bytes across the package's manifest (Task 14).
    pub byte_size: u64,
    /// Number of frames/files in the package's manifest (Task 14).
    pub file_count: u32,
    /// The human batch name (`sync_outbound.display_name`, §D1), or `None` for a
    /// legacy/never-named row. The Transfers UI shows this instead of the raw
    /// package handle.
    pub display_name: Option<String>,
    /// The destination peer's friendly device name, resolved from the cached
    /// `SYNC_DEVICE_NAMES` hex→name map (no hub round-trip). `None` when the peer
    /// is not in the cache.
    pub device_name: Option<String>,
    /// Backend-derived presentation state (§D5): `queued` | `preparing` |
    /// `transferring` | `uploaded` | `waiting` | `confirmed` | `cancelled` |
    /// `failed`. `waiting` (a live backoff window) WINS over the raw
    /// [`state`](Self::state) when a retry is armed for the future; the raw
    /// `state` field stays for compatibility. See
    /// [`outbound_display_state`].
    // NOTE (plain comment on purpose — a `///` line here regenerates
    // `src/types/models.ts` through ts-rs, and the TS/presentation half is a
    // separate dispatch): the vocabulary above is NOT exhaustive. It predates
    // `waiting_peer` (D1) and `queued_at_receiver` (variant A), both of which this
    // field can carry. [`outbound_display_state`] is the canonical list and the
    // full precedence; keep reading there, not here.
    pub display_state: String,
    /// RFC3339 deadline of the armed retry when [`display_state`](Self::display_state)
    /// is `waiting`, else `None` — the countdown target.
    pub stalled_until: Option<String>,
    /// Per-file rollup for the progress line ("N of M files").
    pub file_counts: TransferFileCounts,
    /// Whether a retry is armed (`next_retry_at` is set). The frontend reads this
    /// instead of deriving "retrying" from `attempts`. Distinct from the
    /// `waiting` display-state, which additionally requires the deadline to be in
    /// the future.
    pub retrying: bool,
    /// Whether **Resend** (`retry_sync_package`) would currently succeed for this
    /// row: terminal `failed`/`cancelled` AND the package dir still has its
    /// manifest + payload on disk (the same guard `retry_sync_package` itself
    /// enforces). Always `false` on a live (non-terminal) row from the 10s
    /// `get_sync_status` poll — that path deliberately never fs-stats the package
    /// dir to compute this (a live row never shows Resend anyway) — and defaults
    /// `false` in the shared mapper; only [`crate::api::sync::list_terminal_transfers`]
    /// sets it per row, since retention can delete a confirmed/old package's
    /// payload after the fact, leaving a terminal row whose Resend button would
    /// otherwise dead-end in "data missing on disk".
    pub resendable: bool,
}

/// One in-flight inbound package for the receive-side Active tab (Task 14) — the
/// mirror of [`OutboundSummary`], built from a non-terminal `sync_inbound` row.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct InboundSummary {
    /// Durable `sync_inbound` row id — the handle
    /// [`list_transfer_files`](crate::api::sync::list_transfer_files) resolves the
    /// received-detail read by.
    pub id: i64,
    /// The full wire package id (`sync_inbound.package_id`) — the exact key
    /// `cancel_incoming_package` matches on (`WHERE package_id = ?1`). A row
    /// surfaced only by the status poll (e.g. announced/fetching from a prior
    /// session) has no other way for the caller to obtain the full id, since
    /// [`package_short`](Self::package_short) is a truncated display string.
    pub package_id: String,
    /// Short, human-readable package handle (leading chars of the wire package id).
    pub package_short: String,
    /// Sending peer node id (hex), shortened for display.
    pub peer_short: String,
    pub state: InboundState,
    /// User-facing "attempt N" generation counter (Transfers Batch Model §D5),
    /// bumped by each receiver re-attempt of the same `(peer, batch_uuid)` — NOT
    /// by anything else. The UI shows "attempt {generation}".
    pub generation: u32,
    /// The durable per-transfer batch identity (Transfers Batch Model §D1) the
    /// receiver keys its ONE long-lived row on (`sync_inbound.batch_uuid`).
    /// Falls back to the wire package id for a legacy row whose `batch_uuid`
    /// column is NULL (a v1/v2 receive, or a row pre-dating the column).
    pub batch_uuid: String,
    pub frame_count: u32,
    pub byte_size: u64,
    /// Cumulative bytes fetched so far (0 until the fetch stage reports progress).
    pub bytes_done: u64,
    pub created_at: String,
    /// The human batch name (`sync_inbound.display_name`, §D1) carried in the v2
    /// announce, or `None` for a v1/unnamed batch. Shown instead of the raw
    /// package id.
    pub display_name: Option<String>,
    /// The sending peer's friendly device name, resolved from the cached
    /// `SYNC_DEVICE_NAMES` hex→name map (no hub round-trip). `None` when unknown.
    pub device_name: Option<String>,
    /// Backend-derived presentation state (§D5). Mirrors the raw
    /// [`state`](Self::state) except: `Waiting` renders `waiting_peer` (D2 — one
    /// chip for both directions) and an `Announced` row parked for a receive slot
    /// renders `queued` (variant C). The vocabulary is NOT exhaustive here — the
    /// mapper in `api::sync::inbound_summary` is canonical.
    pub display_state: String,
    /// Always `None` for inbound in v2 (no receiver-side retry backoff yet);
    /// present for shape-parity with [`OutboundSummary`].
    pub stalled_until: Option<String>,
    /// Per-file rollup for the progress line ("N of M files").
    pub file_counts: TransferFileCounts,
    /// The terminal failure/cancel reason (`sync_inbound.last_error`, B5b) — e.g.
    /// `"by sender"` on a sender-revoked cancel, `"sender failed"` on a sender
    /// failure, `"nothing to fetch (superseded by sender)"` on a supersede, or an
    /// ingest/fetch/ack failure reason. `None` on a healthy in-flight row. Lets a
    /// terminal received row (surfaced via
    /// [`list_terminal_transfers`](crate::api::sync::list_terminal_transfers)) say
    /// WHY it ended instead of a bare `cancelled`/`failed`.
    pub last_error: Option<String>,
    /// The sending peer's device capability — `"athenaeum"` (a full peer) or
    /// `"perseus"` (a send-only capture agent) — for the Transfers UI's
    /// per-transfer origin badge (Perseus UI v2). Resolved by the
    /// [`inbound_summary`](crate::api::sync) mapper: the value stamped onto the
    /// `sync_inbound` row at announce time (`peer_capability`, Task 9) wins; a
    /// legacy row whose stamp is NULL falls back to the cached
    /// `SYNC_PEER_CAPABILITIES` hex→kind map keyed on the sending peer. `None`
    /// when neither source knows the peer. Informational only — never gates a
    /// transfer.
    pub peer_kind: Option<String>,
}

/// Send-side rollup: live in-flight counts from the engine's non-terminal
/// snapshot plus terminal totals counted straight from `sync_outbound`.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SyncSenderStatus {
    /// Whether the sender engine has been lazily started this session.
    pub started: bool,
    /// Non-terminal packages not yet in the transferring window (`queued` /
    /// `announced`).
    pub queued: u32,
    /// Packages in the in-flight transferring window (awaiting the peer ack).
    pub transferring: u32,
    /// Terminal `confirmed` package count (all frames ingested-or-duplicate).
    pub confirmed_total: u32,
    /// Terminal `failed` package count (local-unrecoverable payload only).
    pub failed_total: u32,
    /// Terminal `cancelled` package count (user-cancelled sends).
    pub cancelled_total: u32,
    /// The in-flight rows for the Active tab.
    pub active: Vec<OutboundSummary>,
}

/// One announce QUEUED on a peer's receive lane but not yet processed (variant
/// B) — a batch that exists only in memory, since the receiver writes no
/// `sync_inbound` row until its lane picks the announce up.
///
/// The receive side runs one transfer per peer at a time, so a device that sends
/// a second batch while the first is still fetching would otherwise show NOTHING
/// on the receiver until the first finishes. This is the ghost row that says
/// "queued behind the current transfer from this device" instead.
///
/// Deliberately NOT an [`InboundSummary`]: it has no durable row id, no state, no
/// per-file counts and no progress — there is nothing to cancel, expand or resume
/// yet. Giving it the real summary's shape would invite the UI to treat it as a
/// real row. Everything here comes off the wire announce.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct QueuedInboundSummary {
    /// Sending peer node id (hex), shortened for display — same `short_id` handle
    /// [`InboundSummary::peer_short`] carries.
    pub peer_short: String,
    /// The sending peer's friendly device name, resolved from the cached
    /// `SYNC_DEVICE_NAMES` hex→name map (no hub round-trip). `None` when unknown.
    pub device_name: Option<String>,
    /// The durable per-transfer batch identity (Transfers Batch Model §D1) the
    /// inbound row WILL be keyed on once this announce is processed — so the ghost
    /// and the row it becomes share one key.
    pub batch_uuid: String,
    /// The human batch name from the announce, `None` for a v1/unnamed batch.
    pub batch_name: Option<String>,
    pub frame_count: u32,
    pub byte_size: u64,
}

/// Receive-side rollup for the down arrow + Active tab.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SyncReceiverStatus {
    /// Whether the receiver transport is running (a ticket has been minted).
    pub started: bool,
    /// The in-flight inbound rows for the receive-side Active tab (non-terminal
    /// `sync_inbound` rows, Task 14). Empty when nothing is being received.
    pub active: Vec<InboundSummary>,
    /// Announces routed to a peer's lane but not yet processed (variant B): the
    /// batches queued behind whatever that device is currently sending us. Empty
    /// when the receiver is not started. Never contains a batch that already
    /// appears in [`active`](Self::active) — the `queued_inbound_summaries` mapper
    /// in `api::sync` drops those (a sender re-announces the in-flight batch on
    /// every backoff rung, and a ghost must never sit next to its own live row).
    pub queued: Vec<QueuedInboundSummary>,
    /// Total frames received (history rows with `direction = received`).
    pub received_total: u32,
}

/// Per-file detail for one transfer batch (Task 14), for the Transfers UI's
/// expand-a-row view. Built by
/// [`list_transfer_files`](crate::api::sync::list_transfer_files) from the
/// package's manifest joined to this node's per-frame history/receipt records.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct TransferFileEntry {
    /// The file's path relative to the batch root (forward-slash, structured per
    /// §D2) — the primary key of the per-file tables (Transfers Status Model v2).
    /// Drives the detail pane's collapsible directory tree. For a legacy pre-v2
    /// batch with no per-file rows this falls back to the manifest `rel_path`
    /// (sent) or the history `filename` (received).
    pub rel_path: String,
    /// The file's basename within the package (kept for compat).
    pub name: String,
    /// The file's payload size in bytes (from the per-file row / manifest).
    pub bytes_total: u64,
    /// Cumulative bytes transferred for this file, when known; `None` on the
    /// legacy fallback path where no per-file row exists.
    pub bytes_done: Option<u64>,
    /// Per-file lifecycle state (`pending`/`sending`/`uploaded`/`done` outgoing;
    /// `announced`/`fetching`/`done`/`failed` incoming), from the per-file row.
    /// `None` on the legacy fallback path.
    pub state: Option<String>,
    /// Per-frame outcome once settled: outgoing — the peer's ack verdict
    /// (`ingested`/`duplicate`/`rejected`/…); incoming — this node's ingest
    /// verdict. `None` while still in flight / not yet known.
    pub outcome: Option<String>,
    /// A per-file error detail when this file's transfer failed, else `None`.
    pub error: Option<String>,
}

/// The full snapshot the Transfers UI polls. Enriched in task M3 from the
/// original receive-only shape (`devPairingEnabled` / `transportStarted` /
/// `pairingTicket` / `receivedTotal` retained for back-compat) with the
/// [`sender`](Self::sender) rollup and a symmetric [`receiver`](Self::receiver)
/// rollup, and in Task 3.3 with the [`transport`](Self::transport) health line.
#[derive(Debug, Clone, Serialize, ts_rs::TS)]
#[serde(rename_all = "camelCase")]
pub struct SyncStatus {
    /// Whether the dev pairing flag (`sync.dev_ticket_pairing`) is enabled.
    pub dev_pairing_enabled: bool,
    /// Whether the receiver transport is running (a ticket has been minted).
    pub transport_started: bool,
    /// This device's pairing ticket, once the receiver has started.
    pub pairing_ticket: Option<String>,
    /// Total frames received (history rows with `direction = received`).
    pub received_total: u32,
    /// Send-side rollup.
    pub sender: SyncSenderStatus,
    /// Receive-side rollup.
    pub receiver: SyncReceiverStatus,
    /// Transport reachability health (Task 3.3): relay connected / direct-only /
    /// no relay map / not started. Drives the sidebar badge's health dot.
    pub transport: TransportHealth,
}

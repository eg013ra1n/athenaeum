//! Sender-side personal-sync engine (Stage I, task A4).
//!
//! This module owns the *outbound* half of personal sync: a durable state
//! machine that drives one shareable [`package`](crate::package) from "queued to
//! send" to "confirmed received by the peer", surviving process restarts. It
//! sits directly on top of two lower layers and adds catalog/durability logic:
//!
//! - [`crate::sharing::SharingTransport`] (task A2) moves announcements, blobs,
//!   and acks between peers. The engine is transport-agnostic — it is tested end
//!   to end against the in-process
//!   `LoopbackTransport` and runs
//!   unchanged over the real iroh transport (task A5).
//! - [`crate::package`] (task A3) is the on-disk bundle format the engine serves
//!   and whose manifest it reads to build audit history.
//!
//! # Layout
//!
//! - [`models`] — the persisted row types ([`OutboundRow`], [`HistoryRow`]) and
//!   the [`OutboundState`] lifecycle enum.
//! - [`store`] — the [`SyncStore`](store::SyncStore) trait (one DDL, defined
//!   once as consts), the [`StandaloneSyncStore`](store::StandaloneSyncStore)
//!   rusqlite implementation (own WAL SQLite file, used by Perseus), and the
//!   catalog-backed [`CatalogSyncStore`](store::CatalogSyncStore) (task A7) over
//!   the app catalog DB — the sync DDL now lives in `db/schema.rs::init_db` too,
//!   sharing these consts.
//! - [`engine`] — [`SyncEngine`](engine::SyncEngine) / its
//!   [`SyncEngineHandle`](engine::SyncEngineHandle) and the tokio worker task
//!   that implements the sender-side state machine.
//! - [`ingest`] / [`receiver`] — the primary-side receive pipeline (task A7):
//!   [`ingest_package`](ingest::ingest_package) turns a fetched package into
//!   catalog rows + receipts, and [`SyncReceiver`](receiver::SyncReceiver) /
//!   [`SyncRuntime`](receiver::SyncRuntime) drive fetch → ingest → ack over a
//!   transport.
//!
//! # State machine (v1, collapsed)
//!
//! The full lifecycle enum is `Queued | Announced | Transferring | Delivered |
//! Confirmed | Failed`. The sender learns a transfer completed only via the
//! peer's ack, so [`OutboundState::Delivered`] is a non-terminal "uploaded —
//! awaiting confirmation" state: the engine writes it when the transport reports
//! it has finished serving what the peer asked for, and treats it exactly like
//! `Transferring` afterwards. The live path is
//! `Queued → Announced → Transferring → Delivered → Confirmed`, with `Failed`
//! terminal (max-attempts exhaustion or explicit cancel).

use chrono::Utc;

/// Threshold (ms) above which a completed sync store write is logged as slow
/// (Task 4.1, candidate (b) — SQLite write contention between the sender's and
/// receiver's separate rusqlite connections). Applied to the two heaviest writes:
/// the receiver's per-frame ingest transaction ([`ingest`]) and the sender's
/// `confirm` ([`store`]). Well under the 5000ms `busy_timeout` ceiling, so a
/// contended-but-successful write still surfaces. Instrumentation only — no
/// behavior change.
pub(crate) const SLOW_STORE_WRITE_MS: u128 = 500;

pub mod cleanup_coord;
pub mod dedup;
pub mod diagnostics;
pub mod engine;
pub mod ingest;
pub mod models;
pub mod receiver;
pub mod refusal;
pub mod responder;
pub mod retention;
pub mod sender;
pub mod status;
pub mod store;

#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod ingest_tests;
#[cfg(test)]
mod retention_tests;
#[cfg(test)]
mod transport_engine_tests;

pub use cleanup_coord::SharedPackageCleanup;
pub use dedup::{confirm_candidates, partition_offer, WantSplit};
pub use engine::{
    retry_backoff, PackageCleanupSink, SyncConfig, SyncEngine, SyncEngineHandle,
    CANCELLED_BY_RECEIVER_DETAIL, DEFAULT_ACK_TIMEOUT,
};
pub use ingest::{ingest_package, IngestConn, IngestOutcome};
// Peer addresses, the endpoint address reporter and relay resolution live in `athenaeum-net`.
pub use athenaeum_net::pairing;
pub use pairing::{node_id_from_ticket, relay_mode_for, resolve_relays, RelayResolution};
pub use models::{
    Direction, HistoryQuery, HistoryRow, InboundFileRow, InboundFileState, InboundRow,
    InboundState, OutboundFileRow, OutboundFileState, OutboundRow, OutboundState, SyncEventRow,
};
pub use refusal::RefusalRefresher;
pub use retention::{
    disk_usage_pct, evaluate_and_apply, DeleteOutcome, RetentionOutcome, RetentionPolicy,
};
pub use receiver::{
    allow_all_peers, InboundControl, IncomingResolver, PeerAuthorizer, QueuedAnnounce, QueuedAnnounceEntry, ReceiveClass, ReceiveGate, ReceivePermit, ReceiverHooks, SyncFinishedEvent,
    SyncProgressEvent, SyncReceiver, SyncReceiverHandle, SyncRuntime,
    DEFAULT_MAX_CONCURRENT_RECEIVES,
};
pub use crate::sharing::types::{node_id_from_hex, node_id_hex};
pub use responder::{CatalogDedupResponder, DedupResponder};
pub use sender::{PrepareRuntime, StartedSender, SyncSenderRuntime};
pub use status::{
    InboundSummary, OutboundSummary, QueuedInboundSummary, SyncReceiverStatus, SyncSenderStatus,
    SyncStatus, TransferFileCounts, TransferFileEntry, TransportHealth,
};
pub use store::{ensure_history_columns, CatalogSyncStore, StandaloneSyncStore, SyncStore};

/// Canonical timestamp rendering for the sync tables: RFC3339 UTC, millisecond
/// precision, `Z` suffix. Sortable as text, unambiguous across time zones.
pub(crate) fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

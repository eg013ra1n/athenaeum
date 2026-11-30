//! Athenaeum's personal-sync sender: the durable send engine, the history store, retention and the progress events.
//!
//! This crate sits on `athenaeum-net` and knows neither the catalog nor the app. `athenaeum-core` re-exports its
//! modules under `sync::` (and `events` at its root), so `athenaeum_core::sync::engine::…` keeps resolving; the
//! catalog-backed store (`CatalogSyncStore`), the receiver and the app's sender runtime stay in core, and Perseus
//! builds on this crate directly.
//!
//! # Layout
//!
//! - [`models`]: the persisted row types (`OutboundRow`, `HistoryRow`, …) and the `OutboundState` lifecycle enum.
//! - [`store`]: the `SyncStore` trait (the DDL defined once as consts), the shared SQL helpers and the
//!   `StandaloneSyncStore` over its own WAL SQLite file (used by Perseus).
//! - [`engine`]: `SyncEngine` / `SyncEngineHandle` and the tokio worker task that implements the sender-side state
//!   machine.
//! - [`retention`], [`cleanup_coord`]: the confirmed-source retention sweep and the shared package-cleanup counter.
//! - [`progress_events`]: the events the engine emits (`sync-progress`, `sync-finished`, `sync-file-progress`).
//! - [`events`]: the app-wide `ProgressEmitter` trait, shared by every emitter in the app (spec call 10).
//! - [`display_state`], [`diagnostics`], [`content_hash`]: the Transfers display state, the dial-outcome taxonomy and
//!   the sampling content hash the engine stamps on every frame it offers.
//!
//! The modules sit flat at the crate root (no `sync::` level), so a moved file's `super::x` still names its sibling.

pub mod cleanup_coord;
pub mod content_hash;
pub mod diagnostics;
pub mod display_state;
pub mod engine;
pub mod events;
pub mod models;
pub mod progress_events;
pub mod retention;
pub mod store;

#[cfg(test)]
mod engine_tests;
#[cfg(test)]
mod retention_tests;

pub use cleanup_coord::SharedPackageCleanup;
pub use engine::{
    retry_backoff, PackageCleanupSink, SyncConfig, SyncEngine, SyncEngineHandle,
    CANCELLED_BY_RECEIVER_DETAIL, DEFAULT_ACK_TIMEOUT,
};
pub use models::{
    now_iso, Direction, HistoryQuery, HistoryRow, InboundFileRow, InboundFileState, InboundRow,
    InboundState, OutboundFileRow, OutboundFileState, OutboundRow, OutboundState, SyncEventRow,
    TransferFileCounts, SLOW_STORE_WRITE_MS,
};
pub use retention::{
    disk_usage_pct, evaluate_and_apply, DeleteOutcome, RetentionOutcome, RetentionPolicy,
};
pub use store::{ensure_history_columns, StandaloneSyncStore, SyncStore};

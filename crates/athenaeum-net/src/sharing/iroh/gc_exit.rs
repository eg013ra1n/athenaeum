//! The count of blob-store closes whose GC task is about to end through a
//! failed run (`StoreGc::close` in [`node`](super::node)).
//!
//! iroh-blobs 0.103's GC task ends only when a run fails, and logs that
//! failure at `error!`. Each deliberate close announces the one failure it
//! causes here; the logging layer in the host crate
//! (`logging::expected_gc_exit`) reads [`pending_blob_gc_exits`] and swallows
//! that many matching events and no more.

use std::sync::atomic::{AtomicUsize, Ordering};

static PENDING: AtomicUsize = AtomicUsize::new(0);

/// Announce that a blob store's GC task is about to end through a failed run
/// (called once per `StoreGc::close`).
pub(crate) fn expect_blob_gc_exit() {
    PENDING.fetch_add(1, Ordering::SeqCst);
    tracing::debug!("blob store gc closing");
}

/// The process-wide counter of announced, not yet seen GC exits.
pub fn pending_blob_gc_exits() -> &'static AtomicUsize {
    &PENDING
}

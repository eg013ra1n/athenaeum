//! The receive-side dedup decision surface the transport drives during the
//! offer/want/full-hashes handshake. The catalog-backed implementation
//! (`CatalogDedupResponder`) stays in [`crate::sync::responder`].

use crate::sharing::iroh::proto::{FullHashEntry, OfferEntry};

/// The receive-side dedup decision surface the transport drives during the
/// offer/want/full-hashes handshake.
pub trait DedupResponder: Send + Sync {
    /// Split an incoming offer into `(want, candidates)` rel_paths: `want` =
    /// offered frames whose sampling hash is absent locally (definitely new),
    /// `candidates` = sampling hash present (possible duplicate, needs a
    /// full-hash confirm). Input order is preserved within each bucket.
    fn want_for_offer(&self, entries: &[OfferEntry]) -> (Vec<String>, Vec<String>);

    /// Given the provider's full-file digests for the candidates, return the
    /// rel_paths that are STILL wanted — the sampling-hash collisions whose full
    /// hash does NOT match any local file. A true full-hash match is dropped.
    fn confirm_full_hashes(&self, entries: &[FullHashEntry]) -> Vec<String>;
}

//! The sync store: the trait, the DDL and the shared SQL helpers live in `athenaeum-transfer` (`SyncStore`,
//! `StandaloneSyncStore`); the catalog-backed store stays here in [`catalog_store`](super::catalog_store). This module
//! keeps the old `crate::sync::store::…` path for both.

pub use athenaeum_transfer::store::*;
pub use super::catalog_store::CatalogSyncStore;

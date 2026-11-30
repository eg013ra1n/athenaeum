//! Athenaeum's personal-sync transport: the iroh node, the wire types and control protocol, the package format, the
//! hub client and pairing.
//!
//! Nothing here knows the catalog, the settings or the app: `athenaeum-core` re-exports `sharing`, `package` and
//! `account` at their old paths and `pairing` as `sync::pairing`, and Perseus builds on this crate directly.

pub mod account;
pub mod package;
pub mod pairing;
pub mod sharing;

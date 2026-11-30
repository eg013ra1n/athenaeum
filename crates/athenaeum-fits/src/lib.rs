//! The catalog's FITS/XISF header reader: a header read into a `Frame` by the catalog's keyword rules.
//!
//! No catalog, no settings, no database: the rules are an explicit argument of every function that turns a header into
//! a frame. `athenaeum-core` re-exports every module at its old path.

pub mod coordinates;
pub mod fits_parser;
pub mod header_fallbacks;
pub mod models;

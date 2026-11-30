//! The catalog's FITS/XISF header reader: a header read into a `Frame` by the catalog's keyword rules.
//!
//! No catalog, no settings, no database: the rules are an explicit argument of every function that turns a header into
//! a frame. `athenaeum-core` re-exports `coordinates`, `fits_parser` and
//! `header_fallbacks` at their old paths and the three `models` types inside its own `models`.

pub mod coordinates;
pub mod fits_parser;
pub mod header_fallbacks;
pub mod models;

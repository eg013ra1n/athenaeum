// Athenaeum Core Library
// Shared business logic for desktop (Tauri) and web (Axum) frontends

pub mod models;
pub use athenaeum_fits::coordinates;
pub mod paths;
pub mod fingerprint;
pub mod calibration;
pub mod db;
pub mod fits_parser;
pub mod header_fallbacks;
pub mod fits_writer;
pub mod clustering;
pub mod collab;
pub mod settings;
pub mod sessions;
pub mod duplicates;
pub mod relinking;
pub mod frames_set_metadata;
pub mod logging;
pub mod events;
pub use starloom::{geometry, resample};
// Local-vs-network filesystem detection. Ungated (std/libc/windows-sys only):
// `integration::read_concurrency` and `collab::storage::sweep`'s network-
// volume sweep cadence both consume it.
pub mod storage_class;
// Free-space probe. Ungated (std/libc/windows-sys only): the stacking plan
// gate and the collab calibrate space check both consume it.
pub mod disk;
pub mod scanner;
pub mod monitor;
pub mod auto_merge;
pub mod export;
// rustafits (lib name `astroimage`) image pipeline — `render` feature.
#[cfg(feature = "render")]
pub mod rustafits_processor;
pub mod cache;
#[cfg(feature = "render")]
pub mod analysis;
#[cfg(feature = "render")]
pub mod flat_analysis;
// One star-measurement path (spec 2026-10-07): the stacking Measure stage's
// fit, β, frame aggregates, noise and sky statistic, `render`-gated like
// `analysis` so the Analysis tab can consume it without `stacking`. It lives in
// rustafits (`astroimage::star_measure`, moved verbatim at 0b6fb183 by its port
// plan); every `crate::star_measure::…` path resolves through this re-export.
#[cfg(feature = "render")]
pub use astroimage::star_measure;
pub mod orientation;
// catalog/gaia builds on both astroimage (proper-motion) and solvemyastro (cache).
#[cfg(all(feature = "render", feature = "solver"))]
pub mod catalog;
pub mod scope;
pub mod catalog_query;
pub mod mcp;
// plate_solve + registration consume both astroimage and solvemyastro.
#[cfg(all(feature = "render", feature = "solver"))]
pub mod plate_solve;
// HiPS sky-survey tiles for the Sky Chart background. Ungated: fs + reqwest only.
pub mod hips;
pub mod services;
pub mod archive;
pub mod file_op;
#[cfg(all(feature = "render", feature = "solver"))]
pub mod registration;
// stacking builds on astroimage (measurement) and, from Plan 3, registration.
#[cfg(all(feature = "render", feature = "solver"))]
pub mod stacking;
// ts_export references types from every render/solver-gated module; it is a
// build-time TS-generation harness driven only by tests/ts_contract.rs.
#[cfg(all(feature = "render", feature = "solver"))]
pub mod ts_export;
pub mod api;
pub mod updates;
// Shared test fixtures. Test-only — nothing outside `#[cfg(test)]` may use it.
#[cfg(test)]
pub(crate) mod test_support;
// integration/banded reads raw pixels via astroimage — `render` feature.
#[cfg(feature = "render")]
pub mod integration;
pub mod calibration_library;
// ZIP archives in the catalog: the one module that opens a zip (directory, headers, extraction).
pub mod zip_store;
// Personal-sync transport layer (Stage I). Transport-agnostic trait +
// in-process mock; ungated so the headless agent build includes it. No
// render/solver deps.
pub mod sharing;
// Portable package format (NDJSON manifest + payload files) for Stage I sync.
// Ungated — no render/solver deps, compiles in the headless build.
pub mod package;
// Sender-side sync engine (Stage I, task A4): SyncStore + outbound state machine
// + worker over a SharingTransport. Ungated — pure rusqlite/tokio, no
// render/solver deps, compiles in the headless build.
pub mod sync;
// App account layer (Stage II, task B4): hub client, the shared iroh device
// identity, OS-keychain token store. Ungated — no render/solver deps.
pub mod account;

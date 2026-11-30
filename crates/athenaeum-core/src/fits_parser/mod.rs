// FITS/XISF metadata parser module. The pure reader lives in `athenaeum-fits`; this module re-exports it at the old
// path and keeps `calibrated_light` (an export concern that reads the calibration library).

pub use athenaeum_fits::fits_parser::*;

pub mod calibrated_light;
pub use calibrated_light::{calibrated_light_identity, CalibratedIdentity, MasterRef};

#[cfg(test)]
mod zip_parity_tests;

//! Live exchange telemetry lives in [`crate::sharing::iroh::exchange_meter`]
//! (the transport writes it from its fetch and serve loops); this module
//! re-exports it at its old path.

pub use crate::sharing::iroh::exchange_meter::*;

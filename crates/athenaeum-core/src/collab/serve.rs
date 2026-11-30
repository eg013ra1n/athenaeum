//! The per-request serve check lives in [`crate::sharing::iroh::collab_serve`]
//! (the transport asks it before every get on the collab store); this module
//! re-exports it at its old path.

pub use crate::sharing::iroh::collab_serve::{
    decide, ServeDecision, ServeOracle, ServeRecord,
};

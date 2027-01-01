//! What:
//!  Shared support modules for the complete base image Rust integration controls.
//! Why:
//!  The controls read captured fixtures,
//!  evaluate Containerfile rules,
//!  drive `ensureTestBase` with scripted layers and walk sidecar sources.

pub mod containerfile_checks;
pub mod fixture_files;
pub mod marker_lock;
pub mod sidecar_source_guard;
pub mod source_sentinel;

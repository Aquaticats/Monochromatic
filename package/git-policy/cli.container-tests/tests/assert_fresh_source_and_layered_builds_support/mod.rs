//! What:
//!  Shared real-Cargo scratch,
//!  probe-crate,
//!  layered and sidecar fixture helpers for
//!  `assert_fresh_source_and_layered_builds.rs`.
//! Why:
//!  Every control needs an isolated Cargo home and a disposable tree under the build directory,
//!  and splitting by role keeps each file short and each helper easy to read.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // export * from './cargo-scratch';
//! // export * from './probe-crate';
//! ```

/// The disposable Cargo scratch folder and explicit child environment.
#[path = "cargo_scratch.rs"]
mod cargo_scratch;
pub use cargo_scratch::*;

/// The three-line probe crate,
/// its planted stale build state and real-Cargo commands.
#[path = "probe_crate.rs"]
mod probe_crate;
pub use probe_crate::*;

/// Real-Cargo controls for the fresh-build step and its refusals.
#[path = "fresh_build_controls.rs"]
mod fresh_build_controls;
pub use fresh_build_controls::*;

/// The layered stand-in control over the committed fixture crate and real Cargo check.
#[path = "layered_fixture.rs"]
mod layered_fixture;
pub use layered_fixture::*;

/// Materialized sidecar fixtures and the isolated child process that runs the Rust check.
#[path = "sidecar_fixture.rs"]
mod sidecar_fixture;
pub use sidecar_fixture::*;

/// The source snapshot fixture tree and its three-parent planning data path check.
#[path = "snapshot_fixture.rs"]
mod snapshot_fixture;
pub use snapshot_fixture::*;

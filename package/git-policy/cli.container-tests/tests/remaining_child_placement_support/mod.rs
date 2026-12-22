//! What:
//!  Shared fixture helpers and named case modules for the remaining child
//!  placement tests.
//! Why:
//!  One integration test binary runs every captured case and each case module
//!  stays short enough to read on its own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // mod remaining_child_placement_support;
//! ```

/// Fixture loading and disposable tree materialization.
#[path = "remaining_child_placement_fixture.rs"]
mod fixture;
/// Folder index,
/// sidecar and `#[path]` child placement cases.
#[path = "remaining_child_placement_path_cases.rs"]
mod path_cases;
/// Dead-link and round nine allow-list cases.
#[path = "remaining_child_placement_read_cases.rs"]
mod read_cases;

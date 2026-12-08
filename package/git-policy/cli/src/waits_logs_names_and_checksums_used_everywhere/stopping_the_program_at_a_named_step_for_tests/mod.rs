//! Lets a test stop or pause the program at a named step by setting an environment variable.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `fault_points_the_service_can_be_told_to_hit.rs`:
//!   test-only fault points of the commit service.
//! - `service_fault_hooks_test_support.rs`: Test-only hooks of the service's fault points: a control sets code to run, or a step to fail, at a.
//! - `test_only_switches.rs`:
//!   the one read of every test-only switch,
//!   which a build the release ships holds not at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping_the_program_at_a_named_step_for_tests/index.ts: one `export * from './file'` per module below.
//! ```
/// The one read of every test-only switch,
/// which a build the release ships holds not at all.
pub mod test_only_switches;

/// Test-only fault points of the commit service.
pub mod fault_points_the_service_can_be_told_to_hit;

/// Test-only transaction phase markers,
/// whose call stands in the release executable and the read of the variable does not
/// (`waits_logs_names_and_checksums_used_everywhere/stopping_the_program_at_a_named_step_for_tests/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature).
pub mod phase_markers_for_crash_tests;

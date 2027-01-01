//! Lets a test stop or pause the program at a named step by setting an environment variable.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `phase_markers_for_crash_tests.rs`:
//!   test-only transaction phase markers,
//!   whose call stands in the release executable and the read of the variable does not
//!   (`waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping_the_program_at_a_named_step_for_tests/index.ts: one `export * from './file'` per module below.
//! ```
/// Test-only transaction phase markers,
/// whose call stands in the release executable and the read of the variable does not
/// (`waits_logs_names_and_checksums_used_everywhere/the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature).
pub mod phase_markers_for_crash_tests;

/// The control that a build made without the `test-only-switches` feature reads none of the crate's test-only
/// variables;
/// never part of the release executable.
#[cfg(all(test, target_os = "linux"))]
#[path = "no_switch_is_read_without_its_feature_tests.rs"]
pub(crate) mod no_switch_is_read_without_its_feature_tests;

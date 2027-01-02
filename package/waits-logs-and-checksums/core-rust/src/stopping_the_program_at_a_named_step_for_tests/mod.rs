//! Lets a test stop or pause the program at a named step by setting an environment variable.
//!
//! Files in this folder,
//! each using only files listed before it:
//!
//! - `phase_markers_for_crash_tests.rs`:
//!   test-only transaction phase markers,
//!   whose call stands in the release executable and the read of the variable does not
//!   (`the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // stopping_the_program_at_a_named_step_for_tests/index.ts: one `export * from './file'` per module below.
//! ```
/// Test-only transaction phase markers,
/// whose call stands in the release executable and the read of the variable does not
/// (`the_one_read_every_test_only_switch_of_the_program_goes_through/test_only_switches.rs` answers nothing for it in a build without the `test-only-switches` feature).
pub mod phase_markers_for_crash_tests;

/// Test-only hooks of the service's fault points,
/// declared behind the switch a control build turns on.
#[cfg(any(test, feature = "test-only-switches"))]
pub mod service_fault_hooks_test_support;

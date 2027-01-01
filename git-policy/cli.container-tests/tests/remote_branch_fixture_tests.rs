//! Replay every committed branch verification reference case against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one suite over native-rented-branch.unit.test.ts and its sibling test files
//! ```

use monochromatic_empty_home as _;

/// Cleanup case replays.
mod remote_branch_cleanup_cases;
/// Command construction,
/// pattern rejection and binary boundary checks.
mod remote_branch_contract_cases;
/// Shared fixture loading,
/// normalization and native command stand-ins.
mod remote_branch_fixture_support;
/// Landing case replays.
mod remote_branch_landing_cases;
/// End-to-end main case replays.
mod remote_branch_main_cases;
/// Rented step case replays.
mod remote_branch_step_cases;
/// Printed lines,
/// masking,
/// settings and task case replays.
mod remote_branch_text_cases;
/// Worktree and branching case replays.
mod remote_branch_worktree_cases;

/// The original Date constructor accepts the boundary and refuses the next millisecond.
#[test]
fn remote_branch_clock_keeps_the_endpoints_and_marks_invalid_dates() {
    use git_policy_cli_container_tests::remote_branch_lines::time_text_of_milliseconds;
    const EDGE: i64 = 100_000_000 * 24 * 60 * 60 * 1_000;
    for epoch in [-EDGE, EDGE] {
        assert_ne!(time_text_of_milliseconds(epoch), "NaN:NaN:NaN");
        assert_eq!(
            time_text_of_milliseconds(epoch + epoch.signum()),
            "NaN:NaN:NaN"
        );
    }
    assert_eq!(time_text_of_milliseconds(i64::MIN), "NaN:NaN:NaN");
}

//! Replay every committed branch verification reference case against the Rust port.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // one suite over native-rented-branch.unit.test.ts and its sibling test files
//! ```

/// Shared fixture loading,
/// normalization and native command stand-ins.
mod remote_branch_fixture_support;
/// Printed lines,
/// masking,
/// settings and task case replays.
mod remote_branch_text_cases;
/// Worktree and branching case replays.
mod remote_branch_worktree_cases;
/// Landing case replays.
mod remote_branch_landing_cases;
/// Rented step case replays.
mod remote_branch_step_cases;
/// Cleanup case replays.
mod remote_branch_cleanup_cases;
/// End-to-end main case replays.
mod remote_branch_main_cases;
/// Command construction,
/// pattern rejection and binary boundary checks.
mod remote_branch_contract_cases;

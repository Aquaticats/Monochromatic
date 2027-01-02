//! What:
//!  The answer of one release smoke route and the text a refusal quotes,
//!  plus the bounded one-shot start the archive check uses to unpack with `tar`.
//! Why:
//!  The TypeScript release smoke command runs each route without a shell and records a status,
//!  both output streams,
//!  a timeout flag and a start problem;
//!  its checks and archive diagnostics read that same record.

/// Re-exports the command outcome,
/// the answer summary and the bounded runner moved to `git-policy-rented-try`.
pub use git_policy_rented_try::bounded_command::{
    CommandOutcome,
    answer_text_of,
    run_command,
};

/// Declares the sibling tests of the answer summary and the outcome record.
#[cfg(test)]
#[path = "release_smoke_running_a_command_tests.rs"]
mod release_smoke_running_a_command_tests;

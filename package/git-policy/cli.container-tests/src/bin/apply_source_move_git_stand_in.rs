//! What:
//!  The runnable stand-in Git program the apply-source-move command tests put on `PATH`.
//! Why:
//!  Tests exercise real command boundaries without running real Git or touching a checkout.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // #!/usr/bin/env node stand-in `git` fixture program
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the stand-in's answer body.
use git_policy_cli_container_tests::apply_source_move_git_stand_in_program::run_git_stand_in;
/// Import the process exit status type.
use std::process::ExitCode;

/// What:
///  `main` hands the stand-in program its process answer.
///  Its sibling an unrelated helper would make the executable name mean nothing.
/// Why:
///  The binary is copied as `git` into a disposable folder so the move starts it through `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node script top-level body
/// ```
fn main() -> ExitCode {
    return run_git_stand_in();
}

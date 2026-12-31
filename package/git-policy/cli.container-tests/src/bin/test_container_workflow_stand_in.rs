//! What:
//!  The runnable inert stand-in for the gate test-container workflow controls.
//! Why:
//!  One executable linked under the names podman,
//!  cargo,
//!  rustup and node records calls and answers from a scenario without touching real tools,
//!  containers,
//!  network or host services.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // #!/usr/bin/env node; const role = basename(process.argv[1]); ...
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import exit status type.
use std::process::ExitCode;

/// Import the stand-in dispatch implementation.
use git_policy_cli_container_tests::test_container_workflow_standin_other_roles::run_standin;

/// Answer as the role named by this executable's symlink.
fn main() -> ExitCode {
    return run_standin();
}

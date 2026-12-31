//! What:
//!  The tool lock check command:
//!  asks cargo whether each recorded manifest still resolves from its lockfile,
//!  prints one line per manifest and exits nonzero when any locked resolution failed.
//! Why:
//!  This is the Rust entry for `package/git-policy/cli/bin/native-lock-check.ts`,
//!  keeping its command-line refusals,
//!  report lines and exit status.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await runGateMain({ main });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the shared gate command exit path.
///
/// What:
///  `run_gate_main` calls the command body and turns a `NativeGateError` refusal into
///  one standard-error sentence and exit status one;
///  its sibling letting the error escape would print a Rust panic backtrace.
/// Why:
///  A refused option is a sentence a person acts on,
///  not a package defect.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runGateMain } from './native-gate-main.ts';
/// ```
use git_policy_cli_container_tests::gate_scope_gate_main::run_gate_main;
/// Import the command body.
///
/// What:
///  `run_tool_lock_check` parses the arguments,
///  runs the cargo resolutions and prints the report lines.
/// Why:
///  The binary stays a thin wrapper around the tested library body.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { main } from './native-lock-check.ts';
/// ```
use git_policy_cli_container_tests::tool_lock_check_command::run_tool_lock_check;
/// Import the typed process exit status.
///
/// What:
///  `ExitCode` is Rust's process exit status;
///  its sibling `std::process::exit` skips destructors and output flushing.
/// Why:
///  Returning it lets printed product lines flush before the process ends.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// What:
///  Runs the tool lock check over the process arguments and maps its status to an exit code.
/// Why:
///  The process contract is printed standard output,
///  printed standard error on a refusal and the exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runGateMain({ main });
/// ```
fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let status: i32 = run_gate_main(|| return run_tool_lock_check(arguments.as_slice()));
    if status == 0 {
        return ExitCode::SUCCESS;
    }
    return ExitCode::from(1);
}

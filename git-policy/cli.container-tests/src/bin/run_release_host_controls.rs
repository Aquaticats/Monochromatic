//! What:
//!  Runs the btrfs host controls on this host through the shared gate and prints its verdict.
//! Why:
//!  The release host gate's TypeScript entry calls the package's own `pants`
//!  task with one deadline and judges the printed status lines;
//!  this executable connects the real host control runner to the same gate.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exitCode = await runHostControlGate({
//!   filters: process.argv.slice(2).filter(argument => argument !== '--'),
//!   runHostControls: runHostControlsFromThisHost,
//!   print: printLine,
//! });
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
///  Imports the clap filter parser this command owns.
///  The sibling gate takes already-filtered words;
///  this parser drops every `--` and keeps hyphen-leading filters.
/// Why:
///  The deployed TypeScript command forwards every non-separator word.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const filters = process.argv.slice(2).filter(argument => argument !== '--');
/// ```
use git_policy_cli_container_tests::release_host_command_arguments::parse_test_filters;
/// What:
///  Imports the typed run records used by the runner closure.
///  The sibling gate's verdict types are returned by the gate;
///  the closure result needs the run and runner error types named.
/// Why:
///  The closure calls the real host control runner and hands its typed result to the gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { HostControlRun } from './native-release-host-control-run.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_control_records::{
    HostControlRun,
    HostControlRunError,
};
/// What:
///  Imports the fixed release deadline constant.
///  The sibling literal 10800 in this entry would duplicate the requirement.
/// Why:
///  The command gives the real runner the same deadline the TypeScript gate ships.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hostControlLimitSeconds } from './native-release-host-control-requirements.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_control_requirements::HOST_CONTROL_LIMIT_SECONDS;
/// What:
///  Imports the real host control runner over `pants`.
///  The sibling `run_host_controls_with_program` would accept an injected program name;
///  the release command runs the host's own `pants` program.
/// Why:
///  This is the runner the release gate waits for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostControlsOnThisHost } from './native-release-host-control-run.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_control_run::run_host_controls_on_this_host;
/// What:
///  Imports the shared gate that prints the waiting line and judges the run.
///  The sibling judge alone does not print or catch a runner failure;
///  the gate owns both branches and returns the exit status.
/// Why:
///  This entry only connects the typed filter list and real runner to that gate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runHostControlGate } from './native-release-host-controls.ts';
/// ```
use git_policy_cli_container_tests::smoke_execution_host_controls::run_host_control_gate;
/// What:
///  Imports the process argument iterator so this entry reads the words after its own name.
///  The sibling `std::env::args` panics on non-Unicode arguments;
///  `args_os` keeps them and the parser receives lossy text like Node's argv.
/// Why:
///  The command line may carry a path that is not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2)
/// ```
use std::env;
/// What:
///  Imports `ExitCode` for the process status.
///  Its sibling `std::process::exit` skips destructors and buffered output;
///  returning `ExitCode` lets standard streams flush before exit.
/// Why:
///  The gate answers zero for a passing run and one for a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1
/// ```
use std::process::ExitCode;
/// What:
///  Imports `Duration` for the fixed release deadline.
///  Its sibling bare seconds would lose the unit;
///  the host control runner takes a typed span.
/// Why:
///  The requirements ship the deadline in seconds and the runner takes a duration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// setTimeout(stop, hostControlLimitSeconds * 1000)
/// ```
use std::time::Duration;

/// What:
///  `main` reads the command words,
///  runs the host controls through the shared gate and returns its exit status.
/// Why:
///  This is the executable that replaces the TypeScript release host gate command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = await runHostControlGate({ ... });
/// ```
fn main() -> ExitCode {
    // `args_os` yields the program name first, then the command words.
    let mut arguments = env::args_os();
    // `next` discards the program name Node's `slice(2)` also skips.
    let _program_name = arguments.next();
    // `Vec::new` collects every remaining word as lossy UTF-8 text.
    let mut raw_words: Vec<String> = Vec::new();
    for argument in arguments {
        // `.to_string_lossy().into_owned()` owns one decoded argument word.
        raw_words.push(argument.to_string_lossy().into_owned());
    }
    // `parse_test_filters` applies the deployed separator rule through clap.
    let filters: Vec<String> = match parse_test_filters(raw_words.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => {
            // `eprint!` prints clap's refusal sentence on standard error.
            eprint!("{error}");
            // `ExitCode::from` answers clap's usage status two.
            return ExitCode::from(2);
        }
    };
    // `from_secs` turns the requirement's seconds into the runner deadline.
    let limit: Duration = Duration::from_secs(HOST_CONTROL_LIMIT_SECONDS);
    // `run_host_controls` forwards the gate's filter list to the real runner.
    let mut run_host_controls = |given: &[String]| -> Result<HostControlRun, HostControlRunError> {
        // `run_host_controls_on_this_host` starts `pants` with the typed limit.
        return run_host_controls_on_this_host(given, limit);
    };
    // `print_line` emits one gate line to standard output.
    let mut print_line = |line: &str| println!("{line}");
    // `run_host_control_gate` prints the verdict and returns zero or one.
    let status: i32 =
        run_host_control_gate(filters.as_slice(), &mut run_host_controls, &mut print_line);
    // `try_from` maps the small status to the byte `ExitCode::from` takes.
    let status_byte: u8 = u8::try_from(status).unwrap_or(1);
    // `ExitCode::from` returns the process status after streams flush.
    return ExitCode::from(status_byte);
}

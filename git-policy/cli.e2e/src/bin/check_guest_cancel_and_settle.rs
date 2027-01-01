//! What:
//!  The runnable guest cancel-and-settle driver CLI.
//! Why:
//!  It keeps the TypeScript driver's five step words,
//!  shared flags,
//!  backend and log-folder defaults,
//!  and refusal sentences while running through the shared guest execution helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node package/git-policy/cli/e2e/cancel-and-settle-commands-guest.ts <create|prepare|run|destroy|all> [--name <guest>] [--log-dir <dir>] [--keep-guest] [--backend <kind>]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the runner that starts each child command through the shared supervisor.
///
/// What:
///     `SupervisorProgramRunner` starts commands through the shared process supervisor,
///     with an optional replaced child environment;
///     its sibling a plain spawn would skip the supervisor's deadlines and capture.
/// Why:
///     every guest command the driver starts runs under the supervisor.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SupervisorProgramRunner } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the reporter that prints kept guests and errors.
///
/// What:
///     `TerminalGuestRunReporter` prints kept guests on stdout and errors on stderr;
///     its sibling a silent reporter would hide a kept guest a person must remove.
/// Why:
///     the driver's report is the one a person reads after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalGuestRunReporter } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
/// Import the record of guests a process already prepared.
///
/// What:
///     `PreparedGuests` holds the guests a process has already prepared its shared folder for;
///     its sibling preparing again would write the folder twice.
/// Why:
///     the driver prepares the shared folder once and hands the record on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the driver's option parsing,
/// step dispatch and script helpers.
///
/// What:
///     `ProcessEnvironment` is one process environment as a sorted map,
///     `DriverEnvironment` is the environment facts the backend resolution reads,
///     `DriverInvocation` is the parsed options and resolved backend of one driver run,
///     `parse_driver_command` parses the command line with the shared clap grammar,
///     `resolve_driver_invocation` resolves options,
///     backend and backend words,
///     `validate_step_and_make_log_folder` refuses an unknown step and makes the log folder,
///     `dispatch_driver_step` runs one validated step,
///     and `package_root_from_manifest` resolves the package folder from the manifest directory;
///     their sibling inlining these would bloat this entry.
/// Why:
///     the executable keeps the TypeScript driver's step words,
///     defaults and refusal sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dispatchDriverStep, parseDriverCommand, packageRootFromManifest, resolveDriverInvocation, validateStepAndMakeLogFolder } from './check-guest-cancel-and-settle.ts';
/// ```
use git_policy_cli_e2e::check_guest_cancel_and_settle::{
    DriverEnvironment,
    DriverInvocation,
    ProcessEnvironment,
    dispatch_driver_step,
    package_root_from_manifest,
    parse_driver_command,
    resolve_driver_invocation,
    validate_step_and_make_log_folder,
};
/// Import the runner a check environment names for this driver's children.
///
/// What:
///     `supervisor_runner_from_environment` gives children the check environment when
///     CHECK_HOME is named and otherwise returns the process-inheriting runner;
///     its sibling a bare runner would ignore the check home a test names.
/// Why:
///     the executable binds every child it starts through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromEnvironment } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_environment;
/// Import the borrowed and owned path types.
///
/// What:
///     `Path` is a borrowed filesystem path and `PathBuf` its owned sibling;
///     `PathBuf` holds the log folder and package root paths the driver builds.
/// Why:
///     the driver joins a folder with a file name and passes paths to the step runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the executable reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Print one refusal line in JavaScript Error string form.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.error(`${error.name}: ${error.message}`);
/// ```
fn print_refusal(
    name: &str,
    message: &str,
) {
    // Keep the class name and sentence on standard error.
    eprintln!("{name}: {message}");
}

/// Parse the command line and run the selected driver step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // top-level await of cancel-and-settle-commands-guest.ts
/// ```
fn main() -> ExitCode {
    // Collect this process's argument words once for the shared clap parser.
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse_driver_command(arguments.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => error.exit(),
    };
    // Resolve the repository package folder from this crate's compile-time location.
    let package_root: PathBuf =
        match package_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR"))) {
            Ok(found) => PathBuf::from(found),
            Err(message) => {
                print_refusal("Error", message.as_str());
                return ExitCode::FAILURE;
            }
        };
    // Read the driver's own environment into a value tests can also inject.
    let process_environment: ProcessEnvironment = ProcessEnvironment::from_process();
    let driver_environment: DriverEnvironment =
        DriverEnvironment::from_process_environment(&process_environment);
    // Resolve options and the backend before step validation, as the TypeScript driver does.
    let invocation: DriverInvocation =
        match resolve_driver_invocation(&command, package_root.as_path(), &driver_environment) {
            Ok(resolved) => resolved,
            Err(error) => {
                print_refusal(error.name(), error.message());
                return ExitCode::FAILURE;
            }
        };
    // Refuse an unknown step before making its log folder.
    if let Err(error) = validate_step_and_make_log_folder(&invocation.options) {
        print_refusal(error.name(), error.message());
        return ExitCode::FAILURE;
    }
    // Build the production child runner, including CHECK_HOME when this run names one.
    let mut runner: SupervisorProgramRunner =
        match supervisor_runner_from_environment(&process_environment.variables) {
            Ok(built) => built,
            Err(error) => {
                print_refusal(error.name(), error.message());
                return ExitCode::FAILURE;
            }
        };
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    // Dispatch the validated step and report its refusal with status one.
    return match dispatch_driver_step(
        &invocation,
        package_root.as_path(),
        &mut runner,
        &mut prepared,
        &mut reporter,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            print_refusal(error.name(), error.message());
            ExitCode::FAILURE
        }
    };
}

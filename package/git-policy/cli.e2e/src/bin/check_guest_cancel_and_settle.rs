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
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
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
use std::path::{
    Path,
    PathBuf,
};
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
    let package_root: PathBuf = match package_root_from_manifest(Path::new(env!("CARGO_MANIFEST_DIR"))) {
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
    let invocation: DriverInvocation = match resolve_driver_invocation(
        &command,
        package_root.as_path(),
        &driver_environment,
    ) {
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
    // Build the child environment, including CHECK_HOME when this run names one.
    let child_variables: Vec<(String, String)> =
        match process_environment.guest_driver_child_environment() {
            Ok(variables) => variables,
            Err(error) => {
                print_refusal(error.name(), error.message());
                return ExitCode::FAILURE;
            }
        };
    // Start children through the shared program supervisor with that environment.
    let mut runner: SupervisorProgramRunner =
        SupervisorProgramRunner::with_environment(child_variables);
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

//! What:
//!  The runnable removal-force guest driver binary.
//! Why:
//!  It is the Rust entry equivalent of `e2e/removal-force-guest.ts`:
//!  it parses the documented flags with `clap`,
//!  reads the backend environment and provider record folder,
//!  and drives the reusable removal-force module through the shared program supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // node e2e/removal-force-guest.ts <create|prepare|build|arm|destroy|all> [--name <guest>] [--log-dir <dir>]
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's derive parser trait.
/// What:
///     `Parser::parse` reads process arguments into the typed command and
///     prints clap's usage error before exiting on a grammar refusal
///     (sibling `try_parse_from` returns the error for tests).
/// Why:
///     The binary lets clap own the command-line interface and exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Parser } from 'clap';
/// ```
use clap::Parser;

/// Import the reusable driver's public entry points and constants.
/// What:
///     `RemovalForceCommand`,
/// `RemovalForceCliEnvironment`,
///     `run_removal_force_command`,
/// `DEFAULT_GUEST_NAME`,
///     `default_log_directory` and `package_root_above_crate` are the driver surface this executable binds.
/// Why:
///     The binary stays thin and starts no guest logic of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { options, steps } from './removal-force-guest.ts';
/// ```
use git_policy_cli_e2e::check_guest_removal_force::{
    DEFAULT_GUEST_NAME,
    RemovalForceCliEnvironment,
    RemovalForceCommand,
    default_log_directory,
    package_root_above_crate,
    run_removal_force_command,
};
/// Import the runner a check home names for this driver's children.
///
/// What:
///     `supervisor_runner_from_process_check_home` responds to a named CHECK_HOME with that
///     check's complete child environment and otherwise returns the process-inheriting runner;
///     its sibling a bare runner would ignore the check home a test names.
/// Why:
///     the binary binds every child it starts through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromProcessCheckHome } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;

/// Import the production program supervisor runner.
/// What:
///     `SupervisorProgramRunner` starts step,
///     quiet,
///     visible and host-query commands through the shared
///     `starting-and-watching-programs` supervisor with process-group cleanup
///     (sibling test fakes implement the same `ProgramRunner` trait).
/// Why:
///     Real `mvm`,
///     `tar` and recipe commands run under the accepted supervisor and bounds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// Import the terminal whole-run reporter.
/// What:
///     `TerminalGuestRunReporter` prints kept-guest lines on standard output
///     and keep/destroy failures on standard error (sibling test reporters record those lines).
/// Why:
///     The whole run's user-facing lines match the TypeScript console calls.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;

/// Import the process exit code type.
/// What:
///     `ExitCode` returns a status after standard streams flush (sibling `std::process::exit` skips destructors).
/// Why:
///     The binary reports success or a guest driver refusal cleanly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = status;
/// ```
use std::process::ExitCode;

/// What:
///  Parse the command line,
///  run the removal-force driver through the production supervisor and report one refusal as `ErrorName: message`.
/// Why:
///  The entry keeps the CLI grammar,
///  defaults and error text visible while the reusable module owns behavior.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try {
///   const backend = guestBackend();
///   const runOptions = options();
///   ...
/// } catch (error) {
///   process.stderr.write(`${error.name}: ${error.message}\n`);
///   process.exitCode = 1;
/// }
/// ```
fn main() -> ExitCode {
    // What: Parse the arguments through clap's typed command.
    // Why: Clap owns usage errors and the documented flags.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = process.argv.slice(2);
    // ```
    let command: RemovalForceCommand = RemovalForceCommand::parse();
    // What: Read the backend word,
    // home and provider record override once.
    // Why: The reusable command takes environment values as a record.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const backend = guestBackend();
    // ```
    let environment: RemovalForceCliEnvironment = RemovalForceCliEnvironment::from_process();
    // What: Build the old driver's default log folder beside this package.
    // Why: A run with no `--log-dir` keeps the TypeScript default path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = resolve(import.meta.dirname, '..', 'target', 'removal-force-guest-logs');
    // ```
    let default_log_dir: String = default_log_directory();
    // What: Find the repository package root for the wrapper snapshot.
    // Why: The snapshot copy reads crates below `package`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let package_root = package_root_above_crate();
    // What: Create the production runner that starts real guest commands.
    // Why: The accepted supervisor owns the step process groups and bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // runStepCommand spawns mvm, node and tar
    // ```
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::from(1);
        }
    };
    // What: Create the reporter that prints whole-run lines.
    // Why: The shared lifecycle reports kept guests and destruction failures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log(...); console.error(...);
    // ```
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    // What: Run the command through the reusable driver.
    // Why: Every validation,
    // log and guest command follows the captured order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(runOptions);
    // ```
    let outcome = run_removal_force_command(
        &command,
        &environment,
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
        package_root.as_path(),
        &mut runner,
        &mut reporter,
    );
    return match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => {
            // What: Print the refusal class and sentence on standard error.
            // Why: The captured TypeScript failure line carries both.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write(`${error.name}: ${error.message}\n`);
            // ```
            eprintln!("{}: {}", refusal.name(), refusal.message());
            ExitCode::from(1)
        }
    };
}

//! What:
//!  The real deferred-origin guest driver executable.
//! Why:
//!  This is the Rust replacement for `package/git-policy/cli/e2e/deferred-origin-check-guest.ts`:
//!  it parses the same step and flags with clap,
//!  reads the same backend environment,
//!  and runs the shared guest commands through the program supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const chosen = guestDriverOptions({ argv: process.argv.slice(2), defaultName: 'deferred-origin-check', defaultLogDir });
//! await steps[chosen.step](chosen);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's error type for the parse refusal branch.
/// What:
///     `clap::Error` carries the exit status and preformatted message of a
///     rejected command line (sibling `Parser::parse` exits inside clap).
/// Why:
///     The binary prints clap's own diagnostics and returns its status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // parseArgs throws ERR_PARSE_ARGS_UNKNOWN_OPTION
/// ```
use clap::Error;

/// Import the process exit status type.
/// What:
///     `ExitCode` returns a typed status after streams flush (sibling `process::exit` skips destructors).
/// Why:
///     The binary reports the driver's refusal as status 1 and clap's status otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Import the production program supervisor runner.
/// What:
///     `SupervisorProgramRunner` starts each command through the shared supervisor with captured logs,
/// bounds and process-group stop (sibling `with_environment` replaces the child environment for fixtures).
/// Why:
///     A real run inherits the caller's environment and starts real programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;

/// Import the shared whole-run reporter that prints to terminal streams.
/// What:
///     `TerminalGuestRunReporter` writes keep-guest lines to standard output and
///     refusal lines to standard error (sibling custom reporters capture).
/// Why:
///     The shared lifecycle's messages reach a person exactly as TypeScript printed them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// console.log(...); console.error(...);
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;

/// Import the driver's reusable command,
/// environment and run entry.
/// What:
///     `parse_deferred_origin_command` parses clap flags;
///     `DeferredOriginEnvironment::from_process` reads the process variables;
///     `default_log_dir` and `package_root_of_this_crate` resolve paths from the manifest;
/// `run_deferred_origin_command` executes one step.
/// Why:
///     The binary stays a thin entry over the tested library module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestDriverOptions, guestBackend, runWholeGuestRun } from '../bin/...';
/// ```
use git_policy_cli_e2e::check_guest_deferred_origin::{
    default_log_dir,
    package_root_of_this_crate,
    run_deferred_origin_command,
};
/// Import the parser of the driver's own command line.
///
/// What:
///     `parse_deferred_origin_command` reads the step word and flags of one driver run;
///     its sibling clap's own parse would refuse rather than apply the driver's defaults.
/// Why:
///     the binary keeps the TypeScript driver's words and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseDeferredOriginCommand } from './check-guest-deferred-origin-command.ts';
/// ```
use git_policy_cli_e2e::check_guest_deferred_origin_command::parse_deferred_origin_command;
/// Import the environment record the driver's backend resolution reads.
///
/// What:
///     `DeferredOriginEnvironment` holds the process variables the driver reads;
///     its sibling reading variables directly would make a fixture unable to inject them.
/// Why:
///     the binary builds the environment from the process once and hands it on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DeferredOriginEnvironment } from './check-guest-deferred-origin-environment.ts';
/// ```
use git_policy_cli_e2e::check_guest_deferred_origin_environment::DeferredOriginEnvironment;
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

/// Parse the command line,
/// run the driver step and report its refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await main(process.argv.slice(2));
/// ```
fn main() -> ExitCode {
    // What: Copy the arguments after the program name.
    // Why:  The parser expects only the driver's own words.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = process.argv.slice(2);
    // ```
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // What: Parse the words with clap and report its own refusals.
    // Why:  A mistyped flag or missing value exits with clap's status and
    //       message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = parseDeferredOriginCommand(argv);
    // ```
    let command = match parse_deferred_origin_command(argv.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => return report_parse_error(&error),
    };
    // What: Build the production runner that inherits this process's
    // environment.
    // Why:  Real `mvm`, `node` and `tar` run from PATH as before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // Node spawn inherits process.env
    // ```
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::from(1);
        }
    };
    // What: Build the reporter that prints the shared lifecycle lines.
    // Why:  Keeping and destroy-failure lines reach stdout and stderr.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log / console.error
    // ```
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    // What: Read `MVM_BACKEND`, `HOME` and `MVM_PROVIDER_RECORDS_DIR` once.
    // Why:  Backend selection and the virtual provider record use them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { backendEnv: process.env.MVM_BACKEND, home: os.homedir(), providerRecordsOverride: process.env.MVM_PROVIDER_RECORDS_DIR };
    // ```
    let environment: DeferredOriginEnvironment = DeferredOriginEnvironment::from_process();
    // What: Resolve the default log folder and the package snapshot root.
    // Why:  Neither depends on the current directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const defaultLogDir = resolve(import.meta.dirname, '..', 'target', 'deferred-origin-guest-logs');
    // ```
    let default_log_directory: String = default_log_dir();
    let package_root: std::path::PathBuf = package_root_of_this_crate();
    // What: Run the step and print the first refusal with its class name.
    // Why:  A caught refusal shows `Error:` or `GuestDriverError:` and exits 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await step(chosen); } catch (error) { console.error(String(error)); process.exit(1); }
    // ```
    return match run_deferred_origin_command(
        &command,
        &environment,
        default_log_directory.as_str(),
        package_root.as_path(),
        &mut runner,
        &mut reporter,
    ) {
        Ok(()) => ExitCode::SUCCESS,
        Err(refusal) => {
            eprintln!("{}: {}", refusal.name(), refusal.message());
            ExitCode::from(1)
        }
    };
}

/// Print one clap refusal and answer its exit status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.stderr.write(error.message); process.exitCode = error.exitCode;
/// ```
fn report_parse_error(error: &Error) -> ExitCode {
    // What: Remember clap's exit status before printing the error.
    // Why:  Printing consumes the diagnostic stream and the status must stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = error.exitCode;
    // ```
    let code: i32 = error.exit_code();
    // What: Print the clap message to the stream it selects.
    // Why:  Usage errors go to stderr and help to stdout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // error.print();
    // ```
    if let Err(print_error) = error.print() {
        eprintln!("{print_error}");
    }
    // What: Convert clap's nonnegative status into `ExitCode`.
    // Why:  A status outside one byte cannot be returned and falls back to 1.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = code;
    // ```
    return ExitCode::from(match u8::try_from(code) {
        Ok(status) => status,
        Err(_out_of_range) => 1,
    });
}

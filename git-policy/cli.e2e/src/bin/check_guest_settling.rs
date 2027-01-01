//! What:
//!  The runnable Rust entry of the settling-command guest driver.
//! Why:
//!  This replaces `package/git-policy/cli/e2e/settling-command-guest.ts` with clap parsing,
//!  the shared program supervisor and the existing guest helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const runOptions = options();
//! await step(runOptions);
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's parser trait for the runnable command.
/// What:
///     `Parser` gives `parse()` for the typed `CheckGuestSettlingCommand`.
/// Why:
///     The binary parses its own command line with clap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use clap::Parser;

/// Import the shared production runner and terminal reporter.
/// What:
///     `SupervisorProgramRunner` runs child programs through the shared supervisor;
/// `TerminalGuestRunReporter` prints the whole-run lines.
/// Why:
///     Production runs real commands and prints the keep and failure lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // spawn and console lines of the TypeScript driver
/// ```
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
/// Import the reporter that prints kept guests and errors.
///
/// What:
///     `TerminalGuestRunReporter` prints kept guests on stdout and errors on stderr;
///     its sibling a silent reporter would hide a kept guest a person must remove.
/// Why:
///     the binary prints the whole-run lines a person reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalGuestRunReporter } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;

/// Import the driver's command and entry modules.
/// What:
///     `CheckGuestSettlingCommand` parses flags and `run_check_guest_settling` dispatches the chosen step.
/// Why:
///     The binary stays a thin caller around the reusable library module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // from './check_guest_settling_*.ts'
/// ```
use git_policy_cli_e2e::check_guest_settling_command::CheckGuestSettlingCommand;
/// Import the settling entry and its refusal type.
///
/// What:
///     `run_check_guest_settling` runs the chosen step,
///     `CheckGuestSettlingFailure` is the typed refusal carrying the class name and sentence,
///     and `package_root_from_manifest_dir` finds the package root from the manifest folder;
///     their sibling inlining the entry would bloat this binary.
/// Why:
///     the binary stays a thin caller around the reusable library module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageRootFromManifestDir, runCheckGuestSettling } from './check-guest-settling-entry.ts';
/// ```
use git_policy_cli_e2e::check_guest_settling_entry::{
    CheckGuestSettlingFailure,
    package_root_from_manifest_dir,
    run_check_guest_settling,
};
/// Import the record of the environment the driver reads.
///
/// What:
///     `CheckGuestSettlingEnvironment` holds the process values the driver reads once;
///     its sibling reading the process directly would make a fixture unable to inject them.
/// Why:
///     the binary reads the environment once and hands the record to the entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CheckGuestSettlingEnvironment } from './check-guest-settling-environment.ts';
/// ```
use git_policy_cli_e2e::check_guest_settling_environment::CheckGuestSettlingEnvironment;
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

/// Import `Path` for the compile-time manifest directory.
/// What:
///     `Path` borrows the manifest folder used to find the package root.
/// Why:
///     The default log folder and snapshot root follow the checked-out package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// resolve(import.meta.dirname, '../../..');
/// ```
use std::path::Path;

/// What:
///  Run one driver command and report a refusal on standard error.
/// Why:
///  The process exits with status one for backend and step refusals,
///  as the TypeScript driver does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// try { await step(runOptions); } catch (error) { console.error(String(error)); process.exitCode = 1; }
/// ```
fn main() {
    // Parse the command line with clap.
    // Why: Unknown flags and missing values are clap grammar refusals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const command = CheckGuestSettlingCommand.parse();
    // ```
    let command: CheckGuestSettlingCommand = CheckGuestSettlingCommand::parse();
    // Read this process's environment once.
    // Why: The library takes the environment as a typed value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const environment = { backendWord: process.env.MVM_BACKEND, ... };
    // ```
    let environment: CheckGuestSettlingEnvironment = CheckGuestSettlingEnvironment::from_process();
    // Resolve the package folder from this crate's manifest directory.
    // Why: No default path depends on the current working directory.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packageRoot = resolve(import.meta.dirname, '../../..');
    // ```
    let manifest_dir: &Path = Path::new(env!("CARGO_MANIFEST_DIR"));
    let package_root = package_root_from_manifest_dir(manifest_dir);
    // Run the chosen step with the production runner and terminal reporter.
    // Why: This is what a person starts by hand or from a task.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await step(runOptions);
    // ```
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    };
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    let outcome: Result<(), CheckGuestSettlingFailure> = run_check_guest_settling(
        &command,
        &environment,
        package_root.as_path(),
        &mut runner,
        &mut reporter,
    );
    if let Err(failure) = outcome {
        eprintln!("{}", failure.error_line());
        std::process::exit(1);
    }
}

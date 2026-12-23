//! The Rust entry point for the ZFS step 21 guest driver.
//! Why:
//!  The TypeScript driver's seven step words,
//!  defaults,
//!  backend checks,
//!  child environment and output lines run through this executable,
//!  and a person or Pants invokes it with the shared guest flags.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! node e2e/zfs-step-21-guest.ts <step> [--name <guest>] [--log-dir <dir>] [--backend <kind>]
//! ```

/// Import the driver's command selection.
/// What:
///  `select_step21_command` reads the backend,
///  shared clap flags and defaults (sibling direct parsing would drift from the shared grammar).
/// Why:
///  The binary uses the same selection the captured cases test.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = options({ argumentsRead: runArguments({ argv }) });
/// ```
use git_policy_cli_e2e::check_guest_zfs_step_21_cli::{
    CliSelectionError,
    select_step21_command,
};
/// Import the default guest name,
/// default log folder and package root helpers.
/// What:
///  The constants module owns the fixed defaults and repository package folder (sibling inline text would duplicate them).
/// Why:
///  A command line that names no name or folder uses the captured defaults.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const defaultGuestName = 'zfs-r13-step-21-arms';
/// ```
use git_policy_cli_e2e::check_guest_zfs_step_21_constants::{
    DEFAULT_GUEST_NAME,
    default_log_folder,
    package_root,
};
/// Import the shared check-home child runner builder.
/// What:
///  `supervisor_runner_from_process_check_home` maps an optional `CHECK_HOME`
///  to the child's complete variables or the process-inheriting runner.
/// Why:
///  The supervisor child environment must follow the captured helper.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const given = await environmentAGuestDriversChildIsGiven();
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
/// Import the complete step dispatcher.
/// What:
///  `run_selected_step` validates the step,
///  makes the log folder and runs the selected operation (sibling per-step code here would hide ordering).
/// Why:
///  The binary and tests share one complete driver dispatch.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// await runTheStep(chosen);
/// ```
use git_policy_cli_e2e::check_guest_zfs_step_21_steps::run_selected_step;
/// Import the shared production runner and terminal reporter.
/// What:
///  `SupervisorProgramRunner` starts bounded child process groups through the shared supervisor;
///  `TerminalGuestRunReporter` prints the lifecycle's kept and failure lines.
/// Why:
///  A real run uses the accepted supervisor and the captured console lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// spawn(program, argumentWords, { detached: true });
/// console.error(`${label}: no guest was destroyed, ...`);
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
/// Import the shared provider record folder resolver.
/// What:
///  `provider_records_folder` applies `MVM_PROVIDER_RECORDS_DIR` or the home fallback (sibling hand joining would drift).
/// Why:
///  A `local-beam-gcloud` run reads its concrete provider under that folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// providerRecordsFolder();
/// ```
use git_policy_cli_container_tests::guest_options_backend::provider_records_folder;
/// Import the owned filesystem path type for the home and record folders.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path and `Path` its borrowed sibling;
///     its sibling a `String` would lose the platform's own path handling.
/// Why:
///     the binary holds the home and provider record folders it resolves as owned paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    PathBuf,
};
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the binary returns the driver status without skipping cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Run one driver command from the process arguments and environment.
/// What:
///  `main` selects the command,
///  builds the child environment and supervisor,
///  runs the selected step and prints one refusal line on failure.
/// Why:
///  A person or Pants reads the captured exit status and error sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// guestBackend();
/// await runTheStep(chosen);
/// ```
fn main() -> ExitCode {
    // Gather the command words after the program path.
    // Why: The shared parser takes the same slice the TypeScript driver received.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const words = process.argv.slice(2);
    // ```
    let argv: Vec<String> = std::env::args().skip(1).collect();
    // Read the backend environment word when the line names none.
    // Why: Resolution falls through to `MVM_BACKEND` exactly as the TypeScript helper.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // env: process.env
    // ```
    let env_word: Option<String> = std::env::var("MVM_BACKEND").ok();
    // Compute the default log folder from this crate's repository layout.
    // Why: The default matches the TypeScript driver's own package target folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(import.meta.dirname, '..', defaultLogFolder);
    // ```
    let default_log_dir: String = default_log_folder();
    // Select the backend,
    // options and chosen guest.
    // Why: A refused backend or clap grammar stops before any guest command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const chosen = options(...); guestBackend();
    // ```
    let selected = match select_step21_command(
        argv.as_slice(),
        env_word.as_deref(),
        DEFAULT_GUEST_NAME,
        default_log_dir.as_str(),
    ) {
        // A valid selection continues with its typed values.
        // Why: The step dispatcher takes the options and backend records.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const chosen = options(...);
        // ```
        Ok(selection) => selection,
        // Print a backend refusal as its class name and sentence.
        // Why: The TypeScript throws that error before any step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error(message);
        // ```
        Err(CliSelectionError::Refusal(refusal)) => {
            // Write the captured error line to standard error.
            // Why: A person reads the reason and a caller reads the nonzero status.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(String(error));
            // ```
            eprintln!("{}: {}", refusal.name(), refusal.message());
            return ExitCode::from(1);
        }
        // Print clap's diagnostic for a malformed shared command line.
        // Why: Clap knows the usage and argument name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.error(error.message);
        // ```
        Err(CliSelectionError::Clap(error)) => {
            // Write clap's diagnostic to standard error.
            // Why: A mistyped flag needs the shared grammar's explanation.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(error.message);
            // ```
            eprintln!("{error}");
            return ExitCode::from(1);
        }
    };
    // Build the supervisor with the check-home child environment when one is named.
    // Why: Real runs inherit this process's environment while check runs keep only their own folders.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const given = await environmentAGuestDriversChildIsGiven();
    // spawn(program, args, { env: given.variables });
    // ```
    let mut runner: SupervisorProgramRunner =
        match supervisor_runner_from_process_check_home() {
            // A built runner carries the named check home or inherits this process's environment.
            // Why: One shared helper owns both branches.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return new SupervisorProgramRunner({ environment });
            // ```
            Ok(built) => built,
            // A folder failure is reported as a plain Error line.
            // Why: No guest command should start when the child home cannot be made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // throw error;
            // ```
            Err(error) => {
                eprintln!("Error: {error}");
                return ExitCode::from(1);
            }
        };
    // Build the reporter that prints lifecycle lines.
    // Why: `all` reports kept guests and destruction failures on the console.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // console.log / console.error
    // ```
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    // Resolve the provider record folder from HOME and its override.
    // Why: A virtual-provider machine reads its concrete provider there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // providerRecordsFolder();
    // ```
    let home: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let provider_override: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
    let provider_records_directory: PathBuf =
        provider_records_folder(home.as_path(), provider_override.as_deref());
    // Resolve the repository package folder for snapshot copies.
    // Why: The snapshot list reads each crate below the package folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resolve(import.meta.dirname, '../../..');
    // ```
    let package_root: PathBuf = package_root();
    // Run the selected step over the concrete supervisor.
    // Why: The dispatcher owns validation,
    // folder creation and step order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await runTheStep(chosen);
    // ```
    let result = run_selected_step(
        &selected.options,
        &selected.backend,
        package_root.as_path(),
        provider_records_directory.as_path(),
        &mut runner,
        &mut reporter,
    );
    // Convert the run result into the process exit status.
    // Why: A refusal prints its class and sentence and ends nonzero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // process.exitCode = 0 or 1;
    // ```
    return match result {
        // A zero-ending step exits successfully with no extra line.
        // Why: Successful recipe and arm steps print nothing themselves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return;
        // ```
        Ok(()) => ExitCode::SUCCESS,
        // A refused step prints its class name and sentence on standard error.
        // Why: The TypeScript uncaught error names the class and message.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw error;
        // ```
        Err(refusal) => {
            // Write the refusal line to standard error.
            // Why: A caller reads what failed.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.error(String(error));
            // ```
            eprintln!("{}: {}", refusal.name(), refusal.message());
            ExitCode::from(1)
        }
    };
}

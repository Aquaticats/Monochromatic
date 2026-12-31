//! What:
//!  The runnable removal-lineage guest driver CLI.
//! Why:
//!  It keeps the TypeScript driver's step words and flags while binding every
//!  command to the shared Rust guest operations and the replacement exit status and diagnostic line.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await import('./e2e/removal-lineage-proof-guest.ts');
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// What:
/// The shared supervisor runner and terminal run reporter.
/// Why:
/// Production uses the accepted process supervisor and captured output lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawn } from 'node:child_process';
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

/// What:
/// The shared prepared-guest state.
/// Why:
/// The shared folder preparation happens once per process for one guest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const prepared = new Set<string>();
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;

/// What:
/// The reusable removal-lineage CLI entry and its error record.
/// Why:
/// The binary only reads process arguments/environment and reports the result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // removal-lineage-proof-guest.ts command line
/// ```
use git_policy_cli_e2e::check_guest_removal_lineage_cli::{
    GuestRemovalLineageCliError,
    run_removal_lineage_cli,
};
/// Import the reader of the repository package folder.
///
/// What:
///     `package_root_of_this_checkout` answers the repository package folder holding every wrapper crate snapshot entry;
///     its sibling reading the working directory would fail when the run starts elsewhere.
/// Why:
///     the driver is given the repository package folder it resolves its snapshot entries from.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { packageRootOfThisCheckout } from './check-guest-removal-lineage-driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_removal_lineage_driver::package_root_of_this_checkout;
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
/// Import the owned filesystem path type.
///
/// What:
///     `PathBuf` is an owned,
///     growable filesystem path and `Path` its borrowed sibling;
///     its sibling a `String` would lose the platform's own path handling.
/// Why:
///     the binary holds the package folder it hands the driver as an owned path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Run one removal-lineage driver command line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv, defaultName, defaultLogDir });
/// await step(chosen);
/// ```
fn main() {
    // Read the process inputs without changing this process's environment.
    // Why: The CLI is the process boundary while the reusable module stays pure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const argv = process.argv.slice(2); const env = process.env.MVM_BACKEND;
    // ```
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let backend_env: Option<String> = std::env::var("MVM_BACKEND").ok();
    let home: PathBuf = match std::env::var_os("HOME") {
        Some(value) => PathBuf::from(value),
        None => PathBuf::from("/"),
    };
    let provider_records_override: Option<String> = std::env::var("MVM_PROVIDER_RECORDS_DIR").ok();
    let package_root: PathBuf = package_root_of_this_checkout();
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            std::process::exit(1);
        }
    };
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    // Run the selected step and print one named diagnostic on refusal.
    // Why: Success exits zero and every refusal prints `name: message` and exits one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { await step(chosen); } catch (error) { console.error(String(error)); process.exit(1); }
    // ```
    match run_removal_lineage_cli(
        argv.as_slice(),
        backend_env.as_deref(),
        home.as_path(),
        provider_records_override.as_deref(),
        package_root.as_path(),
        &mut runner,
        &mut prepared,
        &mut reporter,
    ) {
        Ok(()) => {}
        Err(GuestRemovalLineageCliError::Usage(error)) => error.exit(),
        Err(GuestRemovalLineageCliError::Refusal(refusal)) => {
            eprintln!("{}: {}", refusal.name(), refusal.message());
            std::process::exit(1);
        }
    }
}

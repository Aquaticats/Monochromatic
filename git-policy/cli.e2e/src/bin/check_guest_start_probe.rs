//! What:
//! the start-probe guest driver executable.
//! Why:
//! it keeps the TypeScript entry's flags,
//! defaults,
//! backend refusal,
//! step words and final line while running the shared supervisor.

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
///     the binary prints the whole-run lines a person reads.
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
///     the binary prepares the shared folder once and hands the record on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the diagnostic sink that prints to standard error.
///
/// What:
///     `TerminalStartProbeDiagnostics` is the production diagnostic sink that prints its lines to standard error;
///     its sibling a collecting sink would hold the lines in memory for tests.
/// Why:
///     the binary prints its progress and refusals directly to its streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalStartProbeDiagnostics } from './check-guest-start-probe-build.ts';
/// ```
use git_policy_cli_e2e::check_guest_start_probe_build::TerminalStartProbeDiagnostics;
/// Import the two readers that select the start-probe command.
///
/// What:
///     `select_start_probe_command` turns the parsed words into the chosen command,
///     and `StartProbeCliError` is its typed refusal;
///     their sibling inlining the selection would bloat this binary.
/// Why:
///     the binary keeps the driver's step words and refusal sentences.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { selectStartProbeCommand, type StartProbeCliError } from './check-guest-start-probe-cli.ts';
/// ```
use git_policy_cli_e2e::check_guest_start_probe_cli::{
    StartProbeCliError,
    select_start_probe_command,
};
/// Import the start-probe step runner.
///
/// What:
///     `run_the_step` runs one named step after making the log folder the command line named;
///     its sibling running the step inline would skip the folder the logs go to.
/// Why:
///     the executable runs exactly one step and prints what it reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheStep } from './check-guest-start-probe-driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_start_probe_driver::run_the_step;
/// Import the fixture names and paths of the start-probe cases.
///
/// What:
///     `DEFAULT_GUEST_NAME` is the guest name a line naming none asks for,
///     `checkout_package_root` answers the repository package root,
///     and `default_log_dir` resolves the default host log folder;
///     their sibling literals here would drift from the captured cases.
/// Why:
///     the executable hands the driver its default name,
///     folder and package root.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DEFAULT_GUEST_NAME, checkoutPackageRoot, defaultLogDir } from './check-guest-start-probe-fixture.ts';
/// ```
use git_policy_cli_e2e::check_guest_start_probe_fixture::{
    DEFAULT_GUEST_NAME,
    checkout_package_root,
    default_log_dir,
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
/// Import the process environment reader.
///
/// What:
///     `std::env` reads this process's environment variables;
///     its sibling a literal map would ignore what the caller exported.
/// Why:
///     the binary reads `MVM_BACKEND` from the process environment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env.MVM_BACKEND;
/// ```
use std::env;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns and flushes its streams before it;
///     its sibling `process::exit` would end the process without flushing.
/// Why:
///     the binary reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
use std::process::ExitCode;

/// Parse one command line and run the named step.
fn run_command_line(raw_args: &[String]) -> Result<(), String> {
    let env_backend: Option<String> = env::var("MVM_BACKEND").ok();
    let default_log: String = default_log_dir();
    let (options, target) = match select_start_probe_command(
        raw_args,
        env_backend.as_deref(),
        DEFAULT_GUEST_NAME,
        default_log.as_str(),
    ) {
        Ok(selected) => selected,
        Err(StartProbeCliError::Refusal(refusal)) => {
            return Err(format!("{}: {}", refusal.name(), refusal.message()));
        }
        Err(StartProbeCliError::Clap(error)) => return Err(error.to_string()),
    };
    let package_root = checkout_package_root();
    let mut runner: SupervisorProgramRunner = supervisor_runner_from_process_check_home()
        .map_err(|error| return format!("{}: {}", error.name(), error.message()))?;
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    let mut diagnostics: TerminalStartProbeDiagnostics = TerminalStartProbeDiagnostics;
    match run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        package_root.as_path(),
        &options,
        &mut reporter,
        &mut diagnostics,
    ) {
        Ok(()) => {
            println!(
                "git-policy probe guest: step '{}' finished; logs in {}",
                options.step, options.log_dir
            );
            return Ok(());
        }
        Err(error) => {
            return Err(format!("{}: {}", error.name(), error.message()));
        }
    }
}

/// Run the command line and end with its status.
fn main() -> ExitCode {
    let raw_args: Vec<String> = env::args().skip(1).collect();
    match run_command_line(raw_args.as_slice()) {
        Ok(()) => return ExitCode::from(0),
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(1);
        }
    }
}

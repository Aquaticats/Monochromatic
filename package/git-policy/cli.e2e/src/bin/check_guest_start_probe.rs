//! What:
//! the start-probe guest driver executable.
//! Why:
//! it keeps the TypeScript entry's flags,
//! defaults,
//! backend refusal,
//! step words and final line while running the shared supervisor.

use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_start_probe_build::TerminalStartProbeDiagnostics;
use git_policy_cli_e2e::check_guest_start_probe_cli::{
    StartProbeCliError,
    select_start_probe_command,
};
use git_policy_cli_e2e::check_guest_start_probe_driver::run_the_step;
use git_policy_cli_e2e::check_guest_start_probe_fixture::{
    DEFAULT_GUEST_NAME,
    checkout_package_root,
    default_log_dir,
};
use std::env;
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
    let mut runner: SupervisorProgramRunner =
        supervisor_runner_from_process_check_home()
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

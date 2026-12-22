//! What:
//!  The adoption guest driver executable.
//! Why:
//!  It keeps the TypeScript entry's step words,
//!  flags,
//!  defaults,
//!  backend resolution and output while running the shared program supervisor.

use clap::Parser;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_adoption_driver::run_the_step;
use git_policy_cli_e2e::check_guest_adoption_fixture::checkout_package_root;
use git_policy_cli_e2e::check_guest_adoption_options::parse_options;
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
use std::env;
use std::process::ExitCode;

/// The command line words the driver reads.
#[derive(Debug, Parser)]
#[command(
    name = "check-guest-adoption",
    about = "Drive one adoption guest run step.",
    disable_help_flag = true,
    disable_version_flag = true,
    args_override_self = true
)]
struct CheckGuestAdoptionCommand {
    /// The step word and every word after it.
    #[arg(
        value_name = "WORDS",
        num_args = 0..,
        allow_hyphen_values = true,
        trailing_var_arg = true
    )]
    words: Vec<String>,
}

/// Parse one command line and run the named step.
fn run_command_line(raw_args: &[String]) -> Result<(), String> {
    let mut with_program: Vec<String> = vec![String::from("check-guest-adoption")];
    with_program.extend(raw_args.iter().cloned());
    let _parsed = match CheckGuestAdoptionCommand::try_parse_from(with_program) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    let backend_word: String = guest_backend_word_of(raw_args);
    let env_backend: Option<String> = env::var("MVM_BACKEND").ok();
    let backend = match resolve_guest_backend(
        Some(backend_word.as_str()),
        env_backend.as_deref(),
    ) {
        Ok(found) => found,
        Err(error) => {
            return Err(format!("{}: {}", error.name(), error.message()));
        }
    };
    let options = parse_options(raw_args);
    let target: AdoptionGuestTarget =
        AdoptionGuestTarget::for_process(backend, options.name.as_str());
    let package_root = checkout_package_root();
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => return Err(format!("{}: {}", error.name(), error.message())),
    };
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    match run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        package_root.as_path(),
        &options,
        &mut reporter,
    ) {
        Ok(()) => {
            println!(
                "git-policy adoption guest: step '{}' finished; logs in {}",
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

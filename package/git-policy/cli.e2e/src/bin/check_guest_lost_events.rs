//! What:
//!  The lost-event guest driver executable.
//! Why:
//!  It keeps the TypeScript entry's step words,
//!  flags,
//!  defaults,
//!  backend resolution and output while running the shared supervisor.

use clap::Parser;
use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
use git_policy_cli_e2e::check_guest_lost_events_driver::{
    TerminalLostEventOutput,
    run_the_step,
};
use git_policy_cli_e2e::check_guest_lost_events_options::parse_options;
use std::env;
use std::process::ExitCode;

/// The command line words the driver reads.
#[derive(Debug, Parser)]
#[command(
    name = "check-guest-lost-events",
    about = "Drive one lost-event guest run step.",
    disable_help_flag = true,
    disable_version_flag = true,
    args_override_self = true
)]
struct CheckGuestLostEventsCommand {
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
    // Clap accepts the same complete trailing word list the scan reads.
    let mut with_program: Vec<String> = vec![String::from("check-guest-lost-events")];
    with_program.extend(raw_args.iter().cloned());
    let _parsed = match CheckGuestLostEventsCommand::try_parse_from(with_program) {
        Ok(parsed) => parsed,
        Err(error) => return Err(error.to_string()),
    };
    // The options decide whether the run can name no backend.
    let options = parse_options(raw_args);
    // The check step needs no guest backend and ignores a named one.
    let target: AdoptionGuestTarget = if options.step == "check" {
        let fallback = match resolve_guest_backend(Some("libvirt"), None) {
            Ok(found) => found,
            Err(error) => return Err(format!("{}: {}", error.name(), error.message())),
        };
        AdoptionGuestTarget::from_backend(fallback, "")
    } else {
        // Every other step refuses before its table lookup without a backend.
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
        // The virtual provider record names the concrete guest hostname.
        AdoptionGuestTarget::for_process(backend, options.name.as_str())
    };
    // The shared supervisor, folder preparation and terminal reporters serve the run.
    let mut runner: SupervisorProgramRunner =
        supervisor_runner_from_process_check_home()
            .map_err(|error| return format!("{}: {}", error.name(), error.message()))?;
    let mut prepared: PreparedGuests = PreparedGuests::new();
    let mut reporter: TerminalGuestRunReporter = TerminalGuestRunReporter;
    let mut output: TerminalLostEventOutput = TerminalLostEventOutput;
    match run_the_step(
        &mut runner,
        &mut prepared,
        &target,
        &options,
        &mut reporter,
        &mut output,
    ) {
        Ok(()) => {
            // The final line names the finished step and its log folder.
            println!(
                "lost-event triggers guest: step '{}' finished; logs in {}",
                options.step, options.log_dir
            );
            return Ok(());
        }
        Err(error) => {
            // The error class and sentence match the TypeScript entry's line.
            return Err(format!("{}: {}", error.name(), error.message()));
        }
    }
}

/// Run the command line and end with its status.
fn main() -> ExitCode {
    // The arguments after the program name are the driver's words.
    let raw_args: Vec<String> = env::args().skip(1).collect();
    match run_command_line(raw_args.as_slice()) {
        Ok(()) => return ExitCode::from(0),
        Err(message) => {
            // A refusal is printed once on standard error and exits nonzero.
            eprintln!("{message}");
            return ExitCode::from(1);
        }
    }
}

//! What:
//!  The lost-event guest driver executable.
//! Why:
//!  It keeps the TypeScript entry's step words,
//!  flags,
//!  defaults,
//!  backend resolution and output while running the shared supervisor.

/// Import clap's parser derive.
///
/// What:
///     `Parser` generates the command line parser from the structure's fields;
///     its sibling a hand parser would repeat the flag names.
/// Why:
///     the executable reads its step word and flags into one typed structure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;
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
/// Import the runner a check home names for this driver's children.
///
/// What:
///     `supervisor_runner_from_process_check_home` responds to a named CHECK_HOME with that
///     check's complete child environment and otherwise returns the process-inheriting runner;
///     its sibling a bare runner would ignore the check home a test names.
/// Why:
///     the executable binds every child it starts through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { supervisorRunnerFromProcessCheckHome } from './guest-check-home.ts';
/// ```
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
/// Import the reporter that prints kept guests and errors.
///
/// What:
///     `TerminalGuestRunReporter` prints kept guests on stdout and errors on stderr;
///     its sibling a silent reporter would hide a kept guest a person must remove.
/// Why:
///     the executable's report is the one a person reads after the run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalGuestRunReporter } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_execution_whole_run::TerminalGuestRunReporter;
/// Import the two backend readers of the guest commands.
///
/// What:
///     `guest_backend_word_of` reads the `--backend` word from the command line words,
///     and `resolve_guest_backend` resolves it against `MVM_BACKEND` or refuses;
///     their sibling reading the variable alone would ignore an explicit flag.
/// Why:
///     the executable resolves its backend the way `mvm` itself does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { guestBackendWordOf, resolveGuestBackend } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_options_backend_resolution::{
    guest_backend_word_of,
    resolve_guest_backend,
};
/// Import the record of guests a process already prepared.
///
/// What:
///     `PreparedGuests` holds the guests a process has already prepared its shared folder for;
///     its sibling preparing again would write the folder twice.
/// Why:
///     the executable prepares the shared folder once and hands the record on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PreparedGuests } from '@monochromatic-dev/git-policy-cli-container-tests';
/// ```
use git_policy_cli_container_tests::guest_script_shared_folder::PreparedGuests;
/// Import the target record of the adoption backend choice.
///
/// What:
///     `AdoptionGuestTarget` is one backend record together with the backend words resolved for it;
///     its sibling a bare backend name would lose the resolved words.
/// Why:
///     the executable runs its step against the target the backend reader chose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { AdoptionGuestTarget } from './check-guest-adoption-backend.ts';
/// ```
use git_policy_cli_e2e::check_guest_adoption_backend::AdoptionGuestTarget;
/// Import the step runner and output sink of the lost-events driver.
///
/// What:
///     `run_the_step` runs one named step after making the log folder the command line named,
///     and `TerminalLostEventOutput` writes the driver's lines to its terminal streams;
///     their sibling inlining the step would bloat this entry.
/// Why:
///     the executable runs exactly one step and prints what it reported.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheStep, TerminalLostEventOutput } from './check-guest-lost-events-driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_lost_events_driver::{
    TerminalLostEventOutput,
    run_the_step,
};
/// Import the reader of the driver's options.
///
/// What:
///     `parse_options` reads the step word and flags with this driver's defaults;
///     its sibling clap's own parse would refuse rather than apply those defaults.
/// Why:
///     the executable's command line keeps the TypeScript entry's defaults and refusals.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseOptions } from './check-guest-lost-events-options.ts';
/// ```
use git_policy_cli_e2e::check_guest_lost_events_options::parse_options;
/// Import the process environment reader.
///
/// What:
///     `std::env` reads this process's environment variables;
///     its sibling a literal map would ignore what the caller exported.
/// Why:
///     the executable hands the process environment to the backend resolution.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.env;
/// ```
use std::env;
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the executable reports a refusal as a nonzero exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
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

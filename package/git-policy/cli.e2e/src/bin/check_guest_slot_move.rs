//! What:
//!  The runnable slot-state guest driver:
//!  the Rust replacement for `e2e/slot-state-and-move-refusal-guest.ts`.
//! Why:
//!  It keeps the TypeScript CLI flags,
//!  defaults and step dispatch,
//!  and runs its host commands through the shared program supervisor.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! await step(chosen);
//! console.log(`git-policy slot-state guest: step '${chosen.step}' finished; logs in ${chosen.logDir}`);
//! ```

use git_policy_cli_container_tests::guest_execution_program_runner::SupervisorProgramRunner;
use git_policy_cli_e2e::check_guest_slot_move_cli::{
    environment_of_process,
    parse_command_line,
    request_of,
};
use git_policy_cli_e2e::check_guest_slot_move_driver::run_check_guest_slot_move;
use git_policy_cli_e2e::check_guest_slot_move_output::TerminalCheckGuestSlotMoveOutput;
use git_policy_cli_e2e::guest_check_home::supervisor_runner_from_process_check_home;
use std::process::ExitCode;

/// What:
///  Parse the command line and run the one requested step.
/// Why:
///  Only the binary reads process arguments and prints the refused error.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const chosen = guestDriverOptions({ argv: process.argv.slice(2), ... });
/// await steps[chosen.step](chosen);
/// ```
fn main() -> ExitCode {
    let raw_args: Vec<String> = std::env::args().skip(1).collect();
    let command = match parse_command_line(raw_args.as_slice()) {
        Ok(parsed) => parsed,
        Err(error) => {
            if error.use_stderr() {
                eprint!("{error}");
                return ExitCode::from(2);
            }
            print!("{error}");
            return ExitCode::SUCCESS;
        }
    };
    let request = request_of(&command);
    let environment = environment_of_process();
    let mut runner: SupervisorProgramRunner = match supervisor_runner_from_process_check_home() {
        Ok(built) => built,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            return ExitCode::FAILURE;
        }
    };
    let mut output = TerminalCheckGuestSlotMoveOutput;
    return match run_check_guest_slot_move(&request, &environment, &mut runner, &mut output) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{}: {}", error.name(), error.message());
            ExitCode::FAILURE
        }
    };
}

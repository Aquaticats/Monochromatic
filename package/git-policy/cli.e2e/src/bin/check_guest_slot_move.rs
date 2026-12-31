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
/// Import the three readers that turn the process into one slot-move request.
///
/// What:
///     `environment_of_process` reads the process environment,
///     `parse_command_line` parses the command line words,
///     and `request_of` builds one request from both;
///     their sibling inlining them would repeat the argument checks here.
/// Why:
///     the binary stays a thin caller around the reusable library module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { environmentOfProcess, parseCommandLine, requestOf } from './check-guest-slot-move-cli.ts';
/// ```
use git_policy_cli_e2e::check_guest_slot_move_cli::{
    environment_of_process,
    parse_command_line,
    request_of,
};
/// Import the slot-move driver entry.
///
/// What:
///     `run_check_guest_slot_move` runs one slot-move driver request;
///     its sibling inlining the steps would bloat this binary.
/// Why:
///     the binary runs exactly one request and reports what it answered.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runCheckGuestSlotMove } from './check-guest-slot-move-driver.ts';
/// ```
use git_policy_cli_e2e::check_guest_slot_move_driver::run_check_guest_slot_move;
/// Import the output sink that writes to the process's own streams.
///
/// What:
///     `TerminalCheckGuestSlotMoveOutput` writes the driver's lines to the process's own streams;
///     its sibling a collecting sink would hold the lines in memory for tests.
/// Why:
///     the binary writes its progress and refusals directly to its streams.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TerminalCheckGuestSlotMoveOutput } from './check-guest-slot-move-output.ts';
/// ```
use git_policy_cli_e2e::check_guest_slot_move_output::TerminalCheckGuestSlotMoveOutput;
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
/// Import the exit status type the main function answers with.
///
/// What:
///     `ExitCode` is the status a Rust `main` returns;
///     its sibling `std::process::exit` would end the process without unwinding.
/// Why:
///     the binary reports its answer as an exit code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = 1;
/// ```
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

//! What:
//! Tries a list of commands in order and returns the first successful that ends normally,
//! as Starship's `exec_cmds_return_first` does.
//! Why:
//! The C compiler module tries `cc`,
//! then `gcc`,
//! then `clang`,
//! and Terraform tries `terraform`,
//! then `tofu`,
//! and each later command runs only when the earlier one failed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function tryToolCommandsInOrder(commands: string[][], folder: string, machine: MachineThePromptRunsOn, timeoutMs: number, cancellation: ChildCancellation): CommandOutput | undefined;
//! ```

/// Import the borrowed path type.
/// What:
/// `Path` is a file path that belongs to someone else.
/// Its sibling `PathBuf` owns its text and can grow.
/// Why:
/// Every attempt runs in the same working folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a path is a plain string in TS.
/// ```
use std::path::Path;

/// Import the time span type.
/// What:
/// `Duration` is a length of time held as seconds and nanoseconds.
/// Its siblings are `Instant`,
/// a monotonic clock point,
/// and `SystemTime`,
/// a wall-clock point.
/// Why:
/// Each command attempt receives the caller's time limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a duration is milliseconds in TS.
/// ```
use std::time::Duration;

/// Import the caller's end switch.
/// What:
/// `ChildCancellation` is the switch that ends every running child.
/// Why:
/// A cancelled reading stops trying later commands as well as ending the current one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ChildCancellation } from './children_the_caller_can_end.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::children_the_caller_can_end::ChildCancellation;

/// Import the single-command runner and its output type.
/// What:
/// `run_a_child_command` starts one program with the precautions,
/// and `CommandOutput` holds its two streams.
/// Why:
/// Each command in the list is one call to that runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CommandOutput, runAChildCommand } from './running_a_child_command.ts';
/// ```
use crate::reading_the_versions_of_c_gradle_terraform_and_package::running_a_child_command::{
    CommandOutput,
    run_a_child_command,
};

/// Import the machine view.
/// What:
/// `MachineThePromptRunsOn` holds the environment snapshot each child receives.
/// Why:
/// The list of commands runs with one snapshot.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { MachineThePromptRunsOn } from '../reading_what_is_known_at_once/the_machine_the_prompt_runs_on.ts';
/// ```
use crate::reading_what_is_known_at_once::the_machine_the_prompt_runs_on::MachineThePromptRunsOn;

/// What:
/// Tries each command in order and returns the first successful command's output.
/// `Option<CommandOutput>` is either that output or nothing;
/// its siblings are `Result<CommandOutput, Error>` for a failure with a reason,
/// and a plain `CommandOutput` that cannot say "all attempts failed".
/// Why:
/// Starship's `exec_cmds_return_first` uses `find_map`,
/// so attempt order is exactly the list's order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tryToolCommandsInOrder(commands: string[][], folder: string, machine: MachineThePromptRunsOn, timeout: number, cancellation: ChildCancellation): CommandOutput | undefined
/// ```
pub fn try_tool_commands_in_order(
    commands: &[&[&str]],
    working_folder: &Path,
    machine: &MachineThePromptRunsOn,
    timeout: Duration,
    cancellation: &ChildCancellation,
) -> Option<CommandOutput> {
    // What:
    // `for command in commands` walks each command as a slice whose first element is the program and the rest are arguments.
    // Why:
    // Every attempt runs in list order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const command of commands) {
    // ```
    for command in commands {
        if cancellation.is_ended() {
            return None;
        }
        // What:
        // `command.first()` lends the program name as `Option<&str>`;
        // `let Some(program) = ... else { continue; }` skips an empty command.
        // Why:
        // An empty command has no program to run.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [program, ...arguments_] = command;
        // if (program === undefined) continue;
        // ```
        let Some(program) = command.first() else {
            continue;
        };
        // What:
        // `&command[1..]` borrows the rest of the slice as the argument list,
        // using range indexing that starts at the second element.
        // Why:
        // The first element names the program and the remainder are its arguments.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const arguments_ = command.slice(1);
        // ```
        let arguments: &[&str] = &command[1..];
        // What:
        // The single-command runner returns `Option<CommandOutput>`;
        // the result is kept so a present output can be returned at once.
        // Why:
        // A successful command ends the search.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const output = runAChildCommand(program, arguments_, ...);
        // ```
        let output: Option<CommandOutput> = run_a_child_command(
            program,
            arguments,
            working_folder,
            machine,
            timeout,
            cancellation,
        );
        if output.is_some() {
            return output;
        }
        if cancellation.is_ended() {
            return None;
        }
    }
    return None;
}

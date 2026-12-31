//! The every-source-folder command entry.
//!
//! It parses the sweep words and connects no concrete layout reader,
//! dirty-tree guard or mover yet,
//! so each unlinked operation refuses by name until the integrating session connects the shared implementation.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the shared binary helpers of the three source-move entries.
///
/// What:
///     `UnconnectedReport` is the empty report an unconnected step answers,
///     `unconnected` makes the named refusal,
///     `word_defaults` answers the default words,
///     `finish_outcome` writes a runner outcome and answers its status,
///     and `finish_failure` prints a refusal and answers status one;
///     their siblings are the runner functions each entry calls.
/// Why:
///     `main` builds its four refusing callbacks from them and turns the runner's answer into a process status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // import { unconnected, finishOutcome, finishFailure, wordDefaults } from './source-move-sweep-binary.ts';
/// ```
use git_policy_cli_container_tests::source_move_sweep_binary::{
    UnconnectedReport,
    finish_failure,
    finish_outcome,
    unconnected,
    word_defaults,
};
/// Import the callback record the sweep runner hands each step.
///
/// What:
///     `LayoutNames` is the folder names one layout request answers,
///     `LayoutRequest` names the layout being asked about,
///     `MoveCall` holds one move's arguments,
///     and `SweepCallbacks` groups the layout reader,
///     dirty-tree guard,
///     placement reader and folder mover;
///     their siblings are the file and folder callback records of the other two entries.
/// Why:
///     `main` fills a `SweepCallbacks` with its four refusing closures
///     and hands it to `run_sweep_argv`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SweepCallbacks = { readLayout: ...; refuseDirtyTree: ...; readPlacement: ...; moveSourceFolder: ... };
/// ```
use git_policy_cli_container_tests::source_move_sweep_boundary::{
    LayoutNames,
    LayoutRequest,
    MoveCall,
    SweepCallbacks,
};
/// Import the tested every-source-folder runner.
///
/// What:
///     `run_sweep_argv` reads the sweep command's arguments and calls each step through the callbacks.
/// Why:
///     `main` hands it the defaults,
///     the process arguments and its callbacks,
///     so the argument reading is tested without a live move.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runSweepArgv } from './source-move-sweep-command.ts';
/// ```
use git_policy_cli_container_tests::source_move_sweep_command::run_sweep_argv;
/// Import the one refusal type the callbacks answer.
///
/// What:
///     `SweepFailure` is the refusal type of one source-move step,
///     carrying the sentence the binary prints.
/// Why:
///     every refusing callback here answers one,
///     and the runner propagates it to `finish_failure`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { SweepFailure } from './source-move-sweep-failure.ts';
/// ```
use git_policy_cli_container_tests::source_move_sweep_failure::SweepFailure;
/// Import the placement answer type.
///
/// What:
///     `PlacementAnswer` is where the source placement step decided a folder belongs,
///     answered as the whole placement record or a refusal.
/// Why:
///     the refusing placement reader below must name that return type,
///     since the sweep decides one placement per folder before moving it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PlacementAnswer } from './source-placement.ts';
/// ```
use git_policy_cli_container_tests::source_placement::PlacementAnswer;
/// Import the process argument reader.
///
/// What:
///     `env` reads the process argument vector;
///     its sibling `std::env::args_os` keeps arguments that are not UTF-8.
/// Why:
///     `main` sends the words after the program name to the runner.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.argv.slice(2);
/// ```
use std::env;
/// Import the process status type.
///
/// What:
///     `ExitCode` is the status a program returns from `main`;
///     its sibling `std::process::exit` ends the process at once and skips destructors.
/// Why:
///     `main` answers the runner's outcome or refusal as the process status.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// process.exitCode = outcome.status;
/// ```
use std::process::ExitCode;

/// What:
///     run the every-source-folder move command line with four callbacks that refuse as unconnected,
///     and answer the runner's outcome or refusal as the process status.
/// Why:
///     this binary exists before the integrating session connects the layout reader,
///     dirty-tree guard,
///     placement reader and mover,
///     so every request refuses by the missing operation's name instead of moving a folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const callbacks = { readLayout: () => { throw unconnected('source-layout reader'); }, ... };
/// const outcome = runSweepArgv(defaults, process.argv.slice(2), callbacks);
/// process.exitCode = outcome.status;
/// ```
fn main() -> ExitCode {
    let defaults = word_defaults();
    let arguments: Vec<String> = env::args().skip(1).collect();
    let mut read_layout = |_request: &LayoutRequest<'_>| -> Result<LayoutNames, SweepFailure> {
        return Err(unconnected("source-layout reader"));
    };
    let mut refuse_dirty_tree =
        |_call: &MoveCall<'_>, _source_root: &str| -> Result<(), SweepFailure> {
            return Err(unconnected("dirty-tree guard"));
        };
    let mut read_placement = |_call: &MoveCall<'_>| -> Result<PlacementAnswer, SweepFailure> {
        return Err(unconnected("placement reader"));
    };
    let mut move_source_folder = |_call: &MoveCall<'_>| -> Result<UnconnectedReport, SweepFailure> {
        return Err(unconnected("source-folder mover"));
    };
    let mut callbacks = SweepCallbacks {
        read_layout: &mut read_layout,
        refuse_dirty_tree: &mut refuse_dirty_tree,
        read_placement: &mut read_placement,
        move_source_folder: &mut move_source_folder,
    };
    return match run_sweep_argv(&defaults, &arguments, &mut callbacks) {
        Ok(outcome) => finish_outcome(&outcome),
        Err(error) => finish_failure("native-move-every-source-folder", &error),
    };
}

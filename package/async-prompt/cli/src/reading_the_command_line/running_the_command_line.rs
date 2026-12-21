//! What:
//! Runs the command line of the program.
//! Why:
//! This is the one place that turns the words a person typed into an exit code,
//! so `main.rs` holds no decision of its own.

/// Import the command line parser.
/// What:
/// `Parser` is clap's trait for a type that describes a command line;
/// its `parse_from` method reads a list of arguments into that type.
/// Why:
/// This file asks the description in `command_line.rs` to read the arguments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { run } from '@optique/run';
/// ```
use clap::Parser;

/// Import the text that the operating system hands over.
/// What:
/// `OsString` holds an argument exactly as the operating system passes it,
/// which may not be valid UTF-8.
/// Its sibling `String` is always valid text,
/// so turning one into the other can fail.
/// Why:
/// The binary hands the arguments over in this form,
/// and clap deals with any that are not valid text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import:
/// const words: string[] = process.argv;
/// ```
use std::ffi::OsString;

/// Import the write trait for diagnostics.
/// What:
/// `Write` gives `writeln!` on standard error.
/// Why:
/// A failed `start` or worker prints the plain reason to standard error before returning a nonzero code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `process.stderr.write` writes.
/// ```
use std::io::Write;

/// Import the description of this program's command line.
/// What:
/// `CommandLine` is the type deriving `Parser` that names the program and its texts.
/// Why:
/// Parsing through it prints `--version` and `--help` in the layout clap builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { commandLine } from './command_line.ts';
/// ```
use crate::reading_the_command_line::command_line::CommandLine;

/// Import the subcommand choices.
/// What:
/// `Command` names `Start` and the hidden `Worker` command.
/// Why:
/// This file dispatches each chosen subcommand to the function that runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from './command_line.ts';
/// ```
use crate::reading_the_command_line::command_line::Command;

/// Import the start function.
/// What:
/// `start_the_worker` reads configuration, makes the results folder, starts the detached worker, and prints the folder path.
/// Why:
/// The `start` subcommand is what a shell hook runs before each prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { startTheWorker } from '../running_a_prompt_worker/starting_the_worker_and_returning_at_once.ts';
/// ```
use crate::running_a_prompt_worker::starting_the_worker_and_returning_at_once::start_the_worker;

/// Import the worker function.
/// What:
/// `run_the_worker` runs the slow segments in the detached process `start` began.
/// Why:
/// The hidden `worker` subcommand is what `start` runs with its liveness descriptor and folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runTheWorker } from '../running_a_prompt_worker/a_worker_that_runs_a_prompts_slow_segments.ts';
/// ```
use crate::running_a_prompt_worker::a_worker_that_runs_a_prompts_slow_segments::run_the_worker;

/// What:
/// `run_render` gathers this process's folder, configuration, results and state and prints encoded rows.
/// Why:
/// The `render` subcommand is what a shell calls when it draws the prompt again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRender } from '../rendering_the_prompt/rendering_the_prompt_from_the_command_line.ts';
/// ```
use crate::rendering_the_prompt::rendering_the_prompt_from_the_command_line::run_render;

/// What:
/// Reads the arguments and answers the exit code the program ends with.
/// `Vec<OsString>` is a growable owned list of operating system texts;
/// its siblings are the borrowed slice `&[OsString]` and the fixed array `[OsString; N]`.
/// `i32` is the signed 32-bit integer `std::process::exit` takes;
/// its siblings `u32` and `i64` would need a conversion at the exit.
/// Why:
/// The binary calls this once with the list its arguments were collected into,
/// and passes the answered number to `std::process::exit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCli(arguments: string[]): number
/// ```
pub fn run_cli(arguments: Vec<OsString>) -> i32 {
    // What:
    // `CommandLine::parse_from(arguments)` reads the words the shell passed.
    // For `--version`, `--help` or a wrong option it prints the text and ends the program by itself,
    // with the exit code clap chose.
    // Why:
    // The one description in `command_line.rs` gives the version line, the help and the chosen subcommand.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const commandLine = parseCommandLine(arguments);
    // ```
    let command_line: CommandLine = CommandLine::parse_from(arguments);
    // What:
    // `match command_line.command` picks the chosen job and runs it,
    // and the `let result: Result<(), String>` binding keeps the outcome for the exit code.
    // Why:
    // Every command reports plain failure messages and does nothing else in this file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const result = commandLine.command.kind === 'start'
    //   ? startTheWorker(commandLine.command.livenessFd)
    //   : commandLine.command.kind === 'render'
    //     ? runRender(...)
    //     : runTheWorker(...);
    // ```
    let result: Result<(), String> = match command_line.command {
        Command::Start(start_arguments) => start_the_worker(start_arguments.liveness_fd),
        Command::Render(render_arguments) => run_render(
            render_arguments.shell,
            render_arguments.window_width,
            render_arguments.exit_status,
            render_arguments.command_started_at.as_deref(),
            render_arguments.results_folder.as_deref(),
            render_arguments.background_jobs,
        ),
        Command::Worker(worker_arguments) => run_the_worker(
            worker_arguments.liveness_fd,
            worker_arguments.results_folder,
            worker_arguments.folder,
        ),
    };
    // What:
    // `match result` turns success into exit code zero and a failure into a stderr line and exit code one.
    // Why:
    // A shell hook reads zero as the program worked and any other code as a failed start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (result instanceof Error) { console.error(result.message); return 1; }
    // return 0;
    // ```
    match result {
        Ok(()) => {
            // `0` is the convention for "the program did what was asked", written out because clippy denies implicit returns.
            return 0;
        }
        Err(error) => {
            // What:
            // `writeln!(std::io::stderr(), "{error}")` prints the plain failure line to standard error;
            // `let _ = ...` ignores a closed stream because the exit code already reports the failure.
            // Why:
            // A person sees why `start` or the worker failed without a panic or a buried code.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // process.stderr.write(`${error.message}\n`);
            // ```
            let _written: std::io::Result<()> = writeln!(std::io::stderr(), "{error}");
            // `1` is the general failure exit code for a command that could not do its job.
            return 1;
        }
    }
}

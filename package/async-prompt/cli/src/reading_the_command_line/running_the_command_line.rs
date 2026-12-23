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

/// Import the flattened painting options from the command line description.
/// What:
/// `PaintingOptions` holds the optional shell,
/// width and reserved rows plus the render values.
/// Why:
/// `start` and the hidden worker share these options and this file turns them into settings once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PaintingOptions } from './command_line.ts';
/// ```
use crate::reading_the_command_line::command_line::PaintingOptions;

/// Import the painting settings type.
/// What:
/// `PaintingSettings` is the checked set of values the worker paints a prompt with.
/// Why:
/// `start` and the worker both receive the same settings from one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PaintingSettings } from '../running_a_prompt_worker/painting_the_reserved_rows.ts';
/// ```
use crate::running_a_prompt_worker::painting_the_reserved_rows::PaintingSettings;

/// Import the hook-text chooser.
/// What:
/// `hook_text` returns the text `async-prompt init <shell>` prints for one shell.
/// Why:
/// The `init` command prints that text and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookText } from '../printing_the_hook_for_a_shell/hook_text_for_each_shell.ts';
/// ```
use crate::printing_the_hook_for_a_shell::hook_text_for_each_shell::hook_text;

/// Import the start function.
/// What:
/// `start_the_worker` reads configuration,
/// makes the results folder,
/// starts the detached worker,
/// and prints the folder path.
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
/// `run_render` gathers this process's folder,
/// configuration,
/// results and state and prints encoded rows.
/// Why:
/// The `render` subcommand is what a shell calls when it draws the prompt again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runRender } from '../rendering_the_prompt/rendering_the_prompt_from_the_command_line.ts';
/// ```
use crate::rendering_the_prompt::rendering_the_prompt_from_the_command_line::run_render;

/// What:
/// Turns parsed painting options into checked painting settings,
/// or `None` when no shell was given.
/// `options` is borrowed;
/// `Result<Option<PaintingSettings>, String>` is the optional settings or a message.
/// Why:
/// A shell without a width or reserved row count cannot paint the rows safely,
/// while a caller that passes no shell keeps the worker unpainted as before.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function paintingSettings(options: PaintingOptions): PaintingSettings | undefined | Error {
///   if (options.shell === undefined) return undefined;
///   if (options.windowWidth === undefined || options.reservedRows === undefined) throw new Error('...');
///   return { ... };
/// }
/// ```
fn painting_settings(options: &PaintingOptions) -> Result<Option<PaintingSettings>, String> {
    // What:
    // `let Some(shell) = options.shell` takes the copied shell or returns `Ok(None)`.
    // Why:
    // An older hook or existing test that gives no shell wants the worker to paint nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const shell = options.shell;
    // if (shell === undefined) return undefined;
    // ```
    let Some(shell) = options.shell else {
        return Ok(None);
    };
    // What:
    // `let Some(window_width) = options.window_width` takes the copied width or fails with a message.
    // Why:
    // The layout cannot wrap rows without the shell's window width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.windowWidth === undefined) throw new Error('--shell needs --window-width');
    // ```
    let Some(window_width) = options.window_width else {
        return Err(String::from(
            "--shell needs --window-width so the worker can paint the reserved rows",
        ));
    };
    // What:
    // `let Some(reserved_rows) = options.reserved_rows` takes the copied count or fails with a message.
    // Why:
    // The worker needs the reserved count to know how many rows to insert above the prompt row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (options.reservedRows === undefined) throw new Error('--shell needs --reserved-rows');
    // ```
    let Some(reserved_rows) = options.reserved_rows else {
        return Err(String::from(
            "--shell needs --reserved-rows so the worker knows how many rows were reserved",
        ));
    };
    // What:
    // `Ok(Some(PaintingSettings { ... }))` builds the checked settings from the options.
    // Why:
    // Both `start` and the hidden worker hand these exact values to the worker.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { shell, windowWidth, reservedRows: options.reservedRows, exitStatus: options.exitStatus, commandStartedAt: options.commandStartedAt, promptAppearedAt: options.promptAppearedAt, backgroundJobs: options.backgroundJobs };
    // ```
    return Ok(Some(PaintingSettings {
        shell,
        window_width,
        reserved_rows,
        exit_status: options.exit_status,
        // `.clone()` copies the optional owned command start time text so the options stay usable.
        command_started_at: options.command_started_at.clone(),
        // `.clone()` copies the optional owned prompt appearance time text so the options stay usable.
        prompt_appeared_at: options.prompt_appeared_at.clone(),
        background_jobs: options.background_jobs,
        prompt_owner_pid: options.prompt_owner_pid,
    }));
}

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
    //   ? startTheWorker(commandLine.command.livenessFd, paintingSettings(commandLine.command.painting))
    //   : commandLine.command.kind === 'render'
    //     ? runRender(...)
    //     : runTheWorker(..., paintingSettings(commandLine.command.painting));
    // ```
    let result: Result<(), String> = match command_line.command {
        Command::Init(init_arguments) => {
            // What:
            // `hook_text(init_arguments.shell)` picks the fixed hook text for the named shell,
            // `write_all` writes its bytes and `flush` pushes them out before the program exits.
            // Why:
            // `init` prints the hook and nothing else,
            // so a shell can run its output as it is.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const text = hookText(initArguments.shell);
            // process.stdout.write(text);
            // ```
            let text: &str = hook_text(init_arguments.shell);
            let mut stdout = std::io::stdout();
            stdout
                .write_all(text.as_bytes())
                .and_then(|()| return stdout.flush())
                .map_err(|error| return format!("cannot print the hook: {error}"))
        }
        Command::Start(start_arguments) => {
            // What:
            // `painting_settings(&start_arguments.painting)` checks the painting options before starting anything.
            // `match` passes the settings on or returns the message early.
            // Why:
            // A missing width or reserved count must fail `start` before a folder or worker is made.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const settings = paintingSettings(startArguments.painting);
            // if (settings instanceof Error) return settings;
            // return startTheWorker(startArguments.livenessFd, settings);
            // ```
            match painting_settings(&start_arguments.painting) {
                // `Ok(painting)` hands the optional settings and result pipe descriptor to `start`.
                Ok(painting) => start_the_worker(
                    start_arguments.liveness_fd,
                    start_arguments.liveness_path,
                    start_arguments.result_pipe_fd,
                    start_arguments.shell_pid,
                    painting,
                ),
                // `Err(error)` returns the option validation failure.
                Err(error) => Err(error),
            }
        }
        Command::Render(render_arguments) => run_render(
            render_arguments.shell,
            render_arguments.window_width,
            render_arguments.exit_status,
            render_arguments.command_started_at.as_deref(),
            render_arguments.prompt_appeared_at.as_deref(),
            render_arguments.results_folder.as_deref(),
            render_arguments.background_jobs,
        ),
        Command::Worker(worker_arguments) => {
            // What:
            // `painting_settings(&worker_arguments.painting)` checks the worker's painting options.
            // Why:
            // The worker starts the same painting path as `start` described, and fails before work if options are incomplete.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const settings = paintingSettings(workerArguments.painting);
            // if (settings instanceof Error) return settings;
            // return runTheWorker(workerArguments.livenessFd, workerArguments.resultsFolder, workerArguments.folder, settings);
            // ```
            match painting_settings(&worker_arguments.painting) {
                // `Ok(painting)` starts the worker with the optional painting settings.
                Ok(painting) => run_the_worker(
                    worker_arguments.liveness_fd,
                    worker_arguments.liveness_path,
                    worker_arguments.result_pipe_fd,
                    worker_arguments.shell_pid,
                    worker_arguments.results_folder,
                    worker_arguments.folder,
                    painting,
                ),
                // `Err(error)` returns the option validation failure.
                Err(error) => Err(error),
            }
        }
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

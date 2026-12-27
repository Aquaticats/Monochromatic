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

/// Import whether standard output is a terminal.
/// What:
/// `IsTerminal::is_terminal` says whether a person reads what is written.
/// Why:
/// `init SHELL` prints the hook itself to a pipe,
/// and explains the line when a person types it at a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdout.isTTY`.
/// ```
use std::io::IsTerminal;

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
/// `Command` names `Init`,
/// `Start`,
/// `Render` and the hidden `Worker` command.
/// Why:
/// This file dispatches each chosen subcommand to the function that runs it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from './command_line.ts';
/// ```
use crate::reading_the_command_line::command_line::Command;

/// Import the options of `init`.
/// What:
/// `InitArguments` holds the optional shell name and the two switches without a question.
/// Why:
/// `run_init` matches them to pick the list,
/// the printed hook or one of the modes without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { InitArguments } from './command_line.ts';
/// ```
use crate::reading_the_command_line::command_line::InitArguments;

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

/// Import the modes and the offer of the start-file package.
/// What:
/// `every_shell`,
/// `no_shell`,
/// `offer_to_every_shell`,
/// `explain_the_line` and `offer_when_a_person_uses_a_command` change or explain start files.
/// Why:
/// The `init` command and a person's commands reach the start files through them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyShell, noShell, offerToEveryShell, explainTheLine, offerWhenAPersonUsesACommand } from '../putting_the_hook_into_every_shell/offering_to_every_shell.ts';
/// ```
use crate::putting_the_hook_into_every_shell::offering_to_every_shell::{
    COMMANDS_THAT_OFFER_THE_LIST,
    every_shell,
    explain_the_line,
    no_shell,
    offer_to_every_shell,
    offer_when_a_person_uses_a_command,
};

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
/// Prints one failure line to standard error and answers the failure exit code.
/// Why:
/// Every command reports a failure the same way,
/// and a closed stream does not change the code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reportFailure(error: string): number {
///   process.stderr.write(`${error}\n`);
///   return 1;
/// }
/// ```
fn report_failure(error: String) -> i32 {
    let _written: std::io::Result<()> = writeln!(std::io::stderr(), "{error}");
    return 1;
}

/// What:
/// Turns the package's answer into the exit code of this program.
/// Why:
/// Changing a start file can fail in a shell while the others go on,
/// and the package hands back the code that shows it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function finishCode(result: Result<number, Error>): number {
///   return result instanceof Error ? reportFailure(result.message) : result;
/// }
/// ```
fn finish_code(result: Result<i32, String>) -> i32 {
    return match result {
        Ok(code) => code,
        Err(error) => report_failure(error),
    };
}

/// What:
/// Writes one shell's hook text to standard output.
/// Why:
/// A start file pipes this text into its shell,
/// so it must be the whole output and nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function printHook(text: string): number {
///   try { process.stdout.write(text); return 0; } catch (error) { return reportFailure(`cannot print the hook: ${error.message}`); }
/// }
/// ```
fn print_hook(text: &str) -> i32 {
    let mut stdout = std::io::stdout();
    return match stdout
        .write_all(text.as_bytes())
        .and_then(|()| return stdout.flush())
    {
        Ok(()) => 0,
        Err(error) => report_failure(format!("cannot print the hook: {error}")),
    };
}

/// What:
/// Runs `async-prompt init` and answers its exit code.
/// Why:
/// One command serves the list,
/// both modes without a question,
/// printing the hook and explaining one shell's line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runInit(arguments: InitArguments): number {
///   if (arguments.shell !== undefined) return process.stdout.isTTY ? finishCode(explainTheLine(arguments.shell)) : printHook(hookText(arguments.shell));
///   if (arguments.everyShell) return finishCode(everyShell());
///   if (arguments.noShell) return finishCode(noShell());
///   return finishCode(offerToEveryShell());
/// }
/// ```
fn run_init(init_arguments: InitArguments) -> i32 {
    return match init_arguments {
        InitArguments {
            shell: Some(shell),
            ..
        } if std::io::stdout().is_terminal() => finish_code(explain_the_line(shell)),
        InitArguments {
            shell: Some(shell),
            ..
        } => print_hook(hook_text(shell)),
        InitArguments {
            shell: None,
            every_shell: true,
            ..
        } => finish_code(every_shell()),
        InitArguments {
            shell: None,
            no_shell: true,
            ..
        } => finish_code(no_shell()),
        InitArguments {
            shell: None,
            ..
        } => finish_code(offer_to_every_shell()),
    };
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
    // `offered_command` copies the first typed word only when a command can offer the list.
    // Why:
    // `render` and the worker run at every prompt,
    // so with the empty list they copy nothing and keep their speed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const offeredCommand = COMMANDS_THAT_OFFER_THE_LIST.length === 0 ? undefined : arguments[1];
    // ```
    let offered_command: Option<OsString> = if COMMANDS_THAT_OFFER_THE_LIST.is_empty() {
        None
    } else {
        arguments.get(1).cloned()
    };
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
    // `offer_when_a_person_uses_a_command` offers the list once for a named command.
    // `let _written` ignores a closed standard error because the command's answer still stands.
    // Why:
    // The hook's `start`, `render` and worker commands are never named in that list,
    // so they never read a start file or ask a question at a prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (offeredCommand !== undefined) offerWhenAPersonUsesACommand([offeredCommand]);
    // ```
    if let Some(command) = offered_command
        && let Err(problem) = offer_when_a_person_uses_a_command(&[command])
    {
        let _written: std::io::Result<()> = writeln!(std::io::stderr(), "{problem}");
    }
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
        Command::Init(init_arguments) => return run_init(init_arguments),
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
        Err(error) => return report_failure(error),
    }
}

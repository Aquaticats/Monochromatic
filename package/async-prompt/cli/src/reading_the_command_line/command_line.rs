//! What:
//! The shape of the `async-prompt` command line.
//! Why:
//! clap reads the words a person types from this one description,
//! and the same description prints `--version` and `--help`.

/// Import the command line parser.
/// What:
/// `clap` is by far the most used command line library for Rust.
/// Its aim is that a program gets polished behavior without writing it:
/// help,
/// errors and suggestions for a mistyped word all come from one description of the options.
/// `Parser`,
/// written above a type as `#[derive(Parser)]`,
/// makes the options out of the fields of that type while the program is built.
/// Why:
/// The program is called by shell hooks and by a person,
/// and a mistyped option needs an answer that says what to type.
/// `clap` can also be told the options by function calls,
/// which is for programs that only learn them while running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command, or } from '@optique/core/constructs';
/// import { run } from '@optique/run';
/// ```
use clap::Parser;

/// Import the derived argument group trait.
/// What:
/// `Args` turns one struct's fields into a reusable group of options.
/// Why:
/// `start` and `worker` each have their own options described by one struct.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { object } from '@optique/core/constructs';
/// ```
use clap::Args;

/// Import the derived subcommand trait.
/// What:
/// `Subcommand` turns an enum into the words that choose one job,
/// with each variant's options as that job's own.
/// Why:
/// The program has `start` for a shell hook and the hidden `worker` that `start` runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { command, or } from '@optique/core/constructs';
/// ```
use clap::Subcommand;

/// Import the owned path type.
/// What:
/// `PathBuf` is an owned file path whose bytes may be any the operating system allows.
/// Its sibling `Path` borrows a path,
/// and `String` would refuse non-UTF-8 path bytes.
/// Why:
/// The worker receives its results folder and working folder as paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::PathBuf;

/// Import the program's name.
/// What:
/// `PROGRAM_NAME` is the fixed text a person types to start the program,
/// borrowed for the whole run.
/// Why:
/// The version line and the help text must name the program the way its binary is called.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRAM_NAME } from '../naming_the_program/program_name.ts';
/// ```
use crate::naming_the_program::program_name::PROGRAM_NAME;

/// Import the shell enum.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// The `render` command's `--shell` value is parsed into this enum.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the shell-name parser.
/// What:
/// `parse_prompt_shell` turns the `--shell` word into a `PromptShell` or an error message.
/// Why:
/// Clap uses it so a mistyped shell option names the accepted choices.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parsePromptShell } from '../rendering_the_prompt/what_render_is_given_and_gives.ts';
/// ```
use crate::rendering_the_prompt::what_render_is_given_and_gives::parse_prompt_shell;

/// What:
/// The whole command line of `async-prompt`.
/// `#[derive(Parser)]` writes the code that reads the words a person typed,
/// and `#[command(...)]` gives the texts for `--help` and `--version`.
/// `PROGRAM_NAME` is the name the version line starts with,
/// and `version` takes the version from the package manifest.
/// Why:
/// The texts are given in the attribute because clap would otherwise print this comment,
/// and the name is read from `naming_the_program` so the two places cannot drift apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const commandLine = command('async-prompt').version(packageVersion);
/// ```
#[derive(Parser)]
#[command(
    name = PROGRAM_NAME,
    version,
    about = "Draws a shell prompt whose segments arrive on their own.",
    long_about = None,
    arg_required_else_help = true
)]
pub struct CommandLine {
    /// What:
    /// The job this run of the program was asked to do.
    /// Why:
    /// `start` is what a shell hook runs for each prompt,
    /// and `worker` is the detached process it leaves behind.
    #[command(subcommand)]
    pub command: Command,
}

/// What:
/// The jobs `async-prompt` can be asked to do.
/// Why:
/// A shell hook starts one prompt's worker,
/// and the worker is started by `start` with the files it needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { kind: 'start'; livenessFd: number } | { kind: 'worker'; livenessFd: number; resultsFolder: string; folder: string };
/// ```
#[derive(Subcommand)]
pub enum Command {
    /// What:
    /// Chooses the shells that get the hook in their start files,
    /// or prints the hook for one shell.
    /// Why:
    /// A person ticks the shells of this computer in a list,
    /// an agent writes them all without a question,
    /// and a start file pipes one shell's hook text into its shell.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command('init', initArguments);
    /// ```
    #[command(
        about = "Chooses the shells that get the hook, or prints the hook for one shell",
        long_about = None
    )]
    Init(
        /// What:
        /// The options `init` reads its one shell-name argument from:
        /// `InitArguments` is the struct of this program's own options,
        /// where its siblings `StartArguments` and `RenderArguments` belong to the other commands.
        /// Why:
        /// Clap builds the `init` command from the fields of that struct.
        InitArguments,
    ),
    /// What:
    /// Starts one prompt's worker and prints the results folder path.
    /// Why:
    /// A shell hook runs this before each prompt and reads the folder path from standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command('start', startArguments);
    /// ```
    #[command(about = "Start a prompt's worker and print its results folder", long_about = None)]
    Start(
        /// What:
        /// The options `start` reads its descriptor,
        /// path and painting arguments from:
        /// `StartArguments` is the struct of this program's own options,
        /// where its sibling `InitArguments` belongs to `init` alone.
        /// Why:
        /// Clap builds the `start` command from the fields of that struct.
        StartArguments,
    ),
    /// What:
    /// Draws the prompt rows for a repaint from the values known now,
    /// results and kept last values.
    /// Why:
    /// zsh,
    /// fish and PowerShell call this when they draw the prompt again,
    /// and bash's prompt variable uses its rows.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command('render', renderArguments);
    /// ```
    #[command(about = "Draw a prompt's rows from known values, results and kept last values", long_about = None)]
    Render(
        /// What:
        /// The options `render` reads the shell,
        /// width,
        /// width values and results folder from:
        /// `RenderArguments` is the struct of this program's own options,
        /// where its sibling `StartArguments` belongs to `start` alone.
        /// Why:
        /// Clap builds the `render` command from the fields of that struct.
        RenderArguments,
    ),
    /// What:
    /// Runs the detached worker process that `start` leaves behind.
    /// Why:
    /// Its stream setup and process group are set by `start`,
    /// and hiding it keeps the help text to the commands a person runs.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command('worker', workerArguments);
    /// ```
    #[command(hide = true, about = "Run a prompt's worker (started by start)", long_about = None)]
    Worker(
        /// What:
        /// The options the hidden `worker` reads the results folder and working folder from:
        /// `WorkerArguments` is the struct of this program's own options,
        /// where its sibling `RenderArguments` belongs to `render` alone.
        /// Why:
        /// Clap builds the `worker` command from the fields of that struct.
        WorkerArguments,
    ),
}

/// What:
/// The values a shell hook gives `start` and the worker for painting the prompt's reserved rows.
/// Why:
/// The worker draws the same rows `render` would draw at that moment,
/// so it needs the shell,
/// width,
/// reserved row count and the values `render` takes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PaintingOptions = {
///   shell?: PromptShell;
///   windowWidth?: number;
///   reservedRows?: number;
///   exitStatus: number;
///   commandStartedAt?: string;
///   promptAppearedAt?: string;
///   backgroundJobs: number;
/// };
/// ```
#[derive(Args)]
pub struct PaintingOptions {
    /// What:
    /// The shell whose prompt the worker may paint.
    /// `Option<PromptShell>` is absent when a caller passes no painting options.
    /// Why:
    /// It picks whether the worker paints at all and which rows a render encodes.
    #[arg(
        long = "shell",
        value_name = "shell",
        value_parser = parse_prompt_shell,
        help = "Shell whose prompt the worker may paint: bash, zsh, fish or powershell"
    )]
    pub shell: Option<PromptShell>,
    /// What:
    /// The terminal width in screen columns when the prompt appeared.
    /// `Option<usize>` is absent when no painting options were passed.
    /// Why:
    /// The layout wraps segments and over-wide ones to this column count.
    #[arg(
        long = "window-width",
        value_name = "columns",
        help = "Terminal width in columns for painting the reserved rows"
    )]
    pub window_width: Option<usize>,
    /// What:
    /// The number of rows the shell reserved when the prompt appeared.
    /// `Option<usize>` is absent when no painting options were passed.
    /// Why:
    /// The worker inserts missing rows above the prompt row when a late result needs more than this count.
    #[arg(
        long = "reserved-rows",
        value_name = "rows",
        help = "Rows the shell reserved above the prompt row"
    )]
    pub reserved_rows: Option<usize>,
    /// What:
    /// The last command's exit status for the prompt character's colour.
    /// `i32` matches the signed status shells report (siblings:
    /// `u8`,
    /// `i64`).
    /// Why:
    /// The painted character has a different colour after a failure.
    #[arg(
        long = "exit-status",
        value_name = "status",
        allow_hyphen_values = true,
        default_value_t = 0,
        help = "Exit status of the last command"
    )]
    pub exit_status: i32,
    /// What:
    /// When the last command started,
    /// in Unix epoch seconds,
    /// with an optional decimal fraction.
    /// `Option<String>` is owned command-line text (siblings:
    /// `Option<i64>`,
    /// parsed later).
    /// Why:
    /// The duration segment subtracts this start time from the current time.
    #[arg(
        long = "command-started-at",
        value_name = "unix-seconds",
        help = "When the last command started, in Unix epoch seconds (fractional allowed)"
    )]
    pub command_started_at: Option<String>,
    /// What:
    /// When the prompt appeared,
    /// in Unix epoch seconds,
    /// with an optional decimal fraction.
    /// `Option<String>` is owned command-line text (siblings:
    /// `Option<i64>`,
    /// parsed later).
    /// Why:
    /// The clock and duration segments draw from this one moment on every draw of the prompt.
    #[arg(
        long = "prompt-appeared-at",
        value_name = "unix-seconds",
        help = "When the prompt appeared, in Unix epoch seconds (fractional allowed)"
    )]
    pub prompt_appeared_at: Option<String>,
    /// What:
    /// How many background jobs the shell held when the prompt appeared.
    /// `usize` is the unsigned count type the jobs segment uses (siblings:
    /// `u16`,
    /// `u32`).
    /// Why:
    /// Starship's default jobs segment shows once at least one background job exists.
    #[arg(
        long = "background-jobs",
        value_name = "count",
        default_value_t = 0,
        help = "Number of background jobs the shell holds"
    )]
    pub background_jobs: usize,
    /// What:
    /// The process number of the shell whose prompt the worker waits to see drawn before painting,
    /// or `None` when no shell process number was passed.
    /// `Option<i32>` is the process number or absence (siblings:
    /// `Option<u32>`,
    /// `Option<pid_t>`).
    /// Why:
    /// `start` gives the worker its parent shell's number so bash and PowerShell on Linux paint only after that shell has drawn the new prompt.
    #[arg(
        long = "prompt-owner-pid",
        value_name = "process",
        hide = true,
        help = "Process number of the shell whose prompt the worker waits to see drawn"
    )]
    pub prompt_owner_pid: Option<i32>,
}

/// What:
/// The arguments `async-prompt init` takes:
/// an optional shell name and the two switches without a question.
/// `Option<PromptShell>` is this program's closed shell enum or its absence;
/// its sibling `PromptShell` alone would leave no way to show the list.
/// Why:
/// Each shell has its own hook text,
/// while no shell name shows the list of shells to tick.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type InitArguments = { shell?: PromptShell; everyShell: boolean; noShell: boolean };
/// ```
#[derive(Args)]
pub struct InitArguments {
    /// What:
    /// The shell to print the hook for:
    /// bash,
    /// zsh,
    /// fish or PowerShell,
    /// or `None` when the list is shown instead.
    /// Why:
    /// `init bash` prints the hook bash sources,
    /// `init pwsh` (or `init powershell`) prints PowerShell's hook,
    /// and `init` alone shows the list.
    #[arg(
        value_name = "shell",
        value_parser = parse_prompt_shell,
        hide_possible_values = true,
        help = "Shell to print the hook for: bash, zsh, fish or pwsh",
        long_help = None
    )]
    pub shell: Option<PromptShell>,
    /// What:
    /// Whether to put the line into every shell of this computer without a question.
    /// Why:
    /// Agents,
    /// scripts and installations never wait for a person to tick a list.
    #[arg(
        long = "every-shell",
        conflicts_with_all = ["shell", "no_shell"],
        help = "Put the line into every shell without a question"
    )]
    pub every_shell: bool,
    /// What:
    /// Whether to take every line of `async-prompt` out of the start files.
    /// Why:
    /// `init --no-shell` removes the hook from every shell without a question.
    #[arg(
        long = "no-shell",
        conflicts_with_all = ["shell", "every_shell"],
        help = "Take every line out of every start file"
    )]
    pub no_shell: bool,
}

/// What:
/// The options of `async-prompt start`.
/// Why:
/// The shell passes the reading end of the prompt's liveness pipe as a descriptor number,
/// and the painting values the worker needs alongside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartArguments = { livenessFd: number; painting: PaintingOptions };
/// ```
#[derive(Args)]
pub struct StartArguments {
    /// What:
    /// The open descriptor number of the liveness pipe's reading end,
    /// or `None` when the shell names a named-pipe path with `--liveness-path` instead.
    /// `Option<i32>` is the descriptor number or absence;
    /// its siblings `i32` and `Option<u32>` would require a fixed descriptor or a conversion.
    /// Why:
    /// The worker watches this descriptor and ends its whole group when the shell closes the pipe,
    /// and fish,
    /// which cannot hold a descriptor open across prompts,
    /// passes a path instead.
    #[arg(
        long = "liveness-fd",
        value_name = "descriptor",
        help = "Open descriptor of the pipe's reading end; closing the other end ends the worker's group",
        long_help = None
    )]
    pub liveness_fd: Option<i32>,
    /// What:
    /// The path of the liveness named pipe fish opens read-write for this prompt,
    /// or `None` when the shell passes `--liveness-fd` instead.
    /// `Option<PathBuf>` owns the optional path (siblings:
    /// `Option<String>`,
    /// which could not hold any path bytes).
    /// Why:
    /// Fish writes one byte to this path to end the worker,
    /// and cannot pass an open descriptor like bash and zsh.
    #[arg(
        long = "liveness-path",
        value_name = "path",
        help = "Named-pipe path the shell writes to, or removes, to end the worker",
        long_help = None
    )]
    pub liveness_path: Option<PathBuf>,
    /// What:
    /// The open descriptor number of the pipe the shell watches for arriving results.
    /// `Option<i32>` is the descriptor number or `None` when this shell learns of results another way.
    /// Why:
    /// zsh watches this pipe with `zle -F` and redraws its prompt when the worker writes a notification.
    #[arg(
        long = "result-pipe-fd",
        value_name = "descriptor",
        help = "Open descriptor of the pipe the shell watches for arriving results",
        long_help = None
    )]
    pub result_pipe_fd: Option<i32>,
    /// What:
    /// The process number of the fish shell to signal when a result arrives,
    /// or `None` when the shell redraws itself another way.
    /// `Option<i32>` is the process number or absence (siblings:
    /// `Option<u32>`,
    /// `Option<pid_t>`).
    /// Why:
    /// `start` hands this number to the worker so fish receives `SIGUSR1` and repaints.
    #[arg(
        long = "shell-pid",
        value_name = "process",
        help = "Process number of the fish shell to signal when a result arrives",
        long_help = None
    )]
    pub shell_pid: Option<i32>,
    /// What:
    /// The shell,
    /// width,
    /// reserved row count and render values the worker paints with.
    /// Why:
    /// The shell hook knows these only at prompt time and passes them through `start` to the detached worker.
    #[command(flatten)]
    pub painting: PaintingOptions,
}

/// What:
/// The options of `async-prompt render`.
/// Why:
/// The shell knows the width,
/// last exit status,
/// command start time and background jobs,
/// and optionally where this prompt's results folder is;
/// render draws from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RenderArguments = {
///   shell: PromptShell;
///   windowWidth: number;
///   exitStatus: number;
///   commandStartedAt?: string;
///   promptAppearedAt?: string;
///   resultsFolder?: string;
///   backgroundJobs: number;
/// };
/// ```
#[derive(Args)]
pub struct RenderArguments {
    /// What:
    /// The shell whose prompt will receive the rows.
    /// `PromptShell` is this program's closed shell enum (siblings:
    /// a plain `String`,
    /// which could carry a mistyped name).
    /// Why:
    /// It picks the row encoding for the shell whose prompt receives the rows.
    #[arg(
        long = "shell",
        value_name = "shell",
        value_parser = parse_prompt_shell,
        help = "Shell whose prompt receives the rows: bash, zsh, fish or powershell"
    )]
    pub shell: PromptShell,
    /// What:
    /// The terminal width in screen columns.
    /// `usize` is the unsigned count type the layout uses (siblings:
    /// `u16`,
    /// `u32`,
    /// `u64`).
    /// Why:
    /// The prompt wraps segments and over-wide ones to this column count.
    #[arg(
        long = "window-width",
        value_name = "columns",
        help = "Terminal width in columns"
    )]
    pub window_width: usize,
    /// What:
    /// The last command's exit status.
    /// `i32` matches the signed status shells report (siblings:
    /// `u8`,
    /// `i64`).
    /// Why:
    /// The prompt character's colour depends on whether the status is zero.
    #[arg(
        long = "exit-status",
        value_name = "status",
        allow_hyphen_values = true,
        help = "Exit status of the last command"
    )]
    pub exit_status: i32,
    /// What:
    /// When the last command started,
    /// in Unix epoch seconds,
    /// with an optional decimal fraction.
    /// `Option<String>` is owned command-line text (siblings:
    /// `Option<PathBuf>`,
    /// `Option<i64>`);
    /// it is parsed after clap reads it so the error names the epoch seconds expected.
    /// Why:
    /// The duration segment subtracts this start time from the current time.
    #[arg(
        long = "command-started-at",
        value_name = "unix-seconds",
        help = "When the last command started, in Unix epoch seconds (fractional allowed)"
    )]
    pub command_started_at: Option<String>,
    /// What:
    /// When the prompt appeared,
    /// in Unix epoch seconds,
    /// with an optional decimal fraction.
    /// `Option<String>` is owned command-line text (siblings:
    /// `Option<i64>`,
    /// parsed later);
    /// it is parsed after clap reads it so the error names the epoch seconds expected.
    /// Why:
    /// The shell notes this moment once,
    /// and every draw of that prompt shows the same clock and duration.
    #[arg(
        long = "prompt-appeared-at",
        value_name = "unix-seconds",
        help = "When the prompt appeared, in Unix epoch seconds (fractional allowed)"
    )]
    pub prompt_appeared_at: Option<String>,
    /// What:
    /// The results folder of this prompt,
    /// when `start` made one.
    /// `Option<PathBuf>` owns the optional path (siblings:
    /// `Option<String>`,
    /// which could not hold any path bytes).
    /// Why:
    /// Each result present in it is a fresh slow-segment value;
    /// without it only kept last values show.
    #[arg(
        long = "results-folder",
        value_name = "folder",
        help = "Results folder made by start; without one only kept last values show"
    )]
    pub results_folder: Option<PathBuf>,
    /// What:
    /// How many background jobs the shell holds.
    /// `usize` is the unsigned count type the jobs segment uses (siblings:
    /// `u16`,
    /// `u32`).
    /// Why:
    /// Starship's default jobs segment shows once at least one background job exists.
    #[arg(
        long = "background-jobs",
        value_name = "count",
        default_value_t = 0,
        help = "Number of background jobs the shell holds"
    )]
    pub background_jobs: usize,
}

/// What:
/// The options of the hidden `worker` command.
/// Why:
/// `start` gives the worker its liveness descriptor,
/// the two folders it writes and reads,
/// and the painting values for the prompt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerArguments = { livenessFd: number; resultsFolder: string; folder: string; painting: PaintingOptions };
/// ```
#[derive(Args)]
pub struct WorkerArguments {
    /// What:
    /// The inherited descriptor number of the liveness pipe's reading end.
    /// Why:
    /// The worker blocks on this descriptor and ends its group when it sees the pipe close.
    #[arg(
        long = "liveness-fd",
        value_name = "descriptor",
        help = "Inherited descriptor of the liveness pipe's reading end"
    )]
    pub liveness_fd: i32,
    /// What:
    /// The named-pipe path the worker removes when it ends,
    /// or `None` when the shell passed a descriptor whose path `start` already removed.
    /// `Option<PathBuf>` owns the optional path (siblings:
    /// `Option<String>`,
    /// which could not hold any path bytes).
    /// Why:
    /// Fish writes one byte to this path to end the worker,
    /// and the worker removes the path on every way it ends.
    #[arg(
        long = "liveness-path",
        value_name = "path",
        help = "Named-pipe path removed when the worker ends"
    )]
    pub liveness_path: Option<PathBuf>,
    /// What:
    /// The inherited descriptor number of the pipe the shell watches for arriving results.
    /// `Option<i32>` is the descriptor number or `None` when this shell learns of results another way.
    /// Why:
    /// The worker writes one notification line to this pipe after each result it stores.
    #[arg(
        long = "result-pipe-fd",
        value_name = "descriptor",
        help = "Inherited descriptor of the pipe the shell watches for arriving results"
    )]
    pub result_pipe_fd: Option<i32>,
    /// What:
    /// The process number of the fish shell to signal when a result arrives,
    /// or `None` when the shell redraws itself another way.
    /// `Option<i32>` is the process number or absence (siblings:
    /// `Option<u32>`,
    /// `Option<pid_t>`).
    /// Why:
    /// The worker sends `SIGUSR1` to fish after storing each result so its handler repaints.
    #[arg(
        long = "shell-pid",
        value_name = "process",
        help = "Process number of the fish shell to signal when a result arrives"
    )]
    pub shell_pid: Option<i32>,
    /// What:
    /// The private results folder `start` made for this prompt.
    /// `PathBuf` owns the path because the worker adopts the folder for its lifetime.
    /// Why:
    /// The worker writes each segment's result into this folder and removes it when it ends.
    #[arg(
        long = "results-folder",
        value_name = "folder",
        help = "Private results folder made by start"
    )]
    pub results_folder: PathBuf,
    /// What:
    /// The working folder whose Git status,
    /// tool switches and state file the worker reads.
    /// Why:
    /// The worker must run from the folder the shell prompt shows.
    #[arg(
        long = "folder",
        value_name = "folder",
        help = "Working folder whose slow segments the worker reads"
    )]
    pub folder: PathBuf,
    /// What:
    /// The shell,
    /// width,
    /// reserved row count and render values the worker paints with.
    /// Why:
    /// `start` passes the prompt's painting values to the detached worker through these options.
    #[command(flatten)]
    pub painting: PaintingOptions,
}

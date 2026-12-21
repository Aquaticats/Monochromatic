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
/// Its sibling `Path` borrows a path, and `String` would refuse non-UTF-8 path bytes.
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
    /// Starts one prompt's worker and prints the results folder path.
    /// Why:
    /// A shell hook runs this before each prompt and reads the folder path from standard output.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// command('start', startArguments);
    /// ```
    #[command(about = "Start a prompt's worker and print its results folder", long_about = None)]
    Start(StartArguments),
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
    Worker(WorkerArguments),
}

/// What:
/// The options of `async-prompt start`.
/// Why:
/// The shell passes the reading end of the prompt's liveness pipe as a descriptor number.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartArguments = { livenessFd: number };
/// ```
#[derive(Args)]
pub struct StartArguments {
    /// What:
    /// The open descriptor number of the liveness pipe's reading end.
    /// `i32` is the descriptor number type Linux uses;
    /// its siblings `u32` and `usize` would need conversion to the operating system call.
    /// Why:
    /// The worker watches this descriptor and ends its whole group when the shell closes the pipe.
    #[arg(
        long = "liveness-fd",
        value_name = "descriptor",
        help = "Open descriptor of the pipe's reading end; closing the other end ends the worker's group",
        long_help = None
    )]
    pub liveness_fd: i32,
}

/// What:
/// The options of the hidden `worker` command.
/// Why:
/// `start` gives the worker its liveness descriptor and the two folders it writes and reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type WorkerArguments = { livenessFd: number; resultsFolder: string; folder: string };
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
    /// The working folder whose Git status, tool switches and state file the worker reads.
    /// Why:
    /// The worker must run from the folder the shell prompt shows.
    #[arg(
        long = "folder",
        value_name = "folder",
        help = "Working folder whose slow segments the worker reads"
    )]
    pub folder: PathBuf,
}

//! What:
//! The command line of `folder-variables`.
//! Why:
//! `hook` prints a shell's hook,
//! `doctor` explains,
//! and `apply` is the hidden helper for hooks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { Command } from '@commander-js/extra-typings';
//! ```

/// Import the command-line parser.
/// What:
/// `clap` is the usual command-line library for Rust,
/// and `Parser` derives a parser from a type.
/// Why:
/// The help,
/// typo suggestions and errors come from one description of the commands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::{
    Parser,
    Subcommand,
};

/// What:
/// The whole command line.
/// Why:
/// A person types `folder-variables hook bash` or `folder-variables doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { command: Command };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "folder-variables",
    about = "Sets a project's variables after cd, within the person's allowed pairs of patterns."
)]
pub struct Cli {
    /// The command to run.
    #[command(subcommand)]
    pub command: Command,
}

/// What:
/// The commands the program takes.
/// Why:
/// Each command does one thing and the hidden one is only for hooks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { kind: 'hook'; shell: string } | { kind: 'doctor' } | { kind: 'apply'; shell: string; folder: string; marker?: string };
/// ```
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Prints the hook a shell loads from its start file.
    Hook {
        /// The shell whose hook is printed:
        /// bash,
        /// zsh or fish.
        shell: String,
    },
    /// Says what is not in order and what the project gets and why.
    Doctor,
    /// Prints shell code that sets the project's variables;
    /// the hooks run it.
    #[command(hide = true)]
    Apply {
        /// The shell whose code is printed.
        #[arg(long)]
        shell: String,
        /// The folder the shell stands in.
        #[arg(long)]
        folder: String,
        /// The marker file whose time the hook compares with the two files.
        #[arg(long)]
        marker: Option<String>,
    },
}

//! What:
//! The command line of `folder-variables`.
//! Why:
//! `init` puts the hook into the shells,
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
/// A person types `folder-variables init` or `folder-variables doctor`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { command: Command };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "folder-variables",
    version,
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
/// type Command = { kind: 'init'; shell?: string; everyShell: boolean; noShell: boolean } | { kind: 'doctor' } | { kind: 'apply'; shell: string; folder: string };
/// ```
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Chooses the shells that have the hook in every new terminal
    Init {
        /// Print the hook for this shell instead:
        /// bash,
        /// zsh,
        /// fish or pwsh.
        shell: Option<String>,
        /// Give every shell the line,
        /// without a question.
        #[arg(long, conflicts_with_all = ["shell", "no_shell"])]
        every_shell: bool,
        /// Take every line out.
        #[arg(long, conflicts_with_all = ["shell", "every_shell"])]
        no_shell: bool,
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
    },
}

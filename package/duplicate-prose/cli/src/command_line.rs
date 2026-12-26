//! What:
//!     Defines the command-line surface of `duplicate-prose`.
//! Why:
//!     Version 1 has one subcommand,
//!     `passages`,
//!     and its help text states what the command prints.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // duplicate-prose passages
//! ```

/// Import the argument parser and its derive macros.
/// What:
///     `clap::Parser` parses `std::env::args` into a struct,
///     `Subcommand` marks an enum as a subcommand list,
///     and `command` sets the program name,
/// version and help text.
///     Its sibling `Arg` describes a single option instead of a whole command.
/// Why:
///     The binary needs `passages` as a named subcommand and a help screen that explains it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Command } from 'commander';
/// ```
use clap::{
    Parser,
    Subcommand,
};

/// What:
///     The parsed command line of `duplicate-prose`.
/// Why:
///     `main` parses these arguments once and dispatches on the chosen subcommand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Cli = { command: 'passages' };
/// ```
#[derive(Debug, Parser)]
#[command(
    name = "duplicate-prose",
    version,
    about = "Find prose that says the same thing twice",
    long_about = None
)]
pub(crate) struct Cli {
    /// The subcommand selected on the command line.
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// What:
///     The subcommands accepted by this version of `duplicate-prose`.
/// Why:
///     Step 1 prints passages;
///     later steps add comparison commands beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Command = { name: 'passages' };
/// ```
#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    /// Print every passage as JSON lines with path,
    /// startLine,
    /// endLine and text.
    Passages,
}

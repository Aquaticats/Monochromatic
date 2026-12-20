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
pub struct CommandLine {}

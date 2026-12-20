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
    // The one thing this package promises so far is that `--version` prints its name and version,
    // and clap builds that line from the description in `command_line.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // `run` prints --version / --help itself and returns the parsed options otherwise.
    // const commandLine = run(parsedCommandLine, arguments);
    // ```
    CommandLine::parse_from(arguments);
    // What:
    // `0` is the convention for "the program did what was asked".
    // `return` is written out because the clippy settings deny implicit returns.
    // Why:
    // A shell hook reads this code and knows the program answered normally.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return 0;
    // ```
    return 0;
}

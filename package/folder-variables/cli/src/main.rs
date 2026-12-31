//! What:
//! Where the `folder-variables` program starts.
//! Why:
//! It only parses the command line and hands over to the library.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! process.exit(runCli(parseArgs(process.argv)));
//! ```

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import the command-line parser trait.
/// What:
/// `Parser::parse` reads the process arguments into the `Cli` type.
/// Why:
/// Every command and option comes from one description.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { parseArgs } from 'node:util';
/// ```
use clap::Parser;

/// Import the terminal text shower.
/// What:
/// `shown_for_a_terminal` makes unseen characters visible in an error line.
/// Why:
/// An error may name a file path from the person's folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { shown_for_a_terminal } from './showing_characters_nobody_can_see';
/// ```
use folder_variables::showing_characters_nobody_can_see::shown_for_a_terminal;

/// Import the command-line type.
/// What:
/// `Cli` holds the command that was typed.
/// Why:
/// `main` hands it to `run_cli`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cli } from 'folder_variables';
/// ```
use folder_variables::cli_command::Cli;

/// What:
/// The entry point the operating system calls.
/// Why:
/// A returned failure is printed once and ends with status 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const code = runCli(Cli.parse(), process.argv.slice(2));
/// process.exit(code);
/// ```
fn main() {
    let cli: Cli = Cli::parse();
    let typed: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let code: i32 = match folder_variables::run_cli(cli, &typed) {
        Ok(code) => code,
        Err(problem) => {
            eprintln!("folder-variables: {}", shown_for_a_terminal(&problem));
            1
        }
    };
    std::process::exit(code);
}

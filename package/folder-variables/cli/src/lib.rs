//! What:
//! The `folder-variables` crate root:
//! every part of the program that sets a project's variables after cd.
//! Why:
//! The library lets tests call the decisions without starting a process.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export * from './cli_command';
//! export * from './reading_the_texts';
//! export * from './names_with_extra_power';
//! export * from './deciding';
//! export * from './shells';
//! export * from './doing_what_is_asked';
//! ```

/// The command line and its subcommands.
pub mod cli_command;

/// Reads the allowed file and the project's file.
pub mod reading_the_texts;

/// Names that run code or lead a connection elsewhere.
pub mod names_with_extra_power;

/// Finds the files and decides each variable.
pub mod deciding;

/// The shell hooks and shell quoting.
pub mod shells;

/// Applies variables and runs doctor.
pub mod doing_what_is_asked;

/// The record that travels in the environment between a shell and its children.
pub mod record_of_managed_variables;

/// Makes characters nobody can see visible before they reach the terminal.
pub mod showing_characters_nobody_can_see;

/// What:
/// Runs the command line and returns its exit status.
/// Why:
/// `main` only calls this,
/// and tests can call it without starting a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCli(cli: Cli): number
/// ```
pub fn run_cli(cli: Cli) -> Result<i32, String> {
    return match cli.command {
        Command::Hook {
            shell: shell_name,
        } => {
            let Some(shell) = shells::shell_from_name(&shell_name) else {
                return Err(format!(
                    "there is no hook for shell \"{shell_name}\"; use bash, zsh, fish or pwsh"
                ));
            };
            print!("{}", shells::hook_text(shell));
            Ok(0)
        }
        Command::Doctor => doing_what_is_asked::doctor::doctor(),
        Command::Apply {
            shell,
            folder,
        } => {
            let Some(shell_kind) = shells::shell_from_name(&shell) else {
                return Err(format!(
                    "there is no shell code for \"{shell}\"; use bash, zsh, fish or pwsh"
                ));
            };
            doing_what_is_asked::apply::apply(shell_kind, &folder)
        }
    };
}

/// Import the command-line type.
/// What:
/// `Cli` and `Command` are the parsed command line.
/// Why:
/// `run_cli` matches on the command it was given.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Cli, Command } from './cli_command';
/// ```
use crate::cli_command::{
    Cli,
    Command,
};

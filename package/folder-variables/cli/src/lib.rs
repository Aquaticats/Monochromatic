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

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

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
/// `typed` is what was written after the program name.
/// Why:
/// `main` only calls this,
/// and tests can call it without starting a process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runCli(cli: Cli, typed: string[]): number
/// ```
pub fn run_cli(
    cli: Cli,
    typed: &[std::ffi::OsString],
) -> Result<i32, String> {
    if let Err(problem) =
        doing_what_is_asked::offering_to_every_shell::offer_when_a_person_uses_a_command(typed)
    {
        eprintln!("folder-variables: {problem}");
    }
    return match cli.command {
        Command::Init {
            shell: None,
            every_shell: true,
            ..
        } => doing_what_is_asked::offering_to_every_shell::every_shell(),
        Command::Init {
            shell: None,
            no_shell: true,
            ..
        } => doing_what_is_asked::offering_to_every_shell::no_shell(),
        Command::Init {
            shell: None,
            ..
        } => doing_what_is_asked::offering_to_every_shell::offer_to_every_shell(),
        Command::Init {
            shell: Some(shell_name),
            ..
        } => {
            let Some(shell) = shells::shell_from_name(&shell_name) else {
                return Err(format!(
                    "there is no shell named \"{shell_name}\"; use bash, zsh, fish or pwsh"
                ));
            };
            if std::io::stdout().is_terminal() {
                doing_what_is_asked::offering_to_every_shell::explain_the_line(shell)
            } else {
                print!("{}", shells::hook_text(shell));
                Ok(0)
            }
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

/// Import whether standard output is a terminal.
/// What:
/// `IsTerminal::is_terminal` tells whether a person reads what is printed.
/// Why:
/// `init SHELL` prints the hook itself when a start file calls it,
/// and explains the line when a person types it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.stdout.isTTY`.
/// ```
use std::io::IsTerminal;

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

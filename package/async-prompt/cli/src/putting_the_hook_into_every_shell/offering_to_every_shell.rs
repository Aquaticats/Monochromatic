//! What:
//! `async-prompt init` without the name of a shell,
//! and the same for `--every-shell` and `--no-shell`.
//! Why:
//! The work with start files lives in the package that every tool uses.
//! This file only says what `async-prompt` hands to it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tool = (): Tool => new Tool('async-prompt', COMMENT, 'async-prompt init', Shell.ALL);
//! ```

/// Import the type for an environment value.
/// What:
/// `OsString` holds a value of the environment,
/// which can be bytes that are no text.
/// Why:
/// The variables of the person name start folders and the list of programs to search.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// Import the owned path type.
/// What:
/// `PathBuf` holds the home folder of the person.
/// Why:
/// The start files are found from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// Import the package that writes the lines into start files.
/// What:
/// It knows the start file of each shell,
/// its line and its list.
/// Why:
/// Every tool puts its hook into the shells the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tool, everyShell, noShell, offerToEveryShell } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    offering_to_every_shell as package,
    the_shells::Shell as ShellWithAHook,
};

/// Import the shell enum of the prompt.
/// What:
/// `PromptShell` names bash,
/// zsh,
/// fish and PowerShell.
/// Why:
/// The command line passes one of them to `init`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { PromptShell } from '../making_text_safe_for_a_shell_and_a_terminal/shell_whose_prompt_receives_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::shell_whose_prompt_receives_text::PromptShell;

/// Import the program's name.
/// What:
/// `PROGRAM_NAME` is the fixed text a person types to start the program.
/// Why:
/// The tool description and the sentences about the hook carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PROGRAM_NAME } from '../naming_the_program/program_name.ts';
/// ```
use crate::naming_the_program::program_name::PROGRAM_NAME;

/// What:
/// The comment above the line in every start file.
/// Why:
/// Whoever finds it later learns what it does and which command changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = '# Draws your shell prompt with async-prompt. To change that, type: async-prompt init';
/// ```
const COMMENT: &str =
    "# Draws your shell prompt with async-prompt. To change that, type: async-prompt init";

/// What:
/// The command that prints the hook for a shell,
/// with the shell name at its end.
/// Why:
/// It is the line in the start file,
/// and the line checks that `async-prompt` is still on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOW_IT_IS_STARTED = 'async-prompt init';
/// ```
const HOW_IT_IS_STARTED: &str = "async-prompt init";

/// What:
/// The commands of `async-prompt` that offer the list once while no shell has its hook.
/// Why:
/// Only a command a person types may open a list,
/// and `init` shows the list by itself.
/// `start`,
/// `render` and the hidden `worker` run from the hook at every prompt,
/// so they never look at a start file or ask a question,
/// and a new command stays quiet until it is named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMANDS_THAT_OFFER_THE_LIST: string[] = [];
/// ```
pub(crate) const COMMANDS_THAT_OFFER_THE_LIST: &[&str] = &[];

/// What:
/// What `async-prompt` hands the package.
/// Why:
/// It has a hook for all four shells,
/// its hook is for a person at a prompt only,
/// and no earlier command started its hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = (): Tool => new Tool('async-prompt', COMMENT, HOW_IT_IS_STARTED, ShellWithAHook.ALL);
/// ```
pub fn tool() -> Tool {
    return Tool::new(
        PROGRAM_NAME,
        COMMENT,
        HOW_IT_IS_STARTED,
        &ShellWithAHook::ALL,
    );
}

/// What:
/// The home folder of the person who runs the command.
/// Why:
/// Start files belong to them and live under it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const home = (): string => {
///   const value = process.env.HOME ?? process.env.USERPROFILE;
///   if (value === undefined || value === '') throw new Error('neither HOME nor USERPROFILE is set, so the start files cannot be found');
///   return value;
/// };
/// ```
fn home() -> Result<PathBuf, String> {
    for name in ["HOME", "USERPROFILE"] {
        if let Some(found) = std::env::var_os(name)
            && !found.is_empty()
        {
            return Ok(PathBuf::from(found));
        }
    }
    return Err(String::from(
        "neither HOME nor USERPROFILE is set, so the start files cannot be found",
    ));
}

/// What:
/// The value of one variable of this program.
/// Why:
/// Tests give other values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variable = (name: string) => process.env[name];
/// ```
fn variable(name: &str) -> Option<OsString> {
    return std::env::var_os(name);
}

/// What:
/// The shell kind that the start-file package knows.
/// Why:
/// The command line and this program name shells with their own type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asShellWithAHook = (shell: PromptShell): ShellWithAHook => shell === 'powershell' ? 'pwsh' : shell;
/// ```
pub fn shell_with_a_hook(shell: PromptShell) -> ShellWithAHook {
    return match shell {
        PromptShell::Bash => ShellWithAHook::Bash,
        PromptShell::Zsh => ShellWithAHook::Zsh,
        PromptShell::Fish => ShellWithAHook::Fish,
        PromptShell::PowerShell => ShellWithAHook::Pwsh,
    };
}

/// What:
/// Lets the person tick the shells that get the hook in every new terminal.
/// Why:
/// `async-prompt init` shows the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function offerToEveryShell(): Promise<number>
/// ```
pub fn offer_to_every_shell() -> Result<i32, String> {
    let home: PathBuf = home()?;
    return package::offer_to_every_shell(&tool(), &home, &variable);
}

/// What:
/// Adds the line to every shell of this computer that has a hook for the tool.
/// Why:
/// Agents,
/// scripts and installations put it there without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyShell(): number
/// ```
pub fn every_shell() -> Result<i32, String> {
    let home: PathBuf = home()?;
    return package::every_shell(&tool(), &home, &variable);
}

/// What:
/// Takes every line of `async-prompt` out of the start files.
/// Why:
/// `async-prompt init --no-shell` takes them out without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShell(): number
/// ```
pub fn no_shell() -> Result<i32, String> {
    let home: PathBuf = home()?;
    return package::no_shell(&tool(), &home, &variable);
}

/// What:
/// Says what the line for a shell is and where it belongs.
/// Why:
/// `async-prompt init fish` typed by hand says where the line goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainTheLine(shell: PromptShell): number
/// ```
pub fn explain_the_line(shell: PromptShell) -> Result<i32, String> {
    let home: PathBuf = home()?;
    return Ok(package::explain_the_line(
        &tool(),
        shell_with_a_hook(shell),
        &home,
        &variable,
    ));
}

/// What:
/// Offers the list once when no shell has the line of `async-prompt`.
/// Why:
/// A person who types a command of the tool learns about the line,
/// and an agent is told the command that needs no question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenNoShellHasIt(): void
/// ```
pub fn offer_when_no_shell_has_it() -> Result<(), String> {
    let home: PathBuf = home()?;
    package::offer_when_no_shell_has_it(&tool(), &home, &variable);
    return Ok(());
}

/// What:
/// Offers the list when a person uses a command of `async-prompt` while no shell has its line.
/// Why:
/// Only the commands named in the list beside it count,
/// so the hook's commands never read a start file or ask a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenAPersonUsesACommand(arguments: string[]): void {
///   if (COMMANDS_THAT_OFFER_THE_LIST.includes(arguments[0])) offerWhenNoShellHasIt();
/// }
/// ```
pub fn offer_when_a_person_uses_a_command(arguments: &[OsString]) -> Result<(), String> {
    let Some(command) = arguments.first().and_then(|word| return word.to_str()) else {
        return Ok(());
    };
    if COMMANDS_THAT_OFFER_THE_LIST.contains(&command) {
        return offer_when_no_shell_has_it();
    }
    return Ok(());
}

/// What:
/// The tests of this file,
/// which are built only for testing.
/// Why:
/// They are kept in a file of their own beside this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // offering_to_every_shell.unit.test.ts
/// ```
#[cfg(test)]
#[path = "offering_to_every_shell_tests.rs"]
mod tests;

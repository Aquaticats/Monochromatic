//! What:
//! `before-enter init` without a shell name,
//! the two modes without a question,
//! and the offer when no shell has the line yet.
//! Why:
//! The work with start files lives in the package that every tool uses.
//! This file only says what `before-enter` hands to it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tool = (): Tool => new Tool('before-enter', COMMENT, 'before-enter init', Shell.ALL)
//!   .replacingEarlierStartCommands(['before-enter hook']);
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// A variable names a folder or a list of folders.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The type for a path that owns its text.
/// Why:
/// The home folder of the person is one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

/// What:
/// The package that writes the lines into start files.
/// Why:
/// Every tool puts its hook into the shells the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tool, everyShell, noShell, offerToEveryShell, offerWhenNoShellHasIt } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    installed_shells_and_their_offers::files_of_installed_shells,
    offering_to_every_shell as package,
    the_shells::Shell as ShellWithAHook,
};

/// What:
/// Switches the check on and off for commands that run without a prompt.
/// Why:
/// Whoever wants every shell checked means those commands too,
/// and whoever wants none wants nothing left behind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { checkCommandsWithoutAPrompt, stopCheckingCommandsWithoutAPrompt } from './checking_commands_without_a_prompt.ts';
/// ```
use crate::answering_the_shell_and_the_person::checking_commands_without_a_prompt::{
    check_commands_without_a_prompt,
    stop_checking_commands_without_a_prompt,
};

/// What:
/// The comment above the line in every start file.
/// Why:
/// Whoever finds it later learns what it does and which command changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = '# Checks typed lines before they run. To change that, type: before-enter init';
/// ```
const COMMENT: &str =
    "# Checks typed lines before they run. To change that, type: before-enter init";

/// What:
/// What `before-enter` hands the package.
/// Why:
/// It has a hook for all four shells,
/// its hook is for a person only,
/// and the old `hook` command's lines are replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = (): Tool => new Tool('before-enter', COMMENT, 'before-enter init', ShellWithAHook.ALL)
///   .replacingEarlierStartCommands(['before-enter hook']);
/// ```
pub fn tool() -> Tool {
    return Tool::new(
        "before-enter",
        COMMENT,
        "before-enter init",
        &ShellWithAHook::ALL,
    )
    .replacing_earlier_start_commands(&["before-enter hook"]);
}

/// What:
/// The home folder of the person running this command.
/// Why:
/// The start files belong to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const home = (): string => {
///   const value = process.env.HOME;
///   if (!value) throw new Error('HOME is not set, so the start files cannot be found');
///   return value;
/// };
/// ```
fn home() -> Result<PathBuf, String> {
    let Some(found) = std::env::var_os("HOME") else {
        // What:
        // `Err` is the failure variant of `Result`,
        // and `String::from` turns the fixed text into an owned string.
        // Why:
        // The caller prints this sentence and ends with code 1.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // throw new Error('HOME is not set, so the start files cannot be found');
        // ```
        return Err(String::from(
            "HOME is not set, so the start files cannot be found",
        ));
    };
    // `Ok` wraps the path so the caller gets it as a success.
    return Ok(PathBuf::from(found));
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
/// Lets the person tick the shells that get the hook in every new terminal.
/// Why:
/// `before-enter init` shows the list.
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
    let code: i32 = package::every_shell(&tool(), &home, &variable)?;
    let installed = files_of_installed_shells(&tool(), &home, &variable).map_err(|problem| {
        return format!("the start file of a shell cannot be found: {problem}");
    })?;
    check_commands_without_a_prompt(&installed, &home)?;
    return Ok(code);
}

/// What:
/// Takes every line of `before-enter` out of the start files.
/// Why:
/// `before-enter init --no-shell` takes them out without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShell(): number
/// ```
pub fn no_shell() -> Result<i32, String> {
    let home: PathBuf = home()?;
    // This line stands right above the other one,
    // whose removal looks at what is above it.
    stop_checking_commands_without_a_prompt(&home)?;
    return package::no_shell(&tool(), &home, &variable);
}

/// What:
/// Offers the list once when no shell has the line of `before-enter`.
/// Why:
/// A person who types a command of `before-enter` learns about the line,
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
/// Offers the list when a person uses a command of `before-enter` while no shell has its line.
/// Why:
/// Only these commands are typed by a person who wants to look at something.
/// The hook of a shell calls `check` as well,
/// and it may never meet a question.
/// So a command counts only when it stands here,
/// and a new one is quiet until somebody adds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenAPersonUsesACommand(typed: string[]): void {
///   if (['info', 'explain'].includes(typed[0])) offerWhenNoShellHasIt();
/// }
/// ```
pub fn offer_when_a_person_uses_a_command(arguments: &[OsString]) -> Result<(), String> {
    let Some(command) = arguments.first().and_then(|word| return word.to_str()) else {
        return Ok(());
    };
    if matches!(command, "info" | "explain") {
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
/// // offering_the_start_line.unit.test.ts
/// ```
#[cfg(test)]
#[path = "offering_the_start_line_tests.rs"]
mod tests;

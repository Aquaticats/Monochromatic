//! What:
//! `folder-variables init` without the name of a shell,
//! and the same for `--every-shell` and `--no-shell`.
//! Why:
//! The work with start files lives in the package that every tool uses.
//! This file only says what `folder-variables` hands to it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tool = (): Tool => new Tool('folder-variables', COMMENT, 'folder-variables init', ['fish', 'bash', 'zsh', 'pwsh']);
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

/// Import the type for an owned path.
/// What:
/// `PathBuf` holds the home folder of the person.
/// Why:
/// The start files are found from it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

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
    settings_files_of_shells::SettingsFile,
    the_shells::Shell as ShellWithAHook,
};

/// Import the home folder lookup.
/// What:
/// `home_folder` reads `HOME` as the person's home.
/// Why:
/// The start files live there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { homeFolder } from '../deciding/places_on_disk';
/// ```
use crate::deciding::places_on_disk::home_folder;

/// Import the shell names of this program.
/// What:
/// `Shell` names bash,
/// zsh,
/// fish and pwsh.
/// Why:
/// The command line passes one of them to `init`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Shell } from '../shells';
/// ```
use crate::shells::Shell;

/// What:
/// The comment above the line in every start file.
/// Why:
/// Whoever finds it later learns what it does and how to change that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = "# Sets a project's variables after cd. To change that, type: folder-variables init";
/// ```
const COMMENT: &str =
    "# Sets a project's variables after cd. To change that, type: folder-variables init";

/// What:
/// What `folder-variables` hands the package.
/// Why:
/// It has a hook for all four shells,
/// it counts in shells without a prompt too,
/// and the old `hook` command's lines are replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = (): Tool => new Tool('folder-variables', COMMENT, 'folder-variables init', ShellWithAHook.ALL)
///   .inShellsWithoutAPromptToo()
///   .replacingEarlierStartCommands(['folder-variables hook']);
/// ```
pub fn tool() -> Tool {
    return Tool::new(
        "folder-variables",
        COMMENT,
        "folder-variables init",
        &ShellWithAHook::ALL,
    )
    .in_shells_without_a_prompt_too()
    .replacing_earlier_start_commands(&["folder-variables hook"]);
}

/// What:
/// The home folder of the person who runs the command.
/// Why:
/// Start files belong to them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const home = (): string => { const value = process.env.HOME; if (!value) throw new Error('HOME is not set'); return value; };
/// ```
fn home() -> Result<PathBuf, String> {
    let Some(found) = home_folder() else {
        return Err(String::from(
            "HOME is not set, so the start files cannot be found",
        ));
    };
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
/// The shell kind that the start-file package knows.
/// Why:
/// The command line and this program name shells with their own type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const asShellWithAHook = (shell: Shell): ShellWithAHook => shell;
/// ```
pub fn shell_with_a_hook(shell: Shell) -> ShellWithAHook {
    return match shell {
        Shell::Fish => ShellWithAHook::Fish,
        Shell::Bash => ShellWithAHook::Bash,
        Shell::Zsh => ShellWithAHook::Zsh,
        Shell::Pwsh => ShellWithAHook::Pwsh,
    };
}

/// What:
/// Lets the person tick the shells that get the hook in every new terminal.
/// Why:
/// `folder-variables init` shows the same list.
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
/// Takes every line of `folder-variables` out of the start files.
/// Why:
/// `folder-variables init --no-shell` takes them out without a question.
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
/// `folder-variables init fish` typed by hand says where the line goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainTheLine(shell: Shell): number
/// ```
pub fn explain_the_line(shell: Shell) -> Result<i32, String> {
    let home: PathBuf = home()?;
    return Ok(package::explain_the_line(
        &tool(),
        shell_with_a_hook(shell),
        &home,
        &variable,
    ));
}

/// What:
/// Offers the list once when no shell has the line of `folder-variables`.
/// Why:
/// A person who types a command of `folder-variables` learns about the line,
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
/// Offers the list when a person uses a command of `folder-variables` while no shell has its line.
/// Why:
/// Only these commands are typed by a person who wants to look at something.
/// The hook of a shell calls `apply` as well,
/// and it may never meet a question.
/// So a command counts only when it stands here,
/// and a new one is quiet until somebody adds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenAPersonUsesACommand(typed: string[]): void {
///   if (typed[0] === 'doctor') offerWhenNoShellHasIt();
/// }
/// ```
pub fn offer_when_a_person_uses_a_command(arguments: &[OsString]) -> Result<(), String> {
    let Some(command) = arguments.first().and_then(|word| return word.to_str()) else {
        return Ok(());
    };
    if matches!(command, "doctor") {
        return offer_when_no_shell_has_it();
    }
    return Ok(());
}

/// What:
/// The shells of this computer whose start file has no current line of the tool.
/// Why:
/// `folder-variables doctor` names every such shell and what to type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shellsWithoutTheLine(home: string): SettingsFile[]
/// ```
pub fn shells_without_the_line(home: &Path) -> Result<Vec<SettingsFile>, String> {
    return package::shells_whose_file_has_no_line(&tool(), home, &variable);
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

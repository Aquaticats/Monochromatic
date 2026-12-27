//! What:
//! `secret init` without the name of a shell,
//! and the same for `--every-shell` and `--no-shell`.
//! Why:
//! The work with start files lives in the package that every tool uses.
//! This file only says what `secret` hands to it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const tool = (): Tool => new Tool('secret', COMMENT, '/usr/local/bin/secret init', [Fish, Bash, Zsh]);
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// The variables of the person are read in this form.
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
/// The number of the person this program runs for.
/// Why:
/// It leads to their home folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `process.getuid()`.
/// ```
use rustix::process::getuid;

/// What:
/// The package that writes the lines into start files.
/// Why:
/// Every tool puts its hook into the shells the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyShell, noShell, offerToEveryShell, takeTheLinesBack } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    offering_to_every_shell as package,
    the_shells::Shell as ShellWithAHook,
};

/// What:
/// The shell names that `secret init` takes.
/// Why:
/// The script it prints is written for these three shells.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './settling_into_a_terminal.ts';
/// ```
use crate::doing_what_is_asked::settling_into_a_terminal::Shell;

/// What:
/// A person.
/// Why:
/// Their home folder holds their start files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Person } from '../places_on_this_computer/a_person.ts';
/// ```
use crate::places_on_this_computer::a_person::Person;

/// What:
/// Where the installed command is.
/// Why:
/// The line starts it by its full path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND } from '../places_on_this_computer/where_everything_is.ts';
/// ```
use crate::places_on_this_computer::where_everything_is::COMMAND;

/// What:
/// The comment above the line.
/// Why:
/// Whoever finds it later learns what it does and how to change that.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = '# Gives every new terminal stand-ins for your secrets. To change that, type: secret init';
/// ```
const COMMENT: &str =
    "# Gives every new terminal stand-ins for your secrets. To change that, type: secret init";

/// What:
/// What `secret` hands the package.
/// Why:
/// It has a hook for fish,
/// bash and zsh until its PowerShell hook lands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = (): Tool => new Tool('secret', COMMENT, `${COMMAND} init`, [ShellWithAHook.Fish, ShellWithAHook.Bash, ShellWithAHook.Zsh]);
/// ```
fn tool() -> Tool {
    return Tool::new(
        "secret",
        COMMENT,
        &format!("{COMMAND} init"),
        &[
            ShellWithAHook::Fish,
            ShellWithAHook::Bash,
            ShellWithAHook::Zsh,
        ],
    );
}

/// What:
/// The home folder of the person running this command.
/// Why:
/// Start files belong to them and not to the administrator.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const homeOfPerson = () => Person.withNumber(getuid()).home;
/// ```
fn home_of_person() -> Result<PathBuf, String> {
    let person: Person = Person::with_number(getuid().as_raw())?;
    return Ok(person.home);
}

/// What:
/// The value of a variable of this program.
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
/// Whether a person sits at a terminal and can tick something.
/// Why:
/// An installation from a script must not wait for anybody.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const somebodyIsThere = () => process.stdin.isTTY && process.stderr.isTTY;
/// ```
pub fn somebody_is_there() -> bool {
    return package::somebody_is_there();
}

/// What:
/// Lets the person tick the shells that have stand-ins in every new terminal.
/// Why:
/// The installation shows the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// async function offerToEveryShell(): Promise<number>
/// ```
pub fn offer_to_every_shell() -> Result<i32, String> {
    let home: PathBuf = home_of_person()?;
    return package::offer_to_every_shell(&tool(), &home, &variable);
}

/// What:
/// Adds the line to every shell of this computer that `secret` has a hook for.
/// Why:
/// Agents,
/// scripts and installations put it there without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyShell(): number
/// ```
pub fn every_shell() -> Result<i32, String> {
    let home: PathBuf = home_of_person()?;
    return package::every_shell(&tool(), &home, &variable);
}

/// What:
/// Takes every line of `secret` out of the start files.
/// Why:
/// `secret init --no-shell` takes them out without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShell(): number
/// ```
pub fn no_shell() -> Result<i32, String> {
    let home: PathBuf = home_of_person()?;
    return package::no_shell(&tool(), &home, &variable);
}

/// What:
/// Says what the line for a shell is and where it belongs.
/// Why:
/// `secret init fish` prints a script for fish.
/// Whoever types it by hand wants something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainTheLine(shell: Shell): number
/// ```
pub fn explain_the_line(shell: Shell) -> Result<i32, String> {
    let home: PathBuf = home_of_person()?;
    let with_a_hook: ShellWithAHook = match shell {
        Shell::Fish => ShellWithAHook::Fish,
        Shell::Bash => ShellWithAHook::Bash,
        Shell::Zsh => ShellWithAHook::Zsh,
    };
    return Ok(package::explain_the_line(
        &tool(),
        with_a_hook,
        &home,
        &variable,
    ));
}

/// What:
/// Takes the lines out of all start files.
/// Why:
/// Nothing of an uninstalled program should be left in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeTheLinesBack(): void
/// ```
pub fn take_the_lines_back() -> Result<(), String> {
    let home: PathBuf = home_of_person()?;
    package::take_the_lines_back(&tool(), &home, &variable);
    return Ok(());
}

/// What:
/// Offers the list once when no shell has the line of `secret`.
/// Why:
/// A person who types a command of `secret` learns about the line,
/// and an agent is told the command that needs no question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenNoShellHasIt(): void
/// ```
pub fn offer_when_no_shell_has_it() -> Result<(), String> {
    let home: PathBuf = home_of_person()?;
    package::offer_when_no_shell_has_it(&tool(), &home, &variable);
    return Ok(());
}

/// What:
/// Offers the list when a person uses a command of `secret` while no shell has its line.
/// Why:
/// Only these commands are typed by a person who wants to look at something
/// and need no administrator.
/// Podman,
/// systemd and the hook of a shell call `secret` as well,
/// and none of them may meet a question.
/// So a command counts only when it stands here,
/// and a new one is quiet until somebody adds it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenAPersonUsesACommand(typed: string[]): void {
///   if (['list', 'status', 'doctor'].includes(typed[0])) offerWhenNoShellHasIt();
/// }
/// ```
pub fn offer_when_a_person_uses_a_command(arguments: &[OsString]) -> Result<(), String> {
    let Some(command) = arguments.first().and_then(|word| return word.to_str()) else {
        return Ok(());
    };
    if matches!(command, "list" | "status" | "doctor") {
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

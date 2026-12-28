//! What:
//! What `chromapm` hands the package that puts its hook into the start files of fish,
//! bash,
//! zsh and PowerShell,
//! and the commands of `chromapm` that offer the list once while no shell has the line.
//! Why:
//! Every rule about start files lives in that package,
//! so this file only names the tool,
//! its comment and the commands that may offer the list.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function tool(): Tool
//! export function variableIn(env: EnvMap): (name: string) => string | undefined
//! ```

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// A variable of the person can name a folder whose bytes are not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The borrowed path type.
/// Its sibling `PathBuf` owns its text.
/// Why:
/// The home folder is lent to every function that finds a start file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::Path;

/// What:
/// The package that writes a tool's hook into start files.
/// Its `Tool` describes one tool,
/// and the functions in `offering_to_every_shell` list,
/// add,
/// remove and explain the lines.
/// Why:
/// Every tool of this repository puts its hook into the shells the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Tool, everyShell, explainTheLine, noShell, offerToEveryShell, offerWhenNoShellHasIt } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    offering_to_every_shell as package,
    the_shells::Shell,
};

/// What:
/// The environment of this run as names to values.
/// Why:
/// `PATH` and the folder variables come from it instead of the process.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EnvMap } from './scope.ts';
/// ```
use super::scope::{
    EnvMap,
    PATH_VARIABLE_NAME,
};

/// What:
/// The name a person types for this tool.
/// Why:
/// The record of offers and the sentences about the hook carry it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const TOOL_NAME = 'chromapm';
/// ```
const TOOL_NAME: &str = "chromapm";

/// What:
/// The comment above the line in a start file.
/// Why:
/// Whoever finds it later learns what it does and which command changes it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMENT = "# Puts a checkout's folders on PATH after cd. To change that, type: chromapm init";
/// ```
const COMMENT: &str =
    "# Puts a checkout's folders on PATH after cd. To change that, type: chromapm init";

/// What:
/// The command that prints the hook for a shell,
/// with the shell name at its end.
/// Why:
/// It is the line in the start file,
/// and the old `chromapm hook` command is replaced by it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const HOW_IT_IS_STARTED = 'chromapm init';
/// ```
const HOW_IT_IS_STARTED: &str = "chromapm init";

/// What:
/// The commands of `chromapm` that offer the list of shells once while no shell has the line.
/// Why:
/// Only a command a person types may open a list;
/// `install`,
/// `update` and what the hook itself calls stay quiet,
/// and a new command stays quiet until it is named here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const COMMANDS_THAT_OFFER_THE_LIST = ['doctor'];
/// ```
const COMMANDS_THAT_OFFER_THE_LIST: &[&str] = &["doctor"];

/// What:
/// The shell expression of the person's bin folder that the start-file line puts on `PATH`.
/// Why:
/// `init` links `chromapm` into that folder,
/// and the line must find it there in a new terminal whose `PATH` does not yet hold the folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { THE_PERSONS_BIN_FOLDER_IN_A_START_FILE, aNewTerminalNeedsThePersonsBinFolder } from './the_link_that_puts_chromapm_on_a_new_terminals_path.ts';
/// ```
use super::the_link_that_puts_chromapm_on_a_new_terminals_path::{
    THE_PERSONS_BIN_FOLDER_IN_A_START_FILE,
    a_new_terminal_needs_the_persons_bin_folder,
};

/// What:
/// What `chromapm` hands the package.
/// Why:
/// Its hook counts in shells without a prompt too,
/// and a line a person wrote with the old `chromapm hook` command is replaced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const tool = (): Tool => new Tool('chromapm', COMMENT, HOW_IT_IS_STARTED, Shell.ALL)
///   .inShellsWithoutAPromptToo()
///   .replacingEarlierStartCommands(['chromapm hook']);
/// ```
pub(crate) fn tool() -> Tool {
    return Tool::new(TOOL_NAME, COMMENT, HOW_IT_IS_STARTED, &Shell::ALL)
        .in_shells_without_a_prompt_too()
        .replacing_earlier_start_commands(&["chromapm hook"]);
}

/// What:
/// The same tool for a line that is written now:
/// it names the person's bin folder when a new terminal would not find `chromapm` without it.
/// Why:
/// Most people have that folder on `PATH`,
/// and their line stays short.
/// Reading a start file needs no such question,
/// because both forms of the line are recognized by the command in them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const toolToWrite = (home: string, variable): Tool =>
///   aNewTerminalNeedsThePersonsBinFolder(home, variable) ? tool().puttingAFolderOnPath('$HOME/.local/bin') : tool();
/// ```
fn tool_to_write(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Tool {
    if a_new_terminal_needs_the_persons_bin_folder(home, variable) {
        return tool().putting_a_folder_on_path(THE_PERSONS_BIN_FOLDER_IN_A_START_FILE);
    }
    return tool();
}

/// What:
/// Reads one variable of this run from the environment map.
/// Why:
/// The package asks for `PATH`,
/// `XDG_CONFIG_HOME`,
/// `XDG_STATE_HOME` and `ZDOTDIR` through one function,
/// and `PATH` has to keep bytes that are not text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const variableIn = (env: EnvMap) => (name: string) => name === 'PATH' ? env.pathVariable() : env.get(name);
/// ```
pub(crate) fn variable_in(env: &EnvMap) -> impl Fn(&str) -> Option<OsString> + '_ {
    // What: the closure answers one name at a time from the map it borrows.
    // Why: the package and its start-file reader call it for each shell and each variable.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return (name) => name === 'PATH' ? env.pathVariable() : env.get(name);
    // ```
    return |name: &str| -> Option<OsString> {
        if name == PATH_VARIABLE_NAME {
            return env.path_variable();
        }
        return env.get(name).map(OsString::from);
    };
}

/// What:
/// Shows the list of shells of this computer to tick,
/// or tells a script or agent the command that needs no question.
/// Why:
/// `chromapm init` without a shell name shows the same list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerToEveryShell(home: string, variable: (name: string) => string | undefined): number
/// ```
pub(crate) fn offer_to_every_shell(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<i32, String> {
    return package::offer_to_every_shell(&tool_to_write(home, variable), home, variable);
}

/// What:
/// Adds the line of `chromapm` to every shell of this computer that is installed.
/// Why:
/// `chromapm init --every-shell` puts the hook there without a question.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyShell(home: string, variable: (name: string) => string | undefined): number
/// ```
pub(crate) fn every_shell(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<i32, String> {
    return package::every_shell(&tool_to_write(home, variable), home, variable);
}

/// What:
/// Takes every line of `chromapm` out of the start files of its shells.
/// Why:
/// `chromapm init --no-shell` leaves none behind,
/// a line of the old `chromapm hook` command included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function noShell(home: string, variable: (name: string) => string | undefined): number
/// ```
pub(crate) fn no_shell(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<i32, String> {
    return package::no_shell(&tool(), home, variable);
}

/// What:
/// Says where the line of one shell belongs and what puts it there.
/// Why:
/// A person who types `chromapm init bash` by hand wants those words,
/// while a start file's call prints the hook text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function explainTheLine(shell: Shell, home: string, variable: (name: string) => string | undefined): number
/// ```
pub(crate) fn explain_the_line(
    shell: Shell,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> i32 {
    return package::explain_the_line(&tool_to_write(home, variable), shell, home, variable);
}

/// What:
/// Offers the list once when a person uses one of the commands that may offer it while no shell has the line.
/// Why:
/// `install`,
/// `update`,
/// `setup` and the commands the hook starts never look at a start file,
/// so only the commands named beside the list can open it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function offerWhenAPersonUsesACommand(command: string, home: string, variable: (name: string) => string | undefined): void {
///   if (COMMANDS_THAT_OFFER_THE_LIST.includes(command)) offerWhenNoShellHasIt(tool(), home, variable);
/// }
/// ```
pub(crate) fn offer_when_a_person_uses_a_command(
    command: &str,
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) {
    if !COMMANDS_THAT_OFFER_THE_LIST.contains(&command) {
        return;
    }
    package::offer_when_no_shell_has_it(&tool_to_write(home, variable), home, variable);
}

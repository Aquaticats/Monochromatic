//! What:
//! `chromapm init`:
//! the list of shells to tick,
//! `--every-shell`,
//! `--no-shell`,
//! and the hook text or its explanation for one shell.
//! Why:
//! Nobody is handed a line to paste into a start file.
//! The work with start files lives in the package that every tool uses.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function initVerb(matches: ParsedArgs, home: string, env: EnvMap): number
//! ```

/// What:
/// Arguments accepted for the selected command.
/// Why:
/// The verb reads its shell name and its two switches from them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { ArgMatches } from 'clap';
/// ```
use clap::ArgMatches;

/// What:
/// Text of the system that can hold bytes that are no text.
/// Why:
/// The variable reader hands the package values of that type.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: strings.
/// ```
use std::ffi::OsString;

/// What:
/// The borrowed and owned path types.
/// `Path` is the borrowed view and `PathBuf` owns its text.
/// Why:
/// The home folder is owned by this verb while it hands it to the package,
/// and the link step borrows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
/// The environment of this run and its variable reader.
/// Why:
/// The start files are found from the variables of this run.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { EnvMap } from '../scope.ts';
/// ```
use super::super::scope::{
    EnvMap,
    home_dir,
};

/// What:
/// What `chromapm` hands the package that writes start files.
/// Why:
/// The tool description and the offer stay in one module.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { everyShell, explainTheLine, noShell, offerToEveryShell, variableIn } from '../offering_to_every_shell.ts';
/// ```
use super::super::offering_to_every_shell::{
    every_shell,
    explain_the_line,
    no_shell,
    offer_to_every_shell,
    variable_in,
};

/// What:
/// The shells `chromapm` has a hook for.
/// Why:
/// The verb maps its `--shell` word to the package's type,
/// and the hook text files are keyed by the same names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from '@monochromatic-dev/putting-a-hook-into-every-shell-core-rust';
/// ```
use monochromatic_putting_a_hook_into_every_shell::{
    a_tool_with_a_hook::Tool,
    installed_shells_and_their_offers::files_of_installed_shells,
    the_shells::Shell,
};

/// What:
/// What `chromapm` hands the package for the tool it describes.
/// Why:
/// The start-file check and the link step both ask which tool this is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { tool } from '../offering_to_every_shell.ts';
/// ```
use super::super::offering_to_every_shell::tool;

/// What:
/// The link that puts `chromapm` on a new terminal's `PATH`,
/// and what that step answers.
/// Why:
/// Each `init` form that adds a line makes the link when `chromapm` is not found,
/// names a foreign entry instead of replacing it,
/// and says when the person's bin folder is not on `PATH`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { linkTheNewestCopyIntoThePersonsBinFolder, pathFoldersANewTerminalBeginsWith, personBinIsOnPath, shownUnderHome } from '../the_link_that_puts_chromapm_on_a_new_terminals_path.ts';
/// ```
use super::super::the_link_that_puts_chromapm_on_a_new_terminals_path::{
    LinkOutcome,
    link_the_newest_copy_into_the_persons_bin_folder,
    newest_copy_path,
    path_folders_a_new_terminal_begins_with,
    person_bin_dir,
    person_bin_is_on_path,
    shown_under_home,
};

/// What:
/// The shell texts `chromapm init <shell>` prints.
/// Why:
/// They live in files with each shell's own extension,
/// and a pipe receives one of them exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { hookText } from '../the_shell_hooks_of_a_checkouts_folder_list.ts';
/// ```
use super::super::the_shell_hooks_of_a_checkouts_folder_list::hook_text;

/// What:
/// The failure type and its exit code.
/// Why:
/// A shell name the parser did not know or a missing text is refused with parts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ToolchainError } from '../error.ts';
/// ```
use super::super::error::ToolchainError;

/// What:
/// The one error printer every verb answers with.
/// Why:
/// Every refusal of this verb reaches standard error there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { report } from './what_every_verb_prints.ts';
/// ```
use super::what_every_verb_prints::report;

/// What:
/// Runs `chromapm init` and returns its exit code.
/// Why:
/// One verb serves the list,
/// both modes without a question,
/// and printing the hook for a shell.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function initVerb(matches: ParsedArgs, env: EnvMap): number {
///   const variable = variableIn(env);
///   if (matches.getFlag('every-shell')) return reportResult(everyShell(homeOf(env), variable));
///   if (matches.getFlag('no-shell')) return reportResult(noShell(homeOf(env), variable));
///   const shell = matches.getOne('shell');
///   if (shell === undefined) return reportResult(offerToEveryShell(homeOf(env), variable));
///   return showForOneShell(shell, env, &variable);
/// }
/// ```
pub(super) fn init_verb(
    matches: &ArgMatches,
    env: &EnvMap,
) -> i32 {
    let variable = variable_in(env);
    if matches.get_flag("every-shell") {
        let home: PathBuf = match home_dir(env) {
            Ok(found) => found,
            Err(error) => return report(&error),
        };
        if let Err(error) = make_the_link(&home, env, &variable) {
            return report(&error);
        }
        let code: i32 = answer(every_shell(&home, &variable));
        say_where_the_person_bin_folder_comes_from(&home, &variable);
        return code;
    }
    if matches.get_flag("no-shell") {
        let home: PathBuf = match home_dir(env) {
            Ok(found) => found,
            Err(error) => return report(&error),
        };
        let code: i32 = answer(no_shell(&home, &variable));
        let link: PathBuf = person_bin_dir(&home).join("chromapm");
        if std::fs::symlink_metadata(&link).is_ok() {
            crate::notices::say(&format!(
                "The link {} stays, because chromapm may be used without the hook.",
                shown_under_home(&link, &home)
            ));
        }
        return code;
    }
    let Some(shell_name) = matches.get_one::<String>("shell") else {
        let home: PathBuf = match home_dir(env) {
            Ok(found) => found,
            Err(error) => return report(&error),
        };
        if let Err(error) = make_the_link(&home, env, &variable) {
            return report(&error);
        }
        let code: i32 = answer(offer_to_every_shell(&home, &variable));
        say_where_the_person_bin_folder_comes_from(&home, &variable);
        return code;
    };
    return show_for_one_shell(shell_name, env, &variable);
}

/// What:
/// Makes `~/.local/bin/chromapm` link to the newest installed copy when `chromapm` is not found on `PATH`.
/// Why:
/// Every `init` form that adds a line needs a new terminal to find the program the line checks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function makeTheLink(home: Path, env: EnvMap, variable): void {
///   const outcome = linkTheNewestCopyIntoThePersonsBinFolder(home, env, variable);
///   if (outcome.kind === 'foreign-entry') say(`${outcome.path} is not chromapm's link, so it stays; ...`);
///   else if (outcome.kind === 'linked' && outcome.changed) say(`...`);
///   else if (outcome.kind === 'no-newest-copy') say(`...`);
/// }
/// ```
fn make_the_link(
    home: &Path,
    env: &EnvMap,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> Result<(), ToolchainError> {
    let outcome: LinkOutcome =
        link_the_newest_copy_into_the_persons_bin_folder(home, env, variable)?;
    return match outcome {
        LinkOutcome::ChromapmAlreadyOnPath => Ok(()),
        LinkOutcome::Linked {
            changed,
            target,
        } => {
            let link: PathBuf = person_bin_dir(home).join("chromapm");
            if changed {
                crate::notices::say(&format!(
                    "{}: linked to {}, so a new terminal finds chromapm.",
                    shown_under_home(&link, home),
                    shown_under_home(&target, home)
                ));
            }
            Ok(())
        }
        LinkOutcome::ForeignEntry {
            path,
        } => {
            crate::notices::say(&format!(
                "{} is not chromapm's link to the newest installed copy, so it stays and a new terminal will not find chromapm through it; move that file away or link it to {} yourself.",
                shown_under_home(&path, home),
                shown_under_home(&newest_copy_path(home, env), home)
            ));
            Ok(())
        }
        LinkOutcome::NoNewestCopy {
            path,
        } => {
            crate::notices::say(&format!(
                "{} is not there yet, so no link was made for a new terminal; run chromapm install and then chromapm init again.",
                shown_under_home(&path, home)
            ));
            Ok(())
        }
        #[cfg(not(unix))]
        LinkOutcome::NothingIsBuiltOnWindows => Ok(()),
    };
}

/// What:
/// Says when the person's bin folder is not part of the `PATH` a new terminal begins with,
/// naming who puts it there in each shell that has the line.
/// Why:
/// The link alone is not enough when a shell never looks in `~/.local/bin`;
/// the start-file line adds it,
/// and the answer names which shells carry that line rather than handing a line to paste.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sayWhereThePersonBinFolderComesFrom(home: Path, variable): void {
///   const folders = pathFoldersANewTerminalBeginsWith(variable);
///   if (personBinIsOnPath(home, folders)) return;
///   const shells = shellsWithTheLine(home, variable);
///   say(`~/.local/bin is not on PATH; the line in ... puts $HOME/.local/bin on PATH when a new terminal starts in ...`);
/// }
/// ```
fn say_where_the_person_bin_folder_comes_from(
    home: &Path,
    variable: &impl Fn(&str) -> Option<OsString>,
) {
    let folders: Vec<PathBuf> = path_folders_a_new_terminal_begins_with(variable);
    if person_bin_is_on_path(home, &folders) {
        return;
    }
    let mut parts: Vec<String> = Vec::new();
    let described: Tool = tool();
    if let Ok(installed) = files_of_installed_shells(&described, home, variable) {
        for file in installed {
            let has_it: bool = match file.has_the_line(&described) {
                Ok(answer) => answer,
                Err(_) => continue,
            };
            if has_it {
                parts.push(format!("{} ({})", file.shell.name(), file.shown(home)));
            }
        }
    }
    if parts.is_empty() {
        crate::notices::say(&format!(
            "{} is not on PATH, and no start file has chromapm's line yet to put it there.",
            shown_under_home(&person_bin_dir(home), home)
        ));
        return;
    }
    crate::notices::say(&format!(
        "{} is not on PATH; the line chromapm put in the start file of {} adds $HOME/.local/bin to PATH when a new terminal starts, so a new terminal there finds chromapm.",
        shown_under_home(&person_bin_dir(home), home),
        parts.join(", ")
    ));
}

/// What:
/// Turns the package's answer into the exit code of this program.
/// Why:
/// A failed change of a start file is a failure of the command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answer(result: Result<number, string>): number
/// ```
fn answer(result: Result<i32, String>) -> i32 {
    return match result {
        Ok(code) => code,
        Err(problem) => report(&ToolchainError::failure(problem)),
    };
}

/// What:
/// Prints the hook text for a shell to a pipe,
/// or explains its line to a person at a terminal.
/// Why:
/// The line in a start file pipes the command's output into the shell,
/// and a person who types it wants to know where the line belongs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function showForOneShell(name: string, env: EnvMap, variable: (name: string) => string | undefined): number {
///   const shell = Shell.fromName(name) ?? report(new ToolchainError('config', [`chromapm init: unknown shell ${name}`]));
///   if (!process.stdout.isTTY) return reportText(hookText(name) ?? errorText(name));
///   return explainTheLine(shell, homeOf(env), variable);
/// }
/// ```
fn show_for_one_shell(
    shell_name: &str,
    env: &EnvMap,
    variable: &impl Fn(&str) -> Option<OsString>,
) -> i32 {
    let Some(shell) = Shell::from_name(shell_name) else {
        return report(&ToolchainError::config(format!(
            "chromapm init: no hook is written for the shell {shell_name:?}; choose bash, fish, pwsh or zsh"
        )));
    };
    if !crate::notices::standard_output_is_a_terminal() {
        let Some(text) = hook_text(shell.name()) else {
            return report(&ToolchainError::config(format!(
                "chromapm init: no hook text is stored for the shell {shell_name:?}"
            )));
        };
        let reached = crate::notices::report(text);
        return reached.the_status_when_the_report_is_the_only_product(0);
    }
    let home: PathBuf = match home_dir(env) {
        Ok(found) => found,
        Err(error) => return report(&error),
    };
    return explain_the_line(shell, &home, variable);
}

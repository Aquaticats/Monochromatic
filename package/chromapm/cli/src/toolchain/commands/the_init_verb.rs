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
/// The owned path type.
/// Its sibling `Path` is the borrowed view.
/// Why:
/// The home folder is owned by this verb while it hands it to the package.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::PathBuf;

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
use monochromatic_putting_a_hook_into_every_shell::the_shells::Shell;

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
        return answer(every_shell(&home, &variable));
    }
    if matches.get_flag("no-shell") {
        let home: PathBuf = match home_dir(env) {
            Ok(found) => found,
            Err(error) => return report(&error),
        };
        return answer(no_shell(&home, &variable));
    }
    let Some(shell_name) = matches.get_one::<String>("shell") else {
        let home: PathBuf = match home_dir(env) {
            Ok(found) => found,
            Err(error) => return report(&error),
        };
        return answer(offer_to_every_shell(&home, &variable));
    };
    return show_for_one_shell(shell_name, env, &variable);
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

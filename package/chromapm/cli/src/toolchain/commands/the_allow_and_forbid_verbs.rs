//! What:
//! `chromapm allow` and `chromapm forbid`:
//! show the folders of a checkout's list and ask before copying it as allowed on this computer,
//! or take that allowance back.
//! Why:
//! A list that came with a downloaded project is never allowed by itself,
//! so a person sees its folders in plain words and answers a question,
//! while a script answers it with `--yes`.
//! pnpm has no verb for allowing or forbidding a folder list,
//! so these two names stand outside the pnpm-named verbs and are explained in the README.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function allowVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! export function forbidVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number
//! ```

/// Imports `ArgMatches` from `clap`,
/// the parsed command line this verb reads its `--yes` flag from.
use clap::ArgMatches;

/// Imports `ToolchainError` from `super::super::error`,
/// the failure type the refusals answer with.
use super::super::error::ToolchainError;
/// Imports what this module uses from `super::super::scope`.
use super::super::scope::{
    EnvMap,
    Scope,
    ScopeKind,
};
/// Imports where a checkout's list stands.
/// `allow` asks whether one is there before it reads it.
use super::super::the_folders_a_checkout_adds_to_path::list_file;
/// Imports the checked list read from `super::super::the_folders_a_checkout_adds_to_path`.
use super::super::the_folders_a_checkout_adds_to_path::reading_a_list_that_is_there::read_list;
/// Imports the allowed copy write and removal from `super::super::the_lists_a_person_allowed`.
use super::super::the_lists_a_person_allowed::{
    allow_list,
    forbid_list,
};
/// Imports the folder record writer.
use super::super::installed_folders::record_this_scope;
/// Imports the search the hook and `doctor` make for the checkout a person stands in.
use super::super::the_rule_that_holds_where_a_person_stands::place_the_hook_stands_in;
/// Imports the question whether a worktree is forbidden and the way back.
use super::super::the_worktrees_a_person_forbade::{
    is_worktree_forbidden,
    remove_worktree_forbidden,
};
/// Imports the error printer and the folder the command was started in from `super::what_every_verb_prints`.
use super::what_every_verb_prints::{
    report,
    start_directory,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Refuses `--global` in a verb that needs a checkout.
/// Why:
/// The list is a checkout's folders relative to that checkout,
/// and the machine-global scope has no checkout to allow.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function refuseGlobal(verb: string, scope: Scope): ToolchainError {
///   return new ToolchainError('config', [`chromapm ${verb}: --global has no checkout folders list; run it inside a checkout`])
/// }
/// ```
fn refuse_global(
    verb: &str,
    scope: &Scope,
) -> ToolchainError {
    if scope.kind != ScopeKind::Global {
        return ToolchainError::config("unreachable global refusal");
    }
    return ToolchainError::config(format!(
        "chromapm {verb}: --global has no checkout folders list; run it inside a checkout"
    ));
}

/// What:
/// The scope with the checkout that the shell hook means where a person stands.
/// It is the scope as it was,
/// unless a Git checkout lies between that place and the folder with the plan.
/// Why:
/// The search for a plan goes on past a `.git`,
/// so in a worktree without a plan of its own it ends at the main checkout around it,
/// and `forbid` typed there would take back what the person allowed for the main checkout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function scopeWhereTheHookStands(scope: Scope): Scope {
///   const place = scope.kind === 'repo' ? placeTheHookStandsIn(startDirectory()) : undefined
///   const root = realpathSync(scope.root)
///   if (place === undefined || place === root || !place.startsWith(`${root}/`)) return scope
///   return { ...scope, root: place }
/// }
/// ```
pub(super) fn scope_where_the_hook_stands(scope: &Scope) -> Scope {
    let mut found: Scope = scope.clone();
    if scope.kind == ScopeKind::Global {
        return found;
    }
    let Some(place) = place_the_hook_stands_in(&start_directory()) else {
        return found;
    };
    let (Ok(place_there), Ok(root_there)) = (
        std::fs::canonicalize(&place),
        std::fs::canonicalize(&scope.root),
    ) else {
        return found;
    };
    if place_there != root_there && place_there.starts_with(&root_there) {
        found.root = place_there;
    }
    return found;
}

/// What:
/// Takes back an earlier `chromapm forbid` in a linked worktree that has no folders list of its own.
/// `Some(code)` is the exit code of the finished command,
/// and `None` says that there was nothing of that kind to do.
/// Why:
/// Such a worktree uses the folders its main checkout is allowed,
/// so there is no list to show or to ask about,
/// and without this step nothing a person can type would undo the `forbid`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeBackAForbidWhereNoListIs(scope: Scope, env: EnvMap): number | undefined {
///   if (existsSync(listFile(scope)) || !isWorktreeForbidden(env, scope.home, scope.root)) return undefined
///   removeWorktreeForbidden(env, scope.home, scope.root)
///   reportLine(...)
///   return 0
/// }
/// ```
fn take_back_a_forbid_where_no_list_is(
    scope: &Scope,
    env: &EnvMap,
) -> Option<i32> {
    if list_file(scope).exists() {
        return None;
    }
    match is_worktree_forbidden(env, &scope.home, &scope.root) {
        Ok(true) => {}
        Ok(false) => return None,
        Err(error) => return Some(report(&error)),
    }
    if let Err(error) = remove_worktree_forbidden(env, &scope.home, &scope.root) {
        return Some(report(&error));
    }
    crate::notices::report_line(&format!(
        "chromapm allow: the folders of the main checkout count in the worktree {} again, as far as they are allowed on this computer",
        shown_in_a_sentence(&scope.root)
    ));
    return Some(0);
}

/// What:
/// Runs `chromapm allow`:
/// shows the folders in the list,
/// asks unless `--yes` was given,
/// and copies the list bytes to the checkout's allowed copy in the person's state folder.
/// Why:
/// The person sees what they are allowing,
/// a no answer writes nothing,
/// and a script can answer without a terminal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function allowVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number {
///   if (scope.kind === 'global') return report(refuseGlobal('allow', scope))
///   const list = readList(scope)
///   printFolders(list)
///   if (!matches.getFlag('yes') && !answerIsYes()) return 1
///   const outcome = allowList(env, scope.home, scope.root, list.bytes)
///   reportLine(...)
///   return 0
/// }
/// ```
pub(super) fn allow_verb(
    matches: &ArgMatches,
    scope: &Scope,
    env: &EnvMap,
) -> i32 {
    if scope.kind == ScopeKind::Global {
        return report(&refuse_global("allow", scope));
    }
    if let Some(code) = take_back_a_forbid_where_no_list_is(scope, env) {
        return code;
    }
    let list = match read_list(scope) {
        Ok(list) => list,
        Err(error) => return report(&error),
    };
    let file_label: String = shown_in_a_sentence(&list.file);
    if list.folders.is_empty() {
        crate::notices::report_line(&format!(
            "chromapm allow: the folders list {file_label} adds no folder to PATH"
        ));
    } else {
        crate::notices::report_line(&format!(
            "chromapm allow: the folders list {file_label} adds these folders to PATH, in this order:"
        ));
        for folder in &list.folders {
            crate::notices::report_line(&format!(
                "  {}",
                shown_in_a_sentence(std::path::Path::new(folder))
            ));
        }
    }
    let yes: bool = matches.get_flag("yes");
    if !yes {
        crate::notices::report_line(&format!(
            "Allow these folders for {}? [y/N]",
            shown_in_a_sentence(&scope.root)
        ));
        let mut answer: String = String::new();
        if let Err(error) = std::io::stdin().read_line(&mut answer) {
            return report(&ToolchainError::failure(format!(
                "chromapm allow: cannot read the answer from standard input: {error}"
            )));
        }
        let answer_text: String = answer.trim().to_ascii_lowercase();
        if answer_text != "y" && answer_text != "yes" {
            crate::notices::report_line("chromapm allow: not allowed");
            return 1;
        }
    }
    return match allow_list(env, &scope.home, &scope.root, &list.bytes) {
        Ok(outcome) => {
            if let Err(error) = record_this_scope(scope) {
                return report(&error);
            }
            if outcome.changed {
                crate::notices::report_line(&format!(
                    "chromapm allow: allowed the folders list of {} on this computer",
                    shown_in_a_sentence(&scope.root)
                ));
            } else {
                crate::notices::report_line(&format!(
                    "chromapm allow: the folders list of {} was already allowed",
                    shown_in_a_sentence(&scope.root)
                ));
            }
            0
        }
        Err(error) => report(&error),
    };
}

/// What:
/// Runs `chromapm forbid`:
/// removes this checkout's allowed copy from the person's state folder,
/// and the folders that are empty then.
/// Why:
/// Taking an allowance back must work even when the list changed after it was allowed,
/// so the removal names the checkout's own copy and not one list text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function forbidVerb(matches: ParsedArgs, scope: Scope, env: EnvMap): number {
///   if (scope.kind === 'global') return report(refuseGlobal('forbid', scope))
///   const outcome = forbidList(env, scope.home, scope.root)
///   if (!outcome.removed) reportLine('was not allowed')
///   else reportLine('took back the allowed folders list')
///   return 0
/// }
/// ```
pub(super) fn forbid_verb(
    _matches: &ArgMatches,
    scope: &Scope,
    env: &EnvMap,
) -> i32 {
    if scope.kind == ScopeKind::Global {
        return report(&refuse_global("forbid", scope));
    }
    return match forbid_list(env, &scope.home, &scope.root) {
        Ok(outcome) => {
            let root_label: String = shown_in_a_sentence(&scope.root);
            // In a linked worktree the marker also ends what the main checkout's allowed list gave it,
            // and "was not allowed" would sound as if nothing had been done.
            let ends_the_main_checkouts: bool =
                match is_worktree_forbidden(env, &scope.home, &scope.root) {
                    Ok(answer) => answer,
                    Err(error) => return report(&error),
                };
            if ends_the_main_checkouts {
                crate::notices::report_line(&format!(
                    "chromapm forbid: no folders are put on PATH in the worktree {root_label} any more, neither its own nor those of its main checkout; to change that, type: chromapm allow"
                ));
            } else if !outcome.removed {
                crate::notices::report_line(&format!(
                    "chromapm forbid: the folders list of {root_label} was not allowed"
                ));
            } else {
                crate::notices::report_line(&format!(
                    "chromapm forbid: took back the allowed folders list of {root_label}"
                ));
            }
            0
        }
        Err(error) => report(&error),
    };
}

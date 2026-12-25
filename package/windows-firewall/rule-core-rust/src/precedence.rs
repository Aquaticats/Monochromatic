//! What:
//!     Which stored answers apply to one program.
//! Why:
//!     A program's own rule beats its folder's rule,
//!     an inner folder's rule beats an outer folder's rule,
//!     and every program answer with a limit still counts beside the folder answer.
//!     With links one program is found in several places,
//!     and these rules hold for all of its places together.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function answersForFile(rules: Rule[], path: WindowsPath, signer: string | undefined,
//!   now: number, currentBootId: number): Rule[]
//! export function answersForProgram(rules: Rule[], places: ProgramPlace[],
//!   now: number, currentBootId: number): Rule[]
//! ```

/// What:
///     `crate::answer_replacement::{ active_ending_rules, is_hidden_by_active_ending }` collect the active answers with an end
///     and say whether one of them hides a lasting answer for the same thing.
/// Why:
///     Only the deciding answer for one thing has to reach Windows rules,
///     so no conflict appears between an ending answer and the lasting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { activeEndingRules, isHiddenByActiveEnding } from './answer_replacement.ts';
/// ```
use crate::answer_replacement::{
    active_ending_rules,
    is_hidden_by_active_ending,
};
/// What:
///     `crate::rule::{ Rule, Target }` are the stored rule and its target cases.
/// Why:
///     Precedence compares a present file with program and folder targets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Rule, Target } from './rule.ts';
/// ```
use crate::rule::{
    Rule,
    Target,
};
/// What:
///     `crate::update_following::follows_update` says whether a stored program rule follows
///     a file that moved to a new version folder.
/// Why:
///     A program rule that does not name the present path still applies when it follows the update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { followsUpdate } from './update_following.ts';
/// ```
use crate::update_following::follows_update;
/// What:
///     `crate::windows_path::WindowsPath` is one Windows path stored as text whose equality and hash
///     ignore letter case,
///     unlike `String`.
/// Why:
///     `answers_for_file` asks `is_in_folder` whether the present file lies under a folder answer
///     and compares the present path with a program answer,
///     both without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `ProgramPlace` is one place where a program is found,
///     with the company that signed the file.
///     `'a` says that both are borrowed and live at least as long as this value.
///     `Copy` lets it be handed on like a number.
/// Why:
///     `scoop` and `mise` put every program behind a link,
///     so the same file has a path through the link and a real one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ProgramPlace = { path: WindowsPath; signer?: string };
/// ```
#[derive(Clone, Copy, Debug)]
pub struct ProgramPlace<'a> {
    /// The path of the program in this place.
    pub path: &'a WindowsPath,
    /// The company in its valid signature,
    /// or `None` when there is none or nobody looked.
    pub signer: Option<&'a str>,
}

/// What:
///     `answers_for_file` returns every active rule that answers for a program with a single place.
///     `Vec<&Rule>` is a growable list of borrowed rules,
///     where `&[Rule]` would borrow a list someone else owns and `[&Rule; N]` has fixed length.
/// Why:
///     Where nothing is known about links,
///     the path is all there is to go by.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersForFile(rules: Rule[], path: WindowsPath, signer: string | undefined,
///   now: number, currentBootId: number): Rule[]
/// ```
pub fn answers_for_file<'a>(
    rules: &'a [Rule],
    path: &WindowsPath,
    signer: Option<&str>,
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Vec<&'a Rule> {
    let only_place: ProgramPlace<'_> = ProgramPlace {
        path,
        signer,
    };
    return answers_for_program(rules, &[only_place], now_unix_seconds, current_boot_id);
}

/// What:
///     `answers_for_program` returns every active rule that answers for one program,
///     which may be found in several `places`.
/// Why:
///     A person allows a program in a blocked folder under one of its paths.
///     If each place were decided alone,
///     the folder would still block the others,
///     and in Windows one block is enough to stop the program.
///     A limited block and a wider allow both have to count,
///     and only a rule with no limit beats the folder rules.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function answersForProgram(rules: Rule[], places: ProgramPlace[], now: number, currentBootId: number): Rule[]
/// ```
pub fn answers_for_program<'a>(
    rules: &'a [Rule],
    places: &[ProgramPlace<'_>],
    now_unix_seconds: i64,
    current_boot_id: u32,
) -> Vec<&'a Rule> {
    let mut answers: Vec<&'a Rule> = Vec::new();
    let mut folder_rules: Vec<&'a Rule> = Vec::new();
    let mut has_unlimited_program_rule: bool = false;
    for rule in rules {
        if !rule.is_active(now_unix_seconds, current_boot_id) {
            continue;
        }
        // PLANTED COST for one run: find the active rules with an end again for every rule.
        let active_endings: Vec<&Rule> =
            active_ending_rules(rules, now_unix_seconds, current_boot_id);
        // An active answer with an end hides the lasting answer for the same thing.
        if is_hidden_by_active_ending(active_endings.as_slice(), rule) {
            continue;
        }
        // `match` on a borrow of the target reads its fields without moving them out of storage.
        match &rule.target {
            Target::Program {
                path: stored_path,
                signer: stored_signer,
                limit,
            } => {
                // `any` stops at the first place for which the closure says yes.
                // An exact path needs no signature; a moved path needs `follows_update`.
                let fits: bool = places.iter().any(|place| {
                    return stored_path == place.path
                        || follows_update(
                            stored_path,
                            stored_signer.as_deref(),
                            place.path,
                            place.signer,
                        );
                });
                if fits {
                    has_unlimited_program_rule = has_unlimited_program_rule || limit.is_none();
                    answers.push(rule);
                }
            }
            Target::Folder {
                ..
            } => folder_rules.push(rule),
            // A port rule never answers for a program.
            Target::Port {
                ..
            } => {}
        }
    }
    if !has_unlimited_program_rule {
        answers.extend(deciding_folder_rules(folder_rules.as_slice(), places));
    }
    return answers;
}

/// What:
///     `deciding_folder_rules` returns the folder rules that decide about a program:
///     for each place the innermost folder around it,
///     without those that lie around another one of them.
/// Why:
///     Two folders that have nothing to do with each other may both lead to the program.
///     Then both rules are returned,
///     and whoever makes the rules of Windows lets the block win and reports it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function decidingFolderRules(folderRules: Rule[], places: ProgramPlace[]): Rule[]
/// ```
fn deciding_folder_rules<'a>(
    folder_rules: &[&'a Rule],
    places: &[ProgramPlace<'_>],
) -> Vec<&'a Rule> {
    let mut innermost: Vec<&'a Rule> = Vec::new();
    for place in places {
        if let Some(rule) = innermost_folder_rule(folder_rules, place.path)
            && !innermost.contains(&rule)
        {
            innermost.push(rule);
        }
    }
    let candidates: Vec<&'a Rule> = innermost.clone();
    // `retain` keeps the rules for which the closure says yes.
    innermost.retain(|rule| {
        return !candidates
            .iter()
            .any(|other| return lies_inside(other, rule));
    });
    return innermost;
}

/// What:
///     `innermost_folder_rule` returns the rule of the deepest folder that `path` is in,
///     and the later rule of two about equally deep folders.
///     `None` means that the path is in none of them.
/// Why:
///     A folder in a folder is the closer decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function innermostFolderRule(folderRules: Rule[], path: WindowsPath): Rule | undefined
/// ```
fn innermost_folder_rule<'a>(
    folder_rules: &[&'a Rule],
    path: &WindowsPath,
) -> Option<&'a Rule> {
    let mut innermost: Option<&'a Rule> = None;
    let mut innermost_depth: usize = 0;
    for rule in folder_rules {
        let Target::Folder {
            path: folder,
        } = &rule.target
        else {
            continue;
        };
        // A deeper folder has more parts in its path.
        let depth: usize = folder.part_count();
        if path.is_in_folder(folder) && (innermost.is_none() || depth >= innermost_depth) {
            innermost = Some(rule);
            innermost_depth = depth;
        }
    }
    return innermost;
}

/// What:
///     `lies_inside` says whether the folder of `inner` is in the folder of `outer`.
/// Why:
///     A link can lead from one part of a folder to another part with a decision of its own.
///     The outer decision then gives way there too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function liesInside(inner: Rule, outer: Rule): boolean
/// ```
fn lies_inside(
    inner: &Rule,
    outer: &Rule,
) -> bool {
    return match (&inner.target, &outer.target) {
        (
            Target::Folder {
                path: inner_folder,
            },
            Target::Folder {
                path: outer_folder,
            },
        ) => inner_folder.is_in_folder(outer_folder),
        _ => false,
    };
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "precedence_tests.rs"]
mod tests;

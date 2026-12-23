//! What:
//!     Which stored answers apply to one present program file.
//! Why:
//!     A program's own rule beats its folder's rule,
//!     an inner folder's rule beats an outer folder's rule,
//!     and every program answer with a limit still counts beside the folder answer.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function answersForFile(rules: Rule[], path: WindowsPath, signer: string | undefined,
//!   now: number, currentBootId: number): Rule[]
//! ```

/// What:
///     `crate::answer_replacement::is_hidden_by_ending` says whether an active answer with an end
///     hides a lasting answer for the same thing.
/// Why:
///     Only the deciding answer for one thing has to reach Windows rules,
///     so no conflict appears between an ending answer and the lasting one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { isHiddenByEnding } from './answer_replacement.ts';
/// ```
use crate::answer_replacement::is_hidden_by_ending;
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
///     `answers_for_file` returns every active rule that answers for one present file.
///     `Vec<&Rule>` is a growable list of borrowed rules,
///     where `&[Rule]` would borrow a list someone else owns and `[&Rule; N]` has fixed length.
/// Why:
///     A limited block and a wider allow both have to count,
///     and only a rule with no limit beats its folder rule.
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
    // `Vec::new()` starts the answer list empty.
    let mut answers: Vec<&'a Rule> = Vec::new();
    // `Option<&Rule>` starts empty; `None` is the absent variant.
    let mut best_folder: Option<&'a Rule> = None;
    let mut best_folder_depth: usize = 0;
    let mut has_unlimited_program_rule: bool = false;
    // `for` walks every stored rule in order; a later folder rule of the same depth wins.
    for rule in rules {
        if !rule.is_active(now_unix_seconds, current_boot_id) {
            continue;
        }
        // An active answer with an end hides the lasting answer for the same thing.
        if is_hidden_by_ending(rules, rule, now_unix_seconds, current_boot_id) {
            continue;
        }
        // `match` on a borrow of the target extracts fields without moving them out of storage.
        match &rule.target {
            Target::Program {
                path: stored_path,
                signer: stored_signer,
                limit,
            } => {
                // An exact path needs no signature; a moved path needs `follows_update`.
                let exact_match: bool = stored_path == path;
                // `.as_deref()` lends the stored owned signer text as `Option<&str>`.
                let followed_match: bool = !exact_match
                    && follows_update(stored_path, stored_signer.as_deref(), path, signer);
                if exact_match || followed_match {
                    // A program rule without a limit beats its folder rule;
                    // a limited one still counts beside the folder rule.
                    if limit.is_none() {
                        has_unlimited_program_rule = true;
                    }
                    answers.push(rule);
                }
            }
            Target::Folder {
                path: folder_path,
            } => {
                if !path.is_in_folder(folder_path) {
                    continue;
                }
                // A deeper folder has more path parts, which is how the inner rule wins.
                let depth: usize = folder_path.part_count();
                if best_folder.is_none() || depth >= best_folder_depth {
                    // `Some(rule)` wraps the borrowed folder rule, kept until a deeper one is seen.
                    best_folder = Some(rule);
                    best_folder_depth = depth;
                }
            }
            // A port rule never answers for one program file.
            Target::Port {
                ..
            } => {}
        }
    }
    // An unlimited program rule replaces the folder answer;
    // otherwise the deepest folder answer applies beside every program answer.
    if !has_unlimited_program_rule && let Some(folder_rule) = best_folder {
        answers.push(folder_rule);
    }
    return answers;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "precedence_tests.rs"]
mod tests;

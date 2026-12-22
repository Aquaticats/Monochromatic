//! What:
//!     Which stored rule answers for one present program file.
//! Why:
//!     A program's own rule beats its folder's rule,
//!     and an inner folder's rule beats an outer folder's rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function winningRule(rules: Rule[], path: WindowsPath, signer: string | undefined,
//!   now: number, pcRestarted: boolean): Rule | undefined
//! ```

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
///     A program rule that does not name the present path still wins when it follows the update.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { followsUpdate } from './update_following.ts';
/// ```
use crate::update_following::follows_update;
/// What:
///     `crate::windows_path::WindowsPath` is this crate's case-insensitive Windows path text.
/// Why:
///     Folder containment and file equality both compare Windows paths.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from './windows_path.ts';
/// ```
use crate::windows_path::WindowsPath;

/// What:
///     `winning_rule` returns the active rule that answers for one present file,
///     or `None` when no active rule covers it.
///     `Option<&Rule>` borrows the stored rule,
///     where `Rule` would copy its owned paths and text.
/// Why:
///     Precedence must be decided before the exact Windows rules are computed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function winningRule(rules: Rule[], path: WindowsPath, signer: string | undefined,
///   now: number, pcRestarted: boolean): Rule | undefined
/// ```
pub fn winning_rule<'a>(
    rules: &'a [Rule],
    path: &WindowsPath,
    signer: Option<&str>,
    now_unix_seconds: i64,
    pc_restarted: bool,
) -> Option<&'a Rule> {
    // `Option<&Rule>` starts empty; `None` is the absent variant.
    let mut best_program: Option<&'a Rule> = None;
    // The folder candidate starts empty too, and its depth starts at zero.
    let mut best_folder: Option<&'a Rule> = None;
    let mut best_folder_depth: usize = 0;
    // `for` walks every stored rule in order; a later rule replaces an earlier one of the same weight.
    for rule in rules {
        if !rule.is_active(now_unix_seconds, pc_restarted) {
            continue;
        }
        // `match` on a borrow of the target extracts fields without moving them out of storage.
        match &rule.target {
            Target::Program {
                path: stored_path,
                signer: stored_signer,
            } => {
                // An exact path needs no signature; a moved path needs `follows_update`.
                let exact_match: bool = stored_path == path;
                // `.as_deref()` lends the stored owned signer text as `Option<&str>`.
                let followed_match: bool = !exact_match
                    && follows_update(stored_path, stored_signer.as_deref(), path, signer);
                if exact_match || followed_match {
                    // `Some(rule)` and `None` are the two variants of `Option`.
                    // `Some` means there is a winning program rule for this file.
                    best_program = Some(rule);
                }
            }
            Target::Folder {
                path: folder_path,
                exceptions,
            } => {
                if exceptions.contains(path) {
                    continue;
                }
                if !path.is_in_folder(folder_path) {
                    continue;
                }
                // A deeper folder has more path parts, which is how the inner rule wins.
                let depth: usize = folder_path.part_count();
                if best_folder.is_none() || depth >= best_folder_depth {
                    // `Some(rule)` wraps the borrowed folder rule, which is kept until a deeper one is seen.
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
    // A program rule always beats every folder rule.
    if best_program.is_some() {
        return best_program;
    }
    return best_folder;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "precedence_tests.rs"]
mod tests;

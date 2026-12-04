//! What:
//! The rule the owner set for how much of one tool the cleanup keeps:
//! the two newest version names of the tool,
//! and every version a known lock pins,
//! whatever its age or its number.
//! Why:
//! The owner's answer of 2026-11-15 is "Only keep the newest 2 of any tool",
//! and asked whether a pinned version goes too,
//! "Newest two plus pinned"
//! (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`, lines 25 to 29).
//! One function answers it for every kind of version the pass judges,
//! so a `cargo` crate and a version directory the other routes install into cannot come to keep different amounts
//! of the same tool.
//! This repository's own release archives are the exception and keep the newest finished version alone,
//! because the answer that governs them is
//! "No older repo-maintained tools should ever exist when newer is present"
//! (`package/mpm-shadow/cli/src/toolchain/published_archive.rs:10` to `:13`).
//! A version whose install did not finish is the caller's to keep,
//! because only the caller knows what a half-written copy there looks like,
//! and it takes no place among the two names that stay.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-versions-the-pass-keeps.ts
//! export const VERSION_NAMES_OF_A_TOOL_THAT_STAY = 2;
//! export function theNamesThatStay(versions: PresentVersion[], pinned?: Set<string>): Set<string>
//! ```

/// Imports the sorted collection the answer is held in.
use std::collections::BTreeSet;

/// Imports the version order every newest-wins rule here uses.
use crate::version::compare_versions;

/// Imports one version directory found on disk,
/// with whether its install finished.
use super::the_rule_that_decides_what_goes::PresentVersion;

/// What:
/// How many version names of one tool stay,
/// two.
/// Why:
/// The owner's answer is "Only keep the newest 2 of any tool"
/// (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`, lines 25 to 29).
/// The figure is a name here so the rule and the documents beside it cannot drift apart,
/// and so a control can state what it expects without a bare number.
/// Neither the size a store keeps nor any age is decided anywhere the records hold,
/// so nothing but this figure decides how many names stay.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const VERSION_NAMES_OF_A_TOOL_THAT_STAY = 2;
/// ```
pub(crate) const VERSION_NAMES_OF_A_TOOL_THAT_STAY: usize = 2;

/// What:
/// The version names of one tool that stay:
/// the newest [`VERSION_NAMES_OF_A_TOOL_THAT_STAY`] finished ones,
/// and every name `pinned` holds.
/// Why:
/// The pass removes what this set does not hold,
/// so one answer here is the whole keep rule of the owner's answer of 2026-11-15,
/// and a caller with no lock naming the tool passes `None` rather than an empty set,
/// which keeps the same two names.
/// Only a finished version can be one of the two newest,
/// because an install that is still writing has no version to compare yet,
/// and a copy whose install did not finish is kept by the caller that judges its finish,
/// which names it instead of taking a place among the two.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theNamesThatStay(versions: PresentVersion[], pinned?: Set<string>): Set<string> {
///   const finished = versions.filter((v) => v.finished).map((v) => v.version);
///   finished.sort(compareVersions).reverse();
///   const stay = new Set(finished.slice(0, VERSION_NAMES_OF_A_TOOL_THAT_STAY));
///   for (const name of pinned ?? []) stay.add(name);
///   return stay;
/// }
/// ```
pub(crate) fn the_names_that_stay(
    versions: &[PresentVersion],
    pinned: Option<&BTreeSet<String>>,
) -> BTreeSet<String> {
    // What: the names of the versions whose install finished, in the order the version comparator gives them.
    // Why: only those can be one of the two newest, and the comparator is the one every other newest-wins rule
    //  of this crate reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const finished = versions.filter((v) => v.finished).map((v) => v.version);
    // ```
    let mut finished: Vec<&str> = Vec::new();
    for candidate in versions {
        if !candidate.finished {
            continue;
        }
        finished.push(candidate.version.as_str());
    }
    finished.sort_by(|left, right| return compare_versions(right, left));
    // What: the names that stay, which the two newest finished ones begin.
    // Why: a set and not a list, because every question asked of it is "does this name stay".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stay = new Set<string>();
    // ```
    let mut stay: BTreeSet<String> = BTreeSet::new();
    for name in finished.iter().take(VERSION_NAMES_OF_A_TOOL_THAT_STAY) {
        stay.insert((*name).to_string());
    }
    // What: every version some known lock pins, which stays outside the two newest.
    // Why: the owner's answer keeps a pinned version beside the two newest ones,
    //  because a worktree that pins it may run it at any moment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of pinned ?? []) stay.add(name);
    // ```
    if let Some(pinned) = pinned {
        for name in pinned {
            stay.insert(name.clone());
        }
    }
    return stay;
}

//! What:
//! The rule the owner set for how much of one tool the cleanup keeps:
//! the two newest version names of the tool,
//! and every version a known lock pins,
//! whatever its age or its number.
//! Why:
//! The owner's answer of 2026-11-15 is "Only keep the newest 2 of any tool",
//! and asked whether a pinned version goes too,
//! "Newest two plus pinned",
//! at `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 25 to 29.
//! The answer is read as the rule of the `cargo` route,
//! because that is the route the evidence it rests on comes from,
//! a `cargo-binstall` crate,
//! and the version directories the `archive`,
//! `cargo-git`,
//! `go-install` and `android-sdk` routes install into keep their own answer,
//! that a copy no known lock names goes and one a lock names stays.
//! It is read more narrowly than "any tool" because no record says what the other routes should keep,
//! and a reading that goes further is the owner's to give rather than this file's to take.
//! The count is by version name and not by finished version,
//! because a name an install is still writing is a name all the same,
//! and a copy whose install did not finish therefore keeps its place among the two
//! rather than losing it to a finished copy beside it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-versions-the-pass-keeps.ts
//! export const VERSION_NAMES_OF_A_TOOL_THAT_STAY = 2;
//! export function theNamesThatStay(names: string[], pinned?: Set<string>): Set<string>
//! ```

/// Imports the sorted collection the answer is held in.
use std::collections::BTreeSet;

/// Imports the version order every newest-wins rule here uses.
use crate::version::compare_versions;

/// What:
/// How many version names of one tool stay,
/// two.
/// Why:
/// The owner's answer is "Only keep the newest 2 of any tool"
/// (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
/// lines 25 to 29).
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
/// the newest [`VERSION_NAMES_OF_A_TOOL_THAT_STAY`] of `names`,
/// and every name `pinned` holds.
/// Why:
/// The pass removes what this set does not hold,
/// so one answer here is the whole keep rule of the owner's answer of 2026-11-15 for this route,
/// and a caller with no lock naming the tool passes `None` rather than an empty set,
/// which keeps the same two names.
/// The count is by name,
/// so a copy whose install is still writing keeps its place and no half-written name loses it to a finished one
/// beside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theNamesThatStay(names: string[], pinned?: Set<string>): Set<string> {
///   const newest = [...names].sort(compareVersions).reverse().slice(0, VERSION_NAMES_OF_A_TOOL_THAT_STAY);
///   const stay = new Set(newest);
///   for (const name of pinned ?? []) stay.add(name);
///   return stay;
/// }
/// ```
pub(crate) fn the_names_that_stay(
    names: &[&str],
    pinned: Option<&BTreeSet<String>>,
) -> BTreeSet<String> {
    // What: every name of the tool, in the order the version comparator gives them.
    // Why: the two newest of that order are what stay, and the comparator is the one every other newest-wins rule
    //  of this crate reads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordered = [...names].sort(compareVersions).reverse();
    // ```
    let mut ordered: Vec<&str> = names.to_vec();
    ordered.sort_by(|left, right| return compare_versions(right, left));
    // What: the names that stay, which the two newest begin.
    // Why: a set and not a list, because every question asked of it is "does this name stay".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stay = new Set(ordered.slice(0, VERSION_NAMES_OF_A_TOOL_THAT_STAY));
    // ```
    let mut stay: BTreeSet<String> = BTreeSet::new();
    for name in ordered.iter().take(VERSION_NAMES_OF_A_TOOL_THAT_STAY) {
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
    if let Some(pinned_names) = pinned {
        for name in pinned_names {
            stay.insert(name.clone());
        }
    }
    return stay;
}

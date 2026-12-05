//! What:
//! The rule the owner set for how much of one tool the cleanup keeps:
//! the two newest finished versions of the tool,
//! and every version a known lock pins,
//! whatever its age or its number.
//! Why:
//! The owner's answer of 2026-11-15 is "Only keep the newest 2 of any tool",
//! and asked whether a pinned version goes too,
//! "Newest two plus pinned",
//! at `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
//! lines 25 to 29.
//! The answer is the rule of every tool,
//! which is what the owner's answer of 2026-12-04 reads it as:
//! "for every other tool the two newest finished versions and every pinned one",
//! at `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
//! lines 8214 to 8218.
//! The `cargo` route keeps it through `plan_prune`,
//! and the version directories the `archive`,
//! `cargo-git`,
//! `go-install` and `android-sdk` routes install into keep it through
//! `the_version_directories_under_the_toolchain_root`,
//! which calls this one function over the finished copies of one tool directory.
//! A tool this repository publishes does not come here at all:
//! its own records are stricter,
//! "stale versions are deleted immediately after a new version is provisioned",
//! at `doc/decision/mpm-toolchain-adoption.md`,
//! lines 366 to 370,
//! and "No older repo-maintained tools should ever exist when newer is present",
//! at `doc/decision/file-enforcer-rust-rewrite.md`,
//! lines 261 to 267,
//! and `plan_prune` keeps its newest finished copy alone.
//! Only a version whose install finished is counted,
//! because a name an install is still writing is not a version of the tool yet:
//! counting it would let the leftover of a killed install and one install in flight take both places,
//! and plan the working copy for deletion,
//! which is the fault two controls in `prune_cargo_tests` hold.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-versions-the-pass-keeps.ts
//! export const VERSION_NAMES_OF_A_TOOL_THAT_STAY = 2;
//! export function theNamesThatStay(versions: PresentVersion[], pinned?: Set<string>): Set<string>
//! ```

/// Imports the sorted collection the answer is held in.
use std::collections::BTreeSet;

/// Imports one version directory found on disk,
/// with whether its install finished.
use super::the_rule_that_decides_what_goes::PresentVersion;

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
/// the newest [`VERSION_NAMES_OF_A_TOOL_THAT_STAY`] finished ones of `versions`,
/// and every name `pinned` holds.
/// Why:
/// The pass removes what this set does not hold,
/// so one answer here is the whole keep rule of the owner's answer of 2026-11-15 for this route,
/// and a caller with no lock naming the tool passes `None` rather than an empty set,
/// which keeps the same two names.
/// The count is over the finished versions only,
/// so no half-written name takes a place and no finished copy loses one to it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theNamesThatStay(versions: PresentVersion[], pinned?: Set<string>): Set<string> {
///   const names = versions.filter((v) => v.finished).map((v) => v.version);
///   const newest = [...names].sort(compareVersions).reverse().slice(0, VERSION_NAMES_OF_A_TOOL_THAT_STAY);
///   const stay = new Set(newest);
///   for (const name of pinned ?? []) stay.add(name);
///   return stay;
/// }
/// ```
pub(crate) fn the_names_that_stay(
    versions: &[PresentVersion],
    pinned: Option<&BTreeSet<String>>,
) -> BTreeSet<String> {
    // What: the names of the versions whose install finished, in the order the version comparator gives them.
    // Why: only a finished copy is a version of the tool, so only those can be one of the names that stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ordered = versions.filter((v) => v.finished).map((v) => v.version).sort(compareVersions).reverse();
    // ```
    let mut ordered: Vec<&str> = Vec::new();
    for candidate in versions {
        if !candidate.finished {
            continue;
        }
        ordered.push(candidate.version.as_str());
    }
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

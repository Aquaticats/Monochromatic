//! What:
//! The rule the cargo cleanup runs:
//! which `(crate, version)` pairs to delete,
//! and which version of one crate the link that names no version may keep.
//! Why:
//! The rule is pure over plain maps,
//! so its tests feed it allowed and rejected cases without a file system:
//! a crate this repository publishes keeps its newest finished version when any lock names the crate,
//! and picks nothing otherwise;
//! any other crate keeps exactly the versions some lock names.
//! A caller imports from `prune_cargo` and never from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type PresentVersion = { version: string; finished: boolean };
//! export function planPrune(present: Map<string, PresentVersion[]>, named: Map<string, Set<string>>): [string, string][];
//! function stays(crateName: string, candidate: PresentVersion, removals: [string, string, string][]): boolean;
//! function newestFinished(kept: PresentVersion[]): string | undefined;
//! ```

/// Imports the sorted collections the rule works on.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports the directory a removal names.
use std::path::PathBuf;

/// Imports the keep rule this crate's three kinds of version share.
use super::the_versions_the_pass_keeps::the_names_that_stay;

/// Imports the version order every newest-wins rule here uses.
use crate::version::compare_versions;
/// One version directory found on disk.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PresentVersion {
    /// The version (the directory's name).
    pub version: String,
    /// Whether cargo's record inside the directory names the crate,
    /// so the install finished.
    pub finished: bool,
}

/// What:
/// The rule:
/// which `(crate, version)` pairs to delete,
/// which is every version of a crate that is neither one of the crate's two newest version names nor a version
/// some known lock pins.
/// Why:
/// Pure over plain maps,
/// so tests feed allowed and rejected cases without a file system,
/// and the keep rule itself is the one function the three kinds of version share
/// ([`the_names_that_stay`]).
/// A crate this repository publishes keeps the same two names plus its pins as any other:
/// the owner's answer is "Only keep the newest 2 of any tool",
/// with a pinned version kept beside them
/// (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`,
/// lines 25 to 29).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planPrune(present: Map<string, PresentVersion[]>, named: Map<string, Set<string>>): [string, string][]
/// ```
pub fn plan_prune(
    present: &BTreeMap<String, Vec<PresentVersion>>,
    named: &BTreeMap<String, BTreeSet<String>>,
) -> Vec<(String, String)> {
    // What: the pairs to delete, gathered in one list.
    // Why: the caller deletes exactly these and prints one line for each.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const removals: [string, string][] = [];
    // ```
    let mut removals: Vec<(String, String)> = Vec::new();
    for (crate_name, versions) in present {
        // What: the version names of this crate that stay, which is the owner's keep rule for one tool.
        // Why: a version of a crate no lock names keeps its place among the two newest exactly as a pinned one
        //  does, so one answer serves both.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stay = theNamesThatStay(versions, named.get(crateName));
        // ```
        let names: Vec<&str> = versions
            .iter()
            .map(|candidate| return candidate.version.as_str())
            .collect();
        let stay: BTreeSet<String> = the_names_that_stay(&names, named.get(crate_name));
        for candidate in versions {
            if stay.contains(&candidate.version) {
                continue;
            }
            removals.push((crate_name.clone(), candidate.version.clone()));
        }
    }
    return removals;
}

/// What:
/// Whether this run keeps `candidate`,
/// a version of `crate_name`,
/// from `removals`.
/// Why:
/// The link decision counts only the versions that stay,
/// and a removal carries the crate it belongs to.
pub(super) fn stays(
    crate_name: &str,
    candidate: &PresentVersion,
    removals: &[(String, String, PathBuf)],
) -> bool {
    return !removals
        .iter()
        .any(|(crate_of_removal, version, _directory)| {
            return crate_of_removal == crate_name && version == &candidate.version;
        });
}

/// What:
/// The newest finished version of `kept`,
/// or `None` when none of them finished.
/// Why:
/// Only a finished version can be what `current` names:
/// an unfinished one is still being written.
pub(super) fn newest_finished(kept: &[&PresentVersion]) -> Option<String> {
    let mut newest: Option<&str> = None;
    for candidate in kept {
        if !candidate.finished {
            continue;
        }
        let is_newer: bool = match newest {
            Some(held) => compare_versions(&candidate.version, held).is_gt(),
            None => true,
        };
        if is_newer {
            newest = Some(&candidate.version);
        }
    }
    return newest.map(|version| return version.to_string());
}

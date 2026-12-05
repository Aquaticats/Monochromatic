//! What:
//! The rule the cargo cleanup runs:
//! which `(crate, version)` pairs to delete,
//! and which version of one crate the link that names no version may keep.
//! Why:
//! The rule is pure over plain maps,
//! so its tests feed it allowed and rejected cases without a file system:
//! a crate this repository publishes keeps what is not older than its newest finished version when any lock names
//! the crate,
//! and picks nothing otherwise;
//! any other crate keeps its two newest finished versions and exactly the versions some lock names.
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

/// Imports the prefix that marks a crate this repository publishes.
use crate::constants::OWN_CRATE_PREFIX;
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
/// for a crate this repository does not publish,
/// every version outside the crate's two newest finished versions and outside the versions some known lock pins;
/// for a crate this repository publishes while any lock names it,
/// every version older than its newest finished one;
/// and every version of a crate this repository publishes that no lock names.
/// Why:
/// Pure over plain maps,
/// so tests feed allowed and rejected cases without a file system,
/// and the keep rule itself is the one function the three kinds of version share
/// ([`the_names_that_stay`]).
/// A crate this repository publishes keeps what is not older than its newest finished copy,
/// pinned or not,
/// while any lock names the crate,
/// and keeps nothing when no lock names it,
/// which three records decide:
/// "stale versions are deleted immediately after a new version is provisioned"
/// (`doc/decision/mpm-toolchain-adoption.md`,
/// lines 366 to 370),
/// and "No older repo-maintained tools should ever exist when newer is present",
/// with a tree whose lock pins an older version running the newer one
/// (`doc/decision/file-enforcer-rust-rewrite.md`,
/// lines 261 to 267),
/// both stricter than the limit the owner's answer of 2026-11-15 sets,
/// "Only keep the newest 2 of any tool" with "Newest two plus pinned" beside it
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
        // What: the versions some known lock names for this crate, which the arm below reads.
        // Why: a crate this repository publishes keeps its newest finished copy only while a lock names the crate,
        //  which is the rule that arm has always had.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const namedHere = named.get(crateName);
        // ```
        let named_here: Option<&BTreeSet<String>> = named.get(crate_name);
        // What: a crate this repository publishes, which three records keep on the newest finished copy alone.
        // Why: "stale versions are deleted immediately after a new version is provisioned"
        //  (`doc/decision/mpm-toolchain-adoption.md`, lines 366 to 370),
        //  "No older repo-maintained tools should ever exist when newer is present", with a tree whose lock pins an
        //  older version running the newer one (`doc/decision/file-enforcer-rust-rewrite.md`, lines 261 to 267),
        //  are stricter than the two-name limit and stand for these tools.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (crateName.startsWith(OWN_CRATE_PREFIX)) { ...the newest finished copy alone...; continue; }
        // ```
        if crate_name.starts_with(OWN_CRATE_PREFIX) {
            let mut newest: Option<&str> = None;
            for candidate in versions {
                if !candidate.finished {
                    continue;
                }
                let is_newer: bool = match newest {
                    Some(kept) => compare_versions(&candidate.version, kept).is_gt(),
                    None => true,
                };
                if is_newer {
                    newest = Some(&candidate.version);
                }
            }
            for candidate in versions {
                let keep: bool = match (named_here, newest) {
                    (Some(_), Some(kept)) => !compare_versions(&candidate.version, kept).is_lt(),
                    (Some(_), None) => true,
                    (None, _) => false,
                };
                if !keep {
                    removals.push((crate_name.clone(), candidate.version.clone()));
                }
            }
            continue;
        }
        // What: the versions of any other crate that stay, which is the owner's answer of 2026-11-15:
        //  the two newest finished ones and every one a known lock pins.
        // Why: the answer is a limit, "Only keep the newest 2 of any tool", with "Newest two plus pinned" beside it
        //  (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md`, lines 25 to 29),
        //  and the arm above is the stricter rule the records give this repository's own tools.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stay = theNamesThatStay(versions, namedHere);
        // ```
        let stay: BTreeSet<String> = the_names_that_stay(versions, named_here);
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

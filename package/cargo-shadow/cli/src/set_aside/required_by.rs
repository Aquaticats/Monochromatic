//! What:
//! The packages that require a policy-refused release,
//! walked from the refused package up its dependency chain to the nearest crate that was locked at an older version before this run.
//! Why:
//! When no older release of the refused crate resolves,
//! setting the nearest requiring crate back to the version it already held can remove the refused release without locking it,
//! while every unrelated version still moves.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // required-by.ts
//! export function holdBackCandidates(currentLock: string, beforeLock: string, refusedName: string, refusedVersion: string): HeldBackCandidate[]
//! ```

/// What:
/// `use std::cmp::Ordering;` imports the three-way comparison result.
/// Why:
/// A requiring crate is held back only when its before version is older than its current version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // TS compares with -, but Rust returns an Ordering value.
/// ```
use std::cmp::Ordering;

/// What:
/// `use std::collections::{BTreeMap, VecDeque};` imports a sorted map and a queue with pop-from-front.
/// Why:
/// The map finds packages by name without scanning the whole lockfile for every dependency edge,
/// and the queue walks the requiring chain breadth-first so the nearest candidate comes first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { BTreeMap } from 'std/collections';
/// // VecDeque is a plain array used as a queue: queue.shift() / queue.push(x).
/// ```
use std::collections::{
    BTreeMap,
    VecDeque,
};

/// What:
/// `use crate::lockfile::{LockedPackage, parse_locked_packages};` imports one lockfile package entry and the reader of all entries.
/// Why:
/// The requiring chain is built from every package's dependencies and matched against the before lockfile's package versions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LockedPackage, parseLockedPackages } from 'crate/lockfile';
/// ```
use crate::lockfile::{
    LockedPackage,
    parse_locked_packages,
};

/// What:
/// `use crate::version_order::compare_texts;` imports the crate's semantic version comparison for version texts.
/// Why:
/// "Older" must use the same version ordering as the set-aside choice,
/// not string order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { compareTexts } from 'crate/version_order';
/// ```
use crate::version_order::compare_texts;

/// What:
/// One requiring crate that can be set back to the version it held before this run.
/// Why:
/// The caller attempts its locked version with cargo's `--precise`,
/// and the warning names the crate,
/// its current version and the version locked instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HeldBackCandidate = { name: string; currentVersion: string; lockedVersion: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HeldBackCandidate {
    /// The requiring crate's name.
    pub name: String,
    /// The version it is locked at in the current lockfile.
    pub current_version: String,
    /// The older version the same crate held in the before lockfile.
    pub locked_version: String,
}

/// What:
/// `fn dependency_name_version_source(entry) -> Option<(&str, Option<&str>, Option<&str>)>` splits one `Cargo.lock` dependency text
/// into its crate name,
/// optional version and optional source.
/// Why:
/// `Cargo.lock` writes an ambiguous dependency as `name version` or `name version (source)`,
/// and a single name otherwise;
/// matching needs each part separately.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyNameVersionSource(entry: string): [string, string?, string?] | undefined
/// ```
fn dependency_name_version_source(entry: &str) -> Option<(&str, Option<&str>, Option<&str>)> {
    // What: `entry.split_whitespace()` yields the space-separated parts without empty pieces.
    // Why: Cargo writes one dependency entry as one or more words.
    let mut parts = entry.split_whitespace();
    // `let Some(...) else`: returns early when the entry is empty.
    let Some(name) = parts.next() else {
        return None;
    };
    let mut version: Option<&str> = None;
    let mut source: Option<&str> = None;
    for part in parts {
        // What: a part wrapped in parentheses is the `(source)` spelling.
        // Why: the source may hold characters such as `+` and `:`; Cargo wraps it in parentheses.
        if part.starts_with('(') && part.ends_with(')') {
            source = Some(&part[1..part.len() - 1]);
        } else if version.is_none() {
            version = Some(part);
        }
    }
    // `Some(...)`: wraps the three parts as the present value of `Option`.
    return Some((name, version, source));
}

/// What:
/// `fn dependency_matches(entry, package) -> bool` says whether one dependency text of a lockfile names this package entry.
/// Why:
/// A dependency text may omit the version when the crate name appears once,
/// or name one version and its source when the crate appears more than once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function dependencyMatches(entry: string, pkg: LockedPackage): boolean {
///   const [name, version, source] = dependencyNameVersionSource(entry);
///   return name === pkg.name && (version === undefined || version === pkg.version) && (source === undefined || source === pkg.source);
/// }
/// ```
fn dependency_matches(
    entry: &str,
    package: &LockedPackage,
) -> bool {
    // `let Some(...) else`: a malformed or empty entry matches no package.
    let Some((name, version, source)) = dependency_name_version_source(entry) else {
        return false;
    };
    if name != package.name {
        return false;
    }
    // What: `if let Some(wanted) = version && wanted != package.version` is a let-chain combining a pattern and a condition.
    // Why: an entry without a version accepts any version the name has; one with a version must equal this package's version.
    if let Some(wanted) = version
        && wanted != package.version
    {
        return false;
    }
    // What: the same test for the source, when the dependency text names one.
    // Why: a dependency can name one of two same-named packages only by its source.
    if let Some(wanted_source) = source
        && wanted_source != package.source
    {
        return false;
    }
    return true;
}

/// What:
/// `fn older_locked_version(package, before_packages) -> Option<String>` returns the newest version of the same crate and source
/// in the before lockfile that is older than the package's current version.
/// Why:
/// `cargo update --package <name>@<current> --precise <older>` can only move a crate back to a version it actually held before this run;
/// an unrelated older release from crates.io was not what the lockfile held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function olderLockedVersion(package: LockedPackage, beforePackages: LockedPackage[]): string | undefined
/// ```
fn older_locked_version(
    package: &LockedPackage,
    before_packages: &[LockedPackage],
) -> Option<String> {
    let mut best: Option<String> = None;
    for earlier in before_packages {
        if earlier.name != package.name || earlier.source != package.source {
            continue;
        }
        // What: `compare_texts(left, right)` answers `Ordering::Greater` when left is newer than right.
        // Why: only a before version older than the current one is "held back"; an unchanged or newer version is not.
        if compare_texts(&package.version, &earlier.version) != Ordering::Greater {
            continue;
        }
        // What: `match &best` inspects the current best without moving it out of the option.
        // Why: choosing the newest older before version keeps the fallback as close to the current lock as the before lockfile allows.
        let take: bool = match &best {
            Some(known) => compare_texts(&earlier.version, known) == Ordering::Greater,
            None => true,
        };
        if take {
            // `.clone()` makes an owned copy of the version text stored in the result.
            best = Some(earlier.version.clone());
        }
    }
    return best;
}

/// What:
/// `pub fn hold_back_candidates(current_source, before_source, refused_name, refused_version) -> Result<Vec<HeldBackCandidate>, String>`
/// walks the current lockfile from the refused package up the dependency chain and returns each requiring crate that had an older
/// locked version before this run,
/// nearest ancestors first.
/// Why:
/// The first candidate cargo accepts as a `--precise` downgrade is the nearest crate to hold back;
/// when the chain has none,
/// the caller keeps the finding standing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function holdBackCandidates(currentSource: string, beforeSource: string, refusedName: string, refusedVersion: string): HeldBackCandidate[]
/// ```
pub fn hold_back_candidates(
    current_source: &str,
    before_source: &str,
    refused_name: &str,
    refused_version: &str,
) -> Result<Vec<HeldBackCandidate>, String> {
    let current_packages: Vec<LockedPackage> = parse_locked_packages(current_source)?;
    let before_packages: Vec<LockedPackage> = parse_locked_packages(before_source)?;
    // What: `BTreeMap<String, Vec<usize>>` maps a crate name to the indexes of its packages in the current lockfile.
    // Why: a lockfile can hold two versions of the same crate, and a lookup by name avoids comparing every package with every edge.
    let mut by_name: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, package) in current_packages.iter().enumerate() {
        // `.entry(...).or_default()` creates an empty list for a name seen first and returns the existing list otherwise.
        by_name.entry(package.name.clone()).or_default().push(index);
    }
    // What: `parents[i]` lists the packages whose `dependencies` include package `i`.
    // Why: the refused package is the starting point and each step goes to the package that requires the current one.
    let mut parents: Vec<Vec<usize>> = Vec::new();
    for _package in &current_packages {
        parents.push(Vec::new());
    }
    for (parent_index, package) in current_packages.iter().enumerate() {
        for entry in &package.dependencies {
            // `let Some(...) else`: an entry that names no crate adds no edge.
            let Some((dependency_name, _version, _source)) = dependency_name_version_source(entry)
            else {
                continue;
            };
            // `let Some(...) else`: a dependency absent from the lockfile adds no edge.
            let Some(indices) = by_name.get(dependency_name) else {
                continue;
            };
            for &dependency_index in indices {
                if dependency_matches(entry, &current_packages[dependency_index]) {
                    parents[dependency_index].push(parent_index);
                }
            }
        }
    }
    // What: `VecDeque<usize>` is a double-ended queue whose `pop_front` removes the oldest pushed index.
    // Why: breadth-first order visits nearer requiring crates before farther ones.
    let mut queue: VecDeque<usize> = VecDeque::new();
    // What: `Vec<bool>` marks each package index already reached.
    // Why: a diamond dependency reaches the same ancestor along two paths, and it is considered once.
    let mut visited: Vec<bool> = Vec::new();
    for _package in &current_packages {
        visited.push(false);
    }
    for (index, package) in current_packages.iter().enumerate() {
        if package.name == refused_name && package.version == refused_version {
            visited[index] = true;
            queue.push_back(index);
        }
    }
    let mut found: Vec<HeldBackCandidate> = Vec::new();
    while let Some(index) = queue.pop_front() {
        for &parent_index in &parents[index] {
            if visited[parent_index] {
                continue;
            }
            visited[parent_index] = true;
            let parent: &LockedPackage = &current_packages[parent_index];
            if let Some(locked_version) = older_locked_version(parent, &before_packages) {
                // `.clone()` copies the owned texts into the candidate while the package list stays borrowed.
                found.push(HeldBackCandidate {
                    name: parent.name.clone(),
                    current_version: parent.version.clone(),
                    locked_version,
                });
            }
            queue.push_back(parent_index);
        }
    }
    // `Ok(...)`: wraps the BFS-ordered candidates as a successful result.
    return Ok(found);
}

/// What:
/// `#[cfg(test)] mod required_by_tests;` declares the chain tests in `src/set_aside/required_by_tests.rs`;
/// the attribute compiles them only for test builds.
/// Why:
/// The nearest-ancestor order and the skip of unchanged requiring crates are pinned here,
/// beside the module that chooses them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // required_by_tests.test.ts, run by the test runner only
/// ```
#[cfg(test)]
#[path = "required_by_tests.rs"]
mod required_by_tests;

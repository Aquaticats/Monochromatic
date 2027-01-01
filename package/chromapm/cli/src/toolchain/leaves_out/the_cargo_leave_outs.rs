//! What:
//! The Cargo folders a copy may leave out inside a target directory:
//! profile `incremental` folders,
//! build folders of local packages,
//! packages the workspace lock no longer names,
//! and unit folders of a package version the lock no longer names.
//! Why:
//! A new worktree has another path,
//! so incremental state and a local package's build folders cannot be reused,
//! and a package or version the lock dropped has no build the new worktree will read.
//! The stale unit folders of two fingerprints of one key are not scanned here:
//! the prewarm worker keeps that comparison and the plan names only these rules for this command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const leftOut = scanTarget(state, targetRelative, entries);
//! ```

/// Imports `BTreeSet` for the local package names.
use std::collections::BTreeSet;
/// Imports `Read` for the bounded head read of a dep-info file.
use std::io::Read as _;
/// Imports `OsStrExt` for building a path from a relative path's bytes.
use std::os::unix::ffi::OsStrExt as _;
/// Imports `PathBuf` for the folder paths read.
use std::path::PathBuf;

/// Imports the shared state of one run.
use super::LeavesOut;
/// Imports the lock record of one workspace and the names and helpers the scans share.
use super::shared::{
    CACHE_NAMES,
    ListedEntry,
    PackageLock,
    TARGET_CACHE_NAMES,
    file_name_bytes,
    holds_git_marker,
    is_named,
    join_relative,
    listed_entries,
    parent_bytes,
    path_of,
};

/// The folder inside a profile that holds one folder for each package.
const UNITS_BY_PACKAGE: &[u8] = b"build";
/// The folder inside a package's unit that holds its dep-info files.
const OUTPUTS: &[u8] = b"out";
/// The files that mark a profile folder,
/// under Cargo's current and older names.
pub(super) const PROFILE_LOCKS: [&[u8]; 2] = [b".cargo-build-lock", b".cargo-lock"];
/// The most folders below a target the profile search reads.
const TARGET_SEARCH_DEPTH: usize = 3;

/// What:
/// The local package names and the lock of one Cargo workspace.
/// Why:
/// Every profile folder of a target directory answers the same workspace's rules.
struct WorkspaceRules<'a> {
    /// The names of the workspace's tracked local packages.
    local: BTreeSet<String>,
    /// The workspace's lock,
    /// when one could be read.
    lock: Option<&'a PackageLock>,
}

/// What:
/// Whether a folder's listing carries Cargo's profile lock.
/// Why:
/// Cargo makes profile folders at the target's top and below a target triple.
pub(super) fn is_profile(entries: &[ListedEntry]) -> bool {
    for entry in entries {
        if entry.is_file && is_named(entry.name.as_slice(), &PROFILE_LOCKS) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether a directory below the root holds the `.git` marker.
/// Why:
/// A nested checkout is left to the wrapper and never named or walked.
fn is_checkout(
    state: &LeavesOut,
    relative: &[u8],
) -> bool {
    let full: PathBuf = path_of(state.root.as_path(), relative);
    return std::fs::symlink_metadata(full.join(".git")).is_ok();
}

/// What:
/// The nearest folder at or above `relative` that holds a tracked `Cargo.toml`.
/// Why:
/// A target directory belongs to the workspace whose manifest stands above it.
pub(super) fn nearest_manifest_folder(
    state: &LeavesOut,
    relative: &[u8],
) -> Option<Vec<u8>> {
    let mut current: Vec<u8> = relative.to_vec();
    loop {
        if state.unreadable_manifests.contains(&current) || state.manifests.contains_key(&current) {
            return Some(current);
        }
        if current.is_empty() {
            return None;
        }
        let parent: Vec<u8> = parent_bytes(current.as_slice()).to_vec();
        current = parent;
    }
}

/// What:
/// Reads the local package names and lock of the workspace above `relative`.
/// Why:
/// A target directory's profile folders ask one workspace's rules.
fn rules_for<'a>(
    state: &'a LeavesOut,
    relative: &[u8],
) -> WorkspaceRules<'a> {
    let Some(folder) = nearest_manifest_folder(state, relative) else {
        return WorkspaceRules {
            local: BTreeSet::new(),
            lock: None,
        };
    };
    if state.unreadable_manifests.contains(&folder) {
        return WorkspaceRules {
            local: BTreeSet::new(),
            lock: None,
        };
    }
    let mut local: BTreeSet<String> = BTreeSet::new();
    let mut pending: Vec<Vec<u8>> = vec![folder.clone()];
    let mut visited: BTreeSet<Vec<u8>> = BTreeSet::new();
    while let Some(manifest_folder) = pending.pop() {
        if !visited.insert(manifest_folder.clone()) {
            continue;
        }
        for (candidate_folder, name) in &state.manifests {
            if name.is_empty() {
                continue;
            }
            let contained: bool = folder.is_empty()
                || candidate_folder == &manifest_folder
                || (candidate_folder.starts_with(manifest_folder.as_slice())
                    && candidate_folder.get(manifest_folder.len()) == Some(&b'/'));
            if contained {
                local.insert(name.clone());
                pending.push(candidate_folder.clone());
            }
        }
        if let Some(dependencies) = state.path_dependencies.get(&manifest_folder) {
            for dependency in dependencies {
                pending.push(dependency.clone());
            }
        }
    }
    let mut lock_relative: Vec<u8> = folder.clone();
    if !lock_relative.is_empty() {
        lock_relative.push(b'/');
    }
    lock_relative.extend_from_slice(b"Cargo.lock");
    return WorkspaceRules {
        local,
        lock: state.locks.get(&lock_relative),
    };
}

/// What:
/// Whether one folder name is a package or build cache name.
/// Why:
/// The target search and the profile scan judge the same cache names.
fn is_a_cache_name(name: &[u8]) -> bool {
    return is_named(name, &TARGET_CACHE_NAMES)
        || is_named(name, &CACHE_NAMES)
        || name == b".cache";
}

/// What:
/// Reads the package version out of a unit folder's dep-info file.
/// Why:
/// The lock keeps a build only while it names the package version a unit was built from.
fn version_of_unit(
    state: &LeavesOut,
    unit_relative: &[u8],
    package: &str,
) -> Option<String> {
    let full: PathBuf = path_of(state.root.as_path(), unit_relative);
    let outputs_folder: PathBuf = full.join(std::ffi::OsStr::from_bytes(OUTPUTS));
    let outputs: Vec<ListedEntry> = listed_entries(outputs_folder.as_path()).ok()?;
    let prefix: String = format!("{package}-");
    for entry in outputs {
        if !entry.is_file || !entry.name.ends_with(b".d") {
            continue;
        }
        let path: PathBuf = outputs_folder.join(std::ffi::OsStr::from_bytes(entry.name.as_slice()));
        let Ok(file) = std::fs::File::open(path) else {
            continue;
        };
        let mut head: String = String::new();
        let mut bounded = file.take(4096);
        if bounded.read_to_string(&mut head).is_err() {
            continue;
        }
        let first_line: &str = head.lines().next().unwrap_or("");
        let Some((_, sources)) = first_line.split_once(':') else {
            continue;
        };
        for token in sources.split_whitespace() {
            for component in token.split('/') {
                let Some(rest) = component.strip_prefix(prefix.as_str()) else {
                    continue;
                };
                let starts_numeric: bool = rest
                    .chars()
                    .next()
                    .is_some_and(|character| return character.is_ascii_digit());
                if starts_numeric {
                    return Some(String::from(rest));
                }
            }
        }
    }
    return None;
}

/// What:
/// The leave-out folders inside one `build` directory.
/// Why:
/// Local packages and packages the lock dropped cannot be reused,
/// and an old unit version is left out by path.
fn scan_build(
    state: &LeavesOut,
    build_relative: &[u8],
    rules: &WorkspaceRules<'_>,
    found: &mut Vec<Vec<u8>>,
) {
    let full: PathBuf = path_of(state.root.as_path(), build_relative);
    let Ok(packages) = listed_entries(full.as_path()) else {
        return;
    };
    for package_entry in packages {
        if !package_entry.is_dir {
            continue;
        }
        let package_relative: Vec<u8> =
            join_relative(build_relative, package_entry.name.as_slice());
        if is_checkout(state, package_relative.as_slice()) {
            continue;
        }
        let Ok(package) = std::str::from_utf8(package_entry.name.as_slice()) else {
            continue;
        };
        if rules.local.contains(package) {
            found.push(package_relative);
            continue;
        }
        let Some(lock) = rules.lock else {
            continue;
        };
        if !lock.names.contains(package) {
            found.push(package_relative);
            continue;
        }
        let package_full: PathBuf = path_of(state.root.as_path(), package_relative.as_slice());
        let Ok(units) = listed_entries(package_full.as_path()) else {
            continue;
        };
        for unit in units {
            if !unit.is_dir {
                continue;
            }
            let unit_relative: Vec<u8> =
                join_relative(package_relative.as_slice(), unit.name.as_slice());
            let Some(version) = version_of_unit(state, unit_relative.as_slice(), package) else {
                continue;
            };
            let pair: String = format!("{package}\0{version}");
            if !lock.versions.contains(&pair) {
                found.push(unit_relative);
            }
        }
    }
}

/// What:
/// The leave-out folders inside one Cargo profile folder.
/// Why:
/// Its incremental state and its build folders are the Cargo clone leave-outs.
fn scan_profile_with_rules(
    state: &LeavesOut,
    profile_relative: &[u8],
    entries: &[ListedEntry],
    rules: &WorkspaceRules<'_>,
    found: &mut Vec<Vec<u8>>,
) {
    for entry in entries {
        if !entry.is_dir {
            continue;
        }
        let child_relative: Vec<u8> = join_relative(profile_relative, entry.name.as_slice());
        if is_checkout(state, child_relative.as_slice()) {
            continue;
        }
        if is_a_cache_name(entry.name.as_slice()) {
            found.push(child_relative);
            continue;
        }
        if entry.name == UNITS_BY_PACKAGE {
            scan_build(state, child_relative.as_slice(), rules, found);
        }
    }
}

/// What:
/// The leave-out folders inside one profile folder found outside a target directory.
/// Why:
/// A Cargo profile may live in any build directory its configuration names.
pub(super) fn scan_profile(
    state: &LeavesOut,
    profile_relative: &[u8],
    entries: &[ListedEntry],
) -> Vec<Vec<u8>> {
    let rules: WorkspaceRules<'_> = rules_for(state, profile_relative);
    let mut found: Vec<Vec<u8>> = Vec::new();
    scan_profile_with_rules(state, profile_relative, entries, &rules, &mut found);
    return found;
}

/// What:
/// The Cargo leave-out folders inside one target directory.
/// Why:
/// The target's profiles may stand at its top level or one target-triple folder down,
/// and its cache names can be left out wherever they sit below the target.
pub(super) fn scan_target(
    state: &LeavesOut,
    target_relative: &[u8],
    entries: &[ListedEntry],
) -> Vec<Vec<u8>> {
    let mut found: Vec<Vec<u8>> = Vec::new();
    let rules: WorkspaceRules<'_> = rules_for(state, target_relative);
    let mut pending: Vec<(Vec<u8>, usize)> = Vec::new();
    for entry in entries {
        if entry.is_dir {
            pending.push((join_relative(target_relative, entry.name.as_slice()), 1));
        }
    }
    while let Some((relative, depth)) = pending.pop() {
        if is_checkout(state, relative.as_slice()) {
            continue;
        }
        let name: &[u8] = file_name_bytes(relative.as_slice());
        if is_a_cache_name(name) {
            found.push(relative);
            continue;
        }
        if name == b"deps" || name == b".fingerprint" || name == UNITS_BY_PACKAGE {
            continue;
        }
        let full: PathBuf = path_of(state.root.as_path(), relative.as_slice());
        let Ok(child_entries) = listed_entries(full.as_path()) else {
            continue;
        };
        if holds_git_marker(child_entries.as_slice()) {
            continue;
        }
        if is_profile(child_entries.as_slice()) {
            scan_profile_with_rules(
                state,
                relative.as_slice(),
                child_entries.as_slice(),
                &rules,
                &mut found,
            );
            continue;
        }
        if depth >= TARGET_SEARCH_DEPTH {
            continue;
        }
        for entry in child_entries {
            if entry.is_dir {
                pending.push((
                    join_relative(relative.as_slice(), entry.name.as_slice()),
                    depth + 1,
                ));
            }
        }
    }
    return found;
}

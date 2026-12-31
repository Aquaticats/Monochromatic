//! What:
//! `chromapm leaves-out --folder <folder> --tracked-paths <file>`:
//! the relative paths of package and build state a copy of `<folder>` may leave out,
//! NUL-terminated on standard output.
//! Why:
//! The Git wrapper calls this before copying a checkout,
//! and chromapm owns the package managers' store,
//! cache and build-state names while the wrapper owns Git,
//! worktrees and its own records.
//! The command reads only,
//! uses no network and asks Git nothing:
//! the caller hands it the tracked paths in a NUL-separated file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const answer = pathsACopyMayLeaveOut(folder, trackedPathsFile);
//! process.stdout.write(answer.map((path) => `${path}\0`).join(''));
//! ```

/// Imports `BTreeMap` and `BTreeSet` for sorted maps and sorted path sets.
use std::collections::{
    BTreeMap,
    BTreeSet,
};
/// Imports the borrowed path type for the two arguments.
use std::path::Path;
/// Imports the owned path type the walk builds.
use std::path::PathBuf;

/// Imports the shared names,
/// listing helper and path helpers.
mod shared;
/// Imports the Cargo rule scanner.
mod the_cargo_leave_outs;
/// Imports the reader of the tracked list and the Cargo files.
mod the_files_the_answer_reads;

/// Imports the path helpers and the shared names used here.
use self::shared::{
    ListedEntry,
    PackageLock,
    file_name_bytes,
    holds_git_marker,
    is_run_record,
    is_wrappers_private,
    listed_entries,
    matches_cache_rule,
    parent_bytes,
    path_of,
};
/// Imports the Cargo target scanner.
use self::the_cargo_leave_outs::scan_target;
/// Imports the files reader and the tracked-paths reader.
use self::the_files_the_answer_reads::{
    read_cargo_files,
    read_tracked_paths,
};

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The state one run of the command builds from the folder and the tracked-paths file.
/// Why:
/// The walk,
/// the Cargo rules and the tracked check share the one protected list.
struct LeavesOut {
    /// The folder whose relative paths the answer carries.
    root: PathBuf,
    /// The sorted tracked paths,
    /// used to keep every tracked path out of the answer.
    tracked: Vec<Vec<u8>>,
    /// The package name of every tracked `Cargo.toml`,
    /// by its folder's relative path.
    manifests: BTreeMap<Vec<u8>, String>,
    /// The parsed lock of every tracked `Cargo.lock`,
    /// by its relative path.
    locks: BTreeMap<Vec<u8>, PackageLock>,
    /// The path-dependency folders of each tracked `Cargo.toml`,
    /// by its folder's relative path.
    path_dependencies: BTreeMap<Vec<u8>, Vec<Vec<u8>>>,
    /// The paths the walk found,
    /// sorted and without duplicates.
    found: BTreeSet<Vec<u8>>,
}

/// What:
/// Whether a relative path is tracked or is a folder above a tracked path.
/// Why:
/// A copy must never leave out a tracked path or the folder that holds it.
fn is_protected(
    state: &LeavesOut,
    relative: &[u8],
) -> bool {
    if relative.is_empty() {
        return false;
    }
    if state
        .tracked
        .binary_search_by(|entry| return entry.as_slice().cmp(relative))
        .is_ok()
    {
        return true;
    }
    let mut prefix: Vec<u8> = Vec::with_capacity(relative.len() + 1);
    prefix.extend_from_slice(relative);
    prefix.push(b'/');
    let index: usize = state
        .tracked
        .partition_point(|entry| return entry.as_slice() < prefix.as_slice());
    return state
        .tracked
        .get(index)
        .is_some_and(|entry| return entry.starts_with(prefix.as_slice()));
}

/// What:
/// Adds one relative path to the answer unless a tracked path holds it.
/// Why:
/// Every rule goes through this one gate so no rule can name a tracked path.
fn emit(
    state: &mut LeavesOut,
    relative: &[u8],
) {
    if !is_protected(state, relative) {
        state.found.insert(relative.to_vec());
    }
}

/// What:
/// Adds every child folder that is not the wrapper's own to the pending walk.
/// Why:
/// The walk does not enter the wrapper's stage,
/// trash or run records.
fn push_children(
    entries: &[ListedEntry],
    relative: &[u8],
    pending: &mut Vec<Vec<u8>>,
) {
    for entry in entries {
        if !entry.is_dir || entry.name == b".git" {
            continue;
        }
        let mut child: Vec<u8> = relative.to_vec();
        if !child.is_empty() {
            child.push(b'/');
        }
        child.extend_from_slice(entry.name.as_slice());
        if is_wrappers_private(child.as_slice()) || is_run_record(child.as_slice()) {
            continue;
        }
        pending.push(child);
    }
}

/// What:
/// The result of one run:
/// the NUL-terminated paths relative to `folder`.
/// Why:
/// The verb prints these bytes and decides its status from the write.
///
/// # Errors
///
/// One sentence naming the folder,
/// tracked-paths file,
/// Cargo manifest or Cargo lock it could not read.
pub fn paths_a_copy_may_leave_out(
    folder: &Path,
    tracked_paths_file: &Path,
) -> Result<Vec<u8>, String> {
    let tracked: Vec<Vec<u8>> = read_tracked_paths(tracked_paths_file)?;
    let root: PathBuf = std::fs::canonicalize(folder).map_err(|error| {
        return format!(
            "cannot read the folder {}: {error}",
            shown_in_a_sentence(folder)
        );
    })?;
    let mut state: LeavesOut = LeavesOut {
        root,
        tracked,
        manifests: BTreeMap::new(),
        locks: BTreeMap::new(),
        path_dependencies: BTreeMap::new(),
        found: BTreeSet::new(),
    };
    read_cargo_files(&mut state)?;
    let mut pending: Vec<Vec<u8>> = vec![Vec::new()];
    while let Some(relative) = pending.pop() {
        let full: PathBuf = path_of(state.root.as_path(), relative.as_slice());
        let entries: Vec<ListedEntry> = match listed_entries(full.as_path()) {
            Ok(found) => found,
            Err(error) if relative.is_empty() => {
                return Err(format!(
                    "cannot read the folder {}: {error}",
                    shown_in_a_sentence(full.as_path())
                ));
            }
            Err(_unreadable) => continue,
        };
        if !relative.is_empty() && holds_git_marker(entries.as_slice()) {
            continue;
        }
        let name: &[u8] = file_name_bytes(relative.as_slice());
        if !relative.is_empty() && name == b"target" {
            let parent: &[u8] = parent_bytes(relative.as_slice());
            let parent_full: PathBuf = path_of(state.root.as_path(), parent);
            if parent_full.join("Cargo.toml").is_file() {
                emit(&mut state, relative.as_slice());
            }
            for child in scan_target(&state, relative.as_slice(), entries.as_slice()) {
                emit(&mut state, child.as_slice());
            }
            continue;
        }
        let is_profile: bool = entries.iter().any(|entry| {
            return entry.is_file
                && (entry.name == b".cargo-build-lock" || entry.name == b".cargo-lock");
        });
        if !relative.is_empty() && is_profile {
            for child in
                the_cargo_leave_outs::scan_profile(&state, relative.as_slice(), entries.as_slice())
            {
                emit(&mut state, child.as_slice());
            }
            continue;
        }
        if !relative.is_empty()
            && matches_cache_rule(relative.as_slice())
            && !is_protected(&state, relative.as_slice())
        {
            emit(&mut state, relative.as_slice());
            continue;
        }
        push_children(entries.as_slice(), relative.as_slice(), &mut pending);
    }
    let mut answer: Vec<u8> = Vec::new();
    for relative in state.found {
        answer.extend_from_slice(relative.as_slice());
        answer.push(0);
    }
    return Ok(answer);
}

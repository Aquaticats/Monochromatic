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
/// Imports the tracked folders the walk may skip opening.
mod the_folders_a_walk_can_skip;
/// Imports the walk over the folders.
mod the_walk_over_the_folders;

/// Imports the lock record the Cargo reads keep.
use self::shared::PackageLock;
/// Imports the one cache rule for reuse by `package-links`.
pub(crate) use self::shared::matches_cache_rule;
/// Imports the files reader and the tracked-paths reader.
use self::the_files_the_answer_reads::{
    read_cargo_files,
    read_tracked_paths,
};
/// Imports the tracked folders the walk may skip opening.
use self::the_folders_a_walk_can_skip::FoldersTheWalkCanSkip;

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
    /// The tracked folders and the immediate tracked child folders they hold.
    folders_the_walk_can_skip: FoldersTheWalkCanSkip,
    /// The package name of every readable tracked `Cargo.toml`,
    /// by its folder's relative path.
    manifests: BTreeMap<Vec<u8>, String>,
    /// The folders whose tracked `Cargo.toml` could not be read or parsed.
    unreadable_manifests: BTreeSet<Vec<u8>>,
    /// The parsed lock of every tracked `Cargo.lock`,
    /// by its relative path.
    locks: BTreeMap<Vec<u8>, PackageLock>,
    /// The path-dependency folders of each tracked `Cargo.toml`,
    /// by its folder's relative path.
    path_dependencies: BTreeMap<Vec<u8>, Vec<Vec<u8>>>,
    /// Whether a Cargo build folder is named whole instead of the parts inside it.
    whole_build_folders: bool,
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
    state: &LeavesOut,
    found: &mut BTreeSet<Vec<u8>>,
    relative: &[u8],
) -> bool {
    if is_protected(state, relative) {
        return false;
    }
    found.insert(relative.to_vec());
    return true;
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
    whole_build_folders: bool,
) -> Result<Vec<u8>, String> {
    let tracked: Vec<Vec<u8>> = read_tracked_paths(tracked_paths_file)?;
    let root: PathBuf = std::fs::canonicalize(folder).map_err(|error| {
        return format!(
            "cannot read the folder {}: {error}",
            shown_in_a_sentence(folder)
        );
    })?;
    let folders_the_walk_can_skip: FoldersTheWalkCanSkip =
        FoldersTheWalkCanSkip::from_tracked(tracked.as_slice());
    let mut state: LeavesOut = LeavesOut {
        root,
        tracked,
        folders_the_walk_can_skip,
        manifests: BTreeMap::new(),
        unreadable_manifests: BTreeSet::new(),
        locks: BTreeMap::new(),
        path_dependencies: BTreeMap::new(),
        whole_build_folders,
    };
    read_cargo_files(&mut state);
    let mut found: BTreeSet<Vec<u8>> = BTreeSet::new();
    the_walk_over_the_folders::walk(&state, &mut found)?;
    let mut answer: Vec<u8> = Vec::new();
    for relative in found {
        answer.extend_from_slice(relative.as_slice());
        answer.push(0);
    }
    return Ok(answer);
}

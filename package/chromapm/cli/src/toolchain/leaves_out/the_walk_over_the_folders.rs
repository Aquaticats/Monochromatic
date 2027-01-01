//! What:
//! The walk over one checkout's folders that builds the leave-out candidates.
//! Why:
//! A folder that cannot hold a different answer is not opened after one look at the folder itself,
//! then the walk goes on to its tracked children.
//! When a tracked folder was deleted while an untracked one was added beside it,
//! the link count can fit by chance;
//! the untracked one is then copied along,
//! and nothing is lost by it.
//! The remaining folders of one depth run side by side on the process's worker budget,
//! and the candidate paths stay the same as the serial walk's.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcomes = runAllSideBySide(chunks, (chunk) => chunk.map(readOneFolder));
//! for (const outcome of outcomes) { emit(outcome.candidates); next.push(...outcome.childFolders); }
//! ```

/// Imports `BTreeSet` for the sorted paths the walk found.
use std::collections::BTreeSet;
/// Imports `OsStrExt` for building a lock file path from its bytes.
use std::os::unix::ffi::OsStrExt as _;
/// Imports `MetadataExt` for the link count of a folder.
use std::os::unix::fs::MetadataExt as _;
/// Imports the borrowed and owned path types the walk reads.
use std::path::{
    Path,
    PathBuf,
};
/// Imports the atomic counter and ordering the reader threads share.
use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

/// Imports the host reading and the worker count for one batch of folders.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::how_many_jobs_may_run_together::{
    HostResources,
    sliced_workers,
};
/// Imports the runner that starts one thread for each share and waits for all of them.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::side_by_side_threads::run_all_side_by_side;

/// Imports the state of one run.
use super::LeavesOut;
/// Imports the protection check the whole-folder branches need before choosing their answer.
use super::is_protected;
/// Imports the listing helper and the names the walk tests.
use super::shared::{
    ListedEntry,
    file_name_bytes,
    holds_git_marker,
    join_relative,
    listed_entries,
    matches_cache_rule,
    path_of,
};
/// Imports the Cargo profile lock names and the Cargo scans.
use super::the_cargo_leave_outs::{
    PROFILE_LOCKS,
    is_profile,
    nearest_manifest_folder,
    scan_profile,
    scan_target,
};
/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// The most reader threads this walk starts for one depth of folders.
/// Why:
/// The brief of 2026-12-31 says never more threads than the crate uses elsewhere,
/// and the Git wrapper's leave-out walk uses this ceiling
/// (`package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_trash_leave_out_walk.rs`,
/// `WALK_MAX_WORKERS`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const WALK_MAX_WORKERS = 8;
/// ```
const WALK_MAX_WORKERS: usize = 8;

/// What:
/// What reading one folder gives the walk.
/// Why:
/// The main thread adds the candidate paths and the next depth's folders after every reader returns.
struct FolderOutcome {
    /// The paths this folder says a copy may leave out.
    candidates: Vec<Vec<u8>>,
    /// The child folders the walk reads at the next depth.
    child_folders: Vec<Vec<u8>>,
}

/// What:
/// What one reader thread is given.
/// Why:
/// The threads borrow the immutable rules and split the depth's folders by the shared counter.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Share = { state: LeavesOut; nlinkCountsSubdirectories: boolean; folders: string[][]; next: { value: number } };
/// ```
#[derive(Clone, Copy)]
struct Share<'a> {
    /// The rules and tracked folders of the run.
    state: &'a LeavesOut,
    /// Whether this filesystem counts subfolders in a folder's link count.
    nlink_counts_subdirectories: bool,
    /// The folders of this depth.
    folders: &'a [Vec<u8>],
    /// The next folder index for a reader thread.
    next: &'a AtomicUsize,
}

/// What:
/// Nothing to emit and no child folder to read.
/// Why:
/// Every branch that skips a folder or finds no candidate answers this same value.
fn nothing() -> FolderOutcome {
    return FolderOutcome {
        candidates: Vec::new(),
        child_folders: Vec::new(),
    };
}

/// What:
/// Whether a folder holds a `.git` marker.
/// Why:
/// A nested checkout is left to the wrapper and the walk does not read inside it.
fn git_marker_present(folder: &Path) -> bool {
    return std::fs::symlink_metadata(folder.join(".git")).is_ok();
}

/// What:
/// Whether a folder holds a regular Cargo profile lock file.
/// Why:
/// Cargo makes profile folders at the target's top level and below a target triple,
/// and the walk reads their parts instead of walking them as ordinary folders.
fn profile_lock_present(folder: &Path) -> bool {
    for name in PROFILE_LOCKS {
        let path: PathBuf = folder.join(std::ffi::OsStr::from_bytes(name));
        if std::fs::symlink_metadata(path.as_path()).is_ok_and(is_a_regular_file) {
            return true;
        }
    }
    return false;
}

/// What:
/// Whether one entry's facts are those of a regular file.
/// Why:
/// A profile lock counts only when it is a regular file,
/// not a folder or a symbolic link.
fn is_a_regular_file(facts: std::fs::Metadata) -> bool {
    return facts.is_file();
}

/// What:
/// The child folders of one listed folder,
/// skipping `.git`.
/// Why:
/// The walk enters folders only,
/// and never a nested checkout's Git folder.
fn child_folders_of(
    entries: &[ListedEntry],
    relative: &[u8],
) -> Vec<Vec<u8>> {
    let mut children: Vec<Vec<u8>> = Vec::new();
    for entry in entries {
        if !entry.is_dir || entry.name == b".git" {
            continue;
        }
        children.push(join_relative(relative, entry.name.as_slice()));
    }
    return children;
}

/// What:
/// Reads one folder and answers what it adds to the leave-out paths and the next depth.
/// Why:
/// The reader runs without changing the shared state,
/// so many folders of one depth are read side by side.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readOneFolder(share: Share, relative: string): FolderOutcome
/// ```
fn read_one_folder(
    share: Share<'_>,
    relative: &[u8],
) -> FolderOutcome {
    let state: &LeavesOut = share.state;
    let full: PathBuf = path_of(state.root.as_path(), relative);
    let name: &[u8] = file_name_bytes(relative);
    let tracked_children: &[Vec<u8>] = state.folders_the_walk_can_skip.children_of(relative);
    let has_no_untracked_directories: bool = share.nlink_counts_subdirectories
        && match std::fs::symlink_metadata(full.as_path()) {
            Ok(facts) => state
                .folders_the_walk_can_skip
                .has_no_untracked_directories(relative, facts.nlink()),
            Err(_unreadable) => false,
        };
    let has_no_child_directories: bool =
        has_no_untracked_directories && tracked_children.is_empty();
    if name == b"target" {
        if git_marker_present(full.as_path()) {
            return nothing();
        }
        if state.whole_build_folders
            && nearest_manifest_folder(state, relative).is_some()
            && !is_protected(state, relative)
        {
            return FolderOutcome {
                candidates: vec![relative.to_vec()],
                child_folders: Vec::new(),
            };
        }
        if has_no_child_directories {
            return nothing();
        }
        let entries: Vec<ListedEntry> = match listed_entries(full.as_path()) {
            Ok(entries) => entries,
            Err(_unreadable) => return nothing(),
        };
        if holds_git_marker(entries.as_slice()) {
            return nothing();
        }
        return FolderOutcome {
            candidates: scan_target(state, relative, entries.as_slice()),
            child_folders: Vec::new(),
        };
    }
    let is_cache_name: bool = matches_cache_rule(relative);
    if is_cache_name {
        if git_marker_present(full.as_path()) {
            return nothing();
        }
        if profile_lock_present(full.as_path()) {
            if state.whole_build_folders
                && nearest_manifest_folder(state, relative).is_some()
                && !is_protected(state, relative)
            {
                return FolderOutcome {
                    candidates: vec![relative.to_vec()],
                    child_folders: Vec::new(),
                };
            }
            if has_no_child_directories {
                return nothing();
            }
            let entries: Vec<ListedEntry> = match listed_entries(full.as_path()) {
                Ok(entries) => entries,
                Err(_unreadable) => return nothing(),
            };
            if holds_git_marker(entries.as_slice()) {
                return nothing();
            }
            return FolderOutcome {
                candidates: scan_profile(state, relative, entries.as_slice()),
                child_folders: Vec::new(),
            };
        }
        return FolderOutcome {
            candidates: vec![relative.to_vec()],
            child_folders: Vec::new(),
        };
    }
    if has_no_untracked_directories {
        // A Cargo profile folder holds `deps`, `build` or `.fingerprint`,
        // which are folders nobody tracks, so the link count would differ;
        // a lock file alone with no such folder beside it is no build state worth leaving out.
        return FolderOutcome {
            candidates: Vec::new(),
            child_folders: tracked_children.to_vec(),
        };
    }
    let entries: Vec<ListedEntry> = match listed_entries(full.as_path()) {
        Ok(entries) => entries,
        Err(_unreadable) => return nothing(),
    };
    if holds_git_marker(entries.as_slice()) {
        return nothing();
    }
    if is_profile(entries.as_slice()) {
        if state.whole_build_folders
            && nearest_manifest_folder(state, relative).is_some()
            && !is_protected(state, relative)
        {
            return FolderOutcome {
                candidates: vec![relative.to_vec()],
                child_folders: Vec::new(),
            };
        }
        return FolderOutcome {
            candidates: scan_profile(state, relative, entries.as_slice()),
            child_folders: Vec::new(),
        };
    }
    return FolderOutcome {
        candidates: Vec::new(),
        child_folders: child_folders_of(entries.as_slice(), relative),
    };
}

/// What:
/// One reader thread:
/// takes folders of this depth until none is left.
/// Why:
/// The atomic counter hands each folder to one reader with no lock.
fn read_a_share(share: Share<'_>) -> FolderOutcome {
    let mut outcome: FolderOutcome = FolderOutcome {
        candidates: Vec::new(),
        child_folders: Vec::new(),
    };
    while let Some(relative) = share
        .folders
        .get(share.next.fetch_add(1, Ordering::Relaxed))
    {
        let one: FolderOutcome = read_one_folder(share, relative.as_slice());
        outcome.candidates.extend(one.candidates);
        outcome.child_folders.extend(one.child_folders);
    }
    return outcome;
}

/// What:
/// Walks the checkout from its root and fills the leave-out paths.
/// Why:
/// The root is always listed to report an unreadable folder and to judge whether this filesystem
/// counts subfolders in a folder's link count;
/// every other folder goes through the skipping and side-by-side readers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(state: LeavesOut, found: Set<Uint8Array>): void
/// ```
pub(super) fn walk(
    state: &LeavesOut,
    found: &mut BTreeSet<Vec<u8>>,
) -> Result<(), String> {
    let root_entries: Vec<ListedEntry> = match listed_entries(state.root.as_path()) {
        Ok(entries) => entries,
        Err(error) => {
            return Err(format!(
                "cannot read the folder {}: {error}",
                shown_in_a_sentence(state.root.as_path())
            ));
        }
    };
    let mut root_subdirectories: u64 = 0;
    for entry in &root_entries {
        if entry.is_dir {
            root_subdirectories += 1;
        }
    }
    let nlink_counts_subdirectories: bool = match std::fs::symlink_metadata(state.root.as_path()) {
        Ok(facts) => facts.nlink() == 2 + root_subdirectories,
        Err(_unreadable) => false,
    };
    let mut depth: Vec<Vec<u8>> = child_folders_of(root_entries.as_slice(), b"");
    let host: HostResources = HostResources::read();
    while !depth.is_empty() {
        let workers: usize = sliced_workers(depth.len(), WALK_MAX_WORKERS, &host).max(1);
        let next: AtomicUsize = AtomicUsize::new(0);
        let share: Share<'_> = Share {
            state,
            nlink_counts_subdirectories,
            folders: depth.as_slice(),
            next: &next,
        };
        let shares: Vec<Share<'_>> = vec![share; workers];
        let answers: Vec<std::thread::Result<FolderOutcome>> = if workers == 1 {
            vec![Ok(read_a_share(share))]
        } else {
            run_all_side_by_side(shares, read_a_share)
        };
        let mut next_depth: Vec<Vec<u8>> = Vec::new();
        for answer in answers {
            let outcome: FolderOutcome = match answer {
                Ok(outcome) => outcome,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            for candidate in outcome.candidates {
                super::emit(state, found, candidate.as_slice());
            }
            next_depth.extend(outcome.child_folders);
        }
        depth = next_depth;
    }
    return Ok(());
}

//! What:
//! Reads only the candidate folders a tracked package or configuration file names.
//! Why:
//! Every tracked package names its output folders without opening source folders,
//! and the return value must stay the same as the full walk's for those folders.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const candidates = candidatesOf(state.tracked);
//! for (const candidate of candidates) process(candidate);
//! ```

/// Imports `BTreeSet` for the sorted output paths.
use std::collections::BTreeSet;
/// Imports `OsStrExt` for building a lock file path from its bytes.
use std::os::unix::ffi::OsStrExt as _;
/// Imports the borrowed and owned path types.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the run state.
use super::LeavesOut;
/// Imports the protection check.
use super::is_protected;
/// Imports the file and path helpers the walk uses.
use super::shared::{
    ListedEntry,
    holds_git_marker,
    join_relative,
    listed_entries,
    matches_cache_rule,
    path_of,
};
/// Imports the candidate paths and their kinds.
use super::the_candidates_the_tracked_paths_name::{
    CandidateKind,
    candidates_of,
};
/// Imports the Cargo profile names and scans.
use super::the_cargo_leave_outs::{
    PROFILE_LOCKS,
    is_profile,
    nearest_manifest_folder,
    scan_profile,
    scan_target,
};

/// What:
/// Whether one entry's facts are a folder.
/// Why:
/// The walk opens only real folders,
/// never a symbolic link.
fn facts_are_dir(facts: std::fs::Metadata) -> bool {
    return facts.is_dir();
}

/// What:
/// Whether one entry's facts are a regular file.
/// Why:
/// A profile lock counts only when it is a regular file.
fn facts_are_file(facts: std::fs::Metadata) -> bool {
    return facts.is_file();
}

/// What:
/// Whether a folder exists as a real folder,
/// not a symbolic link.
/// Why:
/// The old walk never entered a linked folder.
fn is_real_folder(path: &Path) -> bool {
    return std::fs::symlink_metadata(path).is_ok_and(facts_are_dir);
}

/// What:
/// Whether a folder holds a `.git` marker.
/// Why:
/// A nested checkout belongs to the wrapper and is never named.
fn git_marker_present(folder: &Path) -> bool {
    return std::fs::symlink_metadata(folder.join(".git")).is_ok();
}

/// What:
/// Whether a folder holds a regular Cargo profile lock file.
/// Why:
/// A cache holding a profile lock is filtered through its profile entries.
fn profile_lock_present(folder: &Path) -> bool {
    for name in PROFILE_LOCKS {
        let path: PathBuf = folder.join(std::ffi::OsStr::from_bytes(name));
        if std::fs::symlink_metadata(path.as_path()).is_ok_and(facts_are_file) {
            return true;
        }
    }
    return false;
}

/// What:
/// Names one cache folder under its rules.
/// Why:
/// A profile lock inside a cache is filtered,
/// while a plain cache is named whole.
fn process_cache(
    state: &LeavesOut,
    relative: &[u8],
    found: &mut BTreeSet<Vec<u8>>,
) {
    let full: PathBuf = path_of(state.root.as_path(), relative);
    if git_marker_present(full.as_path()) {
        return;
    }
    if profile_lock_present(full.as_path()) {
        if state.whole_build_folders
            && nearest_manifest_folder(state, relative).is_some()
            && !is_protected(state, relative)
        {
            super::emit(state, found, relative);
            return;
        }
        let Ok(entries) = listed_entries(full.as_path()) else {
            return;
        };
        if holds_git_marker(entries.as_slice()) {
            return;
        }
        for candidate in scan_profile(state, relative, entries.as_slice()) {
            super::emit(state, found, candidate.as_slice());
        }
        return;
    }
    super::emit(state, found, relative);
}

/// What:
/// Names one Cargo target folder under its rules.
/// Why:
/// The whole-folder flag can name the target itself,
/// otherwise its filtered parts are named.
fn process_target(
    state: &LeavesOut,
    relative: &[u8],
    found: &mut BTreeSet<Vec<u8>>,
) {
    let full: PathBuf = path_of(state.root.as_path(), relative);
    if git_marker_present(full.as_path()) {
        return;
    }
    if state.whole_build_folders
        && nearest_manifest_folder(state, relative).is_some()
        && !is_protected(state, relative)
    {
        super::emit(state, found, relative);
        return;
    }
    let Ok(entries) = listed_entries(full.as_path()) else {
        return;
    };
    if holds_git_marker(entries.as_slice()) {
        return;
    }
    for candidate in scan_target(state, relative, entries.as_slice()) {
        super::emit(state, found, candidate.as_slice());
    }
}

/// What:
/// Names one folder that holds a Cargo profile lock.
/// Why:
/// The whole-folder flag names the profile folder,
/// otherwise its filtered parts are named.
fn process_profile(
    state: &LeavesOut,
    relative: &[u8],
    entries: &[ListedEntry],
    found: &mut BTreeSet<Vec<u8>>,
) {
    if state.whole_build_folders
        && nearest_manifest_folder(state, relative).is_some()
        && !is_protected(state, relative)
    {
        super::emit(state, found, relative);
        return;
    }
    for candidate in scan_profile(state, relative, entries) {
        super::emit(state, found, candidate.as_slice());
    }
}

/// What:
/// Scans one output folder and its direct children for caches,
/// targets and profiles.
/// Why:
/// Everything inside an output folder is a place a package manager may write,
/// and every leave-out a real checkout held below an output folder stood at most two levels down
/// (`node_modules/.cache`,
/// `build/publication-consumer/.gradle` and `build/central-consumer/.gradle`),
/// while 7,133 of the main checkout's opened folders lay in three deep output trees
/// (`package/git-policy/cli/node_modules`,
/// `package/music-player/android-app/app/build` and `package/linter/kotlin/build`),
/// measured on 2027-01-02 with `git ls-files -z` over that checkout.
/// A cache or target deeper than that is copied along,
/// which costs only time.
fn process_output(
    state: &LeavesOut,
    relative: &[u8],
    found: &mut BTreeSet<Vec<u8>>,
) {
    let mut pending: Vec<Vec<u8>> = vec![relative.to_vec()];
    while let Some(current) = pending.pop() {
        let full: PathBuf = path_of(state.root.as_path(), current.as_slice());
        let Ok(entries) = listed_entries(full.as_path()) else {
            continue;
        };
        if holds_git_marker(entries.as_slice()) {
            continue;
        }
        if is_profile(entries.as_slice()) {
            process_profile(state, current.as_slice(), entries.as_slice(), found);
            continue;
        }
        // What:
        // Whether this folder is the output folder itself rather than one of its direct children.
        // Why:
        // Only a direct child is listed in turn; a folder below it is copied along.
        let at_output: bool = current.as_slice() == relative;
        for entry in entries {
            if !entry.is_dir {
                continue;
            }
            let child: Vec<u8> = join_relative(current.as_slice(), entry.name.as_slice());
            if matches_cache_rule(child.as_slice()) {
                process_cache(state, child.as_slice(), found);
            } else if entry.name == b"target" {
                process_target(state, child.as_slice(), found);
            } else if at_output {
                pending.push(child);
            }
        }
    }
}

/// What:
/// Runs every candidate read and fills the leave-out paths.
/// Why:
/// The command looks only where the tracked packages and configuration files stand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function walk(state: LeavesOut, found: Set<Uint8Array>): void
/// ```
pub(super) fn walk(
    state: &LeavesOut,
    found: &mut BTreeSet<Vec<u8>>,
) -> Result<(), String> {
    let candidates = candidates_of(state);
    for (relative, kind) in candidates {
        let full: PathBuf = path_of(state.root.as_path(), relative.as_slice());
        if !is_real_folder(full.as_path()) {
            continue;
        }
        match kind {
            CandidateKind::Cache => process_cache(state, relative.as_slice(), found),
            CandidateKind::Target => process_target(state, relative.as_slice(), found),
            CandidateKind::Output => process_output(state, relative.as_slice(), found),
        }
    }
    return Ok(());
}

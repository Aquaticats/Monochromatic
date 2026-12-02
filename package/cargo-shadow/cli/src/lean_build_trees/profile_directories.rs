//! What:
//! Which directories of a build tree are profile directories,
//! and where the files a lead is read from live.
//! Why:
//! The locks,
//! the idle figure,
//! the process scan and the leads are all read against a profile directory,
//! and a tree whose profile directories were not all found is a tree the pass did not read whole
//! (Low 4 of the alpha.21 read,
//! and Medium 1 of the alpha.22 read).
//! It sits in a file of its own
//! because `src/lean_build_trees.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export const profileDirsRead = (tree: string): string[] | NotRead => ...
//! ```

/// What:
/// `use super::{NotRead, directories_read};` imports the listing this walk asks for a folder it did not read,
/// and the listing itself.
/// Why:
/// The walk answers a folder it could not list rather than an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { NotRead, directoriesRead } from './directory_listing.ts'
/// ```
use super::{
    NotRead,
    directories_read,
};
/// What:
/// `use crate::lean_lock_probe::LOCK_FILE_NAMES;` imports the lock file names Cargo writes in a profile directory.
/// Why:
/// A lock file is what makes a directory a profile directory.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LOCK_FILE_NAMES } from '../lean_lock_probe.ts'
/// ```
use crate::lean_lock_probe::LOCK_FILE_NAMES;
/// What:
/// `use crate::lean_text::name_of;` imports the final component of a path as text.
/// Why:
/// The directories inside a profile directory are recognised by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nameOf } from '../lean_text.ts'
/// ```
use crate::lean_text::name_of;
/// What:
/// `use std::path::{Path, PathBuf};` imports the borrowed and owned path types.
/// Why:
/// A walk takes a tree and answers directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// Directory names inside a profile directory,
/// never entered when looking for profile directories.
pub const INSIDE_PROFILE: [&str; 5] = ["build", "deps", "incremental", ".fingerprint", "examples"];

/// How deep below a tree its profile directories can be (`<triple>/debug`,
/// `dylint/debug`).
pub const PROFILE_DEPTH: usize = 3;

/// What:
/// `fn holds_a_profile_marker(directory: &Path) -> bool` says whether a directory holds one of the directories Cargo writes inside
/// a profile directory.
/// Why:
/// A profile directory is found by its lock file,
/// and one whose lock file is not there was invisible to the lock,
/// to the idle figure
/// and to the process scan,
/// so a build writing into it could be removed
/// (Low 4 of the alpha.21 read).
/// `build`,
/// `deps`,
/// `incremental`,
/// `.fingerprint` and `examples` are the five directories `cargo` makes in a profile directory and in
/// nothing above one,
/// so their presence is what a profile directory is even when its lock file is not there
/// (Low 1 of the alpha.22 read,
/// where this said four and left `examples` without a control).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAProfileMarker = (directory: string): boolean => ['build', 'deps', 'incremental', '.fingerprint', 'examples'].some((name) => isDirectory(join(directory, name)));
/// ```
fn holds_a_profile_marker(directory: &Path) -> bool {
    for name in INSIDE_PROFILE {
        if directory.join(name).is_dir() {
            return true;
        }
    }
    return false;
}

/// What:
/// `pub fn profile_dirs_of(tree: &Path) -> Vec<PathBuf>` finds the profile directories of a tree:
/// the directories that hold a Cargo lock file or one of the directories Cargo writes inside a profile directory.
/// Why:
/// They are what the locks are taken on and where idleness is read.
/// A directory with no lock file is still a profile directory,
/// and the guard answers that it cannot be shown quiescent
/// (`LockOutcome::NoLockFile`),
/// so the tree is kept rather than removed under a running build,
/// and a dry run says the same sentence (`profile_without_a_lock_file`).
/// The walk stops at a profile directory and never enters its working directories.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function profileDirsOf(tree: string): string[]
/// ```
pub fn profile_dirs_of(tree: &Path) -> Vec<PathBuf> {
    return profile_dirs_read(tree).unwrap_or_default();
}

/// What:
/// `pub fn profile_dirs_read(tree: &Path) -> Result<Vec<PathBuf>, NotRead>` finds the profile directories of a tree,
/// and answers a folder it could not list or a profile directory below the depth the walk enters.
/// Why:
/// A profile directory whose folder cannot be listed holds files no one weighed,
/// and one below `PROFILE_DEPTH` is never entered at all,
/// so a tree with either is a tree this pass did not read whole
/// (Medium 1 of the alpha.22 read).
/// The walk asks the child directories of every directory it stops at,
/// so a profile directory one level below the bound is found and named rather than missed.
/// A profile directory more than one level below the bound is still not seen,
/// and nothing on this account's base has one:
/// Cargo writes a profile directory one or two levels under the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function profileDirsRead(tree: string): string[] | NotRead
/// ```
pub fn profile_dirs_read(tree: &Path) -> Result<Vec<PathBuf>, NotRead> {
    let mut found: Vec<PathBuf> = Vec::new();
    let mut at_the_bound: Vec<PathBuf> = Vec::new();
    let mut stack: Vec<(PathBuf, usize)> = vec![(tree.to_path_buf(), 0)];
    while let Some((directory, depth)) = stack.pop() {
        if depth > 0 && (has_a_lock_file(&directory) || holds_a_profile_marker(&directory)) {
            found.push(directory);
            continue;
        }
        if depth >= PROFILE_DEPTH {
            at_the_bound.push(directory);
            continue;
        }
        for child in directories_read(&directory)? {
            let name: String = name_of(&child);
            if depth > 0 && INSIDE_PROFILE.contains(&name.as_str()) {
                continue;
            }
            stack.push((child, depth + 1));
        }
    }
    // What: a directory one level below the bound that holds a lock file or a profile marker is a profile directory this walk
    // never entered, and the tree is answered as a folder it did not read.
    // Why: the tree would otherwise be judged on the leads of the profile directories it did find, and this one's files were never
    // weighed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const directory of atTheBound) { for (const child of directoriesRead(directory) ?? []) { if (holdsALock(child) || holdsAProfileMarker(child)) return { notRead: { folder: child, why: 'it is a profile directory deeper than the walk enters' } }; } }
    // ```
    for directory in at_the_bound {
        for child in directories_read(&directory)? {
            if has_a_lock_file(&child) || holds_a_profile_marker(&child) {
                return Err(NotRead {
                    folder: child.clone(),
                    why: format!(
                        "it is a profile directory deeper than the {PROFILE_DEPTH} levels this walk enters, so the files in it were never read"
                    ),
                });
            }
        }
    }
    found.sort();
    return Ok(found);
}

/// What:
/// `pub fn profile_without_a_lock_file(tree: &Path) -> Option<PathBuf>` is a profile directory of the tree that holds no Cargo lock
/// file,
/// and nothing when every one of them does.
/// Why:
/// Such a directory cannot be locked,
/// so no real pass removes the tree it belongs to,
/// and a dry run that listed the tree as one it would remove disagreed with every real pass
/// (Low 1 of the alpha.22 read).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const profileWithoutALockFile = (tree: string): string | undefined => profileDirsOf(tree).find((profile) => !hasALockFile(profile));
/// ```
pub fn profile_without_a_lock_file(tree: &Path) -> Option<PathBuf> {
    return profile_dirs_of(tree)
        .into_iter()
        .find(|profile| return !has_a_lock_file(profile));
}

/// What:
/// `fn has_a_lock_file(directory: &Path) -> bool` says whether a directory holds one of Cargo's build lock files.
/// Why:
/// It is what makes a directory a profile directory,
/// and the walk reads it in one place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const hasALockFile = (directory: string): boolean => LOCK_FILE_NAMES.some((name) => existsSync(join(directory, name)));
/// ```
fn has_a_lock_file(directory: &Path) -> bool {
    for lock_name in LOCK_FILE_NAMES {
        if directory.join(lock_name).exists() {
            return true;
        }
    }
    return false;
}

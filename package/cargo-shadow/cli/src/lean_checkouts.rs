//! What:
//! The checkouts of one repository:
//! the main checkout and every registered worktree that still exists,
//! found from the files of the Git directory alone (no Git is started).
//! Why:
//! The tools that decide what is still wanted (a toolchain a lock pins,
//! a worktree whose build tree must stay) need every checkout,
//! and starting Git for it would add a process to a tool that must stay cheap.
//! A worktree's `.git` file names its own directory under `<common>/worktrees/`,
//! which holds `commondir`;
//! each registered worktree has `<common>/worktrees/<name>/gitdir` naming its `.git` file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function listCheckouts(start: string, mounts: MountTable): string[]
//! ```

/// The mounts the run read after correcting its record,
/// and the answers a path's absence has.
use crate::lean_mounts::{
    Absence,
    MountTable,
};
/// The open that never waits and refuses what is not a regular file.
use crate::lean_text::read_regular_text;
/// Files and paths.
use std::{
    fs,
    path::{
        Path,
        PathBuf,
    },
};

/// What:
/// `pub fn common_git_directory(checkout: &Path) -> Option<PathBuf>` is the Git directory all checkouts of the repository share.
/// Why:
/// The main checkout's `.git` directory holds the list of worktrees.
/// The three records it reads are names in a checkout rather than names this tool writes,
/// so each is opened by the rule that never waits:
/// a pipe at one of them would hold the whole run before any deadline exists to cut it with.
/// A record that cannot be read that way answers what an absent one answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function commonGitDirectory(checkout: string): string | undefined
/// ```
pub fn common_git_directory(checkout: &Path) -> Option<PathBuf> {
    let dot_git: PathBuf = checkout.join(".git");
    if dot_git.is_dir() {
        return Some(dot_git);
    }
    let text: String = read_regular_text(&dot_git).ok()?;
    let own: PathBuf = PathBuf::from(text.trim().strip_prefix("gitdir:")?.trim());
    let own_absolute: PathBuf = if own.is_absolute() {
        own
    } else {
        checkout.join(own)
    };
    let common_text: String = read_regular_text(&own_absolute.join("commondir")).ok()?;
    let common: PathBuf = PathBuf::from(common_text.trim());
    let joined: PathBuf = if common.is_absolute() {
        common
    } else {
        own_absolute.join(common)
    };
    return fs::canonicalize(joined).ok();
}

/// What:
/// `pub fn list_checkouts(start: &Path, mounts: &MountTable) -> Vec<PathBuf>` lists the main checkout and every registered worktree whose directory is
/// there or may be on a file system that is not mounted.
/// Why:
/// A registered worktree whose directory is gone is not a checkout,
/// and one whose directory is not there because its file system is not mounted is:
/// its absence is not confirmed,
/// so its pin files are read as files whose content the pass could not see rather than as files that pin nothing.
/// This is the first path a run judges,
/// so it takes the `mounts` to judge by:
/// a run has them only after it corrected its mount record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function listCheckouts(start: string, mounts: MountTable): string[]
/// ```
pub fn list_checkouts(
    start: &Path,
    mounts: &MountTable,
) -> Vec<PathBuf> {
    let mut checkouts: Vec<PathBuf> = Vec::new();
    let Some(common) = common_git_directory(start) else {
        return checkouts;
    };
    if let Some(main) = common.parent()
        && mounts.absence_of(main) != Absence::Gone
    {
        checkouts.push(main.to_path_buf());
    }
    let Ok(entries) = fs::read_dir(common.join("worktrees")) else {
        return checkouts;
    };
    for entry in entries.flatten() {
        let Ok(text) = read_regular_text(&entry.path().join("gitdir")) else {
            continue;
        };
        let dot_git: PathBuf = PathBuf::from(text.trim());
        if let Some(worktree) = dot_git.parent()
            && mounts.absence_of(worktree) != Absence::Gone
        {
            // What: `absence_of(worktree) != Absence::Gone` keeps a registered worktree whose folder is there and one whose absence is not
            // confirmed, and leaves out the registration of a folder that is gone.
            // Why: a worktree on a file system that is not mounted answers `NotFound` for its folder and for every pin file in it,
            // so leaving it out of the list read its lock as absent and retired the nightly it pins
            // (Medium 2 of the second-pass read of `0.1.5-alpha.25`).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (dotGit) { const worktree = dirname(dotGit); if (mounts.absenceOf(worktree).kind !== 'gone') checkouts.push(worktree); }
            // ```
            checkouts.push(worktree.to_path_buf());
        }
    }
    checkouts.sort();
    return checkouts;
}

/// What:
/// `pub fn registered_checkouts(start: &Path) -> Vec<PathBuf>` is the path of every registered worktree of the
/// repository holding `start`,
/// whether or not anything is there now.
/// Why:
/// The name of a build folder is computed from the path a worktree had,
/// and the registration of a worktree removed by hand still says it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function registeredCheckouts(start: string): string[]
/// ```
pub fn registered_checkouts(start: &Path) -> Vec<PathBuf> {
    let mut checkouts: Vec<PathBuf> = Vec::new();
    // `let .. else`: outside a repository nothing is registered.
    let Some(common) = common_git_directory(start) else {
        return checkouts;
    };
    let Ok(entries) = fs::read_dir(common.join("worktrees")) else {
        return checkouts;
    };
    // `flatten()` skips the entries that could not be read.
    for entry in entries.flatten() {
        // What: `gitdir` holds the path of the worktree's `.git` file; its parent is the worktree.
        // Why: no other record names the worktree's folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const worktree = dirname(tryRead(join(entry, 'gitdir'))?.trim())
        // ```
        if let Ok(text) = read_regular_text(&entry.path().join("gitdir"))
            && let Some(worktree) = Path::new(text.trim()).parent()
        {
            checkouts.push(worktree.to_path_buf());
        }
    }
    return checkouts;
}

/// What:
/// `pub fn checkout_above(folder: &Path) -> Option<PathBuf>` is the nearest folder at or above `folder` that holds
/// a `.git` entry,
/// a directory or a worktree's file,
/// and nothing when no folder above does.
/// Why:
/// A workspace of any repository belongs to the checkout it was built in,
/// and only that checkout going takes its build folder early.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function checkoutAbove(folder: string): string | undefined
/// ```
pub fn checkout_above(folder: &Path) -> Option<PathBuf> {
    // `ancestors()` answers the folder itself and then each folder above it.
    for above in folder.ancestors() {
        // What: `symlink_metadata` asks for the entry itself, following no link; `is_ok()` is true when there is one.
        // Why: the entry's being there is all that is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (lstatSync(join(above, '.git'), { throwIfNoEntry: false })) return above
        // ```
        if fs::symlink_metadata(above.join(".git")).is_ok() {
            // `Some(..)` is the filled case of `Option`.
            return Some(above.to_path_buf());
        }
    }
    // `None` is the empty case.
    return None;
}

/// What:
/// `pub fn main_checkout(start: &Path) -> Option<PathBuf>` is the main checkout of the repository that holds `start`.
/// Why:
/// The timer's working directory and the source scan for named images are the main checkout's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function mainCheckout(start: string): string | undefined
/// ```
pub fn main_checkout(start: &Path) -> Option<PathBuf> {
    return common_git_directory(start)?.parent().map(Path::to_path_buf);
}

/// The tests of the checkout listing.
/// `#[path]` keeps its file beside this one and named for what it holds,
/// so each module declares its own controls and the crate root's list stays a list of subjects.
#[cfg(test)]
#[path = "lean_checkouts_tests.rs"]
mod lean_checkouts_tests;

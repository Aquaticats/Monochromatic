//! What:
//!  The questions a cleaning pass asks about one journal folder and its worktree:
//!  whether the Git directory is there,
//!  whether anything in the folder was written lately,
//!  what the folder holds,
//!  and whether it is still unused just before and after it goes.
//! Why:
//!  A folder whose Git directory is missing without proof may be a repository on a drive that comes back,
//!  so it is asked more than one that is proven gone.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const quiet = isQuiet(journal, listed, ADay, now);
//! const unused = isStillUnused({ runtimeDir, instance, expected: { missing: gitDir } });
//! ```

/// What:
///  Import the ending of a conclusion copy's name.
/// Why:
///   A folder that holds such a copy may owe a cleanup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONCLUSION_COPY_EXTENSION } from '../landing_commits/service_journal_file_names';
/// ```
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::CONCLUSION_COPY_EXTENSION;
/// What:
///  Import the proof that a worktree is gone.
/// Why:
///   It is asked again just before a proven folder goes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { worktreeIsGone } from '../finding/service_unit_folders';
/// ```
use crate::pushing_after_a_commit_and_pushing_by_hand::finding_which_worktree_each_commit_service_instance_belongs_to::service_unit_folders_and_the_worktree_of_an_instance::worktree_is_gone_with_place;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::reaching_the_service_of_a_worktree::service_files_of_a_stopped_instance_note_beside_socket::place_recorded_beside_socket;
/// What:
///  Import the question whether a service of an instance runs or is arriving.
/// Why:
///   Its folder is its own while it does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { aServiceIsThere } from '../what_the_commit_service_keeps/service_is_gone_after_a_stop';
/// ```
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_is_gone_after_a_stop::a_service_is_there;
/// What:
///  Import Rust's borrowed and owned path types.
/// Why:
///   Folders are lent in and paths are built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { join } from 'node:path';
/// ```
use std::path::{
    Path,
    PathBuf,
};
/// What:
///  Import a length of time and a moment of the wall clock.
/// Why:
///   A folder is quiet when nothing in it was written for that long.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: numbers of milliseconds and Date.
/// ```
use std::time::{
    Duration,
    SystemTime,
};

/// What:
///  What the pass found about the worktree of a folder that it may remove.
///  `enum` is one of several named cases,
///  and two of them carry the Git directory.
///  `<'a>` says the value only borrows,
///  and cannot outlive what it borrows from.
/// Why:
///   What has to stay true until the folder is gone differs between them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Expected = { provenGone: string } | { missing: string } | 'unmapped';
/// ```
pub(crate) enum Expected<'a> {
    /// The Git directory is missing and the repository is proven gone.
    ProvenGone(&'a Path),
    /// The Git directory is missing and nothing proves it deleted.
    Missing(&'a Path),
    /// Nothing maps the folder to a worktree.
    Unmapped,
}

/// What:
///  What the removal asks about before and after it takes a folder.
/// Why:
///   The removal takes a named function and one value,
///  and this is the value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Owner = { runtimeDir: string; instance: string; expected: Expected };
/// ```
pub(crate) struct Owner<'a> {
    /// The folder of the session's runtime files.
    pub(crate) runtime_dir: &'a Path,
    /// The instance the folder is named by.
    pub(crate) instance: &'a str,
    /// What was found about its worktree.
    pub(crate) expected: Expected<'a>,
}

/// What:
///  Whether there is nothing at a path at all.
///  `matches!` with a condition is true only for the error "no such file".
/// Why:
///   Any other error,
///  such as a mount that does not answer,
///  leaves the path possibly there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isMissing = (path: string): boolean => { try { lstatSync(path); return false; } catch (e) { return e.code === 'ENOENT'; } };
/// ```
pub(crate) fn is_missing(path: &Path) -> bool {
    return matches!(std::fs::symlink_metadata(path), Err(error) if error.kind() == std::io::ErrorKind::NotFound);
}

/// What:
///  Whether no service of the instance is there and what was found about its worktree still holds.
/// Why:
///   A service or a worktree that came back is somebody using the folder again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isStillUnused(owner: Owner): boolean
/// ```
pub(crate) fn is_still_unused(owner: &Owner<'_>) -> bool {
    if a_service_is_there(owner.runtime_dir, owner.instance) {
        return false;
    }
    // `match` takes the case apart and names the path it carries.
    return match owner.expected {
        Expected::ProvenGone(git_dir) => {
            let place = place_recorded_beside_socket(owner.runtime_dir, owner.instance);
            worktree_is_gone_with_place(git_dir, place.as_ref())
        }
        Expected::Missing(git_dir) => is_missing(git_dir),
        Expected::Unmapped => true,
    };
}

/// What:
///  Whether neither the folder nor any listed entry of it was written for a length of time.
///  `&[PathBuf]` is a borrowed view of a list of owned paths.
/// Why:
///   A folder that was just written may be one a service uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isQuiet = (journal: string, listed: string[], quiet: number, now: number): boolean =>
///   [journal, ...listed].every((p) => now - lstatSync(p).mtimeMs >= quiet);
/// ```
pub(crate) fn is_quiet(
    journal: &Path,
    listed: &[PathBuf],
    quiet: Duration,
    now: SystemTime,
) -> bool {
    if !was_written_before(journal, quiet, now) {
        return false;
    }
    for path in listed {
        if !was_written_before(path.as_path(), quiet, now) {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether one entry was last written at least that long ago.
/// Why:
///   An entry whose time cannot be read,
///  or lies in the future,
///  is taken as written just now.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const wasWrittenBefore = (path: string, quiet: number, now: number): boolean => now - lstatSync(path).mtimeMs >= quiet;
/// ```
fn was_written_before(
    path: &Path,
    quiet: Duration,
    now: SystemTime,
) -> bool {
    // `let ... else` leaves at once when the look did not work.
    let Ok(found) = std::fs::symlink_metadata(path) else {
        return false;
    };
    let Ok(modified) = found.modified() else {
        return false;
    };
    // `duration_since` answers an error for a time in the future.
    return match now.duration_since(modified) {
        Ok(age) => age >= quiet,
        Err(_in_the_future) => false,
    };
}

/// What:
///  Whether every listed entry is a directory with nothing listed inside it.
/// Why:
///   Such a folder holds nothing to lose.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsOnlyEmptyFolders = (listed: string[]): boolean => listed.every((p) => isDirectory(p) && !listed.some((q) => dirname(q) === p));
/// ```
pub(crate) fn holds_only_empty_folders(listed: &[PathBuf]) -> bool {
    for path in listed {
        if !path.is_dir() || holds_a_listed_entry(path.as_path(), listed) {
            return false;
        }
    }
    return true;
}

/// What:
///  Whether one of the listed entries is directly inside a folder.
/// Why:
///   A folder that holds an entry is not an empty one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAListedEntry = (folder: string, listed: string[]): boolean => listed.some((p) => dirname(p) === folder);
/// ```
fn holds_a_listed_entry(
    folder: &Path,
    listed: &[PathBuf],
) -> bool {
    for other in listed {
        // `Some(folder)` is the present case of `Option`, which `parent()` answers.
        if other.parent() == Some(folder) {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether one of the listed entries is a file.
/// Why:
///   A folder that maps to no worktree and holds a record is said once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const holdsAFile = (listed: string[]): boolean => listed.some((p) => statSync(p).isFile());
/// ```
pub(crate) fn holds_a_file(listed: &[PathBuf]) -> bool {
    for path in listed {
        if path.is_file() {
            return true;
        }
    }
    return false;
}

/// What:
///  The first listed entry that is named as a batch's conclusion copy,
///  and `None` when there is none.
///  `Option<&PathBuf>` is a borrowed path or nothing.
/// Why:
///   Where the worktree may come back,
///  the cleanup the copy is for may not be done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const conclusionCopyAmong = (listed: string[]): string | undefined => listed.find((p) => p.endsWith('.cleanup'));
/// ```
pub(crate) fn conclusion_copy_among(listed: &[PathBuf]) -> Option<&PathBuf> {
    for path in listed {
        // `extension()` answers an `Option`, so the ending is compared as `Some` of it.
        if path.extension() == Some(std::ffi::OsStr::new(CONCLUSION_COPY_EXTENSION)) {
            // `Some(path)`: found.
            return Some(path);
        }
    }
    // `None`: no copy, and no `;`, so it is the return value.
    return None;
}

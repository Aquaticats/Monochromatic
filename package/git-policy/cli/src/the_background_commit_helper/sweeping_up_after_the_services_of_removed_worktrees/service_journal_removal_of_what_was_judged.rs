//! What:
//!  The removal of a journal folder that takes only the entries a caller listed before judging them.
//! Why:
//!  A service of a new worktree at the same path may write into the folder between the judgment and the removal.
//!  Removing the whole tree would take that record with it.
//!  Removing only what was listed leaves it,
//!  and the folder with it,
//!  because the operating system removes a directory only while it is empty.
//!  No lock is taken.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const listed = listedIn(journal);
//! if (nothingOwed(journal)) removeWhatWasListed(journal, listed, stillUnused);
//! ```

/// What:
///  Import the function that makes a folder only this account may read,
///  with its missing parents.
/// Why:
///   A folder taken just as a service arrived is made again the way every journal folder is made.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { mkdirSync } from 'node:fs'; // mkdirSync(path, { recursive: true, mode: 0o700 })
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::create_private_directory_all;
/// What:
///  Import the function that removes a whole directory tree.
/// Why:
///   A batch's copy of a conclusion state is a small tree of its own that no service writes into again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rmSync } from 'node:fs'; // rmSync(path, { recursive: true })
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_record_or_folder_the_account_alone_may_read_and_write::remove_tree;
/// What:
///  Import the ending of a conclusion copy's name.
/// Why:
///   It tells the one kind of folder that goes with everything in it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CONCLUSION_COPY_EXTENSION } from '../landing_commits/service_journal_file_names';
/// ```
use crate::the_background_commit_helper::landing_commits::service_journal_file_names::CONCLUSION_COPY_EXTENSION;
/// What:
///  Import Rust's two path types:
///  `Path` is a borrowed view of a path and `PathBuf` is a path that owns its bytes.
/// Why:
///   The listing is kept,
///  so it owns its paths,
///  and the folder is only lent in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a path is a string.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  `fn listed_in(journal: &Path) -> Result<Vec<PathBuf>, String>` lists every entry of the folder,
///  and every entry of the folders in it,
///  except what lies inside a conclusion copy.
///  `Result` is either the list or a sentence saying what could not be read.
/// Why:
///   The list is taken before the folder is judged,
///  so a record written after it is never removed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function listedIn(journal: string): string[] // throws when a folder cannot be listed
/// ```
pub(crate) fn listed_in(journal: &Path) -> Result<Vec<PathBuf>, String> {
    // `Vec::new()` is an empty growable list; `mut` says it is changed later.
    let mut listed: Vec<PathBuf> = Vec::new();
    // A journal is two levels deep, so the folders found are kept in a list of their own instead of calling this again.
    let mut folders: Vec<PathBuf> = vec![journal.to_path_buf()];
    // What: `while let Some(folder) = folders.pop()` takes the last folder off the list until none is left.
    // Why:  Every folder is listed once without the function calling itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let folder = folders.pop(); folder !== undefined; folder = folders.pop()) {}
    // ```
    while let Some(folder) = folders.pop() {
        // `match` handles both outcomes: the listing, or a sentence naming the folder that refused it.
        let entries = match std::fs::read_dir(folder.as_path()) {
            Ok(entries) => entries,
            Err(error) => return Err(format!("{} could not be listed ({error})", folder.display())),
        };
        for entry in entries {
            // `?` returns the error to the caller at once; `map_err` first turns it into the sentence this function answers.
            let found = entry.map_err(|error| return format!("{} could not be listed ({error})", folder.display()))?;
            let path: PathBuf = found.path();
            let is_folder: bool = found
                .file_type()
                .map_err(|error| return format!("{} could not be read ({error})", path.display()))?
                .is_dir();
            if is_folder && !is_a_copy(path.as_path()) {
                // `.clone()` makes a second owned path: one goes to the folders to list, one to the answer.
                folders.push(path.clone());
            }
            listed.push(path);
        }
    }
    // `Ok(...)` is the success variant of `Result`; no `;`, so it is the return value.
    return Ok(listed);
}

/// What:
///  Whether a path is named as a batch's conclusion copy,
///  `<batch>.cleanup`.
/// Why:
///   Such a folder is removed with its contents.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isACopy = (path: string): boolean => path.endsWith('.cleanup');
/// ```
fn is_a_copy(path: &Path) -> bool {
    // `extension()` answers `Option` (a value or `None`); `is_some_and` is true only for a value that passes the test.
    return path.extension().is_some_and(|extension| return extension == CONCLUSION_COPY_EXTENSION);
}

/// What:
///  The batch number a file name starts with,
///  and `0` for a name that is no number.
///  `u64` is an unsigned 64-bit integer (siblings `u32`,
///  `i64`,
///  `usize`),
///  which is the type batch numbers have.
/// Why:
///   Records are removed oldest first,
///  so the highest number stays until the last and a service that starts meanwhile numbers above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const batchNumber = (path: string): number => Number.parseInt(basename(path), 10) || 0;
/// ```
fn batch_number(path: &Path) -> u64 {
    // `and_then` runs the next step only when the one before found a value; `unwrap_or(0)` gives `0` otherwise.
    return path
        .file_stem()
        .and_then(std::ffi::OsStr::to_str)
        .and_then(|stem| return stem.parse::<u64>().ok())
        .unwrap_or(0);
}

/// What:
///  Removes the listed entries and then the folder,
///  and answers `true` when the folder is gone.
///  `still_unused: &dyn Fn() -> bool` is a borrowed function of any kind that answers a boolean.
///  It is asked before anything goes and again once the folder is gone.
/// Why:
///   A service that arrived in between finds its folder:
///  an entry it wrote keeps the folder,
///  and a folder removed just as it arrived is made again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeWhatWasListed(journal: string, listed: string[], stillUnused: () => boolean): boolean
/// ```
pub(crate) fn remove_what_was_listed(
    journal: &Path,
    listed: &[PathBuf],
    still_unused: &dyn Fn() -> bool,
) -> Result<bool, String> {
    if !still_unused() {
        return Ok(false);
    }
    // `to_vec()` copies the borrowed list into an owned one, which can be sorted.
    let mut ordered: Vec<PathBuf> = listed.to_vec();
    // `sort_by_key(batch_number)` sorts ascending by the number each path starts with.
    ordered.sort_by_key(|path| return batch_number(path.as_path()));
    let mut folders: Vec<&PathBuf> = Vec::new();
    for path in &ordered {
        // `symlink_metadata` looks at the entry itself and never follows a link out of the folder.
        let Ok(found) = std::fs::symlink_metadata(path) else {
            continue;
        };
        if !found.is_dir() {
            gone_or_said(std::fs::remove_file(path), path)?;
        } else if is_a_copy(path) {
            gone_or_said(remove_tree(path), path)?;
        } else {
            folders.push(path);
        }
    }
    // What: The longest path first, so a folder inside another goes before it.
    // Why:  Only an empty directory can be removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folders.sort((a, b) => b.length - a.length);
    // ```
    folders.sort_by_key(|path| return std::cmp::Reverse(path.as_os_str().len()));
    for folder in folders {
        if !empty_folder_removed(folder)? {
            return Ok(false);
        }
    }
    if !empty_folder_removed(journal)? {
        return Ok(false);
    }
    if !still_unused() {
        create_private_directory_all(journal)
            .map_err(|error| return format!("{} could not be made again ({error})", journal.display()))?;
        return Ok(false);
    }
    return Ok(true);
}

/// What:
///  Turns the outcome of one removal into nothing,
///  or into the sentence that says what could not be removed.
///  `Result<(), String>`:
///  `()` is the empty value,
///  as `void`.
/// Why:
///   An entry somebody else removed first is already as wanted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function goneOrSaid(remove: () => void, path: string): void // throws unless the entry is already gone
/// ```
fn gone_or_said(
    outcome: std::io::Result<()>,
    path: &Path,
) -> Result<(), String> {
    return match outcome {
        // `Err(error) if ...` is a match arm with a condition: it applies only to the error "no such file".
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => {
            // `Err(...)` is the failure variant of `Result`.
            Err(format!("{} could not be removed ({error})", path.display()))
        }
        _ => Ok(()),
    };
}

/// What:
///  Removes a directory only while it is empty,
///  and answers `false` when something is in it.
/// Why:
///   The operating system's refusal is what keeps a record written after the listing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function emptyFolderRemoved(folder: string): boolean // rmdirSync; false on ENOTEMPTY
/// ```
fn empty_folder_removed(folder: &Path) -> Result<bool, String> {
    return match std::fs::remove_dir(folder) {
        Err(error) if error.kind() == std::io::ErrorKind::DirectoryNotEmpty => Ok(false),
        outcome => gone_or_said(outcome, folder).map(|()| return true),
    };
}

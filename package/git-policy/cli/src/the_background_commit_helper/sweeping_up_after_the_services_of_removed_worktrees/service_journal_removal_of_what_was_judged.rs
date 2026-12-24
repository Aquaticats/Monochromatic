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
            Err(error) => {
                return Err(format!(
                    "{} could not be listed ({error})",
                    folder.display()
                ));
            }
        };
        for entry in entries {
            let found = match entry {
                Ok(found) => found,
                Err(error) => {
                    return Err(format!(
                        "{} could not be listed ({error})",
                        folder.display()
                    ));
                }
            };
            let path: PathBuf = found.path();
            let is_folder: bool = match found.file_type() {
                Ok(kind) => kind.is_dir(),
                Err(error) => {
                    return Err(format!("{} could not be read ({error})", path.display()));
                }
            };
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
    // `extension()` answers `Option` (a value or `None`), so the ending is compared as `Some` of it.
    return path.extension() == Some(std::ffi::OsStr::new(CONCLUSION_COPY_EXTENSION));
}

/// What:
///  The batch number a file name starts with,
///  and `0` for a name that is no number.
///  `u64` is an unsigned 64-bit integer (siblings `u32`,
///  `i64`,
///  `usize`),
///  which is the type batch numbers have.
///  `&&Path` is a borrow of the borrowed path a list holds.
/// Why:
///   Records are removed oldest first,
///  so the highest number stays until the last and a service that starts meanwhile numbers above it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const batchNumber = (path: string): number => Number.parseInt(basename(path), 10) || 0;
/// ```
fn batch_number(path: &&Path) -> u64 {
    // `let ... else` leaves with 0 when there is no name or it is not text.
    let Some(stem) = path.file_stem().and_then(std::ffi::OsStr::to_str) else {
        return 0;
    };
    // `parse` answers an error for text that is no number, which counts as 0.
    return stem.parse::<u64>().unwrap_or(0);
}

/// What:
///  The key that sorts the longest path first.
///  `Reverse` turns an order around.
/// Why:
///   A folder inside another has the longer path and has to go first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const longestFirst = (a: string, b: string): number => b.length - a.length;
/// ```
fn longest_first(path: &&Path) -> std::cmp::Reverse<usize> {
    return std::cmp::Reverse(path.as_os_str().len());
}

/// What:
///  Removes the listed entries and then the folder,
///  and answers `true` when the folder is gone.
///  `<S>` is a type the caller chooses,
///  and `still_unused: fn(&S) -> bool` is a named function that answers a boolean about a value of it.
///  It is asked before anything goes and again once the folder is gone.
/// Why:
///   A service that arrived in between finds its folder:
///  an entry it wrote keeps the folder,
///  and a folder removed just as it arrived is made again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeWhatWasListed<S>(journal: string, listed: string[], about: S, stillUnused: (about: S) => boolean): boolean
/// ```
pub(crate) fn remove_what_was_listed<S>(
    journal: &Path,
    listed: &[PathBuf],
    about: &S,
    still_unused: fn(&S) -> bool,
) -> Result<bool, String> {
    if !still_unused(about) {
        return Ok(false);
    }
    // `iter().map(...)` borrows each listed path as a `&Path`, and `collect()` gathers them into a list that can be sorted.
    let mut ordered: Vec<&Path> = listed.iter().map(PathBuf::as_path).collect();
    // `sort_by_key(batch_number)` sorts ascending by the number each path starts with.
    ordered.sort_by_key(batch_number);
    let mut folders: Vec<&Path> = Vec::new();
    for path in ordered {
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
    folders.sort_by_key(longest_first);
    for folder in folders {
        if !empty_folder_removed(folder)? {
            return Ok(false);
        }
    }
    if !empty_folder_removed(journal)? {
        return Ok(false);
    }
    if !still_unused(about) {
        if let Err(error) = create_private_directory_all(journal) {
            return Err(format!(
                "{} could not be made again ({error})",
                journal.display()
            ));
        }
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
        outcome => match gone_or_said(outcome, folder) {
            Ok(()) => Ok(true),
            Err(reason) => Err(reason),
        },
    };
}

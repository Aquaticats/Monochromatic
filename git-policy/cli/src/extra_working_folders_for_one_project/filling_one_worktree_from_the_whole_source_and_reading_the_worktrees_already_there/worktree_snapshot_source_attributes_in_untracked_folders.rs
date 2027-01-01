//! What:
//!  Whether a folder Git lists as wholly untracked may hold a `.gitattributes` file.
//! Why:
//!  `git status` names such a folder and none of the files below it,
//!  and the restore of a dirty source refuses an untracked `.gitattributes` wherever it stands.
//!  This search looks for the name on the disk,
//!  so Git is started again only where such a file stands or the search could not tell.
//!  It knows no ignore rule:
//!  a file it finds below an ignored folder costs that one Git start,
//!  and Git's answer decides.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! if (anUntrackedFolderMayHoldAnAttributesFile(root, untracked, limit)) askGit();
//! ```

/// Import the tag of the lines this file writes for debugging.
/// What:
///     `debug` is this program's own function for a line that is written only when debugging is switched on.
/// Why:
///     A search that could not tell starts Git instead,
///     and the line says which folder and why.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { debug } from '../lines_printed_for_the_person/debug_and_warning_lines';
/// ```
use crate::waits_logs_names_and_checksums_used_everywhere::lines_printed_for_the_person::debug_and_warning_lines_on_standard_error::debug;
/// Import the borrowed operating-system string.
/// What:
///     `OsStr` is a borrowed piece of text in whatever bytes the operating system allows,
///     where `str` must be valid UTF-8.
/// Why:
///     A folder name Git printed may hold any byte but NUL.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: a `Buffer` holds any byte.
/// ```
use std::ffi::OsStr;
/// Import the Unix view of an operating-system string.
/// What:
///     `OsStrExt` adds `from_bytes` to `OsStr` on Unix,
///     where a path is a plain run of bytes.
/// Why:
///     Git's `-z` output is bytes,
///     and each folder name is joined to the root as it stands.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: `path.join(root, name)`.
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import the borrowed path.
/// What:
///     `Path` is a borrowed filesystem path;
///     its owned sibling is `PathBuf`.
/// Why:
///     The caller keeps the root,
///     and the search only reads it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::Path;
/// Import the owned path.
/// What:
///     `PathBuf` is a filesystem path this code owns and may keep in a list;
///     its borrowed sibling is `Path`.
/// Why:
///     The folders still to be read are kept in a list after the entry that named each is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import path from 'node:path';
/// ```
use std::path::PathBuf;

/// What:
///  The most folder entries one search reads before it leaves the question to Git.
///  `usize` is the unsigned integer a count of things in memory has (not `u32` or `u64`).
/// Why:
///  A wholly untracked folder can hold an ignored tree of any size,
///  which Git's listing skips and this search cannot.
///  One `git ls-files --others` of this repository's main checkout visited 66,813 paths in 10,223 folders
///  (`GIT_TRACE2_EVENT`,
///  `read_directory`,
///  2026-12-25),
///  so a search past that many entries would read more than the listing it is there to save.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED = 66_813;
/// ```
pub(super) const ENTRIES_SEARCHED_BEFORE_GIT_IS_ASKED: usize = 66_813;

/// What:
///  Whether an entry named `.gitattributes` may stand below one of the wholly untracked folders.
///  `untracked` is the list of names Git prints,
///  where a folder's name ends in `/`;
///  `&[Vec<u8>]` borrows a list of byte strings.
///  `false` says that every folder was read to its end and none holds the name.
/// Why:
///  `true` means Git has to be asked:
///  a file of that name stands there,
///  or a folder could not be read,
///  or there was more to read than `limit`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function anUntrackedFolderMayHoldAnAttributesFile(root: string, untracked: Buffer[], limit: number): boolean;
/// ```
pub(super) fn an_untracked_folder_may_hold_an_attributes_file(
    root: &Path,
    untracked: &[Vec<u8>],
    limit: usize,
) -> bool {
    // What: `Vec<PathBuf>` is a growable list of owned paths (not the fixed `[PathBuf; N]`), used as a stack.
    // Why:  folders inside folders are read in one loop, without a function that calls itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pending: string[] = untracked.filter((name) => name.endsWith('/')).map((name) => path.join(root, name));
    // ```
    let mut pending: Vec<PathBuf> = Vec::new();
    for name in untracked {
        // What: `b"/"` is the one byte `/` as a byte string.
        // Why:  Git ends a folder's name with it; a name without it is a file, which the caller judges by its name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (name.endsWith('/')) pending.push(path.join(root, name));
        // ```
        if name.ends_with(b"/") {
            // What: `OsStr::from_bytes(name)` views the bytes as a path name without copying them; `join` makes a new path.
            // Why:  Git printed the name from the top of the worktree.
            pending.push(root.join(OsStr::from_bytes(name)));
        }
    }
    let mut read: usize = 0;
    // What: `while let Some(folder) = pending.pop()` takes the last folder off the list for as long as there is one.
    // Why:  a folder found while reading is pushed onto the same list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let folder = pending.pop(); folder !== undefined; folder = pending.pop()) {}
    // ```
    while let Some(folder) = pending.pop() {
        // What: `match` takes the `Result` apart: `Ok` holds the folder's entries, `Err` says why it cannot be read.
        // Why:  a folder that cannot be read proves nothing, so Git is asked.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let entries; try { entries = opendirSync(folder); } catch (error) { debug(error); return true; }
        // ```
        let entries: std::fs::ReadDir = match std::fs::read_dir(folder.as_path()) {
            Ok(entries) => entries,
            Err(error) => return could_not_tell(folder.as_path(), &error),
        };
        for listed in entries {
            // What: each entry is a `Result` of its own, taken apart the same way.
            let entry: std::fs::DirEntry = match listed {
                Ok(entry) => entry,
                Err(error) => return could_not_tell(folder.as_path(), &error),
            };
            read += 1;
            if read > limit {
                debug(
                    "untrackedAttributes",
                    format!("Git is asked: the untracked folders hold more than {limit} entries")
                        .as_str(),
                );
                return true;
            }
            // What: `file_name()` is an owned `OsString`, the last part of the entry's path.
            // Why:  the name decides everything below.
            let name: std::ffi::OsString = entry.file_name();
            if name == ".gitattributes" {
                return true;
            }
            // What: `continue` goes on with the next entry.
            // Why:  Git lists nothing inside a `.git` folder, so nothing there can be in its answer.
            if name == ".git" {
                continue;
            }
            // What: `file_type()` says what the entry itself is; a symbolic link is a link, never its target.
            // Why:  Git does not follow a link into a folder, so neither does this search.
            match entry.file_type() {
                Ok(kind) if kind.is_dir() => pending.push(entry.path()),
                Ok(_) => {}
                Err(error) => return could_not_tell(folder.as_path(), &error),
            }
        }
    }
    // What: a `bool` returned after the loop.
    // Why:  every folder was read to its end and the name was met nowhere.
    return false;
}

/// What:
///  Write down why a folder could not be searched,
///  and answer that Git has to be asked.
///  `&std::io::Error` borrows the error the operating system gave.
/// Why:
///  Each of the three reads of the search fails the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const couldNotTell = (folder: string, error: Error) => { debug(folder, error); return true; };
/// ```
fn could_not_tell(
    folder: &Path,
    error: &std::io::Error,
) -> bool {
    // What: `{folder:?}` writes the path quoted, with control characters as escapes.
    // Why:  a folder's name is another program's choice and must not start a line of its own.
    debug(
        "untrackedAttributes",
        format!("Git is asked: {folder:?} could not be searched ({error})").as_str(),
    );
    return true;
}

/// Controls for the search.
#[cfg(test)]
#[path = "worktree_snapshot_source_attributes_in_untracked_folders_tests.rs"]
mod tests;

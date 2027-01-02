//! What:
//!  The removal of the untracked paths a stage's question already named,
//! without a second tree walk by Git:
//! a file or link goes,
//! a folder loses every path no ignore rule covers and stays when an ignored path or a nested repository is below it.
//! Why:
//!  The untracked listing the restore asked before this step already names every untracked path,
//! and Git's own `clean` walks the whole tree again to find the same names.
//!  The removal walks only the named folders,
//! skips the ignored paths the status named,
//! and keeps every folder that holds a `.git` entry,
//!  as Git's clean does.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const removed = removeUntrackedPaths(stage, questions.untracked, questions.ignored);
//! ```

/// Import the chain of held directories,
/// so every folder is reached through its parent's descriptor.
/// What:
///     `DirectoryChain` holds the directories opened along one path and shares them between paths.
/// Why:
///     No path is resolved by name again between a look and a removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { DirectoryChain } from './fsBeneathDirectoryChain';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_directory_chain::DirectoryChain;
/// Import the calls that examine an entry and remove one from a held folder.
/// What:
///     `entry_metadata_at` reads one entry's facts without following a link,
/// `remove_at` unlinks one entry without following a link.
/// Why:
///     Both name one component of an open folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { entryMetadataAt, removeAt } from './fsBeneathEntries';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::{
    entry_metadata_at,
    remove_at,
};
/// Import the check that a path is a plain sequence of names.
/// What:
///     `plain_components` splits a repository path into plain names,
/// refusing empty names,
/// `.` and `..`.
/// Why:
///     A path from Git's listing is still bytes and is checked before use.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { plainComponents } from './fsBeneathNames';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::plain_components;
/// Import the opening of the stage root.
/// What:
///     `open_root` opens an absolute folder without following a link at its own name.
/// Why:
///     Every removal below the stage starts from that held folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openRoot } from './fsBeneathOpen';
/// ```
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_open::open_root;
/// Import the listing of one held folder.
/// What:
///     `listed_names` returns the names in an open folder.
/// Why:
///     A folder's `.git` entry is found from the same listing the removal reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { listedNames } from './worktreeSnapshotPlaceholdersEntries';
/// ```
use crate::extra_working_folders_for_one_project::making_a_worktree_quickly::worktree_snapshot_placeholders_entries::listed_names;
/// Import the operating-system text type of one entry name.
/// What:
///     `OsStr` is a borrowed name made of bytes and not necessarily UTF-8.
///     Its sibling `OsString` is the owned form.
/// Why:
///     A file name is not guaranteed to be text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's string is UTF-8; raw names arrive as Buffer.
/// ```
use std::ffi::OsStr;
/// Import the owned file handle type.
/// What:
///     `File` is an open operating-system file or folder.
/// Why:
///     `open_root` answers one and the stage root stays held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { openSync } from 'node:fs';
/// ```
use std::fs::File;
/// Import the byte view of an operating-system name.
/// What:
///     `OsStrExt` adds `as_bytes` to `OsStr`.
/// Why:
///     A repository path is compared as bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// Buffer.from(name);
/// ```
use std::os::unix::ffi::OsStrExt;
/// Import the path types.
/// What:
///     `Path` is a borrowed path and `PathBuf` is not used here.
/// Why:
///     The stage is only referred to,
/// never stored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Node's path is a string.
/// ```
use std::path::Path;

/// What:
///  Whether `path` is one of the ignored paths a status named,
/// or lies below an ignored folder.
/// Why:
///  Git's clean leaves ignored files and folders alone,
/// and a wholly untracked folder the listing collapsed may hold some.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isIgnoredPath(path: Buffer, ignored: Buffer[]): boolean;
/// ```
fn is_ignored_path(
    path: &[u8],
    ignored: &[Vec<u8>],
) -> bool {
    for one in ignored {
        let folder: &[u8] = one.strip_suffix(b"/").unwrap_or(one.as_slice());
        if path == folder {
            return true;
        }
        if one.ends_with(b"/")
            && path.starts_with(folder)
            && path.get(folder.len()) == Some(&b'/')
        {
            return true;
        }
    }
    return false;
}

/// What:
///  Whether an error says a folder still holds something and so stays.
/// Why:
///  An ignored path or a nested repository that was kept makes the folder non-empty,
/// and neither is a refusal of the removal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const stillHolds = (error: Error) => error.code === 'ENOTEMPTY' || error.code === 'EEXIST';
/// ```
fn holds_something(error: &std::io::Error) -> bool {
    return error.raw_os_error() == Some(libc::ENOTEMPTY)
        || error.raw_os_error() == Some(libc::EEXIST);
}

/// What:
///  The text of one path for a refusal.
/// Why:
///  Diagnostics show a path even when it is not UTF-8.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.toString('utf8');
/// ```
fn shown(path: &[u8]) -> String {
    return String::from_utf8_lossy(path).into_owned();
}

/// What:
///  The names of `path` below the stage,
/// or the refusal that it is not a plain path.
/// Why:
///  Every lookup takes these names from the held folder above.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const names = plainComponents(path); // throws
/// ```
fn components_of(path: &[u8]) -> Result<Vec<std::ffi::OsString>, String> {
    return plain_components(Path::new(OsStr::from_bytes(path)))
        .map_err(|_unplanned| return format!("{} is not a plain path", shown(path)));
}

/// What:
///  Remove the folder `folder` and every untracked entry below it,
/// keeping ignored entries and any folder that holds a `.git` entry,
/// and answer how many entries were removed.
/// Why:
///  The untracked listing collapses a wholly untracked folder into its name,
/// so its untracked contents are removed by this walk and not by name from Git's output.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function remove_folder(chain: DirectoryChain, ignored: Buffer[], folder: Buffer): number;
/// ```
fn remove_folder(
    chain: &mut DirectoryChain<'_>,
    ignored: &[Vec<u8>],
    folder: &[u8],
) -> Result<usize, String> {
    let mut removed: usize = 0;
    // What: the stack holds a folder not yet entered, or one whose entries were handled and which may now be removed.
    // Why:  a work stack keeps depth off the call stack.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const stack: [Buffer, boolean][] = [[folder, false]];
    // ```
    let mut stack: Vec<(Vec<u8>, bool)> = vec![(folder.to_vec(), false)];
    while let Some((at, leaving)) = stack.pop() {
        let names = components_of(at.as_slice())?;
        if leaving {
            let Some((name, parents)) = names.split_last() else {
                continue;
            };
            let parent: &File = match chain.directory(parents) {
                Ok(found) => found,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(format!(
                        "{} cannot be reached without following a link ({error})",
                        shown(at.as_slice())
                    ));
                }
            };
            match remove_at(parent, name.as_os_str(), true) {
                Ok(()) => removed += 1,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) if holds_something(&error) => {}
                Err(error) => {
                    return Err(format!(
                        "{} could not be removed from the snapshot ({error})",
                        shown(at.as_slice())
                    ));
                }
            }
            continue;
        }
        let folder_handle: &File = match chain.directory(names.as_slice()) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{} cannot be reached without following a link ({error})",
                    shown(at.as_slice())
                ));
            }
        };
        let entries = listed_names(folder_handle)
            .map_err(|error| return format!("{} cannot be listed ({error})", shown(at.as_slice())))?;
        // What: a folder holding `.git` is a repository Git's clean keeps whole.
        // Why:  its files are not this restore's to remove.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (entries.includes('.git')) continue;
        // ```
        if entries
            .iter()
            .any(|entry| return entry.as_os_str() == OsStr::new(".git"))
        {
            continue;
        }
        stack.push((at.clone(), true));
        for entry in entries {
            let mut child: Vec<u8> = at.clone();
            child.push(b'/');
            child.extend_from_slice(entry.as_os_str().as_bytes());
            if is_ignored_path(child.as_slice(), ignored) {
                continue;
            }
            let metadata: std::fs::Metadata = entry_metadata_at(folder_handle, entry.as_os_str())
                .map_err(|error| {
                    return format!(
                        "{} cannot be examined ({error})",
                        shown(child.as_slice())
                    );
                })?;
            if metadata.is_dir() {
                stack.push((child, false));
                continue;
            }
            match remove_at(folder_handle, entry.as_os_str(), false) {
                Ok(()) => removed += 1,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!(
                        "{} could not be removed from the snapshot ({error})",
                        shown(child.as_slice())
                    ));
                }
            }
        }
    }
    return Ok(removed);
}

/// What:
///  Remove every untracked path the stage's listing named,
/// keeping ignored entries and nested repositories,
/// and answer how many entries were removed.
/// Why:
///  This replaces a second Git walk over the stage with the paths Git already listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeUntrackedPaths(stage: string, untracked: Buffer[], ignored: Buffer[]): number;
/// ```
pub(super) fn remove_untracked_paths(
    stage: &Path,
    untracked: &[Vec<u8>],
    ignored: &[Vec<u8>],
) -> Result<usize, String> {
    let held: File = open_root(stage).map_err(|error| {
        return format!(
            "the stage {} cannot be opened without a link ({error})",
            stage.display()
        );
    })?;
    let Ok(mut chain) = DirectoryChain::new(&held) else {
        return Err(String::from("the stage cannot be examined"));
    };
    let mut removed: usize = 0;
    for path in untracked {
        if path.is_empty() {
            continue;
        }
        let names = components_of(path.as_slice())?;
        let Some((name, parents)) = names.split_last() else {
            continue;
        };
        let parent: &File = match chain.directory(parents) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{} cannot be reached without following a link ({error})",
                    shown(path.as_slice())
                ));
            }
        };
        let metadata: std::fs::Metadata = match entry_metadata_at(parent, name.as_os_str()) {
            Ok(found) => found,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "{} cannot be examined ({error})",
                    shown(path.as_slice())
                ));
            }
        };
        if metadata.is_dir() {
            removed += remove_folder(&mut chain, ignored, path.as_slice())?;
            continue;
        }
        match remove_at(parent, name.as_os_str(), false) {
            Ok(()) => removed += 1,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                return Err(format!(
                    "{} could not be removed from the snapshot ({error})",
                    shown(path.as_slice())
                ));
            }
        }
    }
    return Ok(removed);
}

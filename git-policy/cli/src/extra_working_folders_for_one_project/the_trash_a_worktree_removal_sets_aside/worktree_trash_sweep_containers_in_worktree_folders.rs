//! What:
//!  The sweep that finds or removes another command's stage containers inside a directory the leave-out moves whole,
//! visiting only the folders that hold this source's worktrees.
//! Why:
//!  A stage container is named beside the destination of the add it serves,
//! so inside a copied worktree or other checkout it stands only in a worktree folder,
//!  or in the same folder inside a worktree nested there.
//! A clone that carried every copied worktree read gigabytes of their target and node_modules,
//! only to find none;
//! visiting those folders leaves the unrelated directories alone.
//! A container holds another worktree's ignored state,
//! credentials included,
//! and the trash stands inside the new worktree until the emptying runs,
//! so it is removed while the leave-out runs rather than moved.
//! A folder that is visited and cannot be listed or looked inside is never taken for one with nothing to sweep.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const found = sweepContainers({ directory, shown, worktreeFolders, sweep }); // true when an inspection found a stage
//! ```

use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_entries::entry_metadata_at;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_names::{
    handle_path,
    plain_components,
};
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::fs_beneath_walk_chain::open_directory_beneath;
use crate::linux_file_and_disk_calls::file_operations_that_never_follow_a_link::removing_a_folder_tree_below_a_held_parent_folder::remove_tree_beneath;
use crate::waits_logs_names_and_checksums_used_everywhere::lines_about_worktrees_and_large_files::message_when_a_step_on_a_path_fails::path_failure;
use crate::waits_logs_names_and_checksums_used_everywhere::the_failure_and_the_item_names_of_ignored_file_copies::worktree_copy_stage_prefix::STAGE_PREFIX;
use std::ffi::{
    OsStr,
    OsString,
};
use std::fs::File;
use std::os::unix::ffi::OsStrExt as _;
use std::path::{
    Path,
    PathBuf,
};

/// Readers only report that a private stage exists.
/// Only the caller removes one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Sweep = 'inspect' | 'remove';
/// ```
#[derive(Clone, Copy)]
pub(super) enum Sweep {
    Inspect,
    Remove,
}

/// What:
/// Find the first stage in a read-only inspection or remove every stage during an ordered sweep,
/// visiting only the folders that hold this source's worktrees.
/// Return true only when a stage still needs removal.
/// Why:
/// A stage container stands beside the destination of one add,
/// so inside a directory moved whole it stands only in a worktree folder
///  or in the same folder inside a worktree nested there;
/// walking every target and node_modules of a copied worktree reads gigabytes of a clone that is set aside whole.
/// A failed listing or lookup in a folder that is visited is an error even when the folder itself can be renamed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const relative of worktreeFolders) sweepFolder(join(directory, relative)); // if (inspection && isStage(entry)) return true;
/// ```
pub(super) fn sweep_containers(
    directory: &File,
    shown: &Path,
    worktree_folders: &[PathBuf],
    sweep: Sweep,
) -> Result<bool, String> {
    for relative in worktree_folders {
        let names: Vec<OsString> = path_failure(
            plain_components(relative),
            relative,
            "is not a plain path inside the snapshot",
        )?;
        let folder_path: PathBuf = shown.join(relative);
        let folder: File = if names.is_empty() {
            path_failure(directory.try_clone(), &folder_path, "cannot be held")?
        } else {
            match open_directory_beneath(directory, names.as_slice()) {
                Ok(found) => found,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(error) => {
                    return Err(format!(
                        "{} cannot be listed ({error})",
                        folder_path.display()
                    ));
                }
            }
        };
        if sweep_worktree_folder(&folder, &folder_path, relative, names.as_slice(), sweep)? {
            return Ok(true);
        }
    }
    return Ok(false);
}

/// What:
///  Find or remove the stage containers directly in one worktree folder,
/// and in the same folder inside each directory its worktrees hold.
/// Why:
///   A copied worktree can hold worktrees of its own;
/// the folder that holds them is the same relative folder repeated one worktree down.
/// An ordinary directory that is not a worktree has no such folder,
/// so no entry of its target or node_modules is listed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// list(shown); for (const child of dirs) { if (names_the_container(child)) ...; if (!names.isEmpty()) sweep(open(child, names)); }
/// ```
fn sweep_worktree_folder(
    folder: &File,
    shown: &Path,
    relative: &Path,
    names: &[OsString],
    sweep: Sweep,
) -> Result<bool, String> {
    note_folder_listed(shown);
    let mut children: Vec<(OsString, Option<bool>)> = Vec::new();
    for listed in path_failure(
        std::fs::read_dir(handle_path(folder)),
        shown,
        "cannot be listed",
    )? {
        let entry: std::fs::DirEntry = path_failure(listed, shown, "cannot be listed")?;
        children.push((entry.file_name(), listed_directory_of(&entry)));
    }
    for (child, listed_directory) in children {
        let child_path: PathBuf = shown.join(&child);
        if names_the_container(Path::new(child.as_os_str())) {
            if matches!(sweep, Sweep::Inspect) {
                return Ok(true);
            }
            path_failure(
                remove_tree_beneath(shown, folder, child.as_os_str(), None),
                child_path.as_path(),
                "cannot be removed",
            )?;
            continue;
        }
        if names.is_empty() {
            continue;
        }
        // The listing already carries whether the entry is a directory, so only a listing that does not say costs a
        //  lookup of its own.
        let is_directory: bool = match listed_directory {
            Some(found) => found,
            None => is_directory_entry_at(folder, child.as_os_str(), &child_path)?,
        };
        if !is_directory {
            continue;
        }
        let mut below: Vec<OsString> = Vec::with_capacity(names.len() + 1);
        below.push(child);
        below.extend(names.iter().cloned());
        let nested_shown: PathBuf = child_path.join(relative);
        match open_directory_beneath(folder, below.as_slice()) {
            Ok(nested) => {
                if sweep_worktree_folder(&nested, &nested_shown, relative, names, sweep)? {
                    return Ok(true);
                }
            }
            Err(error)
                if matches!(
                    error.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                ) => {}
            Err(error) => {
                return Err(format!(
                    "{} cannot be listed ({error})",
                    nested_shown.display()
                ));
            }
        }
    }
    return Ok(false);
}

/// What:
///  Whether a listed entry is a directory,
/// not a link to one,
/// as far as the listing said,
/// or nothing when the listing did not say.
/// Why:
///   A walk reads every directory's entries anyway,
/// and the type a listing hands back is the entry's own;
/// re-examining the name would be one lookup per entry of every directory the leave-out sets aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const listedDirectoryOf = (entry) => entry.fileType().map((kind) => kind.isDirectory());
/// ```
fn listed_directory_of(entry: &std::fs::DirEntry) -> Option<bool> {
    return entry.file_type().ok().map(is_dir_kind);
}

/// What:
///  Whether the entry `name` of `directory` is a directory,
/// not a link to one,
/// and the reason when nobody could look at it.
/// Why:
///   Only a directory is descended into,
/// so a link named like a directory is never followed out of the snapshot.
/// The answer comes from the held handle,
/// so no path is resolved twice.
/// A subtree the sweep could not examine is not a subtree with nothing in it:
/// an entry that cannot be looked at is a reason to keep what holds it where it is,
/// and the caller names it.
/// An entry that is gone by now is neither,
/// because there is nothing left to sweep.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const isDirectoryEntryAt = (directory, name, shown) => { let found; try { found = lstatSync(join(handlePath(directory), name)); } catch (error) { if (error.code === 'ENOENT') return false; throw `${shown} cannot be examined (${error})`; } return found.isDirectory(); };
/// ```
fn is_directory_entry_at(
    directory: &File,
    name: &OsStr,
    shown: &Path,
) -> Result<bool, String> {
    let found: std::fs::Metadata = match entry_metadata_at(directory, name) {
        Ok(found) => found,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => {
            return path_failure::<bool, std::io::Error>(Err(error), shown, "cannot be examined");
        }
    };
    return Ok(found.is_dir());
}

/// What:
///  Whether a path below the snapshot names another command's stage container,
/// by its last component of the reserved prefix.
/// Why:
///   The walk calls the setting-aside step with the container itself,
/// so the last component is what says whether what it holds is another command's ignored state.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// path.basename(relative).startsWith(STAGE_PREFIX)
/// ```
pub(super) fn names_the_container(relative: &Path) -> bool {
    let Some(name) = relative.file_name() else {
        return false;
    };
    return name.as_bytes().starts_with(STAGE_PREFIX.as_bytes());
}

#[cfg(test)]
thread_local! {
    // The callback a control installs to count the folders a sweep lists on this thread; nothing in a release build reads or sets it.
    static FOLDER_LISTED: std::cell::RefCell<Option<Box<dyn FnMut(&Path)>>> = const { std::cell::RefCell::new(None) };
}

/// What:
///  Install `watch` to run for every worktree folder a sweep lists on this thread,
/// or clear it with `None`.
/// Why:
///   A control holds the number of folders an add lists inside a copied worktree at a small constant;
/// the callback is that count without a process-wide value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// watchFoldersListed((path) => { counted += 1; });
/// ```
#[cfg(test)]
pub(crate) fn watch_folders_listed(watch: Option<Box<dyn FnMut(&Path)>>) {
    FOLDER_LISTED.with(|slot| {
        *slot.borrow_mut() = watch;
    });
}

/// Run the installed callback for the worktree folder just listed,
/// when a control installed one.
#[cfg(test)]
fn note_folder_listed(shown: &Path) {
    FOLDER_LISTED.with(|slot| {
        let mut installed = slot.borrow_mut();
        if let Some(watch) = installed.as_mut() {
            watch(shown);
        }
    });
}

/// Do nothing in a release build.
#[cfg(not(test))]
fn note_folder_listed(_shown: &Path) {}

/// Whether a file type is a directory's.
pub(super) fn is_dir_kind(kind: std::fs::FileType) -> bool {
    return kind.is_dir();
}

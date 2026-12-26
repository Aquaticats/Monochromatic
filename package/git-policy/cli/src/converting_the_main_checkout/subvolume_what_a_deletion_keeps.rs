//! What:
//!  The entries of a tree that is about to be deleted which cannot be proved to stand,
//!  byte for byte,
//!  in the tree that is kept:
//!  moved into a folder of their own beside the checkout,
//!  and the lines that name each of them.
//! Why:
//!  A person's bytes are never deleted,
//!  and an entry written into a tree that is about to go is somebody's until the person says otherwise.
//! Refusing and stopping would leave the person with a tree they cannot delete and no way on but an unverified
//!  `rm --recursive --force`;
//! deleting it silently is the loss this program exists to prevent.
//! So the entry is moved where nothing deletes it,
//! or,
//! where the kernel refuses a rename between two subvolumes,
//! a file or a link is copied there and taken out of the tree that is deleted,
//! the person is told which path of the tree it came from,
//! and the command finishes.
//! The folder is beside the checkout and never in it,
//! so the person's `git status` does not grow by every file that was kept,
//! and an entry that the folder already holds under the same path is not replaced:
//! its bytes are compared,
//! and a folder that holds other bytes there keeps the entry where it stands.
//!  Only a file written since the moment a reading covers is read against the kept tree:
//!  the change time says a file holds what the migration copied,
//!  and a quiet checkout keeps nothing at all.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const kept = keepWhatTheDeletionDoesNotProve(oldTree, checkout, accepted, folder, readEveryByteAfter);
//! for (const line of whatWasKept(folder, kept)) say(line);
//! ```

use crate::converting_the_main_checkout::subvolume_error::MigrateError;
use crate::converting_the_main_checkout::subvolume_preflight_refusal::Refusal;
use crate::converting_the_main_checkout::subvolume_tree_proof::{
    is_bookkeeping_of_this_program,
    proved_to_stand,
    same_bytes,
    written_at_or_after,
};
use std::collections::BTreeSet;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What a deletion moved out of the tree it deletes,
///  and what it could not move.
/// Why:
///   The lines the command says are built from this,
/// and a run over the entries it could not move deletes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Kept = { entries: string[]; left: string[] };
/// ```
pub(crate) struct KeptFromTheDeletion {
    /// The paths of the deleted tree that the folder holds,
    /// each under its own path there.
    pub(crate) entries: Vec<PathBuf>,
    /// The paths the folder could not take,
    /// so the tree that holds them may not be deleted.
    pub(crate) left: Vec<PathBuf>,
}

/// What:
///  Walk the tree at `deleted` and move every entry it cannot prove to stand in the tree at `kept` into `folder`,
///  under the path the entry held.
///  `accepted` names the paths the person said may go,
///  and `read_every_byte_after` is the moment a reading covers:
///  a file whose change time is before it still holds the bytes the migration copied,
///  and `None` reads every file,
///  which a journal this cannot read asks for.
/// Why:
///   The proof answers one question per entry:
///  does the tree that is kept hold these bytes at this path?
///  An entry that answers no was written into the tree that is about to be deleted,
///  and it is somebody's.
///  A directory is judged by its children,
///  so it is walked and never moved on its own account;
///  a directory that cannot be listed is moved whole where the kernel allows a rename of it,
///  because nothing below it can be judged,
///  and a directory the kernel refuses to rename is named as one that could not be kept,
///  so the caller refuses the deletion while its bytes stand only there.
///  What this program writes for itself is nobody's bytes to keep,
///  and what the person accepted with a flag is deleted rather than moved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const kept = { entries: [], left: [] };
/// const pending = [''];
/// while (pending.length > 0) {
///   for (const name of list(deleted, pending.pop())) { ... keep or push ... }
/// }
/// ```
pub(crate) fn keep_what_the_deletion_does_not_prove(
    deleted: &Path,
    kept: &Path,
    accepted: &BTreeSet<PathBuf>,
    folder: &Path,
    read_every_byte_after: Option<std::time::SystemTime>,
) -> Result<KeptFromTheDeletion, MigrateError> {
    let mut found: KeptFromTheDeletion = KeptFromTheDeletion {
        entries: Vec::new(),
        left: Vec::new(),
    };
    let mut pending: Vec<PathBuf> = vec![PathBuf::new()];
    while let Some(relative) = pending.pop() {
        let listing: std::fs::ReadDir = match std::fs::read_dir(deleted.join(&relative)) {
            Ok(listing) => listing,
            Err(error) if relative.as_os_str().is_empty() => {
                return Err(MigrateError::io("list", deleted, &error));
            }
            Err(_unreadable) => {
                move_into_the_folder(deleted, folder, relative.as_path(), &mut found);
                continue;
            }
        };
        for item in listing.flatten() {
            let child: PathBuf = relative.join(item.file_name());
            if accepted.contains(&child) || is_bookkeeping_of_this_program(child.as_path()) {
                continue;
            }
            let Ok(kind) = item.file_type() else {
                found.left.push(child);
                continue;
            };
            if kind.is_dir() {
                pending.push(child);
                continue;
            }
            let now: std::fs::Metadata = match item.metadata() {
                Ok(now) => now,
                // The entry went between the listing and this read, so its bytes are already nowhere in this tree.
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
                Err(_unreadable) => {
                    found.left.push(child);
                    continue;
                }
            };
            // A file nothing has written since the moment this reading covers still holds the bytes that were copied,
            //  and a file the kept tree does not hold at all was either copied by the carry or recorded where it was left
            //  out, so neither needs its bytes read. Only an entry written since then, and one whose path the kept tree
            //  holds, can hold bytes the kept tree does not, and that is the set a deletion reads.
            let written_since: bool = match read_every_byte_after {
                Some(since) => written_at_or_after(&now, since),
                None => true,
            };
            if !written_since {
                continue;
            }
            if proved_to_stand(deleted, kept, child.as_path(), kind) {
                continue;
            }
            move_into_the_folder(deleted, folder, child.as_path(), &mut found);
        }
    }
    found.entries.sort();
    found.left.sort();
    return Ok(found);
}

/// What:
///  Move the entry at `relative` of `deleted` into `folder`,
///  or note that it could not be moved.
/// Why:
///   A rename moves the entry itself,
///  so what is kept is exactly the bytes that stood there,
///  and a writer holding the file open keeps writing into what was kept rather than into what is deleted.
///  A name the folder already holds is never replaced:
///  when it holds the same bytes the entry's bytes are already kept,
///  and anything else keeps the entry where it stands.
///  A rename the kernel refuses because the two names sit in different subvolumes
///  (`EXDEV`,
///  as a migration's subvolume and its parent do)
///  copies a file or a symbolic link into the folder and takes the entry out of the tree that is deleted,
///  so a real btrfs rollback keeps the checkout's bytes instead of refusing and stopping.
///  A copy has one window a rename does not:
///  a writer that keeps writing during the copy lands neither in the folder nor in the tree.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const target = folder.join(relative);
/// if (exists(target)) { sameBytes(...) ? entries.push(relative) : left.push(relative); return; }
/// mkdirParents(dirname(target));
/// if (rename(deleted.join(relative), target) === EXDEV) copyThenRemove(deleted.join(relative), target);
/// ```
fn move_into_the_folder(
    deleted: &Path,
    folder: &Path,
    relative: &Path,
    found: &mut KeptFromTheDeletion,
) {
    move_into_the_folder_with(deleted, folder, relative, found, &rename_one_entry);
}

/// What:
///  The kernel's rename,
///  written as the one signature this walk takes.
/// Why:
///   `std::fs::rename` is generic over the two path types it accepts,
///  so a reference to it has no single function signature a caller can be handed as a value;
///  this wrapper names that signature once.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const renameOneEntry = (from: string, to: string) => fs.renameSync(from, to);
/// ```
fn rename_one_entry(
    from: &Path,
    to: &Path,
) -> std::io::Result<()> {
    return std::fs::rename(from, to);
}

/// What:
///  The same move,
///  with the rename the caller names.
/// Why:
///   The control that proves the `EXDEV` fallback hands in a rename that answers `EXDEV`,
///  because no plain-directory fixture makes the kernel answer it,
///  so the answer this walks is stated rather than hoped for.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveIntoTheFolder(deleted, folder, relative, found, rename = fs.renameSync) { ... }
/// ```
fn move_into_the_folder_with(
    deleted: &Path,
    folder: &Path,
    relative: &Path,
    found: &mut KeptFromTheDeletion,
    rename: &dyn Fn(&Path, &Path) -> std::io::Result<()>,
) {
    let target: PathBuf = folder.join(relative);
    let source: PathBuf = deleted.join(relative);
    let Ok(there) = std::fs::symlink_metadata(&target) else {
        if create_the_parents(folder, relative) {
            let moved: std::io::Result<()> = rename(source.as_path(), &target);
            if moved.is_ok() {
                found.entries.push(relative.to_path_buf());
                return;
            }
            // The kernel refuses a rename between two subvolumes with `EXDEV`, and the bytes still stand a copy away.
            if moved.as_ref().err().and_then(std::io::Error::raw_os_error) == Some(libc::EXDEV)
                && copy_the_entry_into(source.as_path(), target.as_path())
            {
                found.entries.push(relative.to_path_buf());
                return;
            }
        }
        found.left.push(relative.to_path_buf());
        return;
    };
    // A name that is already there is compared and never replaced, and a directory there is walked by its own proof.
    if !there.is_dir()
        && !there.file_type().is_symlink()
        && same_bytes(&deleted.join(relative), &target)
    {
        found.entries.push(relative.to_path_buf());
        return;
    }
    found.left.push(relative.to_path_buf());
}

/// What:
///  Copy the file or symbolic link at `source` to `target` and take the source away.
/// Why:
///  A rename cannot carry an entry from one subvolume into another,
///  so the bytes are copied where the kernel refuses the move,
///  and the source goes so the tree that is deleted holds no second copy.
///  A source that could not be taken away is no loss:
///  its bytes already stand in the folder,
///  and the deletion that follows takes it.
///  A directory and a named pipe are not copied here;
///  the caller names them as entries that could not be kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyTheEntryInto(source, target): boolean { /* copy bytes or link, unlink source */ }
/// ```
fn copy_the_entry_into(
    source: &Path,
    target: &Path,
) -> bool {
    let Ok(kind) = std::fs::symlink_metadata(source) else {
        return false;
    };
    if kind.file_type().is_symlink() {
        let Ok(points_to) = std::fs::read_link(source) else {
            return false;
        };
        if std::os::unix::fs::symlink(&points_to, target).is_err() {
            return false;
        }
    } else if kind.is_file() {
        if crate::waits_logs_names_and_checksums_used_everywhere::opening_only_a_plain_file_and_keeping_the_exact_bytes_of_a_path::plain_file::copy_file_bytes_by_reading_and_writing(source, target).is_err() {
            return false;
        }
    } else {
        return false;
    }
    // The bytes stand in the folder, so the keep holds whether or not the source could be taken away.
    let _removed: std::io::Result<()> = std::fs::remove_file(source);
    return true;
}

/// Whether the folder holds the directory the entry's path needs.
fn create_the_parents(
    folder: &Path,
    relative: &Path,
) -> bool {
    let Some(parent) = relative.parent() else {
        return true;
    };
    return std::fs::create_dir_all(folder.join(parent)).is_ok();
}

/// What:
///  The lines a deletion says about what it kept,
///  one line for the count and one for each path.
/// Why:
///   A kept entry is somebody's file,
///  and a person who is not told where it stands has lost it in every way but the bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// say(`${entries.length} entries ... kept in ${folder}: ${entries.join(', ')}`);
/// ```
pub(crate) fn what_was_kept(
    folder: &Path,
    found: &KeptFromTheDeletion,
) -> Vec<String> {
    if found.entries.is_empty() {
        return Vec::new();
    }
    let mut lines: Vec<String> = Vec::new();
    lines.push(format!(
        "{} entr(ies) the tree this keeps does not hold were not proved to stand there and are kept in {}; read them before you delete that folder:",
        found.entries.len(),
        folder.display()
    ));
    for path in &found.entries {
        lines.push(format!("  kept {}", path.display()));
    }
    return lines;
}

/// What:
///  The refusal of a deletion whose tree holds entries that could not be moved into the folder.
/// Why:
///   The bytes stood nowhere else and could not be taken out of the way,
///  so the tree may not be deleted,
///  and the words name every path with both ways on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const refusal = refusalOfEntriesThatCouldNotBeKept(deleted, folder, kept.left);
/// ```
pub(crate) fn refusal_of_entries_that_could_not_be_kept(
    deleted: &Path,
    folder: &Path,
    left: &[PathBuf],
) -> Refusal {
    let mut shown: Vec<String> = Vec::new();
    for path in left.iter().take(10) {
        shown.push(path.display().to_string());
    }
    let more: usize = left.len().saturating_sub(shown.len());
    let tail: String = if more > 0 {
        format!(", and {more} more")
    } else {
        String::new()
    };
    return Refusal {
        cause: format!(
            "{} holds {} entr(ies) that the tree this keeps does not, and they could not be moved to {}: {}{tail}. Nothing was deleted.",
            deleted.display(),
            left.len(),
            folder.display(),
            shown.join(", ")
        ),
        remedy: format!(
            "Copy what you want out of {} yourself, or move the names that stand in the way out of {}, then run the command again. Both trees are exactly as they were.",
            deleted.display(),
            folder.display()
        ),
    };
}

/// Deletion-keeps controls stay out of the release executable.
#[cfg(test)]
#[path = "subvolume_what_a_deletion_keeps_tests.rs"]
mod tests;

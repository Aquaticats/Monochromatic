//! What:
//! Replaces an older folder's name with a symbolic link to the new folder,
//! exchanging the two names in one call when the file system allows it and falling back to two renames otherwise.
//! Why:
//! A program started by either name stays found at every moment,
//! and a killed fallback is repaired by the next install.

/// Imports `fs` from `std`.
use std::fs;
/// Imports `io` from `std`.
use std::io;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the exchange of two names and the errors that say the file system cannot make it.
use super::super::archive_staging::{
    an_exchange_was_denied,
    exchange_two_names,
    two_names_cannot_be_exchanged,
};
/// Imports `ToolchainError` from the toolchain error module.
use super::super::error::ToolchainError;
/// Imports the atomic link writer.
use super::super::install_support::atomic_symlink;
/// Imports the person-entry mover from its sibling module.
use super::the_persons_entry_survives::move_persons_entries;
/// Imports the folder pair and path helpers of the parent module.
use super::{
    ANewFolderAndItsOldName,
    is_there,
    the_temporary_link,
    the_temporary_old_folder,
};

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// Creates the older name as a symbolic link to the new folder's own name,
/// so the link resolves beside itself in `.cache`.
pub(super) fn make_the_link(pair: &ANewFolderAndItsOldName) -> Result<(), ToolchainError> {
    let _ = fs::remove_file(the_temporary_link(pair));
    return atomic_symlink(&pair.old_path, Path::new(&pair.new_name));
}

/// Notes a symbolic link at the older name that does not resolve to the new folder,
/// because it is not this tool's link to remove.
pub(super) fn note_if_the_link_names_elsewhere(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) {
    let Ok(target) = fs::read_link(&pair.old_path) else {
        return;
    };
    if target == Path::new(&pair.new_name) {
        return;
    }
    let points_at_new: bool =
        fs::canonicalize(&pair.old_path).ok() == fs::canonicalize(&pair.new_path).ok();
    if points_at_new {
        return;
    }
    notes.push(format!(
        "left {} alone, because the link points at {} and not at {}",
        shown_in_a_sentence(&pair.old_path),
        shown_in_a_sentence(&target),
        shown_in_a_sentence(&pair.new_path)
    ));
}

/// Removes the old folder a kill left under the aside name of the two-rename fallback.
pub(super) fn remove_leftover_old_folder(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) {
    let aside: PathBuf = the_temporary_old_folder(pair);
    let Ok(metadata) = fs::symlink_metadata(&aside) else {
        return;
    };
    if metadata.file_type().is_dir() {
        match fs::remove_dir_all(&aside) {
            Ok(()) => notes.push(format!(
                "removed {}, the older folder a killed install left after its name became a link",
                shown_in_a_sentence(&aside)
            )),
            Err(error) => notes.push(format!(
                "cannot remove {}, the older folder a killed install left: {error}",
                shown_in_a_sentence(&aside)
            )),
        }
        return;
    }
    let _ = fs::remove_file(&aside);
    return;
}

/// Removes the older folder a kill left where the temporary link was exchanged with it.
pub(super) fn remove_a_leftover_at_the_temporary_link(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) {
    let temporary_link: PathBuf = the_temporary_link(pair);
    let Ok(metadata) = fs::symlink_metadata(&temporary_link) else {
        return;
    };
    if metadata.file_type().is_dir() {
        match fs::remove_dir_all(&temporary_link) {
            Ok(()) => notes.push(format!(
                "removed {}, the older folder a killed install left after the exchange gave {} its link",
                shown_in_a_sentence(&temporary_link),
                shown_in_a_sentence(&pair.old_path)
            )),
            Err(error) => notes.push(format!(
                "cannot remove {}, the older folder a killed install left: {error}",
                shown_in_a_sentence(&temporary_link)
            )),
        }
        return;
    }
    let _ = fs::remove_file(&temporary_link);
    return;
}

/// What:
/// Replaces one older folder with the link its name holds,
/// after moving every entry a person put there into the new folder.
/// Why:
/// The new folder is already whole,
/// so the exchange shows the link at every moment;
/// a name the new folder already holds is never overwritten,
/// and the older folder stays in place with a warning instead.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function changeTheOldFolderToALink(pair, notes): void {
///   const blocked = movePersonsEntries(pair, notes)
///   if (blocked.length > 0) { notes.push(...); return }
///   atomicSymlink(theTemporaryLink(pair), pair.newName)
///   try { exchangeTwoNames(pair.oldPath, theTemporaryLink(pair)); removeDirAll(theTemporaryLink(pair)) }
///   catch (cannotExchange) { twoRenames(pair) }
/// }
/// ```
pub(super) fn change_the_old_folder_to_a_link(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let blocked: Vec<String> = move_persons_entries(pair, notes)?;
    if !blocked.is_empty() {
        notes.push(format!(
            "kept {} as a folder, because the new folder {} already holds a name a person put there: {}",
            shown_in_a_sentence(&pair.old_path),
            shown_in_a_sentence(&pair.new_path),
            blocked.join(", ")
        ));
        return Ok(());
    }
    let temporary_link: PathBuf = the_temporary_link(pair);
    let _ = fs::remove_file(&temporary_link);
    atomic_symlink(&temporary_link, Path::new(&pair.new_name))?;
    let answer: io::Result<()> = exchange_two_names(&pair.old_path, &temporary_link);
    match answer {
        Ok(()) => {
            remove_the_old_folder_behind_the_link(&temporary_link, notes);
            return Ok(());
        }
        Err(error) if two_names_cannot_be_exchanged(&error) => {
            if an_exchange_was_denied(&error) {
                crate::notices::say(&format!(
                    "chromapm: warning: {error}: changing {} and {} in one exchange was refused, so they are changed in two renames instead, and the instant between those renames, in which {} names nothing, is back; a file system that cannot exchange two names answers the same way, and so does a policy that refuses only that one call",
                    shown_in_a_sentence(&pair.old_path),
                    shown_in_a_sentence(&temporary_link),
                    shown_in_a_sentence(&pair.old_path)
                ));
            }
            return two_renames_for_the_old_folder(pair, &temporary_link, notes);
        }
        Err(error) => {
            let _ = fs::remove_file(&temporary_link);
            return Err(ToolchainError::failure(format!(
                "cannot make {} the link to {}, which is already whole: {error}",
                shown_in_a_sentence(&pair.old_path),
                shown_in_a_sentence(&pair.new_path)
            )));
        }
    }
}

/// Removes the folder the exchange left under the temporary link's name.
fn remove_the_old_folder_behind_the_link(
    temporary_link: &Path,
    notes: &mut Vec<String>,
) {
    match fs::remove_dir_all(temporary_link) {
        Ok(()) => {}
        Err(error) => {
            notes.push(format!(
                "left the older folder {} behind the link: {error}",
                shown_in_a_sentence(temporary_link)
            ));
        }
    }
}

/// Replaces the older folder by its link in two renames,
/// for a file system that cannot exchange two names in one call.
fn two_renames_for_the_old_folder(
    pair: &ANewFolderAndItsOldName,
    temporary_link: &Path,
    notes: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let aside: PathBuf = the_temporary_old_folder(pair);
    if is_there(&aside) {
        match fs::remove_dir_all(&aside) {
            Ok(()) => {}
            Err(error) => {
                notes.push(format!(
                    "cannot remove {}, the older folder a killed install left: {error}",
                    shown_in_a_sentence(&aside)
                ));
            }
        }
    }
    if let Err(error) = fs::rename(&pair.old_path, &aside) {
        let _ = fs::remove_file(temporary_link);
        return Err(ToolchainError::failure(format!(
            "cannot move the older folder {} aside so its name can become the link to {}: {error}",
            shown_in_a_sentence(&pair.old_path),
            shown_in_a_sentence(&pair.new_path)
        )));
    }
    if let Err(error) = fs::rename(temporary_link, &pair.old_path) {
        let _ = fs::rename(&aside, &pair.old_path);
        let _ = fs::remove_file(temporary_link);
        return Err(ToolchainError::failure(format!(
            "cannot give {} the link to {}: {error}",
            shown_in_a_sentence(&pair.old_path),
            shown_in_a_sentence(&pair.new_path)
        )));
    }
    remove_the_old_folder_behind_the_link(&aside, notes);
    return Ok(());
}

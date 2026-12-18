//! What:
//! Fills the new folder with every entry of an older folder,
//! copying each entry through a temporary name so a kill leaves no partial target,
//! and removes temporary entries whose installer is gone.
//! Why:
//! The new folder has to be whole before an older name becomes its link,
//! and the next install finishes after a kill only if no half-written entry stands in its way.

/// Imports `fs` from `std`.
use std::fs;
/// Imports `io` from `std`.
use std::io;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the process liveness marker and the hidden temporary name helper.
use super::super::archive_staging::{
    Liveness,
    Owner,
};
/// Imports `ToolchainError` from the toolchain error module.
use super::super::error::ToolchainError;
/// Imports the atomic link writer and temporary-name helpers.
use super::super::install_support::{
    atomic_symlink,
    liveness_of_the_installer,
    the_temporary_link_of,
};
/// Imports the folder pair and path helpers of the parent module.
use super::{
    ANewFolderAndItsOldName,
    is_there,
    the_temporary_link,
    the_temporary_old_folder,
};

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// What:
/// Repairs the two names a kill between the fallback's two renames left,
/// when the older name is absent and its old folder stands under the hidden aside name.
/// Why:
/// A file system without `RENAME_EXCHANGE` changes the two names in two renames,
/// and a kill between them leaves the older name naming nothing until the next install puts the link there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function repairAKilledRename(pair, notes): void {
///   const aside = theTemporaryOldFolder(pair)
///   const temporaryLink = theTemporaryLink(pair)
///   if (!isThere(pair.oldPath) && isThere(pair.newPath) && isThere(aside)) {
///     if (isThere(temporaryLink)) fs.renameSync(temporaryLink, pair.oldPath)
///   }
/// }
/// ```
pub(super) fn repair_a_killed_rename(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) {
    let aside: PathBuf = the_temporary_old_folder(pair);
    let temporary_link: PathBuf = the_temporary_link(pair);
    let old_is_there: bool = is_there(&pair.old_path);
    if old_is_there {
        return;
    }
    if !is_there(&pair.new_path) || !is_there(&aside) {
        return;
    }
    if !is_there(&temporary_link) {
        return;
    }
    match fs::rename(&temporary_link, &pair.old_path) {
        Ok(()) => notes.push(format!(
            "put the link {} back from {}, which a killed install left between its two renames",
            shown_in_a_sentence(&pair.old_path),
            shown_in_a_sentence(&temporary_link)
        )),
        Err(error) => notes.push(format!(
            "cannot put the link {} back from {}, which a killed install left: {error}",
            shown_in_a_sentence(&pair.old_path),
            shown_in_a_sentence(&temporary_link)
        )),
    }
}

/// What:
/// Copies every entry of the older folder into the new folder when the new folder does not hold that name.
/// Why:
/// The new folder has to be whole before the older name becomes its link,
/// so a program started by either name is found,
/// and a person's file reaches the new folder without being removed from the older one first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyMissingEntries(pair, notes): void {
///   if (!isRealDirectory(pair.oldPath)) return
///   for (const entry of entriesOf(pair.oldPath)) {
///     const target = join(pair.newPath, entry.name)
///     if (isThere(target)) continue
///     copyEntry(entry.path, target)
///   }
/// }
/// ```
pub(super) fn copy_missing_entries(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let Ok(metadata) = fs::symlink_metadata(&pair.old_path) else {
        return Ok(());
    };
    if !metadata.file_type().is_dir() {
        return Ok(());
    }
    let entries: fs::ReadDir = match fs::read_dir(&pair.old_path) {
        Ok(found) => found,
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(&pair.old_path)
            )));
        }
    };
    let mut names: Vec<String> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if name == "." || name == ".." {
            continue;
        }
        names.push(name);
    }
    names.sort();
    for name in names {
        let source: PathBuf = pair.old_path.join(&name);
        let target: PathBuf = pair.new_path.join(&name);
        if is_there(&target) {
            continue;
        }
        copy_entry(&source, &target, notes)?;
    }
    return Ok(());
}

/// What:
/// Removes hidden temporary names of an install that ended,
/// which a killed copy or link write left in a folder.
/// Why:
/// The copy makes every target whole under a temporary name and renames it,
/// so a kill leaves the target absent and a dead temporary entry beside it;
/// removing only entries whose owner is gone keeps a running install's entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdirSync(folder)) if (livenessOfInstaller(entry) === 'gone') rmSync(join(folder, entry), { recursive: true, force: true })
/// ```
pub(super) fn remove_dead_temporary_entries(
    folder: &Path,
    notes: &mut Vec<String>,
) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        if liveness_of_the_installer(&name) != Some(Liveness::Gone) {
            continue;
        }
        let path: PathBuf = entry.path();
        let Ok(metadata) = fs::symlink_metadata(&path) else {
            continue;
        };
        let removed: io::Result<()> = if metadata.file_type().is_dir() {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        match removed {
            Ok(()) => notes.push(format!(
                "removed {}, a temporary entry a killed install left in {}",
                shown_in_a_sentence(&path),
                shown_in_a_sentence(folder)
            )),
            Err(error) => notes.push(format!(
                "cannot remove {}, a temporary entry a killed install left in {}: {error}",
                shown_in_a_sentence(&path),
                shown_in_a_sentence(folder)
            )),
        }
    }
}

/// What:
/// A temporary sibling name for a copy of `target`,
/// unique to this install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = theTemporaryLinkOf(target, ownerOfThisProcess());
/// ```
fn temporary_copy_path(target: &Path) -> PathBuf {
    return the_temporary_link_of(target, Owner::here());
}

/// What:
/// Copies a regular file to its target through a temporary name,
/// so a kill leaves no partial target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = temporaryCopyPath(target); rmSync(temporary, { force: true }); copyFileSync(source, temporary); renameSync(temporary, target);
/// ```
pub(super) fn copy_regular_file(
    source: &Path,
    target: &Path,
) -> io::Result<()> {
    let temporary: PathBuf = temporary_copy_path(target);
    let _ = fs::remove_file(&temporary);
    match fs::copy(source, &temporary) {
        Ok(_bytes) => {}
        Err(error) => {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
    }
    if let Err(error) = fs::rename(&temporary, target) {
        let _ = fs::remove_file(&temporary);
        return Err(error);
    }
    return Ok(());
}

/// What:
/// Copies a folder to its target through a temporary name,
/// so a kill leaves no partial folder at the target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = temporaryCopyPath(target); rmSync(temporary, { recursive: true, force: true }); mkdirSync(temporary, { recursive: true }); copyChildren(source, temporary); renameSync(temporary, target);
/// ```
fn copy_directory(
    source: &Path,
    target: &Path,
    notes: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let temporary: PathBuf = temporary_copy_path(target);
    if let Ok(metadata) = fs::symlink_metadata(&temporary) {
        let _ = if metadata.file_type().is_dir() {
            fs::remove_dir_all(&temporary)
        } else {
            fs::remove_file(&temporary)
        };
    }
    if let Err(error) = fs::create_dir_all(&temporary) {
        return Err(ToolchainError::failure(format!(
            "cannot create {}: {error}",
            shown_in_a_sentence(&temporary)
        )));
    }
    let entries: fs::ReadDir = match fs::read_dir(source) {
        Ok(found) => found,
        Err(error) => {
            let _ = fs::remove_dir_all(&temporary);
            return Err(ToolchainError::failure(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(source)
            )));
        }
    };
    for entry in entries.flatten() {
        let child_source: PathBuf = entry.path();
        let child_target: PathBuf = temporary.join(entry.file_name());
        if let Err(error) = copy_entry(&child_source, &child_target, notes) {
            let _ = fs::remove_dir_all(&temporary);
            return Err(error);
        }
    }
    if let Err(error) = fs::rename(&temporary, target) {
        let _ = fs::remove_dir_all(&temporary);
        return Err(ToolchainError::failure(format!(
            "cannot publish the copy {} as {}: {error}",
            shown_in_a_sentence(&temporary),
            shown_in_a_sentence(target)
        )));
    }
    return Ok(());
}

/// What:
/// Copies one entry into the new folders,
/// recreating a link rather than following it and copying a directory's entries.
/// Why:
/// The old folders hold links and launchers,
/// and a person's folder may hold nested files that must survive unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyEntry(source, target, notes): void {
///   const kind = lstat(source)
///   if (kind === 'symlink') symlink(readLink(source), target)
///   else if (kind === 'dir') { mkdir(target); for (child of entries) copyEntry(...) }
///   else copyFile(source, target)
/// }
/// ```
fn copy_entry(
    source: &Path,
    target: &Path,
    notes: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    let metadata: fs::Metadata = match fs::symlink_metadata(source) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(source)
            )));
        }
    };
    if metadata.file_type().is_symlink() {
        let link_target: PathBuf = match fs::read_link(source) {
            Ok(found) => found,
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot read the link {}: {error}",
                    shown_in_a_sentence(source)
                )));
            }
        };
        if let Err(error) = atomic_symlink(target, &link_target) {
            return Err(ToolchainError::failure(format!(
                "cannot copy the link {} to {}: {error}",
                shown_in_a_sentence(source),
                shown_in_a_sentence(target)
            )));
        }
        return Ok(());
    }
    if metadata.file_type().is_dir() {
        return copy_directory(source, target, notes);
    }
    if let Err(error) = copy_regular_file(source, target) {
        return Err(ToolchainError::failure(format!(
            "cannot copy {} to {}: {error}",
            shown_in_a_sentence(source),
            shown_in_a_sentence(target)
        )));
    }
    return Ok(());
}

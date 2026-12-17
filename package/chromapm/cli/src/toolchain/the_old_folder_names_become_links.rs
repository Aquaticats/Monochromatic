//! What:
//! The move of a checkout's two `.cache` folders from their older names to `chromapm-bin` and `chromapm-launchers`,
//! and the symbolic links the older names become.
//! Why:
//! The decision of 2026-12-17 keeps the older names usable while shells,
//! agents and services still start programs through them:
//! an install builds the new folders whole before either older name becomes a link,
//! so a program started by either name is found at every moment,
//! and a run cut off before the change leaves the older folders whole for the next install to finish.
//! The older folders belong to this tool,
//! so they are replaced by links,
//! except for entries a person put there:
//! those are moved into the new folder,
//! and a name the new folder already holds keeps the older folder in place with a warning rather than deleting the
//! person's entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function prepareTheNewFolders(scope: Scope): string[];   // throws
//! export function moveTheOldNamesToLinks(scope: Scope): string[]; // throws
//! ```

/// Imports `fs` from `std`.
use std::fs;
/// Imports `io` from `std`,
/// whose `ErrorKind` tells a missing name from a failure.
use std::io;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the exchange of two names and the errors that say the file system cannot make it,
/// from the archive publish that already owns that wrapper.
use super::archive_staging::{
    Liveness,
    Owner,
    an_exchange_was_denied,
    exchange_two_names,
    two_names_cannot_be_exchanged,
};
/// Imports the bounded record reader,
/// so a `.launch` file is read no further than a launch record can be.
use super::a_record_read_with_a_bound::the_text;
/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
/// Imports `atomic_symlink` from `super::install_support`.
use super::install_support::atomic_symlink;
/// Imports the launcher record parser and its suffix,
/// which tell a launch record from a person's file of the same ending.
use super::launcher::{
    parse_record,
    RECORD_SUFFIX,
};
/// Imports the judgement whether a hidden name is one this tool's removal or link write left.
use super::install_support::{
    liveness_of_the_installer,
    the_temporary_link_of,
};
/// Imports `taking_an_entry_aside`'s leftover parser,
/// which recognises the hidden names a killed removal leaves in the launcher folder.
use super::taking_an_entry_aside::leftover_of_a_killed_run;
/// Imports the one place that says what the folders are called.
use super::the_folder_names::{
    CACHE_DIRECTORY_NAME,
    EXPOSURE_DIRECTORY_NAME,
    LAUNCHER_DIRECTORY_NAME,
    LEGACY_EXPOSURE_DIRECTORY_NAME,
    LEGACY_LAUNCHER_DIRECTORY_NAME,
};
/// Imports `Scope` and `ScopeKind` from `super::scope`.
use super::scope::{
    Scope,
    ScopeKind,
};

/// Imports the rule a path inside a printed sentence obeys,
/// which shows every character of it nobody can see.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

/// The most bytes of a `.launch` file this module reads to tell a record from a person's file.
const THE_RECORD_BYTES: u64 = 64 * 1024;

/// Which of the two folders a pair names.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum WhichFolder {
    /// The exposure folder of links to declared bins.
    Exposure,
    /// The launcher folder of per-tree launchers and records.
    Launchers,
}

/// One folder under its new name,
/// its older name,
/// and which of the two it is.
struct ANewFolderAndItsOldName {
    /// The new path.
    new_path: PathBuf,
    /// The older path.
    old_path: PathBuf,
    /// Which folder this is.
    which: WhichFolder,
    /// The new folder's own name,
    /// which is the relative target the older name's link holds.
    new_name: String,
    /// The older folder's own name.
    old_name: String,
}

/// The cache directory of a repository scope,
/// or nothing for the machine-global scope whose folders never had the older names.
fn cache_directory(scope: &Scope) -> Option<PathBuf> {
    if scope.kind != ScopeKind::Repo {
        return None;
    }
    return Some(scope.root.join(CACHE_DIRECTORY_NAME));
}

/// The two folder pairs of a repository scope,
/// or an empty list for the machine-global scope.
fn the_two_folders(scope: &Scope) -> Vec<ANewFolderAndItsOldName> {
    let Some(cache) = cache_directory(scope) else {
        return Vec::new();
    };
    let mut folders: Vec<ANewFolderAndItsOldName> = Vec::new();
    folders.push(ANewFolderAndItsOldName {
        new_path: cache.join(EXPOSURE_DIRECTORY_NAME),
        old_path: cache.join(LEGACY_EXPOSURE_DIRECTORY_NAME),
        which: WhichFolder::Exposure,
        new_name: EXPOSURE_DIRECTORY_NAME.to_string(),
        old_name: LEGACY_EXPOSURE_DIRECTORY_NAME.to_string(),
    });
    folders.push(ANewFolderAndItsOldName {
        new_path: cache.join(LAUNCHER_DIRECTORY_NAME),
        old_path: cache.join(LEGACY_LAUNCHER_DIRECTORY_NAME),
        which: WhichFolder::Launchers,
        new_name: LAUNCHER_DIRECTORY_NAME.to_string(),
        old_name: LEGACY_LAUNCHER_DIRECTORY_NAME.to_string(),
    });
    return folders;
}

/// The hidden name of the temporary symbolic link that becomes the older name.
fn the_temporary_link(pair: &ANewFolderAndItsOldName) -> PathBuf {
    let name: String = format!(".{}.to-new-name", pair.old_name);
    return pair.old_path.with_file_name(name);
}

/// The hidden name the older folder is moved to when the file system cannot exchange two names.
fn the_temporary_old_folder(pair: &ANewFolderAndItsOldName) -> PathBuf {
    let name: String = format!(".{}.old-folder", pair.old_name);
    return pair.old_path.with_file_name(name);
}

/// Whether a name stands at `path`,
/// following no link.
fn is_there(path: &Path) -> bool {
    return fs::symlink_metadata(path).is_ok();
}

/// What:
/// Makes sure the new folders exist and carry the records an install reads before it rebuilds them,
/// without changing either older folder.
/// Why:
/// The manager-install and postinstall records live in the launcher folder,
/// and the first phase of an install reads them before the launcher folder is rebuilt;
/// copying those two files into the new folder first keeps the older folder whole while the new one is filled.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function prepareTheNewFolders(scope: Scope): string[] {
///   const notes = []
///   for (const pair of theTwoFolders(scope)) {
///     fs.mkdirSync(pair.newPath, { recursive: true })
///     repairAKilledRename(pair)
///     if (pair.which === 'launchers') copyMissingStateFiles(pair, notes)
///   }
///   return notes
/// }
/// ```
pub fn prepare_the_new_folders(scope: &Scope) -> Result<Vec<String>, ToolchainError> {
    let mut notes: Vec<String> = Vec::new();
    for pair in the_two_folders(scope) {
        if let Err(error) = fs::create_dir_all(&pair.new_path) {
            return Err(failure_creating(&pair.new_path, &error));
        }
        repair_a_killed_rename(&pair, &mut notes);
        remove_dead_temporary_entries(&pair.new_path, &mut notes);
        copy_missing_entries(&pair, &mut notes)?;
        if pair.which == WhichFolder::Launchers {
            copy_missing_state_files(&pair, &mut notes)?;
        }
    }
    return Ok(notes);
}

/// The error sentence for a folder this module could not make.
fn failure_creating(
    path: &Path,
    error: &io::Error,
) -> ToolchainError {
    return ToolchainError::failure(format!(
        "cannot create {}: {error}",
        shown_in_a_sentence(path)
    ));
}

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
fn repair_a_killed_rename(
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
fn copy_missing_entries(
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
/// Removes hidden temporary names of an install that ended, which a killed copy or link write left in a folder.
/// Why:
/// The copy makes every target whole under a temporary name and renames it, so a kill leaves the target absent and a
/// dead temporary entry beside it; removing only entries whose owner is gone keeps a running install's entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const entry of readdirSync(folder)) if (livenessOfInstaller(entry) === 'gone') rmSync(join(folder, entry), { recursive: true, force: true })
/// ```
fn remove_dead_temporary_entries(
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
/// A temporary sibling name for a copy of `target`, unique to this install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = theTemporaryLinkOf(target, ownerOfThisProcess());
/// ```
fn temporary_copy_path(target: &Path) -> PathBuf {
    return the_temporary_link_of(target, Owner::here());
}

/// What:
/// Copies a regular file to its target through a temporary name, so a kill leaves no partial target.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const temporary = temporaryCopyPath(target); rmSync(temporary, { force: true }); copyFileSync(source, temporary); renameSync(temporary, target);
/// ```
fn copy_regular_file(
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
/// Copies a folder to its target through a temporary name, so a kill leaves no partial folder at the target.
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

/// The two state files kept in the launcher folder and read before the launcher folder is rebuilt.
const STATE_FILES: [&str; 2] = [
    ".manager-installs.json",
    ".postinstall-links.json",
];

/// What:
/// Copies a state file the older launcher folder holds into the new folder when the new folder has none.
/// Why:
/// A checkout that already had manager-install records or postinstall links must not forget them when the folder
/// changes its name,
/// or a retirement would lose its memory of an install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copyMissingStateFiles(pair, notes): void {
///   for (const name of STATE_FILES) {
///     const oldFile = join(pair.oldPath, name)
///     const newFile = join(pair.newPath, name)
///     if (isThere(oldFile) && !isThere(newFile)) fs.copyFileSync(oldFile, newFile)
///   }
/// }
/// ```
fn copy_missing_state_files(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) -> Result<(), ToolchainError> {
    for name in STATE_FILES {
        let old_file: PathBuf = pair.old_path.join(name);
        let new_file: PathBuf = pair.new_path.join(name);
        if !is_there(&old_file) || is_there(&new_file) {
            continue;
        }
        match copy_regular_file(&old_file, &new_file) {
            Ok(()) => notes.push(format!(
                "kept the record {} by copying it to {}",
                shown_in_a_sentence(&old_file),
                shown_in_a_sentence(&new_file)
            )),
            Err(error) => {
                return Err(ToolchainError::failure(format!(
                    "cannot copy {} to {}: {error}",
                    shown_in_a_sentence(&old_file),
                    shown_in_a_sentence(&new_file)
                )));
            }
        }
    }
    return Ok(());
}

/// What:
/// Turns each older folder into the symbolic link its name now holds,
/// once the new folder holds every link and launcher an install writes.
/// Why:
/// This runs after the postinstall links and the exposure farm are written into the new folders,
/// so the older name never points at an incomplete folder;
/// an entry a person put in an older folder goes into the new folder first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function moveTheOldNamesToLinks(scope: Scope): string[] {
///   const notes = []
///   for (const pair of theTwoFolders(scope)) {
///     fs.mkdirSync(pair.newPath, { recursive: true })
///     const kind = lstatKind(pair.oldPath)
///     if (kind === 'missing') atomicSymlink(pair.oldPath, Path(pair.newName))
///     else if (kind === 'symlink') { if (!pointsToNew(pair)) notes.push(...); }
///     else if (kind === 'directory') changeOldFolderToLink(pair, notes)
///     else notes.push(...)
///   }
///   return notes
/// }
/// ```
pub fn move_the_old_names_to_links(scope: &Scope) -> Result<Vec<String>, ToolchainError> {
    let mut notes: Vec<String> = Vec::new();
    for pair in the_two_folders(scope) {
        if let Err(error) = fs::create_dir_all(&pair.new_path) {
            return Err(failure_creating(&pair.new_path, &error));
        }
        let metadata: io::Result<fs::Metadata> = fs::symlink_metadata(&pair.old_path);
        match metadata {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                make_the_link(&pair)?;
            }
            Err(error) => {
                notes.push(format!(
                    "left {} alone, because it cannot be read: {error}",
                    shown_in_a_sentence(&pair.old_path)
                ));
            }
            Ok(found) if found.file_type().is_symlink() => {
                note_if_the_link_names_elsewhere(&pair, &mut notes);
                remove_leftover_old_folder(&pair, &mut notes);
                remove_a_leftover_at_the_temporary_link(&pair, &mut notes);
            }
            Ok(found) if found.file_type().is_dir() => {
                change_the_old_folder_to_a_link(&pair, &mut notes)?;
            }
            Ok(_other) => {
                notes.push(format!(
                    "left {} alone, because it is not a folder or a symbolic link",
                    shown_in_a_sentence(&pair.old_path)
                ));
            }
        }
    }
    return Ok(notes);
}

/// Creates the older name as a symbolic link to the new folder's own name,
/// so the link resolves beside itself in `.cache`.
fn make_the_link(pair: &ANewFolderAndItsOldName) -> Result<(), ToolchainError> {
    let _ = fs::remove_file(the_temporary_link(pair));
    return atomic_symlink(&pair.old_path, Path::new(&pair.new_name));
}

/// Notes a symbolic link at the older name that does not resolve to the new folder,
/// because it is not this tool's link to remove.
fn note_if_the_link_names_elsewhere(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) {
    let Ok(target) = fs::read_link(&pair.old_path) else {
        return;
    };
    if target == Path::new(&pair.new_name) {
        return;
    }
    let points_at_new: bool = fs::canonicalize(&pair.old_path).ok()
        == fs::canonicalize(&pair.new_path).ok();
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
fn remove_leftover_old_folder(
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
fn remove_a_leftover_at_the_temporary_link(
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
fn change_the_old_folder_to_a_link(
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

/// What:
/// Moves every entry of the older folder that is a person's into the new folder,
/// and answers the names the new folder already holds.
/// Why:
/// Every other entry in the older folder is this tool's own link,
/// launcher, record or hidden name the install rebuilds,
/// and a person's file or folder must survive the change.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function movePersonsEntries(pair, notes): string[] {
///   const blocked = []
///   for (const entry of entriesOf(pair.oldPath)) {
///     if (!isPersonsEntry(pair, entry)) continue
///     const target = join(pair.newPath, entry.name)
///     if (isThere(target)) { blocked.push(entry.name); continue }
///     fs.renameSync(entry.path, target)
///     notes.push(`moved the person's entry ...`)
///   }
///   return blocked
/// }
/// ```
fn move_persons_entries(
    pair: &ANewFolderAndItsOldName,
    notes: &mut Vec<String>,
) -> Result<Vec<String>, ToolchainError> {
    let entries: fs::ReadDir = match fs::read_dir(&pair.old_path) {
        Ok(found) => found,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => {
            return Err(ToolchainError::failure(format!(
                "cannot read {}: {error}",
                shown_in_a_sentence(&pair.old_path)
            )));
        }
    };
    let mut persons: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let name: String = entry.file_name().to_string_lossy().to_string();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if !is_a_persons_entry(pair, &name, kind.is_symlink()) {
            continue;
        }
        persons.push((name, entry.path()));
    }
    persons.sort();
    let mut blocked: Vec<String> = Vec::new();
    let mut moved: Vec<(String, PathBuf)> = Vec::new();
    for (name, path) in persons {
        let target: PathBuf = pair.new_path.join(&name);
        if is_there(&target) {
            if same_entry(&path, &target) {
                moved.push((name, path));
                continue;
            }
            blocked.push(name);
            continue;
        }
        moved.push((name, path));
    }
    if !blocked.is_empty() {
        return Ok(blocked);
    }
    for (name, path) in moved {
        let target: PathBuf = pair.new_path.join(&name);
        if is_there(&target) {
            continue;
        }
        if let Err(error) = fs::rename(&path, &target) {
            return Err(ToolchainError::failure(format!(
                "cannot move the entry {} from {} to {}: {error}",
                shown_in_a_sentence(&path),
                shown_in_a_sentence(&pair.old_path),
                shown_in_a_sentence(&target)
            )));
        }
        notes.push(format!(
            "moved the entry {name} from {} to {}",
            shown_in_a_sentence(&path),
            shown_in_a_sentence(&target)
        ));
    }
    return Ok(Vec::new());
}

/// What:
/// Whether two entries hold the same thing,
/// a link with the same target or two ordinary files with the same bytes.
/// Why:
/// The preparation copies an older folder's entries into the new folder,
/// and the switch may remove the older copy only when the new folder already holds it unchanged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sameEntry(first, second): boolean {
///   if (both symlinks) return readLink(first) === readLink(second)
///   if (both files) return readFile(first) === readFile(second)
///   return false
/// }
/// ```
fn same_entry(
    first: &Path,
    second: &Path,
) -> bool {
    let Ok(first_meta) = fs::symlink_metadata(first) else {
        return false;
    };
    let Ok(second_meta) = fs::symlink_metadata(second) else {
        return false;
    };
    if first_meta.file_type().is_symlink() && second_meta.file_type().is_symlink() {
        return fs::read_link(first).ok() == fs::read_link(second).ok();
    }
    if first_meta.file_type().is_file() && second_meta.file_type().is_file() {
        if first_meta.len() != second_meta.len() {
            return false;
        }
        return fs::read(first).ok() == fs::read(second).ok();
    }
    return false;
}

/// What:
/// Whether an entry of the older folder is a person's rather than this tool's.
/// Why:
/// In the exposure folder this tool writes only symbolic links,
/// and in the launcher folder it writes launchers beside their `.launch` records,
/// its state files and its dotted temporary names;
/// everything else is moved rather than deleted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isAPersonsEntry(pair, name, isSymlink): boolean {
///   if (pair.which === 'exposure') return !isSymlink
///   return !isChromapmsLauncherEntry(pair, name)
/// }
/// ```
fn is_a_persons_entry(
    pair: &ANewFolderAndItsOldName,
    name: &str,
    is_symlink: bool,
) -> bool {
    if pair.which == WhichFolder::Exposure {
        return !is_symlink;
    }
    return !is_chromapms_launcher_entry(pair, name);
}

/// Whether a name in an older launcher folder is one this tool wrote.
fn is_chromapms_launcher_entry(
    pair: &ANewFolderAndItsOldName,
    name: &str,
) -> bool {
    if name == ".manager-installs.json"
        || name == ".postinstall-links.json"
        || name == ".links-and-launchers.lock"
        || name.starts_with(".postinstall-links.json.")
    {
        return true;
    }
    if name.ends_with(RECORD_SUFFIX) {
        let record: PathBuf = pair.old_path.join(name);
        if let Ok(Some(text)) = the_text(&record, THE_RECORD_BYTES)
            && parse_record(&text).is_some()
        {
            return true;
        }
        return false;
    }
    if name.starts_with('.')
        && (leftover_of_a_killed_run(name).is_some() || liveness_of_the_installer(name).is_some())
    {
        return true;
    }
    let record_name: String = format!("{name}{RECORD_SUFFIX}");
    let old_record: PathBuf = pair.old_path.join(&record_name);
    let new_record: PathBuf = pair.new_path.join(&record_name);
    return is_there(&old_record) || is_there(&new_record);
}

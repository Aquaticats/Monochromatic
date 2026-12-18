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

/// Imports `ToolchainError` from `super::error`.
use super::error::ToolchainError;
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

/// The copy that fills the new folders through temporary names.
mod the_copy_into_the_new_folder;
/// The switch of an older folder's name to a link.
mod the_link_replaces_the_old_folder;
/// The entries a person put in an older folder,
/// which survive the switch.
mod the_persons_entry_survives;

/// Imports the copy functions that fill the new folders and clear dead temporary entries.
use the_copy_into_the_new_folder::{
    copy_missing_entries,
    remove_dead_temporary_entries,
    repair_a_killed_rename,
};
/// Imports the link switch and the recovery of a killed fallback.
use the_link_replaces_the_old_folder::{
    change_the_old_folder_to_a_link,
    make_the_link,
    note_if_the_link_names_elsewhere,
    remove_a_leftover_at_the_temporary_link,
    remove_leftover_old_folder,
};
/// Imports the copy of the state files a checkout had in the older launcher folder.
use the_persons_entry_survives::copy_missing_state_files;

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

/// Whether `path` is a folder itself,
/// not a link to one.
fn is_a_real_folder(path: &Path) -> bool {
    return fs::symlink_metadata(path).is_ok_and(|metadata| return metadata.file_type().is_dir());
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
        // What: the dead temporary entries of a killed copy, swept only while the older name is still a real folder.
        // Why: the copy writes temporary entries only while it fills the new folder from the older one;
        //  once the older name is a link, the new folder is the live farm,
        //  whose own rebuild removes a dead temporary link and says what it was.
        if is_a_real_folder(&pair.old_path) {
            remove_dead_temporary_entries(&pair.new_path, &mut notes);
        }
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

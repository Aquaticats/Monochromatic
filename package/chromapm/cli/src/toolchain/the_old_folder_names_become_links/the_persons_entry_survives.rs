//! What:
//! Moves every entry of an older folder that belongs to a person into the new folder and keeps a name the new folder
//! already holds untouched.
//! Why:
//! The older folders belong to this tool except for entries a person put there,
//! and those must survive the change without deleting what the new folder already has.

/// Imports `fs` from `std`.
use std::fs;
/// Imports `io` from `std`.
use std::io;
/// Imports what this module uses from `std::path`.
use std::path::{
    Path,
    PathBuf,
};

/// Imports the bounded record reader.
use super::super::a_record_read_with_a_bound::the_text;
/// Imports `ToolchainError` from the toolchain error module.
use super::super::error::ToolchainError;
/// Imports the liveness marker helper.
use super::super::install_support::liveness_of_the_installer;
/// Imports the launcher record parser and its suffix.
use super::super::launcher::{
    parse_record,
    RECORD_SUFFIX,
};
/// Imports the leftover parser of a killed removal.
use super::super::taking_an_entry_aside::leftover_of_a_killed_run;
/// Imports the folder pair,
/// record bound,
/// folder kind and helpers of the parent module.
use super::{
    ANewFolderAndItsOldName,
    THE_RECORD_BYTES,
    WhichFolder,
    is_there,
};
/// Imports the file copier from its sibling module.
use super::the_copy_into_the_new_folder::copy_regular_file;

/// Imports the rule a path inside a printed sentence obeys.
use crate::a_path_in_a_printed_line::shown_in_a_sentence;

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
pub(super) fn copy_missing_state_files(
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
/// Moves every entry of the older folder that is a person's into the new folder,
/// and answers the names the new folder already holds.
/// Why:
/// Every other entry in the older folder is this tool's own link,
/// launcher,
/// record or hidden name the install rebuilds,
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
pub(super) fn move_persons_entries(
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
            "moved the entry {} from {} to {}",
            shown_in_a_sentence(Path::new(&name)),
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

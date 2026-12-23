//! What:
//!     Staging,
//!     swapping and restoring the older and new wfwc program and data files.
//! Why:
//!     Old files keep their named copies,
//!     every step is idempotent for a resumed takeover,
//!     and rollback puts the old files back.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function stageNewBinaries(sourceFolder: string, programFolder: string): boolean
//! export function swapBinaries(programFolder: string, installedCommand: boolean): void
//! export function keepOldDataFiles(dataFolder: string): void
//! export function restoreOldDataFiles(dataFolder: string): void
//! ```

/// What:
///     `TakeoverStepError` carries a readable message and a structured failure reason.
/// Why:
///     A file held open by another program is reported with its path and holder programs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverStepError } from '../takeover_step_error.ts';
/// ```
use crate::takeover_step_error::TakeoverStepError;
/// What:
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     Every file helper here takes borrowed `&Path` folder arguments and joins a file name onto an
///     owned `PathBuf` for each staged,
///     swapped,
///     kept or restored file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `SERVICE_PROGRAM_FILE`,
///     `COMMAND_PROGRAM_FILE` and `POPUP_PROGRAM_FILE` are the three installed
///     program names (`wfwc-svc.exe`,
///     `wfwc.exe`,
///     `wfwc-popup.exe`);
///     `NEW_SERVICE_STATE_FILE` is the new state file;
///     `OLD_WATCHES_FILE`,
///     `OLD_POLICY_BACKUP_FILE` and `OLD_LOGS_FOLDER` are the older data entries;
///     and `kept_older_name` appends the kept suffix to one of those names.
/// Why:
///     Staging,
///     swapping and keeping files here join these names to the program and data folders,
///     so every phase moves the same named file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND_PROGRAM_FILE, NEW_SERVICE_STATE_FILE, OLD_LOGS_FOLDER,
///   OLD_POLICY_BACKUP_FILE, OLD_WATCHES_FILE, POPUP_PROGRAM_FILE,
///   SERVICE_PROGRAM_FILE, keptOlderName } from './takeover_files.ts';
/// ```
use crate::takeover_files::{
    COMMAND_PROGRAM_FILE,
    NEW_SERVICE_STATE_FILE,
    OLD_LOGS_FOLDER,
    OLD_POLICY_BACKUP_FILE,
    OLD_WATCHES_FILE,
    POPUP_PROGRAM_FILE,
    SERVICE_PROGRAM_FILE,
    kept_older_name,
};

/// What:
///     `NEW_ASIDE_SUFFIX` names new files moved aside by rollback.
/// Why:
///     Rollback keeps the new state and programs for inspection instead of deleting them.
pub const NEW_ASIDE_SUFFIX: &str = ".new-wfwc";

/// What:
///     `path_exists` checks an entry without following a link or losing a broken link.
/// Why:
///     File moves must recognize existing links,
///     folders and files alike.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathExists(path: string): boolean
/// ```
fn path_exists(path: &Path) -> bool {
    return std::fs::symlink_metadata(path).is_ok();
}

/// What:
///     `rename_idempotent` renames one entry when the source exists.
/// Why:
///     A killed step resumes on the next attempt without failing on an already moved file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function renameIfExists(from: string, to: string): void
/// ```
fn rename_if_exists(
    from: &Path,
    to: &Path,
) -> Result<(), TakeoverStepError> {
    if !path_exists(from) {
        return Ok(());
    }
    if path_exists(to) {
        return Err(TakeoverStepError::other(format!(
            "cannot rename {} to {}: the target already exists",
            from.display(),
            to.display()
        )));
    }
    return std::fs::rename(from, to).map_err(|error| {
        return TakeoverStepError::from_file_error("cannot rename", from, &error);
    });
}

/// What:
///     `copy_synced` copies one program file and flushes it to disk.
/// Why:
///     The staged new binary must be whole before the old service stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function copySynced(source: string, target: string): void
/// ```
fn copy_synced(
    source: &Path,
    target: &Path,
) -> Result<(), TakeoverStepError> {
    let bytes: Vec<u8> = std::fs::read(source).map_err(|error| {
        return TakeoverStepError::from_file_error("cannot read", source, &error);
    })?;
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(target)
        .map_err(|error| {
            return TakeoverStepError::from_file_error("cannot open", target, &error);
        })?;
    /// What:
    ///     `Write` is the standard library's trait for writing bytes to an output;
    ///     it provides `write_all` and `flush`.
    /// Why:
    ///     `copy_synced` writes the copied program bytes into the staged file
    ///     and flushes its buffered writes before returning.
    ///
    /// In TS you'd write (pseudocode):
    /// ```ts
    /// import { writeFileSync, openSync, fsyncSync } from 'node:fs';
    /// ```
    use std::io::Write;
    file.write_all(bytes.as_slice()).map_err(|error| {
        return TakeoverStepError::from_file_error("cannot write", target, &error);
    })?;
    file.flush().map_err(|error| {
        return TakeoverStepError::from_file_error("cannot flush", target, &error);
    })?;
    file.sync_all().map_err(|error| {
        return TakeoverStepError::from_file_error("cannot sync", target, &error);
    })?;
    return Ok(());
}

/// What:
///     `StagedBinaries` says which optional new programs were copied beside the old ones.
///     Its sibling is a bare boolean,
///     which could not tell the command and popup apart.
/// Why:
///     Swap and rollback know whether a new command and popup were staged.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StagedBinaries = { installed_command: boolean; installed_popup: boolean };
/// ```
pub(crate) struct StagedBinaries {
    /// Whether the new `wfwc.exe` was copied.
    pub installed_command: bool,
    /// Whether the new `wfwc-popup.exe` was copied.
    pub installed_popup: bool,
}

/// What:
///     `stage_new_binaries` copies the new programs beside the old ones with `.new` names.
/// Why:
///     Old service keeps running until the new programs and state are ready.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stageNewBinaries(sourceFolder: string, programFolder: string): StagedBinaries
/// ```
pub(crate) fn stage_new_binaries(
    source_folder: &Path,
    program_folder: &Path,
) -> Result<StagedBinaries, TakeoverStepError> {
    let source_service: PathBuf = source_folder.join(SERVICE_PROGRAM_FILE);
    let target_service: PathBuf = program_folder.join(format!("{SERVICE_PROGRAM_FILE}.new"));
    if !source_service.is_file() {
        return Err(TakeoverStepError::other(format!(
            "the new service program {} is missing",
            source_service.display()
        )));
    }
    copy_synced(source_service.as_path(), target_service.as_path())?;
    let source_command: PathBuf = source_folder.join(COMMAND_PROGRAM_FILE);
    let target_command: PathBuf = program_folder.join(format!("{COMMAND_PROGRAM_FILE}.new"));
    let installed_command: bool = source_command.is_file();
    if installed_command {
        copy_synced(source_command.as_path(), target_command.as_path())?;
    }
    let source_popup: PathBuf = source_folder.join(POPUP_PROGRAM_FILE);
    let target_popup: PathBuf = program_folder.join(format!("{POPUP_PROGRAM_FILE}.new"));
    if !source_popup.is_file() {
        return Err(TakeoverStepError::other(format!(
            "the new popup program {} is missing",
            source_popup.display()
        )));
    }
    copy_synced(source_popup.as_path(), target_popup.as_path())?;
    return Ok(StagedBinaries {
        installed_command,
        installed_popup: true,
    });
}

/// What:
///     `swap_one_binary` puts one staged new program in place after keeping the old one.
/// Why:
///     The resumed step recognizes whether the old file is still active,
///     already kept or the new program already moved in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function swapOneBinary(programFolder: string, name: string, hasNew: boolean): void
/// ```
fn swap_one_binary(
    program_folder: &Path,
    name: &str,
    has_new: bool,
) -> Result<(), TakeoverStepError> {
    let active: PathBuf = program_folder.join(name);
    let kept: PathBuf = program_folder.join(kept_older_name(name));
    let staged: PathBuf = program_folder.join(format!("{name}.new"));
    if path_exists(kept.as_path()) {
        if path_exists(active.as_path()) {
            if path_exists(staged.as_path()) {
                let _ = std::fs::remove_file(staged.as_path());
            }
            return Ok(());
        }
        if path_exists(staged.as_path()) {
            return std::fs::rename(staged.as_path(), active.as_path()).map_err(|error| {
                return TakeoverStepError::from_file_error("cannot put new", &active, &error);
            });
        }
        if has_new {
            return Err(TakeoverStepError::other(format!(
                "the staged new {name} is missing"
            )));
        }
        return Ok(());
    }
    if path_exists(active.as_path()) {
        std::fs::rename(active.as_path(), kept.as_path()).map_err(|error| {
            return TakeoverStepError::from_file_error("cannot keep old", &active, &error);
        })?;
    }
    if path_exists(staged.as_path()) {
        return std::fs::rename(staged.as_path(), active.as_path()).map_err(|error| {
            return TakeoverStepError::from_file_error("cannot put new", &active, &error);
        });
    }
    if has_new {
        return Err(TakeoverStepError::other(format!(
            "the staged new {name} is missing"
        )));
    }
    return Ok(());
}

/// What:
///     `swap_binaries` replaces the older programs with the staged new ones and keeps the old.
/// Why:
///     The service name and paths stay the same while the old files remain under kept names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function swapBinaries(programFolder: string, installedCommand: boolean): void
/// ```
pub(crate) fn swap_binaries(
    program_folder: &Path,
    installed_command: bool,
    installed_popup: bool,
) -> Result<(), TakeoverStepError> {
    swap_one_binary(program_folder, SERVICE_PROGRAM_FILE, true)?;
    swap_one_binary(program_folder, COMMAND_PROGRAM_FILE, installed_command)?;
    return swap_one_binary(program_folder, POPUP_PROGRAM_FILE, installed_popup);
}

/// What:
///     `write_layout_marker` writes the take-over-in-progress marker into the program folder.
/// Why:
///     While the older version's place is being taken only this text makes the next command look closer;
///     the finished text is written only after the record says done.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLayoutMarker(programFolder: string): void
/// ```
pub(crate) fn write_layout_marker(program_folder: &Path) -> Result<(), String> {
    return write_layout_marker_text(program_folder, wfwc_rule_core::INSTALL_LAYOUT_TAKEOVER_TEXT);
}

/// What:
///     `write_final_layout_marker` writes this build's finished install marker into the program folder.
/// Why:
///     A healthy folder carries the finished text so later commands never read the plan again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeFinalLayoutMarker(programFolder: string): void
/// ```
pub(crate) fn write_final_layout_marker(program_folder: &Path) -> Result<(), String> {
    return write_layout_marker_text(program_folder, wfwc_rule_core::INSTALL_LAYOUT_MARKER_TEXT);
}

/// What:
///     `write_layout_marker_text` replaces the marker through a temporary file.
/// Why:
///     A cut during the write leaves the old marker instead of no marker or a half-written text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeLayoutMarkerText(programFolder: string, text: string): void
/// ```
fn write_layout_marker_text(
    program_folder: &Path,
    text: &str,
) -> Result<(), String> {
    let marker: PathBuf = program_folder.join(wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE);
    let temporary: PathBuf = program_folder.join(format!(
        "{}.new",
        wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE
    ));
    std::fs::write(temporary.as_path(), text).map_err(|error| {
        return format!(
            "cannot write the setup marker {}: {error}",
            temporary.display()
        );
    })?;
    // Windows rename replaces an existing marker, so a cut between two operations leaves the old marker.
    return std::fs::rename(temporary.as_path(), marker.as_path()).map_err(|error| {
        return format!(
            "cannot put the setup marker {} in place: {error}",
            marker.display()
        );
    });
}

/// What:
///     `mark_rollback_in_progress` attempts the take-over marker while putting the older version back.
/// Why:
///     The marker only helps notice a cut;
///     putting the older version back matters more,
///     so a full disk or held marker never stops it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markRollbackInProgress(programFolder: string): void {
///   if (!isDirectory(programFolder)) return;
///   try { writeLayoutMarker(programFolder); } catch { /* marker is only a hint */ }
/// }
/// ```
pub(crate) fn mark_rollback_in_progress(program_folder: &Path) {
    if !program_folder.is_dir() {
        return;
    }
    // A marker failure is ignored because restoring the older version must still run.
    let _ = write_layout_marker(program_folder);
}

/// What:
///     `read_layout_marker` classifies the marker in one program folder.
/// Why:
///     The plan reports done as unfinished when the marker still names the take-over in progress.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function readLayoutMarker(programFolder: string): InstallMarker
/// ```
pub(crate) fn read_layout_marker(program_folder: &Path) -> wfwc_rule_core::InstallMarker {
    let marker: PathBuf = program_folder.join(wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE);
    return match std::fs::read_to_string(marker.as_path()) {
        Ok(text) => wfwc_rule_core::classify_install_marker(Some(text.as_str())),
        Err(_) => {
            if marker.exists() {
                wfwc_rule_core::InstallMarker::Other
            } else {
                wfwc_rule_core::InstallMarker::Missing
            }
        }
    };
}

/// What:
///     `move_layout_marker_aside` moves the install marker aside during rollback.
/// Why:
///     An older version must not look like this build after going back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveLayoutMarkerAside(programFolder: string): void
/// ```
fn move_layout_marker_aside(program_folder: &Path) -> Result<(), String> {
    let marker: PathBuf = program_folder.join(wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE);
    let temporary: PathBuf = program_folder.join(format!(
        "{}.new",
        wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE
    ));
    if path_exists(temporary.as_path()) {
        let _ = std::fs::remove_file(temporary.as_path());
    }
    return move_aside(marker.as_path());
}

/// What:
///     `keep_old_data_files` renames the older watch list,
///     policy backup and logs folder to their kept names.
/// Why:
///     New service state has different files and old files stay recoverable by name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function keepOldDataFiles(dataFolder: string): void
/// ```
pub(crate) fn keep_old_data_files(data_folder: &Path) -> Result<(), TakeoverStepError> {
    for name in [OLD_WATCHES_FILE, OLD_POLICY_BACKUP_FILE, OLD_LOGS_FOLDER] {
        let original: PathBuf = data_folder.join(name);
        let kept: PathBuf = data_folder.join(kept_older_name(name));
        if path_exists(original.as_path()) && path_exists(kept.as_path()) {
            return Err(TakeoverStepError::other(format!(
                "both {} and kept {} exist; refusing to guess which to keep",
                original.display(),
                kept.display()
            )));
        }
        rename_if_exists(original.as_path(), kept.as_path())?;
    }
    return Ok(());
}

/// What:
///     `move_aside` renames a new file to its `.new-wfwc` name idempotently during rollback.
/// Why:
///     Rollback puts old files back without deleting the new ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function moveAside(source: string): void
/// ```
fn move_aside(source: &Path) -> Result<(), String> {
    if !path_exists(source) {
        return Ok(());
    }
    let mut name: std::ffi::OsString = source
        .file_name()
        .map(|value| return value.to_os_string())
        .unwrap_or_default();
    name.push(NEW_ASIDE_SUFFIX);
    let target: PathBuf = match source.parent() {
        Some(parent) => parent.join(name),
        None => PathBuf::from(name),
    };
    if path_exists(target.as_path()) {
        std::fs::remove_file(target.as_path()).map_err(|error| {
            return format!("cannot replace {}: {error}", target.display());
        })?;
    }
    return std::fs::rename(source, target.as_path()).map_err(|error| {
        return format!("cannot move {} aside: {error}", source.display());
    });
}

/// What:
///     `restore_one_binary` puts back one old program from its kept name.
/// Why:
///     Rollback resumes safely whether the new program is still active or already moved aside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreOneBinary(programFolder: string, name: string, hadNew: boolean): void
/// ```
fn restore_one_binary(
    program_folder: &Path,
    name: &str,
    had_new: bool,
) -> Result<(), String> {
    let active: PathBuf = program_folder.join(name);
    let kept: PathBuf = program_folder.join(kept_older_name(name));
    if path_exists(kept.as_path()) {
        if path_exists(active.as_path()) && had_new {
            move_aside(active.as_path())?;
        }
        return std::fs::rename(kept.as_path(), active.as_path()).map_err(|error| {
            return format!("cannot restore old {name}: {error}");
        });
    }
    return Ok(());
}

/// What:
///     `restore_binaries` puts the older programs back and moves new ones aside.
/// Why:
///     The old service starts from the same path after rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreBinaries(programFolder: string, hadNewCommand: boolean): void
/// ```
pub(crate) fn restore_binaries(
    program_folder: &Path,
    had_new_command: bool,
    had_new_popup: bool,
) -> Result<(), String> {
    restore_one_binary(program_folder, SERVICE_PROGRAM_FILE, true)?;
    restore_one_binary(program_folder, COMMAND_PROGRAM_FILE, had_new_command)?;
    restore_one_binary(program_folder, POPUP_PROGRAM_FILE, had_new_popup)?;
    return move_layout_marker_aside(program_folder);
}

/// What:
///     `restore_old_data_files` puts old data files back and moves new state aside.
/// Why:
///     Rollback returns the old version to its watch list and policy backup.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreOldDataFiles(dataFolder: string): void
/// ```
pub(crate) fn restore_old_data_files(data_folder: &Path) -> Result<(), String> {
    for name in [OLD_WATCHES_FILE, OLD_POLICY_BACKUP_FILE, OLD_LOGS_FOLDER] {
        let original: PathBuf = data_folder.join(name);
        let kept: PathBuf = data_folder.join(kept_older_name(name));
        if path_exists(kept.as_path()) && path_exists(original.as_path()) {
            return Err(format!(
                "both {} and kept {} exist; refusing to overwrite",
                original.display(),
                kept.display()
            ));
        }
        if path_exists(kept.as_path()) {
            std::fs::rename(kept.as_path(), original.as_path()).map_err(|error| {
                return format!("cannot restore {}: {error}", original.display());
            })?;
        }
    }
    let state: PathBuf = data_folder.join(NEW_SERVICE_STATE_FILE);
    move_aside(state.as_path())?;
    let report: PathBuf = data_folder.join(crate::takeover_files::TAKEOVER_REPORT_FILE);
    move_aside(report.as_path())?;
    return Ok(());
}

/// What:
///     `mod tests` declares the sidecar marker file controls.
/// Why:
///     Replacing a marker is a Windows file operation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_files_windows_tests.rs` beside `takeover_files_windows.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_files_windows_tests.rs"]
mod tests;

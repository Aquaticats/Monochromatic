//! What:
//!     Restoring the older program and data files during rollback and deleting new leftovers.
//! Why:
//!     Going back must leave only the older installation and the journal,
//!     survive a cut at any step,
//!     and ignore a leftover that is held open.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function restoreBinaries(programFolder: string, hadNewCommand: boolean,
//!   hadNewPopup: boolean, oldPopupWasPresent: boolean): void
//! export function restoreOldDataFiles(dataFolder: string): void
//! ```

/// What:
///     `Path` and `PathBuf` are the standard library's borrowed and owned filesystem paths.
/// Why:
///     Every restore helper joins file names onto borrowed folders and builds owned paths for files.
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
///     `COMMAND_PROGRAM_FILE`,
///     `NEW_SERVICE_STATE_FILE`,
///     `OLD_LOGS_FOLDER`,
///     `OLD_POLICY_BACKUP_FILE`,
///     `OLD_WATCHES_FILE`,
///     `POPUP_PROGRAM_FILE`,
///     `SERVICE_PROGRAM_FILE`,
///     `TAKEOVER_JOURNAL_FILE`,
///     `TAKEOVER_REPORT_FILE`
///     and `kept_older_name` are the shared takeover file names.
/// Why:
///     Restoring and cleanup move the same older and newer files that forward takeover wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND_PROGRAM_FILE, NEW_SERVICE_STATE_FILE, OLD_LOGS_FOLDER,
///   OLD_POLICY_BACKUP_FILE, OLD_WATCHES_FILE, POPUP_PROGRAM_FILE,
///   SERVICE_PROGRAM_FILE, TAKEOVER_JOURNAL_FILE, TAKEOVER_REPORT_FILE,
///   keptOlderName } from './takeover_files.ts';
/// ```
use crate::takeover_files::{
    COMMAND_PROGRAM_FILE,
    NEW_SERVICE_STATE_FILE,
    OLD_LOGS_FOLDER,
    OLD_POLICY_BACKUP_FILE,
    OLD_WATCHES_FILE,
    POPUP_PROGRAM_FILE,
    SERVICE_PROGRAM_FILE,
    TAKEOVER_JOURNAL_FILE,
    TAKEOVER_REPORT_FILE,
    kept_older_name,
};

/// What:
///     `NEW_ASIDE_SUFFIX` is the suffix old rollback builds gave moved-aside new files.
/// Why:
///     Cleanup deletes those old leftovers too so a second rollback ends without them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NEW_ASIDE_SUFFIX = '.new-wfwc';
/// ```
pub const NEW_ASIDE_SUFFIX: &str = ".new-wfwc";

/// What:
///     `path_exists` checks an entry without following a link or losing a broken link.
/// Why:
///     Restore recognizes links,
///     folders and files at the exact names it moves or deletes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pathExists(path: string): boolean
/// ```
fn path_exists(path: &Path) -> bool {
    return std::fs::symlink_metadata(path).is_ok();
}

/// What:
///     `remove_leftover` deletes one leftover file and ignores any failure from an open file.
/// Why:
///     A leftover held open must not fail putting the older version back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeLeftover(path: string): void {
///   try { if (exists(path)) rmSync(path); } catch { /* leftover stays */ }
/// }
/// ```
fn remove_leftover(path: &Path) {
    if !path_exists(path) {
        return;
    }
    // `let _` ignores a delete refusal from an open or otherwise held file.
    let _ = std::fs::remove_file(path);
}

/// What:
///     `remove_suffix_leftovers` deletes entries in one folder ending with `.new-wfwc`.
/// Why:
///     The requirement removes every moved-aside leftover by its suffix,
///     including names an interrupted older build wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeSuffixLeftovers(folder: string, suffix: string): void {
///   for (const entry of readdirSync(folder)) {
///     if (entry.endsWith(suffix)) removeLeftover(join(folder, entry));
///   }
/// }
/// ```
fn remove_suffix_leftovers(
    folder: &Path,
    suffix: &str,
) {
    let Ok(entries) = std::fs::read_dir(folder) else {
        return;
    };
    for entry_result in entries {
        let Ok(entry) = entry_result else {
            continue;
        };
        let name: String = entry.file_name().to_string_lossy().into_owned();
        if name.ends_with(suffix) {
            remove_leftover(entry.path().as_path());
        }
    }
}

/// What:
///     `restore_one_binary` puts one old program back,
///     after moving the new one out of its place,
///     and deletes a new one that has no old copy.
/// Why:
///     Every starting state and every repeated rollback reaches the same older program state,
///     also while the new program still runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreOneBinary(programFolder: string, name: string, hadNew: boolean,
///   oldBinaryWasPresent: boolean): void
/// ```
fn restore_one_binary(
    program_folder: &Path,
    name: &str,
    had_new: bool,
    old_binary_was_present: bool,
) -> Result<(), String> {
    let active: PathBuf = program_folder.join(name);
    let kept: PathBuf = program_folder.join(kept_older_name(name));
    if path_exists(kept.as_path()) {
        if path_exists(active.as_path()) && had_new {
            // Windows lets a running program be renamed but not deleted,
            // and a service that has just stopped may take a moment to end.
            // What is moved aside here is deleted with the other leftovers.
            let aside: PathBuf = program_folder.join(format!("{name}{NEW_ASIDE_SUFFIX}"));
            std::fs::rename(active.as_path(), aside.as_path()).map_err(|error| {
                return format!("cannot move new {name} aside: {error}");
            })?;
        }
        if path_exists(active.as_path()) {
            return Err(format!(
                "both {} and kept {} exist; refusing to overwrite",
                active.display(),
                kept.display()
            ));
        }
        std::fs::rename(kept.as_path(), active.as_path()).map_err(|error| {
            return format!("cannot restore old {name}: {error}");
        })?;
        return Ok(());
    }
    if had_new && !old_binary_was_present && path_exists(active.as_path()) {
        // A new program with no older copy is a leftover; an open refusal leaves it without failing.
        remove_leftover(active.as_path());
    }
    return Ok(());
}

/// What:
///     `remove_program_leftovers` deletes staged files,
///     the layout marker and every `.new-wfwc` file from the program folder.
/// Why:
///     The older installation had none of these files,
///     and an open leftover is ignored.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeProgramLeftovers(programFolder: string): void
/// ```
fn remove_program_leftovers(program_folder: &Path) {
    for name in [
        SERVICE_PROGRAM_FILE,
        COMMAND_PROGRAM_FILE,
        POPUP_PROGRAM_FILE,
        wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE,
    ] {
        let staged: PathBuf = program_folder.join(format!("{name}.new"));
        remove_leftover(staged.as_path());
    }
    let marker: PathBuf = program_folder.join(wfwc_rule_core::INSTALL_LAYOUT_MARKER_FILE);
    remove_leftover(marker.as_path());
    remove_suffix_leftovers(program_folder, NEW_ASIDE_SUFFIX);
}

/// What:
///     `restore_binaries` puts the older programs back and deletes new programs and leftovers.
/// Why:
///     Rollback ends with the older programs in place and no new pop-up or staged copies beside them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreBinaries(programFolder: string, hadNewCommand: boolean,
///   hadNewPopup: boolean, oldPopupWasPresent: boolean): void
/// ```
pub fn restore_binaries(
    program_folder: &Path,
    had_new_command: bool,
    had_new_popup: bool,
    old_popup_was_present: bool,
) -> Result<(), String> {
    restore_one_binary(program_folder, SERVICE_PROGRAM_FILE, true, true)?;
    restore_one_binary(program_folder, COMMAND_PROGRAM_FILE, had_new_command, true)?;
    restore_one_binary(
        program_folder,
        POPUP_PROGRAM_FILE,
        had_new_popup,
        old_popup_was_present,
    )?;
    remove_program_leftovers(program_folder);
    return Ok(());
}

/// What:
///     `remove_data_leftovers` deletes new state,
///     report,
///     temporary files and every `.new-wfwc` file from the data folder.
/// Why:
///     Only the older data files and the journal remain after going back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeDataLeftovers(dataFolder: string): void
/// ```
fn remove_data_leftovers(data_folder: &Path) {
    for name in [NEW_SERVICE_STATE_FILE, TAKEOVER_REPORT_FILE] {
        let path: PathBuf = data_folder.join(name);
        remove_leftover(path.as_path());
    }
    for name in [
        NEW_SERVICE_STATE_FILE,
        TAKEOVER_REPORT_FILE,
        TAKEOVER_JOURNAL_FILE,
    ] {
        let temporary: PathBuf = data_folder.join(format!("{name}.new"));
        remove_leftover(temporary.as_path());
    }
    remove_suffix_leftovers(data_folder, NEW_ASIDE_SUFFIX);
}

/// What:
///     `remove_finished_journal` deletes the takeover journal once rollback finished.
/// Why:
///     After the older version is back nothing needs the record,
///     and the folder holds what it held before the take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeFinishedJournal(journalPath: string): void
/// ```
pub fn remove_finished_journal(journal_path: &Path) {
    remove_leftover(journal_path);
}

/// What:
///     `restore_old_data_files` puts older data files back and deletes new data leftovers.
/// Why:
///     Rollback returns the old version to its watch list and policy backup without new state files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function restoreOldDataFiles(dataFolder: string): void
/// ```
pub fn restore_old_data_files(data_folder: &Path) -> Result<(), String> {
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
    remove_data_leftovers(data_folder);
    return Ok(());
}

/// What:
///     `mod tests` declares the rollback file controls.
/// Why:
///     Restoring from every state twice and ignoring open leftovers runs on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_rollback_files_tests.rs` beside `takeover_rollback_files.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_rollback_files_tests.rs"]
mod tests;

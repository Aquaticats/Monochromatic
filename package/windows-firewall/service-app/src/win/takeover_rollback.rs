//! What:
//!     Finishing or resuming rollback from any recorded takeover phase.
//! Why:
//!     A failure or a killed rollback must return the older version and its decisions,
//!     restarting the old service when it was running.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function rollbackJournal(journal: TakeoverJournal, journalPath: string): void
//! ```

/// What:
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     `remove_staged_files` and `stop_new_service_if_running` take borrowed `&Path` folders,
///     and `rollback_journal` builds the program and data folders as owned `PathBuf` values
///     from the journal's folder texts.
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
///     `SERVICE_PROGRAM_FILE` and `COMMAND_PROGRAM_FILE` are the service and command program file names,
///     and `kept_older_name` appends the kept suffix to one of them.
/// Why:
///     `remove_staged_files` removes the staged `.new` copy of each program,
///     and `stop_new_service_if_running` joins `kept_older_name(SERVICE_PROGRAM_FILE)`
///     to find the kept old service program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND_PROGRAM_FILE, SERVICE_PROGRAM_FILE, keptOlderName } from './takeover_files.ts';
/// ```
use crate::takeover_files::{
    COMMAND_PROGRAM_FILE,
    SERVICE_PROGRAM_FILE,
    kept_older_name,
};
/// What:
///     `TakeoverJournal` is the resumable record of phases and prepared values,
///     `TakeoverPhase` names each phase,
///     and `write_journal` writes the journal atomically.
/// Why:
///     `rollback_journal` takes the journal mutably,
///     sets its phase to `RolledBack`
///     and writes it so a finished rollback is recorded and a killed one resumes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal, TakeoverPhase, writeJournal } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::{
    TakeoverJournal,
    TakeoverPhase,
    write_journal,
};
/// What:
///     `restore_service_configuration` writes one stored service configuration back to the service.
/// Why:
///     `rollback_journal` restores display name,
///     start type,
///     failure policy,
///     its flag,
///     dependencies and binary path from the journal's old settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restoreServiceConfiguration } from './service_configuration.ts';
/// ```
use crate::win::service_configuration::restore_service_configuration;
/// What:
///     `apply_old_data_acl` sets the older data folder rights back on the data folder.
/// Why:
///     `rollback_journal` calls it after restoring the old data files
///     so the older version's data folder permissions are back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyOldDataAcl } from './takeover_acl.ts';
/// ```
use crate::win::takeover_acl::apply_old_data_acl;
/// What:
///     `mark_rollback_in_progress` best-effort marks a folder whose rollback is in progress;
///     `restore_binaries` moves the new program files aside and puts the older binaries back;
///     `restore_old_data_files` moves the new data files aside and restores the older data files.
/// Why:
///     `rollback_journal` calls both after stopping the new service
///     so the older version's programs and data files are back in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markRollbackInProgress, restoreBinaries, restoreOldDataFiles } from './takeover_files_windows.ts';
/// ```
use crate::win::takeover_files_windows::{
    mark_rollback_in_progress,
    restore_binaries,
    restore_old_data_files,
};
/// What:
///     `rollback_takeover_rules` adds back the older rules the take-over removed and removes
///     the new rules it added,
///     reporting progress.
/// Why:
///     `rollback_journal` calls it first so the older version's rules exist before files return.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollbackTakeoverRules } from './takeover_rules.ts';
/// ```
use crate::win::takeover_rules::rollback_takeover_rules;
/// What:
///     `service_is_running` says whether the wfwc service is started,
///     `stop_old_service` stops it and waits,
///     and `start_service_quiet` starts it without printing.
/// Why:
///     `stop_new_service_if_running` stops the new service before restoring files,
///     and the end of `rollback_journal` starts the old service again when it had been running.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceIsRunning, startServiceQuiet, stopOldService } from './takeover_service.ts';
/// ```
use crate::win::takeover_service::{
    service_is_running,
    start_service_quiet,
    stop_old_service,
};

/// What:
///     `remove_staged_files` deletes leftover `.new` program copies from a rollback before swap.
/// Why:
///     Rollback from a staged but not swapped attempt leaves no new files beside the old ones.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeStagedFiles(programFolder: string): void
/// ```
fn remove_staged_files(program_folder: &Path) -> Result<(), String> {
    for name in [SERVICE_PROGRAM_FILE, COMMAND_PROGRAM_FILE] {
        let staged: PathBuf = program_folder.join(format!("{name}.new"));
        if staged.is_file() {
            std::fs::remove_file(staged.as_path()).map_err(|error| {
                return format!("cannot remove staged {}: {error}", staged.display());
            })?;
        }
    }
    return Ok(());
}

/// What:
///     `stop_new_service_if_running` stops the service only after its old binary was kept aside.
/// Why:
///     Rollback before the binary swap must leave a running old service alone,
///     while rollback after the swap must stop the new service before restoring files.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stopNewServiceIfRunning(programFolder: string): void
/// ```
fn stop_new_service_if_running(program_folder: &Path) -> Result<(), String> {
    let kept_service: PathBuf = program_folder.join(kept_older_name(SERVICE_PROGRAM_FILE));
    if !kept_service.exists() {
        return Ok(());
    }
    if service_is_running()? {
        stop_old_service()?;
    }
    return Ok(());
}

/// What:
///     `rollback_journal` restores old rules,
///     files,
///     rights,
///     dependencies and the old service from a takeover journal.
/// Why:
///     Every step is idempotent so a killed rollback continues on the next attempt.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rollbackJournal(journal: TakeoverJournal, journalPath: string): void
/// ```
pub(crate) fn rollback_journal(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), String> {
    let program_folder: PathBuf = PathBuf::from(journal.program_folder.as_str());
    let data_folder: PathBuf = PathBuf::from(journal.data_folder.as_str());
    progress("rolling_back", 1, 1);
    // The marker is only a hint; a full disk or held marker must not stop the older version coming back.
    mark_rollback_in_progress(program_folder.as_path());
    stop_new_service_if_running(program_folder.as_path())?;
    rollback_takeover_rules(journal, progress)?;
    restore_old_data_files(data_folder.as_path())?;
    restore_binaries(
        program_folder.as_path(),
        journal.installed_command_binary,
        journal.installed_popup_binary,
    )?;
    remove_staged_files(program_folder.as_path())?;
    restore_service_configuration(&journal.old_service_configuration)?;
    apply_old_data_acl(data_folder.as_path())?;
    if journal.old_service_was_running && !service_is_running()? {
        start_service_quiet(progress)?;
    }
    journal.phase = TakeoverPhase::RolledBack;
    write_journal(journal_path, journal)?;
    progress("rolled_back", 1, 1);
    return Ok(());
}

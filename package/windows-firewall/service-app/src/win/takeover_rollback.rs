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
///     `Path, PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The takeover steps pass every file and folder place as one standard path value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Path, PathBuf } from 'std::path';
/// ```
use std::path::{
    Path,
    PathBuf,
};

/// What:
///     `COMMAND_PROGRAM_FILE, SERVICE_PROGRAM_FILE, kept_older_name` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { COMMAND_PROGRAM_FILE, SERVICE_PROGRAM_FILE, kept_older_name } from 'crate::takeover_files';
/// ```
use crate::takeover_files::{
    COMMAND_PROGRAM_FILE,
    SERVICE_PROGRAM_FILE,
    kept_older_name,
};
/// What:
///     `TakeoverJournal, TakeoverPhase, write_journal` carry the takeover journal version,
///     phases and file helpers.
/// Why:
///     Every phase is recorded before the next step so a killed takeover can resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal, TakeoverPhase, write_journal } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::{
    TakeoverJournal,
    TakeoverPhase,
    write_journal,
};
/// What:
///     `restore_service_configuration` writes the old service settings back.
/// Why:
///     Rollback restores display name,
///     start type,
///     failure policy,
///     its flag and dependencies exactly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restore_service_configuration } from 'crate::win::service_configuration';
/// ```
use crate::win::service_configuration::restore_service_configuration;
/// What:
///     `apply_old_data_acl` apply the program-folder and data-folder ACLs for takeover and rollback.
/// Why:
///     New files are admin-only and rollback restores the older data folder rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_old_data_acl } from 'crate::win::takeover_acl';
/// ```
use crate::win::takeover_acl::apply_old_data_acl;
/// What:
///     `restore_binaries, restore_old_data_files, write_layout_marker` stage,
///     swap,
///     keep and restore the takeover program and data files,
///     and mark a folder whose rollback is in progress.
/// Why:
///     Every file move is idempotent so a killed phase resumes or rolls back safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { restore_binaries, restore_old_data_files, write_layout_marker } from 'crate::win::takeover_files_windows';
/// ```
use crate::win::takeover_files_windows::{
    restore_binaries,
    restore_old_data_files,
    write_layout_marker,
};
/// What:
///     `rollback_takeover_rules` apply takeover rule additions and removals with progress and roll them back.
/// Why:
///     New rules exist before old rules are removed and removed old rules return on rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollback_takeover_rules } from 'crate::win::takeover_rules';
/// ```
use crate::win::takeover_rules::rollback_takeover_rules;
/// What:
///     `service_is_running, start_service_quiet, stop_old_service` query,
///     start and stop the wfwc service during takeover.
/// Why:
///     Takeover controls the same service name while replacing its programs and settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { service_is_running, start_service_quiet, stop_old_service } from 'crate::win::takeover_service';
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
    // A missing program folder has no marker to write and nothing to take over yet.
    if program_folder.is_dir() {
        write_layout_marker(program_folder.as_path())?;
    }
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
        start_service_quiet()?;
    }
    journal.phase = TakeoverPhase::RolledBack;
    write_journal(journal_path, journal)?;
    progress("rolled_back", 1, 1);
    return Ok(());
}

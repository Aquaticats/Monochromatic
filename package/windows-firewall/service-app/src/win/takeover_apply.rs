//! What:
//!     Planning,
//!     confirming and resuming the atomic takeover step.
//! Why:
//!     The person sees counts and kept reasons first,
//!     and a kill at any phase continues from the journal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function planTakeover(currentExe: string, programFolder?: string): TakeoverPlan
//! export function confirmAndApply(currentExe: string, programFolder?: string,
//!   sourceFolder?: string, confirm: (plan: TakeoverPlan) => boolean): TakeoverOutcome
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
///     `ServiceData` hold the stored service state records this module reads or writes.
/// Why:
///     The persisted state is the one source of answers and present files after a takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from 'crate::data';
/// ```
use crate::data::ServiceData;
/// What:
///     `TAKEOVER_JOURNAL_FILE` name the older,
///     new and kept files takeover reads and writes.
/// Why:
///     One set of names keeps the plan,
///     rename and rollback in step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKEOVER_JOURNAL_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::{
    SERVICE_PROGRAM_FILE,
    TAKEOVER_JOURNAL_FILE,
};
/// What:
///     `fingerprint_file` computes the fingerprint of the staged service program.
/// Why:
///     The final check compares the active program bytes with the staged program bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fingerprint_file } from 'crate::takeover_fingerprint';
/// ```
use crate::takeover_fingerprint::fingerprint_file;
/// What:
///     `JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, read_journal, write_journal` carry the takeover journal version,
///     phases and file helpers.
/// Why:
///     Every phase is recorded before the next step so a killed takeover can resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, read_journal, write_journal } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
    write_journal,
};
/// What:
///     `old_removed_rules, state_from_computation, write_prepared_files` build and write the prepared state and takeover report.
/// Why:
///     Both files must exist whole before the older service stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { old_removed_rules, state_from_computation, write_prepared_files } from 'crate::takeover_prepared';
/// ```
use crate::takeover_prepared::{
    old_removed_rules,
    state_from_computation,
    write_prepared_files,
};
/// What:
///     `TakeoverPlan, no_older_plan` hold the report numbers and kept-reason types the plan prints.
/// Why:
///     The person confirms the same values that apply later writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, no_older_plan } from 'crate::takeover_report';
/// ```
use crate::takeover_report::{
    TakeoverPlan,
    no_older_plan,
    refused_record_plan,
    unreadable_plan,
};
/// What:
///     `StoredFirewallRule` store a firewall rule as plain JSON fields in the journal.
/// Why:
///     Rollback restores the exact old rule removed during takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from 'crate::takeover_stored_rule';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;
/// What:
///     `data_folder` provide the data folder,
///     elevation check and system-admin ACL helper.
/// Why:
///     Takeover runs elevated and repairs its folders through the same ACL code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { data_folder } from 'crate::win::acl';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `apply_new_data_acl, apply_program_folder_acl` apply the program-folder and data-folder ACLs for takeover and rollback.
/// Why:
///     New files are admin-only and rollback restores the older data folder rights.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_new_data_acl, apply_program_folder_acl } from 'crate::win::takeover_acl';
/// ```
use crate::win::takeover_acl::{
    apply_new_data_acl,
    apply_program_folder_acl,
};
/// What:
///     `keep_old_data_files, stage_new_binaries, swap_binaries` stage,
///     swap,
///     keep and restore the takeover program and data files.
/// Why:
///     Every file move is idempotent so a killed phase resumes or rolls back safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { keep_old_data_files, stage_new_binaries, swap_binaries } from 'crate::win::takeover_files_windows';
/// ```
use crate::win::takeover_files_windows::{
    keep_old_data_files,
    stage_new_binaries,
    swap_binaries,
};
/// What:
///     `TakeoverPreparation, prepare_takeover` observe the older installation,
///     folders,
///     programs and firewall rules.
/// Why:
///     The planner receives plain observations from the Windows boundary.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPreparation, prepare_takeover } from 'crate::win::takeover_observe';
/// ```
use crate::win::takeover_observe::{
    TakeoverPreparation,
    prepare_takeover,
};
/// What:
///     `JournalLoad, load_takeover_record` load and validate the trusted takeover record.
/// Why:
///     An ordinary user can create a made-up record and only trusted records may drive takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JournalLoad, load_takeover_record } from 'crate::win::takeover_record';
/// ```
use crate::win::takeover_record::{
    JournalLoad,
    load_takeover_record,
};
/// What:
///     `rollback_journal` restore the older version from the journal.
/// Why:
///     A failed or requested rollback uses the same idempotent steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollback_journal } from 'crate::win::takeover_rollback';
/// ```
use crate::win::takeover_rollback::rollback_journal;
use crate::win::service_configuration::{
    configure_installed_new_service,
    restore_service_configuration,
};
/// What:
///     `running_service_program` reads the process image the service runs.
/// Why:
///     The end of takeover checks that the running process is the new program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { running_service_program } from 'crate::win::service_process';
/// ```
use crate::win::service_process::running_service_program;
/// What:
///     `SERVICE_START_AUTO, SERVICE_START_DEMAND` choose the shared new setup's start type.
/// Why:
///     Takeover keeps demand start while files are not ready and restores auto at the end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_START_AUTO, SERVICE_START_DEMAND } from 'crate::takeover_service_settings';
/// ```
use crate::takeover_service_settings::{
    SERVICE_START_AUTO,
    SERVICE_START_DEMAND,
};
/// What:
///     `apply_takeover_rules` apply takeover rule additions and removals with progress and roll them back.
/// Why:
///     New rules exist before old rules are removed and removed old rules return on rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { apply_takeover_rules } from 'crate::win::takeover_rules';
/// ```
use crate::win::takeover_rules::apply_takeover_rules;
/// What:
///     `configure_service_dependencies, ...` query, configure, stop and start the wfwc service during takeover.
/// Why:
///     Takeover controls the same service name while replacing its programs and dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configure_service_dependencies, service_is_running, start_service_quiet, stop_old_service } from 'crate::win::takeover_service';
/// ```
use crate::win::takeover_service::{
    service_is_running,
    start_service_strict,
    stop_old_service,
};
/// What:
///     `WindowsPath` compares running and target service program paths without letter case.
/// Why:
///     The running process path and the staged service path must name the same program.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { WindowsPath } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::WindowsPath;
/// What:
///     `FirewallRule` read,
///     change and translate Windows firewall rules and program files.
/// Why:
///     Takeover works on the exact Windows rules and plain firewall fields.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FirewallRule } from 'wfwc_windows_access';
/// ```
use wfwc_windows_access::FirewallRule;

/// What:
///     `TakeoverOutcome` is what one apply command did.
/// Why:
///     The command reports done,
///     declined or rolled back with the same plan shape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverOutcome = { kind: 'done'; plan: TakeoverPlan }
///   | { kind: 'declined' } | { kind: 'rolled_back'; plan: TakeoverPlan };
/// ```
pub enum TakeoverOutcome {
    /// Takeover completed and the new service runs.
    Done {
        /// The completed plan the command prints.
        plan: Box<TakeoverPlan>,
    },
    /// The person did not type y;
    /// nothing changed.
    Declined,
    /// A resumed rollback completed and the old service runs again.
    RolledBack,
}

/// What:
///     `resume_forward` continues takeover from the journal's recorded phase.
/// Why:
///     Each phase is idempotent and durably recorded before the next step starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resumeForward(journal: TakeoverJournal, journalPath: string): void
/// ```
/// What:
///     `maybe_pause` pauses at the named phase only in test builds with the test-hooks feature.
/// Why:
///     Kill and resume tests need a stable stopping point without shipping the hook.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maybePause(pauseAtPhase: string | null, phase: string): void
/// ```
#[cfg(feature = "test-hooks")]
fn maybe_pause(pause_at_phase: Option<TakeoverPhase>, phase: TakeoverPhase) {
    if pause_at_phase == Some(phase) {
        println!(
            "paused at phase {}; kill this process to test resume",
            phase.name()
        );
        loop {
            std::thread::sleep(std::time::Duration::from_secs(30));
        }
    }
}

/// What:
///     `maybe_pause` is a no-op in normal builds.
/// Why:
///     The pause option and its behavior exist only in test builds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function maybePause(pauseAtPhase: string | null, phase: string): void {}
/// ```
#[cfg(not(feature = "test-hooks"))]
fn maybe_pause(_pause_at_phase: Option<TakeoverPhase>, _phase: TakeoverPhase) {}

/// What:
///     `phase_step` gives the progress number of each forward takeover phase.
/// Why:
///     Progress lines report how far the step is through its phases.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseStep(phase: string): number
/// ```
fn phase_step(phase: TakeoverPhase) -> usize {
    return match phase {
        TakeoverPhase::Prepared => 1,
        TakeoverPhase::Staged => 2,
        TakeoverPhase::Stopped => 3,
        TakeoverPhase::RulesApplied => 4,
        TakeoverPhase::BinariesSwapped => 5,
        TakeoverPhase::ServiceConfigured => 6,
        TakeoverPhase::FilesKept => 7,
        TakeoverPhase::Done => 8,
        TakeoverPhase::RollingBack | TakeoverPhase::RolledBack => 8,
    };
}

fn resume_forward(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    source_folder: &Path,
    pause_at_phase: Option<TakeoverPhase>,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), String> {
    loop {
        maybe_pause(pause_at_phase, journal.phase);
        let current_phase: TakeoverPhase = journal.phase;
        progress(current_phase.name(), phase_step(current_phase), 8);
        let managed_phase: bool = matches!(
            current_phase,
            TakeoverPhase::Stopped
                | TakeoverPhase::RulesApplied
                | TakeoverPhase::BinariesSwapped
                | TakeoverPhase::ServiceConfigured
                | TakeoverPhase::FilesKept
        );
        let mut service_was_running: bool = false;
        if managed_phase && service_is_running()? {
            stop_old_service()?;
            service_was_running = true;
        }
        if matches!(
            current_phase,
            TakeoverPhase::RulesApplied
                | TakeoverPhase::BinariesSwapped
                | TakeoverPhase::ServiceConfigured
                | TakeoverPhase::FilesKept
        ) && (current_phase == TakeoverPhase::RulesApplied || service_was_running)
        {
            let removed: Vec<FirewallRule> = old_removed_rules(journal);
            apply_takeover_rules(
                journal.new_state.wanted_rules.as_slice(),
                removed.as_slice(),
                progress,
            )?;
        }
        match journal.phase {
            TakeoverPhase::Prepared => {
                write_prepared_files(journal)?;
                let target: PathBuf = PathBuf::from(journal.program_folder.as_str());
                let installed: bool =
                    stage_new_binaries(source_folder, target.as_path())?;
                journal.source_program_folder = source_folder.to_string_lossy().into_owned();
                let staged: PathBuf = target.join(format!("{SERVICE_PROGRAM_FILE}.new"));
                journal.new_service_fingerprint = fingerprint_file(staged.as_path())?;
                journal.installed_command_binary = installed;
                journal.phase = TakeoverPhase::Staged;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::Staged => {
                let mut demand: crate::takeover_service_settings::ServiceConfiguration =
                    journal.old_service_configuration.clone();
                demand.start_type = SERVICE_START_DEMAND;
                restore_service_configuration(&demand)?;
                if service_is_running()? {
                    stop_old_service()?;
                }
                journal.phase = TakeoverPhase::Stopped;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::Stopped => {
                let removed: Vec<FirewallRule> = old_removed_rules(journal);
                apply_takeover_rules(
                    journal.new_state.wanted_rules.as_slice(),
                    removed.as_slice(),
                    progress,
                )?;
                journal.phase = TakeoverPhase::RulesApplied;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::RulesApplied => {
                let target: PathBuf = PathBuf::from(journal.program_folder.as_str());
                swap_binaries(target.as_path(), journal.installed_command_binary)?;
                journal.phase = TakeoverPhase::BinariesSwapped;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::BinariesSwapped => {
                let programs: PathBuf = PathBuf::from(journal.program_folder.as_str());
                let binary: PathBuf = programs.join(SERVICE_PROGRAM_FILE);
                let binary_text: String = format!("\"{}\"", binary.display());
                configure_installed_new_service(binary_text.as_str(), SERVICE_START_DEMAND)?;
                journal.phase = TakeoverPhase::ServiceConfigured;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::ServiceConfigured => {
                let data: PathBuf = PathBuf::from(journal.data_folder.as_str());
                let programs: PathBuf = PathBuf::from(journal.program_folder.as_str());
                keep_old_data_files(data.as_path())?;
                apply_program_folder_acl(programs.as_path())?;
                apply_new_data_acl(data.as_path())?;
                journal.phase = TakeoverPhase::FilesKept;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::FilesKept => {
                let data: PathBuf = PathBuf::from(journal.data_folder.as_str());
                let programs: PathBuf = PathBuf::from(journal.program_folder.as_str());
                keep_old_data_files(data.as_path())?;
                apply_program_folder_acl(programs.as_path())?;
                apply_new_data_acl(data.as_path())?;
                write_prepared_files(journal)?;
                apply_new_data_acl(data.as_path())?;
                let binary: PathBuf = programs.join(SERVICE_PROGRAM_FILE);
                let binary_text: String = format!("\"{}\"", binary.display());
                configure_installed_new_service(binary_text.as_str(), SERVICE_START_AUTO)?;
                if service_is_running()? {
                    stop_old_service()?;
                }
                if let Err(error) = start_service_strict() {
                    if service_is_running()? {
                        stop_old_service()?;
                        start_service_strict()?;
                    } else {
                        return Err(error);
                    }
                }
                let active = fingerprint_file(binary.as_path())?;
                if active != journal.new_service_fingerprint {
                    return Err("the active service program is not the staged new program".to_string());
                }
                let running = running_service_program()?;
                let expected: WindowsPath = WindowsPath::new(binary.to_string_lossy().as_ref());
                match running {
                    Some(path) if WindowsPath::new(path.to_string_lossy().as_ref()) == expected => {}
                    Some(path) => {
                        return Err(format!(
                            "the running service program is {}, not the new program {}",
                            path.display(),
                            binary.display()
                        ));
                    }
                    None => return Err("the service reported no running program".to_string()),
                }
                journal.phase = TakeoverPhase::Done;
                write_journal(journal_path, journal)?;
                return Ok(());
            }
            TakeoverPhase::Done => return Ok(()),
            TakeoverPhase::RollingBack => {
                return Err(
                    "a rollback is in progress; run takeover-rollback or takeover to finish it"
                        .to_string(),
                );
            }
            TakeoverPhase::RolledBack => {
                return Err("this takeover was already rolled back".to_string());
            }
        }
    }
}

/// What:
///     `run_with_rollback` runs forward steps and rolls back when a step fails.
/// Why:
///     A caught failure restarts the old service instead of leaving the PC half switched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function runWithRollback(journal: TakeoverJournal, journalPath: string): void
/// ```
pub(crate) fn run_with_rollback(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    source_folder: &Path,
    pause_at_phase: Option<TakeoverPhase>,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), String> {
    match resume_forward(journal, journal_path, source_folder, pause_at_phase, progress) {
        Ok(()) => return Ok(()),
        Err(error) => {
            journal.phase = TakeoverPhase::RollingBack;
            let journal_write = write_journal(journal_path, journal);
            let rollback_result: Result<(), String> = match journal_write {
                Ok(()) => rollback_journal(journal, journal_path, progress),
                Err(write_error) => Err(write_error),
            };
            return match rollback_result {
                Ok(()) => Err(format!(
                    "takeover failed: {error}; the older version was restored"
                )),
                Err(rollback_error) => Err(format!(
                    "takeover failed: {error}; rollback also failed: {rollback_error}"
                )),
            };
        }
    }
}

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
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     The apply entry points take borrowed `&Path` arguments,
///     and `resume_forward` turns the journal's `program_folder` and `data_folder` texts into owned
///     `PathBuf` values that it lends to the staging,
///     swap and ACL helpers.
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
///     `SERVICE_PROGRAM_FILE` is the service program's file name `wfwc-svc.exe`,
///     and `POPUP_PROGRAM_FILE` is `wfwc-popup.exe`, both from `src/takeover_files.rs`.
/// Why:
///     `resume_forward` joins those names for the staged programs,
///     the configured binary path,
///     the installed active program the fingerprint check reads,
///     and the older pop-up check recorded in the journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { POPUP_PROGRAM_FILE, SERVICE_PROGRAM_FILE } from './takeover_files.ts';
/// ```
use crate::takeover_files::{
    POPUP_PROGRAM_FILE,
    SERVICE_PROGRAM_FILE,
};
/// What:
///     `fingerprint_file` reads one file and returns its length and SHA-256 fingerprint.
/// Why:
///     The Prepared phase records the staged service program's fingerprint in the journal,
///     and the FilesKept phase compares the installed active program against that recorded value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { fingerprintFile } from './takeover_fingerprint.ts';
/// ```
use crate::takeover_fingerprint::fingerprint_file;
/// What:
///     `TakeoverJournal` is the resumable record of the phases and prepared values,
///     `TakeoverPhase` names each phase,
///     and `write_journal` writes the journal to its file atomically.
/// Why:
///     `resume_forward` advances `journal.phase` and writes the journal after each step,
///     and the failure path marks `RollingBack` and writes it before rollback,
///     so a killed takeover resumes from the recorded phase.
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
///     `old_removed_rules` lists the older rules a rollback or resume must remove again,
///     and `write_prepared_files` writes the new state file and takeover report from the journal.
/// Why:
///     The Prepared phase writes both prepared files and the FilesKept phase writes them again,
///     and each rule step re-applies the removals the journal records after a kill.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { oldRemovedRules, writePreparedFiles } from './takeover_prepared.ts';
/// ```
use crate::takeover_prepared::{
    old_removed_rules,
    write_prepared_files,
};
/// What:
///     `TakeoverPlan` is the report record of counts,
///     trust state and kept reasons.
/// Why:
///     The `Done` outcome boxes and carries the plan the command prints as what was applied.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `SERVICE_START_AUTO` and `SERVICE_START_DEMAND` are the Win32 start-type values for automatic
///     and manual (demand) service start.
/// Why:
///     The Staged phase sets the old service to demand start before stopping it,
///     and the FilesKept phase writes automatic start only once the files are in place.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_START_AUTO, SERVICE_START_DEMAND } from './takeover_service_settings.ts';
/// ```
use crate::takeover_service_settings::{
    SERVICE_START_AUTO,
    SERVICE_START_DEMAND,
};
/// What:
///     `TakeoverStepError` carries a step's readable message and structured reason.
/// Why:
///     A failed step reports the file or service it is about to the failure handler.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverStepError } from '../takeover_step_error.ts';
/// ```
use crate::takeover_step_error::TakeoverStepError;
/// What:
///     `configure_installed_new_service` writes the shared new service configuration and start type,
///     and `restore_service_configuration` writes a stored configuration back.
/// Why:
///     Staged restores the old settings with demand start,
///     BinariesSwapped configures the new service under demand start,
///     and FilesKept configures it again with automatic start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configureInstalledNewService, restoreServiceConfiguration } from './service_configuration.ts';
/// ```
use crate::win::service_configuration::{
    configure_installed_new_service,
    restore_service_configuration,
};
/// What:
///     `running_service_program` returns the program path the running wfwc service process runs,
///     or `None` when the service is not running.
/// Why:
///     The FilesKept phase compares that path with the installed new program before writing `Done`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { runningServiceProgram } from './service_process.ts';
/// ```
use crate::win::service_process::running_service_program;
/// What:
///     `apply_new_data_acl` sets the system-and-administrators rights on the data folder,
///     and `apply_program_folder_acl` sets the rights on the program folder.
/// Why:
///     The ServiceConfigured and FilesKept phases repair both folders' rights
///     after the new files are kept and again after the prepared files are rewritten.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyNewDataAcl, applyProgramFolderAcl } from './takeover_acl.ts';
/// ```
use crate::win::takeover_acl::{
    apply_new_data_acl,
    apply_program_folder_acl,
};
/// What:
///     `handle_forward_failure` keeps the saved step during shutdown or rolls back.
/// Why:
///     One failure handler owns the shutdown check and the rollback record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { handleForwardFailure } from './takeover_failure_handling.ts';
/// ```
use crate::win::takeover_failure_handling::handle_forward_failure;
/// What:
///     `StagedBinaries` names the command and pop-up binaries the staging installed;
///     `keep_old_data_files` renames the older data files aside;
///     `stage_new_binaries` copies the new programs beside the old;
///     `swap_binaries` replaces the old programs with the staged ones;
///     and `write_layout_marker` and `write_final_layout_marker` write the `wfwc.layout` marker.
/// Why:
///     The Prepared phase stages the programs and keeps the installed names,
///     the RulesApplied phase swaps them,
///     both keep the old data files,
///     and the FilesKept phase marks the layout final.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StagedBinaries, keepOldDataFiles, stageNewBinaries, swapBinaries,
///   writeFinalLayoutMarker, writeLayoutMarker } from './takeover_files_windows.ts';
/// ```
use crate::win::takeover_files_windows::{
    StagedBinaries,
    keep_old_data_files,
    stage_new_binaries,
    swap_binaries,
    write_final_layout_marker,
    write_layout_marker,
};
/// What:
///     `apply_takeover_rules` adds the new Windows rules and removes the covered old ones,
///     reporting progress as it goes.
/// Why:
///     `resume_forward` calls it in the Stopped phase and again at the start of a resumed run
///     inside the later phases,
///     so the desired rules exist before files swap and old rules vanish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { applyTakeoverRules } from './takeover_rules.ts';
/// ```
use crate::win::takeover_rules::apply_takeover_rules;
/// What:
///     `service_is_running` says whether the wfwc service is started,
///     `stop_old_service` stops it and waits,
///     and `start_service_strict` starts it and fails if it does not come up.
/// Why:
///     `resume_forward` stops the old service at every managed phase before touching files,
///     stops it again before the new start,
///     and checks the result of the new start.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { serviceIsRunning, startServiceStrict, stopOldService } from './takeover_service.ts';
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
///     `FirewallRule` is the plain record of one Windows firewall rule.
/// Why:
///     `old_removed_rules` hands the older rules to remove as `FirewallRule` values
///     to `apply_takeover_rules`.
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
///   | { kind: 'declined' } | { kind: 'rolled_back'; plan: TakeoverPlan; old_service_was_running: boolean };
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
    /// A resumed rollback completed and reports whether the old service ran before the take-over.
    RolledBack {
        /// Whether the old service ran before the take-over.
        old_service_was_running: bool,
    },
}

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
fn maybe_pause(
    pause_at_phase: Option<TakeoverPhase>,
    phase: TakeoverPhase,
) {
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
fn maybe_pause(
    _pause_at_phase: Option<TakeoverPhase>,
    _phase: TakeoverPhase,
) {
}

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

/// What:
///     `resume_forward` runs the needed remaining takeover phases from the journal.
/// Why:
///     Every phase is idempotent so a killed or restarted process continues safely.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resumeForward(journal: TakeoverJournal, journalPath: string, sourceFolder: string, pauseAtPhase: string | null, progress: ProgressFn): void
/// ```
fn resume_forward(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    source_folder: &Path,
    pause_at_phase: Option<TakeoverPhase>,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), TakeoverStepError> {
    // `rules_step_reported` remembers that step 4 was printed before its rule counts.
    let mut rules_step_reported: bool = false;
    loop {
        maybe_pause(pause_at_phase, journal.phase);
        let current_phase: TakeoverPhase = journal.phase;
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
            progress("stopped", phase_step(TakeoverPhase::Stopped), 8);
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
            if !rules_step_reported {
                progress("rules_applied", phase_step(TakeoverPhase::RulesApplied), 8);
                rules_step_reported = true;
            }
            let removed: Vec<FirewallRule> = old_removed_rules(journal);
            apply_takeover_rules(
                journal.new_state.wanted_rules.as_slice(),
                removed.as_slice(),
                progress,
            )?;
        }
        match journal.phase {
            TakeoverPhase::Prepared => {
                progress("prepared", phase_step(TakeoverPhase::Prepared), 8);
                write_prepared_files(journal)?;
                progress("staged", phase_step(TakeoverPhase::Staged), 8);
                let target: PathBuf = PathBuf::from(journal.program_folder.as_str());
                let staged_binaries: StagedBinaries =
                    stage_new_binaries(source_folder, target.as_path())?;
                journal.source_program_folder = source_folder.to_string_lossy().into_owned();
                let staged: PathBuf = target.join(format!("{SERVICE_PROGRAM_FILE}.new"));
                journal.new_service_fingerprint = fingerprint_file(staged.as_path())?;
                journal.installed_command_binary = staged_binaries.installed_command;
                journal.installed_popup_binary = staged_binaries.installed_popup;
                let old_popup: PathBuf = target.join(POPUP_PROGRAM_FILE);
                journal.old_popup_binary = std::fs::symlink_metadata(old_popup.as_path()).is_ok();
                journal.phase = TakeoverPhase::Staged;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::Staged => {
                progress("stopped", phase_step(TakeoverPhase::Stopped), 8);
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
                if !rules_step_reported {
                    progress("rules_applied", phase_step(TakeoverPhase::RulesApplied), 8);
                    rules_step_reported = true;
                }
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
                progress(
                    "binaries_swapped",
                    phase_step(TakeoverPhase::BinariesSwapped),
                    8,
                );
                let target: PathBuf = PathBuf::from(journal.program_folder.as_str());
                swap_binaries(
                    target.as_path(),
                    journal.installed_command_binary,
                    journal.installed_popup_binary,
                )?;
                journal.phase = TakeoverPhase::BinariesSwapped;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::BinariesSwapped => {
                progress(
                    "service_configured",
                    phase_step(TakeoverPhase::ServiceConfigured),
                    8,
                );
                let programs: PathBuf = PathBuf::from(journal.program_folder.as_str());
                let binary: PathBuf = programs.join(SERVICE_PROGRAM_FILE);
                let binary_text: String = format!("\"{}\"", binary.display());
                configure_installed_new_service(binary_text.as_str(), SERVICE_START_DEMAND)?;
                journal.phase = TakeoverPhase::ServiceConfigured;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::ServiceConfigured => {
                progress("files_kept", phase_step(TakeoverPhase::FilesKept), 8);
                let data: PathBuf = PathBuf::from(journal.data_folder.as_str());
                let programs: PathBuf = PathBuf::from(journal.program_folder.as_str());
                keep_old_data_files(data.as_path())?;
                apply_program_folder_acl(programs.as_path())?;
                apply_new_data_acl(data.as_path())?;
                journal.phase = TakeoverPhase::FilesKept;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::FilesKept => {
                progress("done", phase_step(TakeoverPhase::Done), 8);
                let data: PathBuf = PathBuf::from(journal.data_folder.as_str());
                let programs: PathBuf = PathBuf::from(journal.program_folder.as_str());
                keep_old_data_files(data.as_path())?;
                apply_program_folder_acl(programs.as_path())?;
                apply_new_data_acl(data.as_path())?;
                write_layout_marker(programs.as_path())?;
                write_prepared_files(journal)?;
                apply_new_data_acl(data.as_path())?;
                let binary: PathBuf = programs.join(SERVICE_PROGRAM_FILE);
                let binary_text: String = format!("\"{}\"", binary.display());
                configure_installed_new_service(binary_text.as_str(), SERVICE_START_AUTO)?;
                if service_is_running()? {
                    stop_old_service()?;
                }
                if let Err(error) = start_service_strict(progress) {
                    if service_is_running()? {
                        stop_old_service()?;
                        start_service_strict(progress).map_err(|retry_error| {
                            return TakeoverStepError::service_start(
                                crate::win::service::SERVICE_NAME,
                                retry_error,
                            );
                        })?;
                    } else {
                        return Err(TakeoverStepError::service_start(
                            crate::win::service::SERVICE_NAME,
                            error,
                        ));
                    }
                }
                let active = fingerprint_file(binary.as_path())?;
                if active != journal.new_service_fingerprint {
                    return Err(TakeoverStepError::other(
                        "the active service program is not the staged new program".to_string(),
                    ));
                }
                let running = running_service_program()?;
                let expected: WindowsPath = WindowsPath::new(binary.to_string_lossy().as_ref());
                match running {
                    Some(path) if WindowsPath::new(path.to_string_lossy().as_ref()) == expected => {
                    }
                    Some(path) => {
                        return Err(TakeoverStepError::other(format!(
                            "the running service program is {}, not the new program {}",
                            path.display(),
                            binary.display()
                        )));
                    }
                    None => {
                        return Err(TakeoverStepError::other(
                            "the service reported no running program".to_string(),
                        ));
                    }
                }
                journal.phase = TakeoverPhase::Done;
                write_journal(journal_path, journal)?;
                // The test hook stops between the done record and the final marker.
                maybe_pause(pause_at_phase, TakeoverPhase::Done);
                write_final_layout_marker(programs.as_path())?;
                return Ok(());
            }
            TakeoverPhase::Done => return Ok(()),
            TakeoverPhase::RollingBack => {
                return Err(TakeoverStepError::other(
                    "a rollback is in progress; run takeover-rollback or takeover to finish it"
                        .to_string(),
                ));
            }
            TakeoverPhase::RolledBack => {
                return Err(TakeoverStepError::other(
                    "this takeover was already rolled back".to_string(),
                ));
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
/// function runWithRollback(journal: TakeoverJournal, journalPath: string): void // throws TakeoverFailure
/// ```
pub(crate) fn run_with_rollback(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    source_folder: &Path,
    pause_at_phase: Option<TakeoverPhase>,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<(), crate::takeover_command_failure::TakeoverFailure> {
    match resume_forward(
        journal,
        journal_path,
        source_folder,
        pause_at_phase,
        progress,
    ) {
        Ok(()) => return Ok(()),
        Err(error) => {
            // `handle_forward_failure` keeps the saved step during shutdown and rolls back otherwise.
            return Err(handle_forward_failure(
                journal,
                journal_path,
                error,
                progress,
            ));
        }
    }
}

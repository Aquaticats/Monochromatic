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
use crate::takeover_files::TAKEOVER_JOURNAL_FILE;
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
    read_journal,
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
///     `rollback_journal` restore the older version from the journal.
/// Why:
///     A failed or requested rollback uses the same idempotent steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollback_journal } from 'crate::win::takeover_rollback';
/// ```
use crate::win::takeover_rollback::rollback_journal;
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
///     `configure_service_dependencies, service_is_running, start_service_quiet, stop_old_service` query,
///     configure,
///     stop and start the wfwc service during takeover.
/// Why:
///     Takeover controls the same service name while replacing its programs and dependencies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { configure_service_dependencies, service_is_running, start_service_quiet, stop_old_service } from 'crate::win::takeover_service';
/// ```
use crate::win::takeover_service::{
    configure_service_dependencies,
    service_is_running,
    start_service_quiet,
    stop_old_service,
};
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
fn resume_forward(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    pause_at_phase: Option<TakeoverPhase>,
) -> Result<(), String> {
    loop {
        if pause_at_phase == Some(journal.phase) {
            println!(
                "paused at phase {}; kill this process to test resume",
                journal.phase.name()
            );
            loop {
                std::thread::sleep(std::time::Duration::from_secs(30));
            }
        }
        match journal.phase {
            TakeoverPhase::Prepared => {
                write_prepared_files(journal)?;
                let source: PathBuf = PathBuf::from(journal.source_program_folder.as_str());
                let target: PathBuf = PathBuf::from(journal.program_folder.as_str());
                let installed: bool = stage_new_binaries(source.as_path(), target.as_path())?;
                journal.installed_command_binary = installed;
                journal.phase = TakeoverPhase::Staged;
                write_journal(journal_path, journal)?;
            }
            TakeoverPhase::Staged => {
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
                configure_service_dependencies(&["BFE".to_string(), "EventLog".to_string()])?;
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
                start_service_quiet()?;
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
fn run_with_rollback(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    pause_at_phase: Option<TakeoverPhase>,
) -> Result<(), String> {
    match resume_forward(journal, journal_path, pause_at_phase) {
        Ok(()) => return Ok(()),
        Err(error) => {
            journal.phase = TakeoverPhase::RollingBack;
            let journal_write = write_journal(journal_path, journal);
            let rollback_result: Result<(), String> = match journal_write {
                Ok(()) => rollback_journal(journal, journal_path),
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

/// What:
///     `plan_command` returns the dry-run plan without changing anything.
/// Why:
///     The person sees numbers and kept reasons before typing y.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function planCommand(currentExe: string, programFolder?: string): TakeoverPlan
/// ```
pub(crate) fn plan_command(
    current_exe: &Path,
    program_folder_override: Option<&Path>,
) -> Result<TakeoverPlan, String> {
    let journal_path: PathBuf = data_folder().join(TAKEOVER_JOURNAL_FILE);
    if journal_path.exists() {
        let journal: TakeoverJournal = read_journal(journal_path.as_path())?;
        match journal.phase {
            TakeoverPhase::RollingBack => {
                return Err(
                    "a rollback is in progress; run takeover-rollback or takeover to finish it"
                        .to_string(),
                );
            }
            TakeoverPhase::RolledBack => {}
            _ => return Ok(journal.plan),
        }
    }
    return match prepare_takeover(current_exe, program_folder_override)? {
        TakeoverPreparation::NoOlder => Ok(no_older_plan()),
        TakeoverPreparation::Refused {
            plan,
        } => Ok(*plan),
        TakeoverPreparation::Ready {
            ready,
        } => Ok(ready.computation.plan.clone()),
    };
}

/// What:
///     `confirm_and_apply` prepares or resumes takeover after the person confirms the plan.
/// Why:
///     A fresh attempt asks for y and writes a journal;
///     a killed attempt continues and a failure rolls back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function confirmAndApply(currentExe: string, programFolder: string | null,
///   sourceFolder: string | null, confirm: (plan: TakeoverPlan) => boolean): TakeoverOutcome
/// ```
pub(crate) fn confirm_and_apply(
    current_exe: &Path,
    program_folder_override: Option<&Path>,
    source_folder_override: Option<&Path>,
    pause_at_phase: Option<TakeoverPhase>,
    confirm: &mut dyn FnMut(&TakeoverPlan) -> Result<bool, String>,
) -> Result<TakeoverOutcome, String> {
    let journal_path: PathBuf = data_folder().join(TAKEOVER_JOURNAL_FILE);
    if journal_path.exists() {
        let mut journal: TakeoverJournal = read_journal(journal_path.as_path())?;
        match journal.phase {
            TakeoverPhase::RollingBack => {
                rollback_journal(&mut journal, journal_path.as_path())?;
                return Ok(TakeoverOutcome::RolledBack);
            }
            TakeoverPhase::Done => {
                return Ok(TakeoverOutcome::Done {
                    plan: Box::new(journal.plan),
                });
            }
            TakeoverPhase::RolledBack => {}
            _ => {
                run_with_rollback(&mut journal, journal_path.as_path(), pause_at_phase)?;
                return Ok(TakeoverOutcome::Done {
                    plan: Box::new(journal.plan),
                });
            }
        }
    }
    let preparation = prepare_takeover(current_exe, program_folder_override)?;
    let ready = match preparation {
        TakeoverPreparation::NoOlder => {
            return Err("no older wfwc installation was found".to_string());
        }
        TakeoverPreparation::Refused {
            plan,
        } => {
            return Err(format!(
                "the older watch list was not trusted: {}",
                plan.problems.join("; ")
            ));
        }
        TakeoverPreparation::Ready {
            ready,
        } => ready,
    };
    let plan: TakeoverPlan = ready.computation.plan.clone();
    if !confirm(&plan)? {
        return Ok(TakeoverOutcome::Declined);
    }
    let source_folder: PathBuf = match source_folder_override {
        Some(folder) => folder.to_path_buf(),
        None => match current_exe.parent() {
            Some(parent) => parent.to_path_buf(),
            None => return Err("cannot find the folder holding the new programs".to_string()),
        },
    };
    let new_state: ServiceData = state_from_computation(&ready.computation);
    let old_rules_removed: Vec<StoredFirewallRule> = ready
        .computation
        .old_rules_to_remove
        .iter()
        .map(StoredFirewallRule::from)
        .collect();
    let mut journal = TakeoverJournal {
        version: JOURNAL_VERSION,
        phase: TakeoverPhase::Prepared,
        data_folder: ready.data_folder.to_string_lossy().into_owned(),
        program_folder: ready.program_folder.to_string_lossy().into_owned(),
        source_program_folder: source_folder.to_string_lossy().into_owned(),
        old_service_was_running: ready.old_service_was_running,
        old_service_binary: ready.old_service_binary,
        old_dependencies: ready.old_dependencies,
        installed_command_binary: false,
        new_state,
        old_rules_removed,
        plan: plan.clone(),
    };
    write_journal(journal_path.as_path(), &journal)?;
    run_with_rollback(&mut journal, journal_path.as_path(), pause_at_phase)?;
    return Ok(TakeoverOutcome::Done {
        plan: Box::new(plan),
    });
}

/// What:
///     `rollback_command` rolls back a completed or interrupted takeover after confirmation.
/// Why:
///     The older version and its decisions return through the documented command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rollbackCommand(confirm: (plan: TakeoverPlan) => boolean): TakeoverOutcome
/// ```
pub(crate) fn rollback_command(
    confirm: &mut dyn FnMut(&TakeoverPlan) -> Result<bool, String>
) -> Result<TakeoverOutcome, String> {
    let journal_path: PathBuf = data_folder().join(TAKEOVER_JOURNAL_FILE);
    if !journal_path.exists() {
        return Err("no takeover record was found to roll back".to_string());
    }
    let mut journal: TakeoverJournal = read_journal(journal_path.as_path())?;
    if journal.phase == TakeoverPhase::RolledBack {
        return Err("the takeover was already rolled back".to_string());
    }
    if journal.phase != TakeoverPhase::RollingBack {
        let plan: TakeoverPlan = journal.plan.clone();
        if !confirm(&plan)? {
            return Ok(TakeoverOutcome::Declined);
        }
        journal.phase = TakeoverPhase::RollingBack;
        write_journal(journal_path.as_path(), &journal)?;
    }
    rollback_journal(&mut journal, journal_path.as_path())?;
    return Ok(TakeoverOutcome::RolledBack);
}

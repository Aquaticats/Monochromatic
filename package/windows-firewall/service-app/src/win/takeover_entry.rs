//! What:
//!     The `takeover-plan`,
//!     `takeover` and `takeover-rollback` entry points.
//! Why:
//!     They confirm a current plan,
//!     resume a killed step and roll back through the same journal helpers.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function planCommand(currentExe: string, programFolder?: string): TakeoverPlan
//! export function confirmAndApply(...): TakeoverOutcome
//! export function rollbackCommand(...): TakeoverOutcome
//! ```

/// What:
///     `Path` is the standard library's borrowed file-system path and `PathBuf` is its owned sibling,
///     as `&str` and `String` are for text.
/// Why:
///     `plan_command` and `confirm_and_apply` take borrowed `&Path` arguments for the current program
///     and overridden program folder,
///     and build the journal and program folder as owned `PathBuf` values.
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
///     `ServiceData` is the stored service state record the new state file keeps.
/// Why:
///     A fresh apply builds the prepared `ServiceData` from the fresh computation
///     and stores it in the journal for rollback and later writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from './data.ts';
/// ```
use crate::data::ServiceData;
/// What:
///     `TakeoverFailure` is the failure value with its ending name and a readable message.
/// Why:
///     `confirm_and_apply` returns `Result<TakeoverOutcome, TakeoverFailure>` and builds it
///     through `failed`,
///     `plan_changed` and `rollback_failed` for each failure ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailure } from './takeover_command_failure.ts';
/// ```
use crate::takeover_command_failure::TakeoverFailure;
/// What:
///     `TAKEOVER_JOURNAL_FILE` is the journal file name `takeover-state.json` from `src/takeover_files.rs`.
/// Why:
///     Both `plan_command` and `confirm_and_apply` join this name onto the service data folder
///     to reach the one trusted record path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKEOVER_JOURNAL_FILE } from './takeover_files.ts';
/// ```
use crate::takeover_files::TAKEOVER_JOURNAL_FILE;
/// What:
///     `JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, plan_flags_for_phase, write_journal` handle the record.
/// Why:
///     The entry points load the journal,
///     branch on its phase to resume or refuse,
///     build a fresh journal at `JOURNAL_VERSION` and write it;
///     `plan_command` names unfinished and put-back states from the record and marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, planFlagsForPhase, writeJournal } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
    plan_flags_for_phase,
    write_journal,
};
/// What:
///     `state_from_computation` builds the new `ServiceData` from a takeover computation.
/// Why:
///     `confirm_and_apply` stores the freshly computed service state as the journal's `new_state`
///     before the forward phases write it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { stateFromComputation } from './takeover_prepared.ts';
/// ```
use crate::takeover_prepared::state_from_computation;
/// What:
///     `TakeoverPlan` is the report record with counts,
///     trust state and kept reasons;
///     `no_older_plan` builds the plan for a PC with no older version;
///     `refused_record_plan` builds a refused plan carrying record trust problems;
///     and `unreadable_plan` builds a plan naming unreadable inputs.
/// Why:
///     `plan_command` returns one of these plans,
///     and `confirm_and_apply` compares the confirmed plan
///     with the fresh one and keeps the final plan in the `Done` outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, noOlderPlan, refusedRecordPlan, unreadablePlan } from './takeover_report.ts';
/// ```
use crate::takeover_report::{
    TakeoverPlan,
    no_older_plan,
    refused_record_plan,
    unreadable_plan,
};
/// What:
///     `StoredFirewallRule` is one Windows firewall rule stored as plain serializable fields in the journal.
/// Why:
///     `confirm_and_apply` converts the fresh computation's old rules to remove into `StoredFirewallRule`
///     values for the journal,
///     so rollback restores each exact removed rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { StoredFirewallRule } from './takeover_stored_rule.ts';
/// ```
use crate::takeover_stored_rule::StoredFirewallRule;
/// What:
///     `data_folder` returns the service data folder path `%ProgramData%\wfwc`.
/// Why:
///     Both entry points join the journal name onto it,
///     and the fresh journal stores that folder as text for the later phases and rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { dataFolder } from './acl.ts';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `TakeoverOutcome` names how an apply ended (`Done` with its plan,
///     `Declined` or `RolledBack`),
///     and `run_with_rollback` runs the forward phases and rolls back on a failed step.
/// Why:
///     `confirm_and_apply` returns the outcome values and runs both a fresh and a resumed apply
///     through `run_with_rollback`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverOutcome, runWithRollback } from './takeover_apply.ts';
/// ```
use crate::win::takeover_apply::{
    TakeoverOutcome,
    run_with_rollback,
};
/// What:
///     `TakeoverPreparation` is the result of observing the installation
///     (`NoOlder`,
///     `Refused` with a plan or `Ready` with the observed values),
///     and `prepare_takeover` checks for an older install and computes the plan.
/// Why:
///     Both `plan_command` and `confirm_and_apply` call `prepare_takeover`
///     and branch on those three variants to build their plan or journal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPreparation, prepareTakeover } from './takeover_observe.ts';
/// ```
use crate::win::takeover_observe::{
    TakeoverPreparation,
    prepare_takeover,
};
/// What:
///     `JournalLoad` is the result of reading the record (`Trusted`,
///     `Refused` or `Absent`);
///     `load_takeover_record` checks trust and reads the record;
///     `UntrustedRecordAction` is `Refused` or `PutAside`;
///     `plan_untrusted_record` names the untrusted items a plan would put aside;
///     and `resolve_untrusted_record` puts them aside before apply.
/// Why:
///     `plan_command` uses `plan_untrusted_record` to report untrusted items,
///     `confirm_and_apply` uses `resolve_untrusted_record` to move them,
///     and both load the record through `load_takeover_record`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JournalLoad, UntrustedRecordAction, loadTakeoverRecord, planUntrustedRecord,
///   resolveUntrustedRecord } from './takeover_record.ts';
/// ```
use crate::win::takeover_record::{
    JournalLoad,
    UntrustedRecordAction,
    load_takeover_record,
    plan_untrusted_record,
    resolve_untrusted_record,
};
/// What:
///     `rollback_journal` restores the older version from the journal:
///     old rules,
///     data files,
///     programs,
///     settings and the old service.
/// Why:
///     A resumed command whose journal phase is `RollingBack` calls it to finish the rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollbackJournal } from './takeover_rollback.ts';
/// ```
use crate::win::takeover_rollback::rollback_journal;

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
    let data: PathBuf = data_folder();
    let journal_path: PathBuf = data.join(TAKEOVER_JOURNAL_FILE);
    match load_takeover_record(data.as_path(), journal_path.as_path())? {
        JournalLoad::Refused {
            problems,
        } => match plan_untrusted_record(
            current_exe,
            data.as_path(),
            journal_path.as_path(),
            problems,
        )? {
            UntrustedRecordAction::Refused {
                problems: refused_problems,
            } => return Ok(refused_record_plan(refused_problems)),
            UntrustedRecordAction::PutAside {
                names,
            } => {
                let mut plan: TakeoverPlan = no_older_plan();
                plan.put_aside = names;
                return Ok(plan);
            }
        },
        JournalLoad::Trusted {
            journal,
        } => match journal.phase {
            TakeoverPhase::RolledBack => {}
            TakeoverPhase::Done => {
                let folder: PathBuf = PathBuf::from(journal.program_folder.as_str());
                let marker =
                    crate::win::takeover_files_windows::read_layout_marker(folder.as_path());
                let mut plan: TakeoverPlan = journal.plan.clone();
                let flags = plan_flags_for_phase(journal.phase, marker);
                plan.unfinished = flags.unfinished;
                plan.rolling_back = flags.rolling_back;
                return Ok(plan);
            }
            _ => {
                // What:
                //     `journal.plan.clone()` copies the plan the unfinished record kept.
                // Why:
                //     The offer screen can show its numbers again without changing the record.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const plan = { ...journal.plan };
                // ```
                let mut plan: TakeoverPlan = journal.plan.clone();
                // What:
                //     `plan_flags_for_phase` names the record's plan state for this phase and marker.
                // Why:
                //     Putting the older version back has its own field and is never inferred from error words.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const flags = planFlagsForPhase(journal.phase, InstallMarker.Missing);
                // plan.unfinished = flags.unfinished;
                // plan.rolling_back = flags.rolling_back;
                // ```
                let flags =
                    plan_flags_for_phase(journal.phase, wfwc_rule_core::InstallMarker::Missing);
                plan.unfinished = flags.unfinished;
                plan.rolling_back = flags.rolling_back;
                // What:
                //     `Ok(plan)` wraps the marked report as a successful plan result.
                // Why:
                //     The caller reads plan JSON and shows the half-done or put-back screen.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // return plan;
                // ```
                return Ok(plan);
            }
        },
        JournalLoad::Absent => {}
    }
    let prepared = prepare_takeover(current_exe, program_folder_override);
    return match prepared {
        Ok(preparation) => match preparation {
            TakeoverPreparation::NoOlder => Ok(no_older_plan()),
            TakeoverPreparation::Refused {
                plan,
            } => Ok(*plan),
            TakeoverPreparation::Ready {
                ready,
            } => Ok(ready.computation.plan.clone()),
        },
        Err(error) => Ok(unreadable_plan(vec![error])),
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
    pause_at_phase: Option<TakeoverPhase>,
    progress: &mut dyn FnMut(&'static str, usize, usize),
    confirm: &mut dyn FnMut(&TakeoverPlan) -> Result<bool, String>,
) -> Result<TakeoverOutcome, TakeoverFailure> {
    let data: PathBuf = data_folder();
    let journal_path: PathBuf = data.join(TAKEOVER_JOURNAL_FILE);
    let source_folder: PathBuf = match current_exe.parent() {
        Some(parent) => parent.to_path_buf(),
        None => {
            return Err(TakeoverFailure::failed(
                "cannot find the folder holding the new programs".to_string(),
            ));
        }
    };
    match load_takeover_record(data.as_path(), journal_path.as_path())? {
        JournalLoad::Refused {
            problems,
        } => match resolve_untrusted_record(
            current_exe,
            data.as_path(),
            journal_path.as_path(),
            problems,
        )? {
            UntrustedRecordAction::Refused {
                problems: refused_problems,
            } => {
                return Err(TakeoverFailure::failed(format!(
                    "the takeover record was not trusted: {}",
                    refused_problems.join("; ")
                )));
            }
            UntrustedRecordAction::PutAside {
                ..
            } => {}
        },
        JournalLoad::Trusted {
            journal: loaded,
        } => {
            let mut journal: TakeoverJournal = *loaded;
            match journal.phase {
                TakeoverPhase::RollingBack => {
                    rollback_journal(&mut journal, journal_path.as_path(), progress).map_err(
                        |error| {
                            return TakeoverFailure::rollback_failed(error).with_putting_back(true);
                        },
                    )?;
                    return Ok(TakeoverOutcome::RolledBack {
                        old_service_was_running: journal.old_service_was_running,
                    });
                }
                TakeoverPhase::Done => {
                    let folder: PathBuf = PathBuf::from(journal.program_folder.as_str());
                    crate::win::takeover_files_windows::write_final_layout_marker(
                        folder.as_path(),
                    )?;
                    return Ok(TakeoverOutcome::Done {
                        plan: Box::new(journal.plan),
                    });
                }
                TakeoverPhase::RolledBack => {}
                _ => {
                    run_with_rollback(
                        &mut journal,
                        journal_path.as_path(),
                        source_folder.as_path(),
                        pause_at_phase,
                        progress,
                    )?;
                    return Ok(TakeoverOutcome::Done {
                        plan: Box::new(journal.plan),
                    });
                }
            }
        }
        JournalLoad::Absent => {}
    }
    let preparation = prepare_takeover(current_exe, program_folder_override)?;
    let first_ready = match preparation {
        TakeoverPreparation::NoOlder => {
            return Err(TakeoverFailure::failed(
                "no older wfwc installation was found".to_string(),
            ));
        }
        TakeoverPreparation::Refused {
            plan,
        } => {
            return Err(TakeoverFailure::failed(format!(
                "the older watch list was not trusted: {}",
                plan.problems.join("; ")
            )));
        }
        TakeoverPreparation::Ready {
            ready,
        } => ready,
    };
    let confirmed_plan: TakeoverPlan = first_ready.computation.plan.clone();
    if !confirm(&confirmed_plan)? {
        return Ok(TakeoverOutcome::Declined);
    }
    let fresh_ready = match prepare_takeover(current_exe, program_folder_override)? {
        TakeoverPreparation::Ready {
            ready,
        } => ready,
        TakeoverPreparation::NoOlder
        | TakeoverPreparation::Refused {
            ..
        } => {
            return Err(TakeoverFailure::plan_changed(
                "the older installation changed after confirmation; nothing was changed"
                    .to_string(),
            ));
        }
    };
    let fresh_plan: TakeoverPlan = fresh_ready.computation.plan.clone();
    if fresh_plan.folders != confirmed_plan.folders
        || fresh_plan.folder_answers != confirmed_plan.folder_answers
        || fresh_plan.folders_kept != confirmed_plan.folders_kept
        || fresh_plan.single_programs != confirmed_plan.single_programs
        || fresh_plan.programs != confirmed_plan.programs
        || fresh_plan.rules_kept != confirmed_plan.rules_kept
    {
        return Err(TakeoverFailure::plan_changed(format!(
            "the takeover plan changed after confirmation (folders {} to {}, programs {} to {}, kept rules {} to {}); nothing was changed",
            confirmed_plan.folders,
            fresh_plan.folders,
            confirmed_plan.programs,
            fresh_plan.programs,
            confirmed_plan.rules_kept,
            fresh_plan.rules_kept
        )));
    }
    let final_plan: TakeoverPlan = fresh_plan;
    let new_state: ServiceData = state_from_computation(&fresh_ready.computation);
    let old_rules_removed: Vec<StoredFirewallRule> = fresh_ready
        .computation
        .old_rules_to_remove
        .iter()
        .map(StoredFirewallRule::from)
        .collect();
    let mut journal = TakeoverJournal {
        version: JOURNAL_VERSION,
        phase: TakeoverPhase::Prepared,
        data_folder: fresh_ready.data_folder.to_string_lossy().into_owned(),
        program_folder: fresh_ready.program_folder.to_string_lossy().into_owned(),
        source_program_folder: source_folder.to_string_lossy().into_owned(),
        old_service_was_running: fresh_ready.old_service_was_running,
        old_service_configuration: fresh_ready.old_service_configuration,
        installed_command_binary: false,
        installed_popup_binary: false,

        old_popup_binary: false,
        new_service_fingerprint: crate::takeover_fingerprint::FileFingerprint::default(),
        new_state,
        old_rules_removed,
        plan: final_plan.clone(),
    };
    write_journal(journal_path.as_path(), &journal)?;
    run_with_rollback(
        &mut journal,
        journal_path.as_path(),
        source_folder.as_path(),
        pause_at_phase,
        progress,
    )?;
    return Ok(TakeoverOutcome::Done {
        plan: Box::new(final_plan),
    });
}

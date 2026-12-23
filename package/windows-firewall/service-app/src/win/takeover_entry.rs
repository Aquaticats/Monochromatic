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
///     `Path, PathBuf` name file and folder places as borrowed or owned paths.
/// Why:
///     The commands pass the program folder and journal path as standard paths.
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
///     `ServiceData` hold the stored service state records this module writes.
/// Why:
///     The journal carries the prepared service state whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ServiceData } from 'crate::data';
/// ```
use crate::data::ServiceData;
/// What:
///     `TAKEOVER_JOURNAL_FILE` names the takeover journal inside the data folder.
/// Why:
///     All three commands load the same trusted record path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKEOVER_JOURNAL_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::TAKEOVER_JOURNAL_FILE;
/// What:
///     `JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, write_journal` carry the takeover journal version,
///     phases and file helpers.
/// Why:
///     Every phase is recorded before the next step so a killed takeover can resume.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JOURNAL_VERSION, TakeoverJournal, TakeoverPhase, write_journal } from 'crate::takeover_journal';
/// ```
use crate::takeover_journal::{
    JOURNAL_VERSION,
    TakeoverJournal,
    TakeoverPhase,
    write_journal,
};
/// What:
///     `old_removed_rules, state_from_computation` build the prepared state and old rule list.
/// Why:
///     Both files must exist whole before the older service stops.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { old_removed_rules, state_from_computation } from 'crate::takeover_prepared';
/// ```
use crate::takeover_prepared::state_from_computation;
/// What:
///     `TakeoverPlan, no_older_plan, refused_record_plan, unreadable_plan` hold the report values the commands print.
/// Why:
///     The person confirms the same values that apply later writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan, no_older_plan, refused_record_plan, unreadable_plan } from 'crate::takeover_report';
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
///     `data_folder` names the shared data folder.
/// Why:
///     The takeover record lives inside it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { data_folder } from 'crate::win::acl';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `TakeoverOutcome, run_with_rollback` run the resumable step and return its result.
/// Why:
///     The commands share one resumable implementation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverOutcome, run_with_rollback } from './takeover_apply';
/// ```
use crate::win::takeover_apply::{
    TakeoverOutcome,
    run_with_rollback,
};
/// What:
///     `TakeoverPreparation, prepare_takeover` observe the older installation,
///     folders,
///     programs and firewall rules.
/// Why:
///     The commander receives plain observations from the Windows boundary.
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
///     `JournalLoad, load_takeover_record, UntrustedRecordAction, plan_untrusted_record, resolve_untrusted_record` load the trusted record and handle untrusted items.
/// Why:
///     An ordinary user can create a made-up record and only trusted records may drive takeover.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JournalLoad, UntrustedRecordAction, load_takeover_record, plan_untrusted_record, resolve_untrusted_record } from 'crate::win::takeover_record';
/// ```
use crate::win::takeover_record::{
    JournalLoad,
    UntrustedRecordAction,
    load_takeover_record,
    plan_untrusted_record,
    resolve_untrusted_record,
};
/// What:
///     `rollback_journal` restores the older version from the journal.
/// Why:
///     A failed or requested rollback uses the same idempotent steps.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollback_journal } from 'crate::win::takeover_rollback';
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
            TakeoverPhase::RollingBack => {
                return Err(
                    "a rollback is in progress; run takeover-rollback or takeover to finish it"
                        .to_string(),
                );
            }
            TakeoverPhase::RolledBack => {}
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
                //     `journal.phase.is_unfinished()` tells whether the record still has work to finish.
                // Why:
                //     The command shows that the take-over is half done and asks to go on.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // plan.unfinished = isUnfinished(journal.phase);
                // ```
                plan.unfinished = journal.phase.is_unfinished();
                // What:
                //     `Ok(plan)` wraps the marked report as a successful plan result.
                // Why:
                //     The caller reads plan JSON and shows the half-done screen.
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
) -> Result<TakeoverOutcome, String> {
    let data: PathBuf = data_folder();
    let journal_path: PathBuf = data.join(TAKEOVER_JOURNAL_FILE);
    let source_folder: PathBuf = match current_exe.parent() {
        Some(parent) => parent.to_path_buf(),
        None => return Err("cannot find the folder holding the new programs".to_string()),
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
                return Err(format!(
                    "the takeover record was not trusted: {}",
                    refused_problems.join("; ")
                ));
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
                    rollback_journal(&mut journal, journal_path.as_path(), progress)?;
                    return Ok(TakeoverOutcome::RolledBack);
                }
                TakeoverPhase::Done => {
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
            return Err(
                "the older installation changed after confirmation; nothing was changed"
                    .to_string(),
            );
        }
    };
    let fresh_plan: TakeoverPlan = fresh_ready.computation.plan.clone();
    if fresh_plan.folders != confirmed_plan.folders
        || fresh_plan.programs != confirmed_plan.programs
        || fresh_plan.rules_kept != confirmed_plan.rules_kept
    {
        return Err(format!(
            "the takeover plan changed after confirmation (folders {} to {}, programs {} to {}, kept rules {} to {}); nothing was changed",
            confirmed_plan.folders,
            fresh_plan.folders,
            confirmed_plan.programs,
            fresh_plan.programs,
            confirmed_plan.rules_kept,
            fresh_plan.rules_kept
        ));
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
    confirm: &mut dyn FnMut(&TakeoverPlan) -> Result<bool, String>,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> Result<TakeoverOutcome, String> {
    let data: PathBuf = data_folder();
    let journal_path: PathBuf = data.join(TAKEOVER_JOURNAL_FILE);
    let current_exe: PathBuf = std::env::current_exe()
        .map_err(|error| return format!("cannot find the program path: {error}"))?;
    let mut journal: TakeoverJournal =
        match load_takeover_record(data.as_path(), journal_path.as_path())? {
            JournalLoad::Absent => {
                return Err("no takeover record was found to roll back".to_string());
            }
            JournalLoad::Refused {
                problems,
            } => {
                match resolve_untrusted_record(
                    current_exe.as_path(),
                    data.as_path(),
                    journal_path.as_path(),
                    problems,
                )? {
                    UntrustedRecordAction::Refused {
                        problems: refused_problems,
                    } => {
                        return Err(format!(
                            "the takeover record was not trusted: {}",
                            refused_problems.join("; ")
                        ));
                    }
                    UntrustedRecordAction::PutAside {
                        ..
                    } => {
                        return Err("no takeover record was found to roll back".to_string());
                    }
                }
            }
            JournalLoad::Trusted {
                journal,
            } => *journal,
        };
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
    rollback_journal(&mut journal, journal_path.as_path(), progress)?;
    return Ok(TakeoverOutcome::RolledBack);
}

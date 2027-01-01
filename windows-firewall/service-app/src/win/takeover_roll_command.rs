//! Rollback command after confirmation.

/// What:
///     `PathBuf` holds the derived journal and record paths.
/// Why:
///     Rollback builds its paths itself and takes none from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { PathBuf } from 'std::path';
/// ```
use std::path::PathBuf;

/// What:
///     `TakeoverFailure` carries the machine ending and plain error text.
/// Why:
///     Rollback failures report whether going back itself failed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailure } from 'crate::takeover_command_failure';
/// ```
use crate::takeover_command_failure::TakeoverFailure;
/// What:
///     `TAKEOVER_JOURNAL_FILE` names the take-over journal inside the data folder.
/// Why:
///     Rollback loads the same trusted record path the take-over wrote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TAKEOVER_JOURNAL_FILE } from 'crate::takeover_files';
/// ```
use crate::takeover_files::TAKEOVER_JOURNAL_FILE;
/// What:
///     `TakeoverJournal, TakeoverPhase, write_journal` load and record the rollback phase.
/// Why:
///     A stopped rollback resumes from `rolling_back` on the next run.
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
///     `TakeoverPlan` holds the numbers and old rule list rollback shows.
/// Why:
///     The command asks once with the recorded plan before changing anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPlan } from 'crate::takeover_report';
/// ```
use crate::takeover_report::TakeoverPlan;
/// What:
///     `data_folder` names the privileged service data folder.
/// Why:
///     Rollback derives the journal path itself instead of taking one from outside.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { data_folder } from 'crate::win::acl';
/// ```
use crate::win::acl::data_folder;
/// What:
///     `TakeoverOutcome` is the rollback result shown by the command.
/// Why:
///     Declining and finishing rollback stay distinct outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverOutcome } from 'crate::win::takeover_apply';
/// ```
use crate::win::takeover_apply::TakeoverOutcome;
/// What:
///     `mark_rollback_in_progress` best-effort marks the folder as being taken over while rollback can fail.
/// Why:
///     A failed rollback keeps the take-over marker text when it can,
///     and a marker that cannot be written never stops putting the older version back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markRollbackInProgress } from './takeover_files_windows';
/// ```
use crate::win::takeover_files_windows::mark_rollback_in_progress;
/// What:
///     `load_takeover_record, JournalLoad, UntrustedRecordAction, resolve_untrusted_record` check the record.
/// Why:
///     Rollback refuses or puts aside a record ordinary users could have written.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { load_takeover_record, JournalLoad, UntrustedRecordAction, resolve_untrusted_record } from 'crate::win::takeover_record';
/// ```
use crate::win::takeover_record::{
    JournalLoad,
    UntrustedRecordAction,
    load_takeover_record,
    resolve_untrusted_record,
};
/// What:
///     `rollback_journal` restores old rules,
///     files and service settings.
/// Why:
///     The command shares that rollback path with a failed take-over.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollback_journal } from 'crate::win::takeover_rollback';
/// ```
use crate::win::takeover_rollback::rollback_journal;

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
) -> Result<TakeoverOutcome, TakeoverFailure> {
    let data: PathBuf = data_folder();
    let journal_path: PathBuf = data.join(TAKEOVER_JOURNAL_FILE);
    let current_exe: PathBuf = std::env::current_exe().map_err(|error| {
        return TakeoverFailure::failed(format!("cannot find the program path: {error}"));
    })?;
    let mut journal: TakeoverJournal =
        match load_takeover_record(data.as_path(), journal_path.as_path())? {
            JournalLoad::Absent => {
                return Err(TakeoverFailure::failed(
                    "no takeover record was found to roll back".to_string(),
                ));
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
                        return Err(TakeoverFailure::failed(format!(
                            "the takeover record was not trusted: {}",
                            refused_problems.join("; ")
                        )));
                    }
                    UntrustedRecordAction::PutAside {
                        ..
                    } => {
                        return Err(TakeoverFailure::failed(
                            "no takeover record was found to roll back".to_string(),
                        ));
                    }
                }
            }
            JournalLoad::Trusted {
                journal,
            } => *journal,
        };
    if journal.phase == TakeoverPhase::RolledBack {
        return Err(TakeoverFailure::failed(
            "the takeover was already rolled back".to_string(),
        ));
    }
    if journal.phase != TakeoverPhase::RollingBack {
        let plan: TakeoverPlan = journal.plan.clone();
        if !confirm(&plan)? {
            return Ok(TakeoverOutcome::Declined);
        }
        let folder: PathBuf = PathBuf::from(journal.program_folder.as_str());
        // The marker is only a hint; a marker that cannot be written must not stop making the record.
        mark_rollback_in_progress(folder.as_path());
        journal.phase = TakeoverPhase::RollingBack;
        write_journal(journal_path.as_path(), &journal)?;
    }
    rollback_journal(&mut journal, journal_path.as_path(), progress)
        .map_err(|error| return TakeoverFailure::rollback_failed(error).with_putting_back(true))?;
    return Ok(TakeoverOutcome::RolledBack {
        old_service_was_running: journal.old_service_was_running,
    });
}

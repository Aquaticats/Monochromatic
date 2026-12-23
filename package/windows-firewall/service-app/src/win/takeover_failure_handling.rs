//! What:
//!     What one failed forward take-over step does next:
//!     stop at its saved step while Windows shuts down,
//!     or record `rolling_back` and put the older version back.
//! Why:
//!     Keeping this decision in one file leaves the forward phases in their own file
//!     and makes every failed step obey the shutdown rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function handleForwardFailure(journal: TakeoverJournal, journalPath: string, error: string, progress: ProgressFn): TakeoverFailure
//! ```

/// What:
///     `Path` is the standard library's borrowed file-system path.
/// Why:
///     `handle_forward_failure` writes the journal at the borrowed path the forward run used.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: a string path is enough in Node.
/// ```
use std::path::Path;

/// What:
///     `TakeoverFailure` is the command failure value with its readable message and ending name.
/// Why:
///     `handle_forward_failure` returns the same failure type the forward phases report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailure } from '../takeover_command_failure.ts';
/// ```
use crate::takeover_command_failure::TakeoverFailure;
/// What:
///     `TakeoverJournal` and `write_journal` record the phase and its prepared values.
/// Why:
///     The failure handler sets the journal phase to `rolling_back` and writes it before rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverJournal, writeJournal } from '../takeover_journal.ts';
/// ```
use crate::takeover_journal::{
    TakeoverJournal,
    write_journal,
};
/// What:
///     `FailureResponse`,
///     `failure_response` and `phase_after_failure` decide whether a failure rolls back.
/// Why:
///     A failure while Windows shuts down keeps the saved step and never starts rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FailureResponse, failureResponse, phaseAfterFailure } from '../takeover_shutdown.ts';
/// ```
use crate::takeover_shutdown::{
    FailureResponse,
    failure_response,
    phase_after_failure,
};
/// What:
///     `TakeoverStepError` carries the step message and its structured reason.
/// Why:
///     The failure handler sends the reason in the ending line and checks shutdown on the message.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverStepError } from '../takeover_step_error.ts';
/// ```
use crate::takeover_step_error::TakeoverStepError;
/// What:
///     `rollback_journal` restores the older version from the journal.
/// Why:
///     Every not-shutdown failure enters rollback through this one call.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { rollbackJournal } from './takeover_rollback.ts';
/// ```
use crate::win::takeover_rollback::rollback_journal;
/// What:
///     `windows_is_shutting_down` asks Windows whether this session is shutting down.
/// Why:
///     Windows starts no service while shutting down,
///     and its answer joins the error-code check in the one failure decision.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { windowsIsShuttingDown } from './takeover_shutdown_windows.ts';
/// ```
use crate::win::takeover_shutdown_windows::windows_is_shutting_down;
/// What:
///     `TakeoverFailureReason` is the reason kind rule-core turns into plain words.
/// Why:
///     Shutdown failure carries its own reason so the screen says Windows was shutting down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailureReason } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::TakeoverFailureReason;

/// What:
///     `handle_forward_failure` decides between keeping the saved step and rolling back,
///     and returns the failure the command reports.
/// Why:
///     One place asks about Windows shutdown and records `rolling_back` only when rollback begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function handleForwardFailure(journal: TakeoverJournal, journalPath: string, error: string, progress: ProgressFn): TakeoverFailure {
///   const response = failureResponse(windowsIsShuttingDown(), error);
///   journal.phase = phaseAfterFailure(journal.phase, response);
///   if (response === 'stop_at_step') return TakeoverFailure.failed(`Windows is shutting down...`);
///   ...
/// }
/// ```
pub(crate) fn handle_forward_failure(
    journal: &mut TakeoverJournal,
    journal_path: &Path,
    error: TakeoverStepError,
    progress: &mut dyn FnMut(&'static str, usize, usize),
) -> TakeoverFailure {
    // `error_text` is the readable message the shutdown check reads.
    let error_text: String = error.message;
    // `reason` is the structured why the screen prints under `Why:`.
    let reason: TakeoverFailureReason = error.reason;
    // `failure_response` combines Windows' shutdown metric with error 1115 in the failure text.
    let response: FailureResponse =
        failure_response(windows_is_shutting_down(), error_text.as_str());
    // `phase_after_failure` keeps the saved phase for shutdown and returns `rolling_back` otherwise.
    journal.phase = phase_after_failure(journal.phase, response);
    if response == FailureResponse::StopAtStep {
        // `TakeoverFailure::failed` reports the saved step without writing the journal or rolling back.
        return TakeoverFailure::failed(format!(
            "Windows is shutting down, so taking over stopped at its saved step {} and nothing was put back: {error_text}",
            journal.phase.name()
        ))
        .with_reason(TakeoverFailureReason::Shutdown);
    }
    // `write_journal` records `rolling_back` before the first rollback change.
    let journal_write = write_journal(journal_path, journal);
    // `rollback_journal` restores the older version only after the rolling-back record was written.
    let rollback_result: Result<(), String> = match journal_write {
        Ok(()) => rollback_journal(journal, journal_path, progress),
        Err(write_error) => Err(write_error),
    };
    // `match` builds the ending that says whether rollback restored the older version.
    return match rollback_result {
        Ok(()) => TakeoverFailure::failed(format!(
            "takeover failed: {error_text}; the older version was restored"
        ))
        .with_reason(reason),
        Err(rollback_error) => TakeoverFailure::rollback_failed(format!(
            "takeover failed: {error_text}; rollback also failed: {rollback_error}"
        ))
        .with_reason(reason)
        .with_going_back_reason(TakeoverFailureReason::Other {
            message: rollback_error,
        }),
    };
}

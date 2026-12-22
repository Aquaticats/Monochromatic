//! What:
//!  Whether the refusal of an attempt's auto-push reached the person.
//! Why:
//!  The service pushes after the commit returned,
//!  so a non-fast-forward refusal may appear on the attempt's own stderr
//!  or on the stderr of a later wrapped command.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { rejectionReachedPerson } from './push-rejection-fixture.ts';
//! ```

/// Import the attempt and auxiliary ledger records the decision reads.
/// What:
///     `AttemptRecord` carries the attempt,
///     its mode,
///     its start time and stderr,
///     and `AuxiliaryRecord` carries a non-commit command's wrapper flag and stderr.
/// Why:
///     The captured rejection fixture uses these exact record shapes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { AttemptRecord, AuxiliaryRecord } from './ledger-fixture.ts';
/// ```
use crate::concurrent_report_ledger_model::{
    AttemptMode,
    AttemptRecord,
    AuxiliaryRecord,
};

/// What:
///  Git's reason for refusing a push that does not fast-forward the remote branch.
/// Why:
///  The rejection must name the non-fast-forward refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NON_FAST_FORWARD = 'non-fast-forward';
/// ```
pub const NON_FAST_FORWARD: &str = "non-fast-forward";

/// What:
///  The note the wrapper prints after every failed auto-push.
/// Why:
///  The refusal reaches the person only together with this wrapper note.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const PUSH_FAILED_NOTE = 'auto-push to origin failed';
/// ```
pub const PUSH_FAILED_NOTE: &str = "auto-push to origin failed";

/// What:
///  The line the wrapper prints when its reconcile of a stale push cannot publish.
/// Why:
///  This is the second wrapper message that says the commit was not published.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const RECONCILE_FAILED_LINE = 'auto-push: not published:';
/// ```
pub const RECONCILE_FAILED_LINE: &str = "auto-push: not published:";

/// What:
///  Whether one stderr shows Git's non-fast-forward refusal and a wrapper publish-failure line.
/// Why:
///  Both parts are needed before the refusal counts as reaching the person.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// stderr.includes(NON_FAST_FORWARD) && (stderr.includes(PUSH_FAILED_NOTE) || stderr.includes(RECONCILE_FAILED_LINE))
/// ```
pub fn surfaces_push_rejection(stderr: &str) -> bool {
    if !stderr.contains(NON_FAST_FORWARD) {
        return false;
    }
    if stderr.contains(PUSH_FAILED_NOTE) {
        return true;
    }
    return stderr.contains(RECONCILE_FAILED_LINE);
}

/// What:
///  Whether the rejection of an attempt's push reached the person.
/// Why:
///  The attempt's own stderr counts first,
///  then any later non-foreign attempt and any wrapper auxiliary command.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// rejectionReachedPerson({ attempt, attempts, auxiliaries }): boolean
/// ```
pub fn rejection_reached_person(
    attempt: &AttemptRecord,
    attempts: &[AttemptRecord],
    auxiliaries: &[AuxiliaryRecord],
) -> bool {
    if surfaces_push_rejection(attempt.outcome.stderr.as_str()) {
        return true;
    }
    for other in attempts {
        if other.started_at > attempt.started_at
            && other.mode != AttemptMode::Foreign
            && surfaces_push_rejection(other.outcome.stderr.as_str())
        {
            return true;
        }
    }
    for auxiliary in auxiliaries {
        if auxiliary.wrapper && surfaces_push_rejection(auxiliary.outcome.stderr.as_str()) {
            return true;
        }
    }
    return false;
}

/// What:
///  Captured-fixture controls for the push rejection decision.
/// Why:
///  Keeps test functions in a sidecar file as the repository's Rust rules require.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // see concurrent_git_read_push_rejection_tests.rs
/// ```
#[cfg(test)]
#[path = "concurrent_git_read_push_rejection_tests.rs"]
mod tests;

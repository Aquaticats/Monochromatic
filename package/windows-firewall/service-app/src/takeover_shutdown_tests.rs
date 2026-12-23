//! Controls for deciding when Windows shutdown stops a take-over without putting it back.

/// What:
///     `crate::takeover_journal::TakeoverPhase` is the saved phase value.
/// Why:
///     The controls check that shutdown keeps the phase the journal already held.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPhase } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::TakeoverPhase;
/// What:
///     `crate::takeover_shutdown` holds the shutdown text check and the failure response values.
/// Why:
///     The controls compare every way Windows reports shutdown and the phase that stays saved.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FailureResponse, errorReportsShutdown, failureResponse, phaseAfterFailure } from './takeover_shutdown.ts';
/// ```
use crate::takeover_shutdown::{
    FailureResponse,
    error_reports_shutdown,
    failure_response,
    phase_after_failure,
};

/// Every spelling of Windows error 1115 is recognised as a shutdown.
#[test]
fn shutdown_error_texts_are_recognised() {
    for text in [
        "StartServiceW failed: A system shutdown is in progress. (0x8007045B)",
        "cannot rename file: A system shutdown is in progress. (os error 1115)",
        "the service did not start: system shutdown is in progress",
        "OpenServiceW failed: 0x8007045b",
    ] {
        assert!(error_reports_shutdown(text), "{text}");
    }
    for text in [
        "cannot rename file: Access is denied. (os error 5)",
        "the service stopped before it finished starting",
        "the staged new wfwc.exe is missing",
    ] {
        assert!(!error_reports_shutdown(text), "{text}");
    }
}

/// Any failure during shutdown stops at the saved step and records rolling back otherwise.
#[test]
fn any_step_failure_during_shutdown_keeps_its_phase() {
    for phase in [
        TakeoverPhase::Prepared,
        TakeoverPhase::Staged,
        TakeoverPhase::Stopped,
        TakeoverPhase::RulesApplied,
        TakeoverPhase::BinariesSwapped,
        TakeoverPhase::ServiceConfigured,
        TakeoverPhase::FilesKept,
    ] {
        assert_eq!(
            failure_response(
                true,
                "cannot replace C:\\Program Files\\wfwc\\wfwc.exe: denied"
            ),
            FailureResponse::StopAtStep
        );
        assert_eq!(
            phase_after_failure(phase, FailureResponse::StopAtStep),
            phase
        );
    }
    assert_eq!(
        failure_response(
            false,
            "StartServiceW failed: A system shutdown is in progress. (0x8007045B)"
        ),
        FailureResponse::StopAtStep
    );
    assert_eq!(
        phase_after_failure(TakeoverPhase::RulesApplied, FailureResponse::PutBack),
        TakeoverPhase::RollingBack
    );
    assert_eq!(
        failure_response(false, "cannot open source: access denied"),
        FailureResponse::PutBack
    );
}

//! Controls for waiting while the service reports starting and failing at once when it stops.

/// What:
///     `crate::takeover_start_wait` holds the limit and the wait outcomes.
/// Why:
///     The controls check the limit beyond the old twenty seconds and the stopped-service failure.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SERVICE_START_WAIT_LIMIT_SECONDS, StartWaitOutcome, ServiceStartState, startWaitOutcome } from './takeover_start_wait.ts';
/// ```
use crate::takeover_start_wait::{
    SERVICE_START_WAIT_LIMIT_SECONDS,
    ServiceStartState,
    StartWaitOutcome,
    start_wait_outcome,
};

/// A service that says starting is waited for past twenty seconds,
/// up to the reasoned limit.
#[test]
fn starting_is_waited_for_past_twenty_seconds_and_times_out_at_the_limit() {
    const {
        assert!(
            SERVICE_START_WAIT_LIMIT_SECONDS > 20,
            "the limit must cover a service starting slower than the old twenty seconds"
        )
    };
    let after_restart: StartWaitOutcome = start_wait_outcome(
        ServiceStartState::Starting,
        25,
        SERVICE_START_WAIT_LIMIT_SECONDS,
    );
    assert_eq!(
        after_restart,
        StartWaitOutcome::StillStarting {
            elapsed_seconds: 25,
            limit_seconds: SERVICE_START_WAIT_LIMIT_SECONDS,
        }
    );
    let last: StartWaitOutcome = start_wait_outcome(
        ServiceStartState::Starting,
        SERVICE_START_WAIT_LIMIT_SECONDS - 1,
        SERVICE_START_WAIT_LIMIT_SECONDS,
    );
    assert!(matches!(last, StartWaitOutcome::StillStarting { .. }));
    assert_eq!(
        start_wait_outcome(
            ServiceStartState::Starting,
            SERVICE_START_WAIT_LIMIT_SECONDS,
            SERVICE_START_WAIT_LIMIT_SECONDS,
        ),
        StartWaitOutcome::TimedOut {
            limit_seconds: SERVICE_START_WAIT_LIMIT_SECONDS,
        }
    );
}

/// A stopped service fails at once even at the first poll,
/// and running succeeds at any second.
#[test]
fn stopped_fails_at_once_and_running_succeeds() {
    assert_eq!(
        start_wait_outcome(
            ServiceStartState::Stopped,
            0,
            SERVICE_START_WAIT_LIMIT_SECONDS,
        ),
        StartWaitOutcome::Stopped
    );
    assert_eq!(
        start_wait_outcome(
            ServiceStartState::Stopped,
            SERVICE_START_WAIT_LIMIT_SECONDS + 5,
            SERVICE_START_WAIT_LIMIT_SECONDS,
        ),
        StartWaitOutcome::Stopped
    );
    assert_eq!(
        start_wait_outcome(
            ServiceStartState::Running,
            0,
            SERVICE_START_WAIT_LIMIT_SECONDS,
        ),
        StartWaitOutcome::Running
    );
    assert_eq!(
        start_wait_outcome(
            ServiceStartState::Other,
            10,
            SERVICE_START_WAIT_LIMIT_SECONDS,
        ),
        StartWaitOutcome::StillStarting {
            elapsed_seconds: 10,
            limit_seconds: SERVICE_START_WAIT_LIMIT_SECONDS,
        }
    );
}

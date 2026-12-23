//! What:
//!     How long a started wfwc service is waited for while Windows reports it as starting.
//! Why:
//!     Right after a restart Windows takes longer than twenty seconds to start an automatic service,
//!     while a service that stopped must fail at once.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function startWaitOutcome(state: ServiceStartState, elapsedSeconds: number, limitSeconds: number): StartWaitOutcome
//! ```

/// What:
///     `SERVICE_START_WAIT_LIMIT_SECONDS` is how many seconds a service reported as starting is waited for.
/// Why:
///     Two minutes lets Windows finish starting pending services after a restart
///     while a service that never starts still ends with one clear timeout sentence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SERVICE_START_WAIT_LIMIT_SECONDS = 120;
/// ```
pub const SERVICE_START_WAIT_LIMIT_SECONDS: u64 = 120;

/// What:
///     `ServiceStartState` is what one service status query reported,
///     in the four states the wait treats differently.
/// Why:
///     Starting waits with a counting limit,
///     running succeeds,
///     stopped fails at once,
///     and every other state waits under the same limit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ServiceStartState = 'running' | 'stopped' | 'starting' | 'other';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceStartState {
    /// The service reports `SERVICE_RUNNING`.
    Running,
    /// The service reports `SERVICE_STOPPED`.
    Stopped,
    /// The service reports `SERVICE_START_PENDING`.
    Starting,
    /// Any other service-control-manager state.
    Other,
}

/// What:
///     `StartWaitOutcome` is what one wait step decides from the service state and elapsed seconds.
/// Why:
///     The caller returns success,
///     fails immediately on stopped,
///     reports the counting line,
///     or times out.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type StartWaitOutcome =
///   | { kind: 'running' }
///   | { kind: 'stopped' }
///   | { kind: 'still_starting'; elapsed_seconds: number; limit_seconds: number }
///   | { kind: 'timed_out'; limit_seconds: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StartWaitOutcome {
    /// The service reached the running state.
    Running,
    /// The service stopped before reaching running.
    Stopped,
    /// The service is still starting and the limit has not passed.
    StillStarting {
        /// Whole seconds waited so far.
        elapsed_seconds: u64,
        /// The limit in whole seconds.
        limit_seconds: u64,
    },
    /// The limit passed while the service still did not run or stop.
    TimedOut {
        /// The limit in whole seconds.
        limit_seconds: u64,
    },
}

/// What:
///     `start_wait_outcome` decides one wait step from the service state and elapsed seconds.
/// Why:
///     All the rules about starting,
///     stopping and the limit are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function startWaitOutcome(state: ServiceStartState, elapsedSeconds: number, limitSeconds: number): StartWaitOutcome {
///   if (state === 'running') return { kind: 'running' };
///   if (state === 'stopped') return { kind: 'stopped' };
///   if (elapsedSeconds >= limitSeconds) return { kind: 'timed_out', limitSeconds };
///   return { kind: 'still_starting', elapsedSeconds, limitSeconds };
/// }
/// ```
pub fn start_wait_outcome(
    state: ServiceStartState,
    elapsed_seconds: u64,
    limit_seconds: u64,
) -> StartWaitOutcome {
    if state == ServiceStartState::Running {
        // `Running` succeeds at once.
        return StartWaitOutcome::Running;
    }
    if state == ServiceStartState::Stopped {
        // `Stopped` fails at once without waiting for the limit.
        return StartWaitOutcome::Stopped;
    }
    if elapsed_seconds >= limit_seconds {
        // `TimedOut` carries the limit so the failure names it.
        return StartWaitOutcome::TimedOut {
            limit_seconds,
        };
    }
    // `StillStarting` carries the seconds already waited and the limit for the counting line.
    return StartWaitOutcome::StillStarting {
        elapsed_seconds,
        limit_seconds,
    };
}

/// What:
///     `mod tests` declares the start-wait decision controls.
/// Why:
///     The limit and the immediate failure on a stopped service are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_start_wait_tests.rs` beside `takeover_start_wait.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_start_wait_tests.rs"]
mod tests;

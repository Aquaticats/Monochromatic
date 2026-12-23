//! What:
//!     Deciding whether a failed take-over step may put the older version back,
//!     or whether Windows is shutting down and the saved step must be kept.
//! Why:
//!     Windows starts no service while it shuts down,
//!     so starting one there must stop the take-over where it is instead of rolling back halfway.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function failureResponse(systemShuttingDown: boolean, errorText: string): FailureResponse
//! ```

/// What:
///     `TakeoverPhase` is the saved step of the take-over journal,
///     a copy of the phase value the journal stores.
/// Why:
///     `phase_after_failure` returns the unchanged saved step when Windows is shutting down.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverPhase } from './takeover_journal.ts';
/// ```
use crate::takeover_journal::TakeoverPhase;

/// What:
///     `SHUTDOWN_OS_ERROR` is Windows error 1115,
///     `ERROR_SHUTDOWN_IN_PROGRESS`,
///     written in Rust's `(os error 1115)` form;
///     `SHUTDOWN_HRESULT_TEXT` is the same error as a Win32 HRESULT in lowercase.
/// Why:
///     A failed file or service call during shutdown may name this error only in its text,
///     and both spellings are matched without regard to letter case.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHUTDOWN_OS_ERROR = "(os error 1115)";
/// const SHUTDOWN_HRESULT_TEXT = "0x8007045b";
/// ```
pub const SHUTDOWN_OS_ERROR: &str = "(os error 1115)";
/// The Windows HRESULT spelling of error 1115 in lowercase text.
pub const SHUTDOWN_HRESULT_TEXT: &str = "0x8007045b";
/// What:
///     `SHUTDOWN_MESSAGE_TEXT` is the plain Windows message text for error 1115 in lowercase.
/// Why:
///     Windows and Rust may print the message without the numeric code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SHUTDOWN_MESSAGE_TEXT = "system shutdown is in progress";
/// ```
pub const SHUTDOWN_MESSAGE_TEXT: &str = "system shutdown is in progress";

/// What:
///     `FailureResponse` is what a failed forward step does next:
///     put the older version back,
///     or keep the saved step because Windows is shutting down.
/// Why:
///     One decision lets every failure path keep the journal and skip rollback during shutdown.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type FailureResponse = 'put_back' | 'stop_at_step';
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum FailureResponse {
    /// Put the older version back and record `rolling_back`.
    PutBack,
    /// Keep the saved step and change nothing because Windows is shutting down.
    StopAtStep,
}

/// What:
///     `error_reports_shutdown` says whether one failure text names Windows error 1115.
/// Why:
///     A step that failed because Windows is shutting down must not start a rollback.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function errorReportsShutdown(errorText: string): boolean {
///   const lower = errorText.toLowerCase();
///   return lower.includes("0x8007045b") || lower.includes("(os error 1115)") || lower.includes("system shutdown is in progress");
/// }
/// ```
pub fn error_reports_shutdown(error_text: &str) -> bool {
    // `.to_ascii_lowercase()` gives a lowercase copy so hex digits and words compare without case.
    let lower: String = error_text.to_ascii_lowercase();
    return lower.contains(SHUTDOWN_HRESULT_TEXT)
        || lower.contains(SHUTDOWN_OS_ERROR)
        || lower.contains(SHUTDOWN_MESSAGE_TEXT);
}

/// What:
///     `failure_response` chooses rollback or keeping the saved step after one forward failure.
/// Why:
///     Both `GetSystemMetrics(SM_SHUTTINGDOWN)` and the error text decide this once where rollback starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function failureResponse(systemShuttingDown: boolean, errorText: string): FailureResponse {
///   return systemShuttingDown || errorReportsShutdown(errorText) ? 'stop_at_step' : 'put_back';
/// }
/// ```
pub fn failure_response(
    system_shutting_down: bool,
    error_text: &str,
) -> FailureResponse {
    if system_shutting_down || error_reports_shutdown(error_text) {
        // `StopAtStep` keeps the journal's saved step and starts no rollback.
        return FailureResponse::StopAtStep;
    }
    // `PutBack` restores the older version as before.
    return FailureResponse::PutBack;
}

/// What:
///     `phase_after_failure` returns the journal phase recorded after a forward failure.
/// Why:
///     Shutdown keeps the last completed step so the next run goes on from it,
///     while a rollback records `rolling_back`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function phaseAfterFailure(phase: TakeoverPhase, response: FailureResponse): TakeoverPhase {
///   return response === 'put_back' ? TakeoverPhase.RollingBack : phase;
/// }
/// ```
pub fn phase_after_failure(
    phase: TakeoverPhase,
    response: FailureResponse,
) -> TakeoverPhase {
    // `match` selects the saved phase for shutdown or the rolling-back phase for a put-back.
    return match response {
        FailureResponse::PutBack => TakeoverPhase::RollingBack,
        FailureResponse::StopAtStep => phase,
    };
}

/// What:
///     `mod tests` declares the shutdown decision controls.
/// Why:
///     Recognising Windows shutdown and keeping the saved step are pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `takeover_shutdown_tests.rs` beside `takeover_shutdown.rs`.
/// ```
#[cfg(test)]
#[path = "takeover_shutdown_tests.rs"]
mod tests;

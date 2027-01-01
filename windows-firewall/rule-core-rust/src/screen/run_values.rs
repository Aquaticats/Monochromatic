//! What:
//!     The plain values the screens of running the take-over read:
//!     how the older version stands after a failure,
//!     what failed,
//!     and the raised part's final takeover result.
//! Why:
//!     Values in and words out keeps the end screens free of Windows and files.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type OlderVersionState = 'running_again' | 'not_running' | 'another_program' | 'could_not_check';
//! export type TakeoverFailureReport = { detail: string; going_back_detail: string | null; older: OlderVersionState };
//! export type TakeoverResult = { kind: 'plan_changed' } | ...;
//! ```

/// What:
///     `TakeoverFailureReason` is the structured why of a failed take-over step.
/// Why:
///     A failure report carries it so the screen names the file or service and what to do.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverFailureReason } from '../takeover_failure_reason.ts';
/// ```
use crate::takeover_failure_reason::TakeoverFailureReason;
/// What:
///     `serde::{ Deserialize, Serialize }` carry these values from the raised part back to the console.
/// Why:
///     The raised part reports the takeover result as JSON over the private pipe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `JSON.stringify` and `JSON.parse` with a schema such as zod.
/// ```
use serde::{
    Deserialize,
    Serialize,
};

/// What:
///     `OlderVersionState` is what looking up the older version after a failure found.
///     Its sibling is a guessed boolean,
///     which could not tell a stopped service from another program.
/// Why:
///     A failure screen must say the older version runs again only when it was looked up and found.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type OlderVersionState = 'running_again' | 'not_running' | 'another_program' | 'could_not_check';
/// ```
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OlderVersionState {
    /// The wfwc service runs the older program again.
    RunningAgain,
    /// The service does not run the older program now.
    NotRunning,
    /// The wfwc service runs a different program than wfwc.
    AnotherProgram,
    /// Looking up the service failed,
    /// so its state is unknown.
    CouldNotCheck,
}

/// What:
///     `TakeoverFailureReport` is what failed during the take-over,
///     whether putting the older version back failed too,
///     and what the lookup found afterwards.
/// Why:
///     The failure screen tells the person each of those three facts plainly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverFailureReport = { detail: string; going_back_failed: boolean; older: OlderVersionState };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct TakeoverFailureReport {
    /// What failed while taking over,
    /// already in the person's words.
    pub detail: String,
    /// Why the step failed,
    /// when the service sent a structured reason.
    #[serde(default)]
    pub reason: Option<TakeoverFailureReason>,
    /// Whether putting the older version back failed too.
    pub going_back_failed: bool,
    /// Why putting the older version back failed,
    /// when the service sent a structured reason for that failure too.
    #[serde(default)]
    pub going_back_reason: Option<Box<TakeoverFailureReason>>,
    /// What looking up the older version found.
    pub older: OlderVersionState,
}

/// What:
///     `TakeoverResult` is the raised part's final report about running the take-over.
///     Its sibling is a bare error string,
///     which would lose whether the older version came back.
/// Why:
///     The console chooses one end screen from these outcomes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverResult =
///   | { kind: 'plan_changed' }
///   | { kind: 'service_changed' }
///   | { kind: 'interrupted' }
///   | { kind: 'declined' }
///   | { kind: 'put_back'; older: OlderVersionState }
///   | { kind: 'put_back_failed'; older: OlderVersionState; old_was_running: boolean }
///   | { kind: 'unknown_ending'; older: OlderVersionState }
///   | { kind: 'failed'; detail: string; going_back_failed: boolean; older: OlderVersionState };
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum TakeoverResult {
    /// The plan read again before starting is not the one the person saw.
    PlanChanged,
    /// The service program beside wfwc is not the one the console checked.
    ServiceChanged,
    /// The raised part or the service stopped before reporting done or failed.
    Interrupted,
    /// The service answered no confirmation and changed nothing.
    Declined,
    /// Putting the older version back finished,
    /// with what looking up the older version found.
    PutBack {
        /// What looking up the older version found.
        older: OlderVersionState,
    },
    /// Putting the older version back finished but it is not as it was before the take-over.
    PutBackFailed {
        /// What looking up the older version found.
        older: OlderVersionState,
        /// Whether the older service ran before the take-over.
        old_was_running: bool,
    },
    /// The service ended without an ending line,
    /// so how it ended is unknown.
    UnknownEnding {
        /// What looking up the older version found.
        older: OlderVersionState,
    },
    /// The take-over failed,
    /// with what failed and what the older-version lookup found.
    Failed {
        /// What failed and how the older version stands afterwards.
        report: TakeoverFailureReport,
    },
}

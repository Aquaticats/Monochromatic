//! What:
//!     The progress events and failures one raised setup run produces,
//!     and how they map to the console's setup outcome or raised result.
//! Why:
//!     The Windows runner only forwards these plain values;
//!     their mapping is pure and tested on Linux.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export type SetupProgressEvent = { kind: 'takeover_line'; line: TakeoverProgressLine } | { kind: 'setup_step'; step: SetupStep; position: number; total: number };
//! export type SetupRunFailure = { kind: 'message'; message: string } | { kind: 'takeover'; failure: TakeoverStepFailure };
//! ```

/// What:
///     `crate::environment::SetupOutcome` is what the console shows after setup ran.
/// Why:
///     The direct elevated host maps the same failures into this outcome.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupOutcome } from './environment.ts';
/// ```
use crate::environment::SetupOutcome;
/// What:
///     `wfwc_rule_core::TakeoverProgressLine` is one parsed service progress line.
/// Why:
///     A setup run forwards each line unchanged to the console.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::TakeoverProgressLine;
/// What:
///     `wfwc_rule_core::screen::{ SetupStep, TakeoverFailureReport, TakeoverResult }` are the step and ending values.
/// Why:
///     Progress events name one setup step and failures map into the raised take-over result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupStep, TakeoverFailureReport, TakeoverResult } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    SetupStep,
    TakeoverFailureReport,
    TakeoverResult,
};

/// What:
///     `SetupProgressEvent` is one thing the raised setup run reports while it works.
///     Its sibling is a raw service line,
///     which does not name a setup step beside the take-over.
/// Why:
///     The worker sends it to the console which paints either progress line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupProgressEvent =
///   | { kind: 'takeover_line'; line: TakeoverProgressLine }
///   | { kind: 'setup_step'; step: SetupStep; position: number; total: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SetupProgressEvent {
    /// One parsed service progress line of the take-over.
    TakeoverLine(
        /// The service line to show.
        TakeoverProgressLine,
    ),
    /// One setup step beside the take-over that runs now.
    SetupStep {
        /// The setup step that runs now.
        step: SetupStep,
        /// Its one-based place in the confirmed steps.
        position: usize,
        /// How many confirmed steps there are.
        total: usize,
    },
}

/// What:
///     `TakeoverStepFailure` is why the take-over step stopped without completing.
///     Its sibling is a plain message string,
///     which would not tell the console which end screen to show.
/// Why:
///     Each ending needs its own refusal or failure screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverStepFailure =
///   | { kind: 'plan_changed' }
///   | { kind: 'service_changed' }
///   | { kind: 'failed'; report: TakeoverFailureReport };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TakeoverStepFailure {
    /// The plan read again is not the one the person saw.
    PlanChanged,
    /// The service program changed before it started.
    ServiceChanged,
    /// The take-over failed and reported what failed and how the older version stands.
    Failed {
        /// The failure facts the screen reads.
        report: TakeoverFailureReport,
    },
}

/// What:
///     `SetupRunFailure` is either an ordinary setup step failure or a take-over step failure.
/// Why:
///     Ordinary failures keep the setup message screen while take-over failures get their own ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupRunFailure = { kind: 'message'; message: string } | { kind: 'takeover'; failure: TakeoverStepFailure };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SetupRunFailure {
    /// An ordinary setup step failed with the existing message lines.
    Message(
        /// The message lines shown by setup failed screen.
        String,
    ),
    /// The take-over step failed with its own ending.
    Takeover(
        /// Why the take-over step stopped.
        TakeoverStepFailure,
    ),
}

/// What:
///     `setup_outcome_from_failure` maps a direct setup failure into the console's outcome.
/// Why:
///     The already elevated host and the raised part report the same take-over endings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupOutcomeFromFailure(failure: SetupRunFailure): SetupOutcome {
///   if (failure.kind === 'message') return { kind: 'failed', message: failure.message };
///   if (failure.failure.kind === 'plan_changed') return { kind: 'takeover_plan_changed' };
///   if (failure.failure.kind === 'service_changed') return { kind: 'takeover_service_changed' };
///   return { kind: 'takeover_failed', report: failure.failure.report };
/// }
/// ```
pub fn setup_outcome_from_failure(failure: SetupRunFailure) -> SetupOutcome {
    // `match` turns each failure kind into the setup outcome the console shows next.
    return match failure {
        SetupRunFailure::Message(message) => SetupOutcome::Failed(message),
        SetupRunFailure::Takeover(TakeoverStepFailure::PlanChanged) => {
            SetupOutcome::TakeoverPlanChanged
        }
        SetupRunFailure::Takeover(TakeoverStepFailure::ServiceChanged) => {
            SetupOutcome::TakeoverServiceChanged
        }
        SetupRunFailure::Takeover(TakeoverStepFailure::Failed {
            report,
        }) => SetupOutcome::TakeoverFailed {
            report,
        },
    };
}

/// What:
///     `takeover_result_from_failure` maps a take-over step failure into the raised result value.
/// Why:
///     The raised part sends this result over the pipe so the console picks the ending screen.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverResultFromFailure(failure: TakeoverStepFailure): TakeoverResult {
///   if (failure.kind === 'plan_changed') return { kind: 'plan_changed' };
///   if (failure.kind === 'service_changed') return { kind: 'service_changed' };
///   return { kind: 'failed', report: failure.report };
/// }
/// ```
pub fn takeover_result_from_failure(failure: TakeoverStepFailure) -> TakeoverResult {
    // `match` turns each take-over failure into the raised result variant.
    return match failure {
        TakeoverStepFailure::PlanChanged => TakeoverResult::PlanChanged,
        TakeoverStepFailure::ServiceChanged => TakeoverResult::ServiceChanged,
        TakeoverStepFailure::Failed {
            report,
        } => TakeoverResult::Failed {
            report,
        },
    };
}

/// What:
///     `setup_outcome_from_takeover_result` maps the raised take-over ending into the console outcome.
/// Why:
///     The host reads a finished raised setup frame and needs one console outcome kind.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function setupOutcomeFromTakeoverResult(result: TakeoverResult): SetupOutcome {
///   if (result.kind === 'plan_changed') return { kind: 'takeover_plan_changed' };
///   if (result.kind === 'service_changed') return { kind: 'takeover_service_changed' };
///   if (result.kind === 'interrupted') return { kind: 'takeover_interrupted' };
///   return { kind: 'takeover_failed', report: result.report };
/// }
/// ```
pub fn setup_outcome_from_takeover_result(result: TakeoverResult) -> SetupOutcome {
    // `match` turns each raised take-over result into the console outcome kind.
    return match result {
        TakeoverResult::PlanChanged => SetupOutcome::TakeoverPlanChanged,
        TakeoverResult::ServiceChanged => SetupOutcome::TakeoverServiceChanged,
        TakeoverResult::Interrupted => SetupOutcome::TakeoverInterrupted,
        TakeoverResult::Failed {
            report,
        } => SetupOutcome::TakeoverFailed {
            report,
        },
    };
}

/// What:
///     `mod tests` declares the setup failure mapping controls.
/// Why:
///     Mapping each failure to its outcome is pure and tested on Linux.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // `setup_run_tests.rs` beside `setup_run.rs`.
/// ```
#[cfg(test)]
#[path = "setup_run_tests.rs"]
mod tests;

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
//! export type SetupRunResult = { kind: 'holds'; holds: SetupHolds } | { kind: 'put_back'; older: OlderVersionState };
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
///     `wfwc_rule_core::screen::{ OlderTakeover, OlderVersionState, SetupStep, TakeoverFailureReport, TakeoverResult,
///     takeover_failure_phrase, takeover_failure_phrase_with_direction, takeover_rolled_back_detail }` are the older install's state,
///     one setup step,
///     a failure report,
///     its mapped result and the failure sentence helpers.
/// Why:
///     Progress events name one setup step and service endings map into the raised take-over result.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderVersionState, SetupStep, TakeoverFailureReport, TakeoverResult, takeoverFailurePhrase, takeoverRolledBackDetail } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderTakeover,
    OlderVersionState,
    SetupHolds,
    SetupStep,
    TakeoverFailureReport,
    TakeoverResult,
    takeover_failure_phrase_with_direction,
    takeover_rolled_back_detail,
};
/// What:
///     `wfwc_rule_core::{ TakeoverEnding, TakeoverProgressLine }` are how a take-over ended and
///     one parsed service progress line.
/// Why:
///     A setup run forwards each line unchanged and maps each ending to its result,
///     so both travel through the worker as these values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverEnding, TakeoverProgressLine } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverEnding,
    TakeoverFailureReason,
    TakeoverProgressLine,
};

/// What:
///     `SetupRunResult` is how setup succeeded:
///     with what holds,
///     or with the older version put back and its looked-up state.
/// Why:
///     Finishing a put-back is a success that continues to the ordinary offer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SetupRunResult =
///   | { kind: 'holds'; holds: SetupHolds }
///   | { kind: 'put_back'; older: OlderVersionState };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SetupRunResult {
    /// Setup ran and reported what holds.
    Holds {
        /// What is true after setup ran.
        holds: SetupHolds,
        /// The real plan read by the raised part when the offer knew no numbers.
        done_plan: Option<OlderTakeover>,
    },
    /// Putting the older version back finished with the looked-up state.
    PutBack {
        /// What looking up the older version found.
        older: OlderVersionState,
    },
}

/// What:
///     `TakeoverStepOutcome` is how one take-over setup step ended.
/// Why:
///     The runner reports a finished put-back or continued setup with the plan it read.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TakeoverStepOutcome = { kind: 'continued'; plan?: OlderTakeover } | { kind: 'put_back'; older: OlderVersionState };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TakeoverStepOutcome {
    /// Setup continues with the other confirmed steps.
    Continued {
        /// The real plan when the console offered without one.
        plan: Option<OlderTakeover>,
    },
    /// Putting the older version back finished with the looked-up state.
    PutBack {
        /// What looking up the older version found.
        older: OlderVersionState,
    },
}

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
///   | { kind: 'put_back_failed'; older: OlderVersionState; old_was_running: boolean }
///   | { kind: 'failed'; report: TakeoverFailureReport };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TakeoverStepFailure {
    /// The plan read again is not the one the person saw.
    PlanChanged,
    /// The service program changed before it started.
    ServiceChanged,
    /// The service declined confirmation and changed nothing.
    Declined,
    /// The put-back finished but the older version is not as it was before the take-over.
    PutBackFailed {
        /// What looking up the older version found.
        older: OlderVersionState,
        /// Whether the old service ran before the take-over.
        old_was_running: bool,
    },
    /// The service ended without an ending line.
    UnknownEnding {
        /// What looking up the older version found.
        older: OlderVersionState,
    },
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
///     `takeover_step_result` turns the service's ending line into the take-over step result.
/// Why:
///     The command goes by the ending line only,
///     and no ending line means the service ended in an unknown way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function takeoverStepResult(ending: TakeoverEnding | undefined, last: TakeoverProgressLine | undefined, older: OlderVersionState, puttingBack: boolean, oldServiceWasRunning: boolean | undefined): OlderVersionState | undefined | TakeoverStepFailure
/// ```
pub fn takeover_step_result(
    ending: Option<TakeoverEnding>,
    last: Option<&TakeoverProgressLine>,
    reason: Option<TakeoverFailureReason>,
    going_back_reason: Option<TakeoverFailureReason>,
    older: OlderVersionState,
    putting_back: bool,
    old_service_was_running: Option<bool>,
) -> Result<Option<OlderVersionState>, TakeoverStepFailure> {
    // `match` maps each ending name to the one screen ending it means.
    return match ending {
        Some(TakeoverEnding::Done) => {
            if putting_back {
                // `Done` during put-back means the service did not put the older version back.
                return Err(TakeoverStepFailure::Failed {
                    report: TakeoverFailureReport {
                        detail: takeover_failure_phrase_with_direction(last, putting_back),
                        reason,
                        going_back_failed: false,
                        older,
                        going_back_reason: None,
                    },
                });
            }
            Ok(None)
        }
        Some(TakeoverEnding::Declined) => Err(TakeoverStepFailure::Declined),
        Some(TakeoverEnding::RolledBack) => {
            if putting_back {
                // A put-back succeeds only when the older version is as it was before the take-over.
                let Some(old_was_running) = old_service_was_running else {
                    return Err(TakeoverStepFailure::UnknownEnding {
                        older,
                    });
                };
                let as_before: bool = (old_was_running && older == OlderVersionState::RunningAgain)
                    || (!old_was_running && older == OlderVersionState::NotRunning);
                if as_before {
                    // `Some(older)` says the put-back finished as it was and carries the looked-up state.
                    return Ok(Some(older));
                }
                return Err(TakeoverStepFailure::PutBackFailed {
                    older,
                    old_was_running,
                });
            }
            Err(TakeoverStepFailure::Failed {
                report: TakeoverFailureReport {
                    detail: takeover_rolled_back_detail(),
                    reason,
                    going_back_failed: false,
                    older,
                    going_back_reason: None,
                },
            })
        }
        Some(TakeoverEnding::PlanChanged) => Err(TakeoverStepFailure::PlanChanged),
        Some(TakeoverEnding::Failed) => Err(TakeoverStepFailure::Failed {
            report: TakeoverFailureReport {
                detail: takeover_failure_phrase_with_direction(last, putting_back),
                reason,
                going_back_failed: false,
                older,
                going_back_reason: None,
            },
        }),
        Some(TakeoverEnding::RollbackFailed) => Err(TakeoverStepFailure::Failed {
            report: TakeoverFailureReport {
                detail: takeover_failure_phrase_with_direction(last, putting_back),
                reason,
                going_back_failed: true,
                older,
                going_back_reason: going_back_reason.map(Box::new),
            },
        }),
        None => Err(TakeoverStepFailure::UnknownEnding {
            older,
        }),
    };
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
        SetupRunFailure::Takeover(TakeoverStepFailure::Declined) => SetupOutcome::TakeoverDeclined,
        SetupRunFailure::Takeover(TakeoverStepFailure::PutBackFailed {
            older,
            old_was_running,
        }) => SetupOutcome::TakeoverPutBackFailed {
            older,
            old_was_running,
        },
        SetupRunFailure::Takeover(TakeoverStepFailure::UnknownEnding {
            older,
        }) => SetupOutcome::TakeoverUnknownEnding {
            older,
        },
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
        TakeoverStepFailure::Declined => TakeoverResult::Declined,
        TakeoverStepFailure::PutBackFailed {
            older,
            old_was_running,
        } => TakeoverResult::PutBackFailed {
            older,
            old_was_running,
        },
        TakeoverStepFailure::UnknownEnding {
            older,
        } => TakeoverResult::UnknownEnding {
            older,
        },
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
        TakeoverResult::Declined => SetupOutcome::TakeoverDeclined,
        TakeoverResult::PutBack {
            older,
        } => SetupOutcome::TakeoverPutBack {
            older,
        },
        TakeoverResult::PutBackFailed {
            older,
            old_was_running,
        } => SetupOutcome::TakeoverPutBackFailed {
            older,
            old_was_running,
        },
        TakeoverResult::UnknownEnding {
            older,
        } => SetupOutcome::TakeoverUnknownEnding {
            older,
        },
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

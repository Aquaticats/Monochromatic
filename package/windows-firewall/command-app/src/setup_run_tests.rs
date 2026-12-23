//! Controls for mapping setup failures to console outcomes and raised results.

/// What:
///     `wfwc_rule_core::screen::{ OlderVersionState, TakeoverFailureReport, TakeoverResult }`
///     are the older install's state,
///     a take-over failure report and its mapped result.
/// Why:
///     The controls build a failure report and compare the mapped take-over results.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { OlderVersionState, TakeoverFailureReport, TakeoverResult } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::screen::{
    OlderVersionState,
    TakeoverFailureReport,
    TakeoverResult,
};
/// What:
///     `wfwc_rule_core::{ TakeoverEnding, TakeoverProgressLine }` are how a take-over ended and
///     one progress line it reports.
/// Why:
///     The controls check the mapped endings and progress values.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverEnding, TakeoverProgressLine } from 'wfwc_rule_core';
/// ```
use wfwc_rule_core::{
    TakeoverEnding,
    TakeoverProgressLine,
};

/// What:
///     `crate::environment::SetupOutcome` is what running setup returned to the command.
/// Why:
///     The controls compare mapped failures with this outcome value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupOutcome } from './environment.ts';
/// ```
use crate::environment::SetupOutcome;
/// What:
///     `crate::setup_run::{ SetupRunFailure, TakeoverStepFailure, setup_outcome_from_failure,
///     setup_outcome_from_takeover_result, takeover_result_from_failure, takeover_step_result }`
///     are the failure kinds and the mappers that turn them into outcomes and results.
/// Why:
///     These controls cover every mapping of a failed step or take-over ending.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SetupRunFailure, TakeoverStepFailure, setupOutcomeFromFailure, setupOutcomeFromTakeoverResult, takeoverResultFromFailure, takeoverStepResult } from './setup_run.ts';
/// ```
use crate::setup_run::{
    SetupRunFailure,
    TakeoverStepFailure,
    setup_outcome_from_failure,
    setup_outcome_from_takeover_result,
    takeover_result_from_failure,
    takeover_step_result,
};

fn report() -> TakeoverFailureReport {
    return TakeoverFailureReport {
        detail: "moving your rules".to_string(),
        reason: None,
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,

        going_back_reason: None,
    };
}

/// An ordinary setup failure keeps its message for the setup failed screen.
#[test]
fn ordinary_failures_keep_their_message() {
    let outcome: SetupOutcome = setup_outcome_from_failure(SetupRunFailure::Message(
        "Step 1 (put the programs) did not work".to_string(),
    ));
    assert_eq!(
        outcome,
        SetupOutcome::Failed("Step 1 (put the programs) did not work".to_string())
    );
}

/// A changed plan or service program maps to its own refusal outcome.
#[test]
fn changed_plan_and_service_map_to_refusal_outcomes() {
    assert_eq!(
        setup_outcome_from_failure(SetupRunFailure::Takeover(TakeoverStepFailure::PlanChanged)),
        SetupOutcome::TakeoverPlanChanged
    );
    assert_eq!(
        setup_outcome_from_failure(SetupRunFailure::Takeover(
            TakeoverStepFailure::ServiceChanged
        )),
        SetupOutcome::TakeoverServiceChanged
    );
    assert_eq!(
        takeover_result_from_failure(TakeoverStepFailure::PlanChanged),
        TakeoverResult::PlanChanged
    );
    assert_eq!(
        takeover_result_from_failure(TakeoverStepFailure::ServiceChanged),
        TakeoverResult::ServiceChanged
    );
}

/// A failed take-over keeps its report in both the outcome and the raised result.
#[test]
fn failed_takeover_keeps_its_report() {
    let facts: TakeoverFailureReport = report();
    assert_eq!(
        setup_outcome_from_failure(SetupRunFailure::Takeover(TakeoverStepFailure::Failed {
            report: facts.clone(),
        })),
        SetupOutcome::TakeoverFailed {
            report: facts.clone(),
        }
    );
    assert_eq!(
        takeover_result_from_failure(TakeoverStepFailure::Failed {
            report: facts.clone(),
        }),
        TakeoverResult::Failed {
            report: facts.clone(),
        }
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::PlanChanged),
        SetupOutcome::TakeoverPlanChanged
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::ServiceChanged),
        SetupOutcome::TakeoverServiceChanged
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::Interrupted),
        SetupOutcome::TakeoverInterrupted
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::Failed {
            report: facts.clone(),
        }),
        SetupOutcome::TakeoverFailed {
            report: facts,
        }
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::PutBack {
            older: OlderVersionState::RunningAgain,
        }),
        SetupOutcome::TakeoverPutBack {
            older: OlderVersionState::RunningAgain,
        }
    );
}

/// Every service ending line maps to its own console result.
#[test]
fn every_ending_name_maps_to_its_console_result() {
    let last: TakeoverProgressLine = TakeoverProgressLine {
        what: "added".to_string(),
        count: 1200,
        of: 1906,
    };
    let older: OlderVersionState = OlderVersionState::RunningAgain;
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::Done),
            Some(&last),
            None,
            None,
            older,
            false,
            None
        ),
        Ok(None)
    );
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::Declined),
            Some(&last),
            None,
            None,
            older,
            false,
            None
        ),
        Err(TakeoverStepFailure::Declined)
    );
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::PlanChanged),
            Some(&last),
            None,
            None,
            older,
            false,
            None
        ),
        Err(TakeoverStepFailure::PlanChanged)
    );
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::RolledBack),
            Some(&last),
            None,
            None,
            older,
            false,
            None
        ),
        Err(TakeoverStepFailure::Failed {
            report: TakeoverFailureReport {
                detail: "moving your rules".to_string(),
                reason: None,
                going_back_failed: false,
                older,
                going_back_reason: None,
            },
        })
    );
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::Failed),
            Some(&last),
            None,
            None,
            older,
            false,
            None
        ),
        Err(TakeoverStepFailure::Failed {
            report: TakeoverFailureReport {
                detail: "moving your rules".to_string(),
                reason: None,
                going_back_failed: false,
                older,

                going_back_reason: None,
            },
        })
    );
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::RollbackFailed),
            Some(&last),
            None,
            None,
            older,
            false,
            None
        ),
        Err(TakeoverStepFailure::Failed {
            report: TakeoverFailureReport {
                detail: "moving your rules".to_string(),
                reason: None,
                going_back_failed: true,
                older,

                going_back_reason: None,
            },
        })
    );
}

/// No ending line means the ending is unknown and keeps the looked-up older state.
#[test]
fn no_ending_line_is_an_unknown_ending() {
    let older: OlderVersionState = OlderVersionState::CouldNotCheck;
    assert_eq!(
        takeover_step_result(None, None, None, None, older, false, None),
        Err(TakeoverStepFailure::UnknownEnding {
            older,
        })
    );
    assert_eq!(
        takeover_result_from_failure(TakeoverStepFailure::UnknownEnding {
            older,
        }),
        TakeoverResult::UnknownEnding {
            older,
        }
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::UnknownEnding {
            older,
        }),
        SetupOutcome::TakeoverUnknownEnding {
            older,
        }
    );
    assert_eq!(
        setup_outcome_from_failure(SetupRunFailure::Takeover(
            TakeoverStepFailure::UnknownEnding {
                older,
            }
        )),
        SetupOutcome::TakeoverUnknownEnding {
            older,
        }
    );
    assert_eq!(
        setup_outcome_from_failure(SetupRunFailure::Takeover(TakeoverStepFailure::Declined)),
        SetupOutcome::TakeoverDeclined
    );
}

/// A putting-back run succeeds only when the older version is as it was before the take-over.
#[test]
fn putting_back_rolled_back_matches_the_before_state() {
    let last: TakeoverProgressLine = TakeoverProgressLine {
        what: "rolled_back".to_string(),
        count: 1,
        of: 1,
    };
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::RolledBack),
            Some(&last),
            None,
            None,
            OlderVersionState::RunningAgain,
            true,
            Some(true)
        ),
        Ok(Some(OlderVersionState::RunningAgain))
    );
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::RolledBack),
            Some(&last),
            None,
            None,
            OlderVersionState::NotRunning,
            true,
            Some(false)
        ),
        Ok(Some(OlderVersionState::NotRunning))
    );
    for (older, old_was_running) in [
        (OlderVersionState::NotRunning, true),
        (OlderVersionState::RunningAgain, false),
        (OlderVersionState::AnotherProgram, true),
        (OlderVersionState::AnotherProgram, false),
        (OlderVersionState::CouldNotCheck, true),
        (OlderVersionState::CouldNotCheck, false),
    ] {
        assert_eq!(
            takeover_step_result(
                Some(TakeoverEnding::RolledBack),
                Some(&last),
                None,
                None,
                older,
                true,
                Some(old_was_running)
            ),
            Err(TakeoverStepFailure::PutBackFailed {
                older,
                old_was_running,
            })
        );
    }
    assert_eq!(
        takeover_step_result(
            Some(TakeoverEnding::RolledBack),
            Some(&last),
            None,
            None,
            OlderVersionState::RunningAgain,
            true,
            None
        ),
        Err(TakeoverStepFailure::UnknownEnding {
            older: OlderVersionState::RunningAgain,
        })
    );
}

/// A done ending cannot finish a putting-back run.
#[test]
fn putting_back_done_ending_is_a_failure() {
    let last: TakeoverProgressLine = TakeoverProgressLine {
        what: "done".to_string(),
        count: 1,
        of: 1,
    };
    let result = takeover_step_result(
        Some(TakeoverEnding::Done),
        Some(&last),
        None,
        None,
        OlderVersionState::RunningAgain,
        true,
        Some(true),
    );
    assert!(matches!(result, Err(TakeoverStepFailure::Failed { .. })));
}

/// A put-back failure maps through both raised and direct console paths.
#[test]
fn put_back_failure_keeps_its_looked_up_state_and_before_state() {
    let failure = TakeoverStepFailure::PutBackFailed {
        older: OlderVersionState::NotRunning,
        old_was_running: true,
    };
    assert_eq!(
        setup_outcome_from_failure(SetupRunFailure::Takeover(failure.clone())),
        SetupOutcome::TakeoverPutBackFailed {
            older: OlderVersionState::NotRunning,
            old_was_running: true,
        }
    );
    assert_eq!(
        takeover_result_from_failure(failure),
        TakeoverResult::PutBackFailed {
            older: OlderVersionState::NotRunning,
            old_was_running: true,
        }
    );
    assert_eq!(
        setup_outcome_from_takeover_result(TakeoverResult::PutBackFailed {
            older: OlderVersionState::NotRunning,
            old_was_running: true,
        }),
        SetupOutcome::TakeoverPutBackFailed {
            older: OlderVersionState::NotRunning,
            old_was_running: true,
        }
    );
}

/// A forward attempt that puts the older version back says what failed and why.
#[test]
fn rolled_back_forward_ending_shows_the_failed_step_and_reason() {
    let last: TakeoverProgressLine = TakeoverProgressLine {
        what: "files_kept".to_string(),
        count: 7,
        of: 8,
    };
    let reason = wfwc_rule_core::TakeoverFailureReason::Other {
        message: "both watches exist".to_string(),
    };
    let result = takeover_step_result(
        Some(TakeoverEnding::RolledBack),
        Some(&last),
        Some(reason.clone()),
        None,
        OlderVersionState::RunningAgain,
        false,
        Some(true),
    );
    match result {
        Err(TakeoverStepFailure::Failed {
            report,
        }) => {
            assert_eq!(report.detail, "setting the older wfwc's files aside");
            assert_eq!(report.reason, Some(reason));
            assert!(!report.going_back_failed);
        }
        other => panic!("expected failure, got {other:?}"),
    }
}

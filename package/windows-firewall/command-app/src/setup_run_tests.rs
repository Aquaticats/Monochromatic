//! Controls for mapping setup failures to console outcomes and raised results.

use wfwc_rule_core::screen::{
    OlderVersionState,
    TakeoverFailureReport,
    TakeoverResult,
};

use crate::environment::SetupOutcome;
use crate::setup_run::{
    SetupRunFailure,
    TakeoverStepFailure,
    setup_outcome_from_failure,
    setup_outcome_from_takeover_result,
    takeover_result_from_failure,
};

fn report() -> TakeoverFailureReport {
    return TakeoverFailureReport {
        detail: "moving your rules".to_string(),
        going_back_failed: false,
        older: OlderVersionState::RunningAgain,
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
}

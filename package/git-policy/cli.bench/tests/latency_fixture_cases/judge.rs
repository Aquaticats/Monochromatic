//! What:
//!  Replays `fixtures/latency-statistics/judge.json` against the pure latency judge.
//! Why:
//!  The fixture pins the constants,
//!  the fractional bound switch,
//!  both kinds and report/round order.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of judgeFixture.cases) assert.deepEqual(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and typed expected values.
use crate::support::{
    case_id,
    cases_with_operation,
    expected_value,
    input_as,
    load_fixture,
};
/// The pure judge,
/// constants and violation record under replay.
use git_policy_cli_bench::latency_judging::{
    BoundViolation,
    COMMIT_DELTA_BOUND_MILLISECONDS,
    COMMIT_DELTA_NATIVE_FACTOR,
    FORWARDED_BOUND_MILLISECONDS,
    commit_delta_bound,
    judge,
};
/// The report record the judge reads.
use git_policy_cli_bench::latency_scenario_report::ScenarioReport;
/// JSON value access for the fixture's constants table.
use serde_json::Value;

/// The committed judge fixture document.
const JUDGE_FIXTURE: &str = include_str!("../../fixtures/latency-statistics/judge.json");

/// The recorded constants match the compiled bounds.
#[test]
fn judge_constants_match_the_fixture_constants() {
    let fixture = load_fixture(JUDGE_FIXTURE);
    let Some(constants) = fixture.get("constants") else {
        panic!("judge fixture holds constants");
    };
    assert_eq!(
        constants
            .get("FORWARDED_BOUND_MILLISECONDS")
            .and_then(Value::as_f64),
        Some(FORWARDED_BOUND_MILLISECONDS)
    );
    assert_eq!(
        constants
            .get("COMMIT_DELTA_BOUND_MILLISECONDS")
            .and_then(Value::as_f64),
        Some(COMMIT_DELTA_BOUND_MILLISECONDS)
    );
    assert_eq!(
        constants
            .get("COMMIT_DELTA_NATIVE_FACTOR")
            .and_then(Value::as_f64),
        Some(COMMIT_DELTA_NATIVE_FACTOR)
    );
}

/// Every captured commit bound matches its recorded value.
#[test]
fn commit_delta_bound_matches_captured_cases() {
    let fixture = load_fixture(JUDGE_FIXTURE);
    for case in cases_with_operation(&fixture, "commitDeltaBound") {
        let native: f64 = input_as(case);
        assert_eq!(
            commit_delta_bound(native),
            expected_value::<f64>(case),
            "{}",
            case_id(case)
        );
    }
}

/// Every captured report produces the recorded violations in report and round order.
#[test]
fn judge_matches_captured_cases() {
    let fixture = load_fixture(JUDGE_FIXTURE);
    for case in cases_with_operation(&fixture, "judge") {
        let report: Vec<ScenarioReport> = input_as(case);
        let actual: Vec<BoundViolation> = judge(report.as_slice());
        assert_eq!(
            actual,
            expected_value::<Vec<BoundViolation>>(case),
            "{}",
            case_id(case)
        );
    }
}

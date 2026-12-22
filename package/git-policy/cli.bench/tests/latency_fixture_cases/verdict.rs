//! What:
//!  Replays `fixtures/latency-statistics/verdict.json` against the verdict decision and errors.
//! Why:
//!  The fixture pins clean acceptance,
//!  singular and plural wording,
//!  both error classes and precedence.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of verdictFixture.cases) assert.equal(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and error expectations.
use crate::support::{
    case_id,
    cases_with_operation,
    expected_error,
    input_as,
    load_fixture,
};
/// The violation record a verdict may carry.
use git_policy_cli_bench::latency_judging::BoundViolation;
/// The failed sample record a verdict may carry.
use git_policy_cli_bench::latency_scenario_report::SampleFailure;
/// The verdict decision and error enum under replay.
use git_policy_cli_bench::latency_verdict::{
    PerfVerdictError,
    assert_perf_verdict,
};
/// Typed case input deserialization.
use serde::Deserialize;
/// JSON value access for the clean case's null value.
use serde_json::Value;

/// The committed verdict fixture document.
const VERDICT_FIXTURE: &str = include_str!("../../fixtures/latency-statistics/verdict.json");

/// The input shape of one `assertPerfVerdict` case.
#[derive(Debug, Deserialize)]
struct VerdictInput {
    /// Failed samples the run produced.
    failures: Vec<SampleFailure>,
    /// Broken requirements the judge found.
    violations: Vec<BoundViolation>,
}

/// Every captured verdict either accepts a clean run or rejects with the exact class and message.
#[test]
fn assert_perf_verdict_matches_captured_cases() {
    let fixture = load_fixture(VERDICT_FIXTURE);
    for case in cases_with_operation(&fixture, "assertPerfVerdict") {
        let input: VerdictInput = input_as(case);
        let result: Result<(), PerfVerdictError> =
            assert_perf_verdict(input.failures.as_slice(), input.violations.as_slice());
        let Some(expected_object) = case.get("expected") else {
            panic!("verdict case {} holds an expected object", case_id(case));
        };
        let expects_error: bool = expected_object.get("error").is_some();
        match result {
            Ok(()) => {
                assert!(!expects_error, "{}", case_id(case));
                assert!(
                    expected_object.get("value").is_some_and(Value::is_null),
                    "{}",
                    case_id(case)
                );
            }
            Err(error) => {
                let (expected_name, expected_message) = expected_error(case);
                assert_eq!(error.name(), expected_name, "{}", case_id(case));
                assert_eq!(error.to_string(), expected_message, "{}", case_id(case));
            }
        }
    }
}

//! What:
//!  Replays `fixtures/latency-statistics/scenario-report.json` against the pure report aggregation.
//! Why:
//!  The fixture pins both kinds,
//!  unmatched rounds,
//!  a single pair and every rejected empty or unpaired input.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of scenarioReportFixture.cases) assert.deepEqual(scenarioReport(testCase.input), testCase.expected);
//! ```

/// Shared fixture reading and typed expected values.
use crate::support::{
    case_id,
    cases_with_operation,
    expected_error,
    expected_value,
    input_as,
    load_fixture,
};
/// The pure scenario report and records under replay.
use git_policy_cli_bench::latency_scenario_report::{
    ScenarioKind,
    ScenarioReport,
    scenario_report,
};
/// The sample record and error type the report uses.
use git_policy_cli_bench::latency_statistics::{
    RoundSample,
    SampleSetError,
};
/// Typed case input deserialization.
use serde::Deserialize;

/// The committed scenario report fixture document.
const SCENARIO_REPORT_FIXTURE: &str =
    include_str!("../../fixtures/latency-statistics/scenario-report.json");

/// The input shape of one `scenarioReport` case.
#[derive(Debug, Deserialize)]
struct ScenarioReportInput {
    /// Scenario name to place in the report.
    scenario: String,
    /// Which latency requirement applies.
    kind: ScenarioKind,
    /// Successful direct samples with their rounds.
    direct: Vec<RoundSample>,
    /// Successful wrapped samples with their rounds.
    wrapped: Vec<RoundSample>,
}

/// Every captured report matches its recorded value or exact rejection.
#[test]
fn scenario_report_matches_captured_cases() {
    let fixture = load_fixture(SCENARIO_REPORT_FIXTURE);
    for case in cases_with_operation(&fixture, "scenarioReport") {
        let input: ScenarioReportInput = input_as(case);
        let result: Result<ScenarioReport, SampleSetError> = scenario_report(
            input.scenario.as_str(),
            input.kind,
            input.direct.as_slice(),
            input.wrapped.as_slice(),
        );
        match result {
            Ok(actual) => assert_eq!(
                actual,
                expected_value::<ScenarioReport>(case),
                "{}",
                case_id(case)
            ),
            Err(error) => {
                let (expected_name, expected_message) = expected_error(case);
                assert_eq!(error.name(), expected_name, "{}", case_id(case));
                assert_eq!(error.to_string(), expected_message, "{}", case_id(case));
            }
        }
    }
}

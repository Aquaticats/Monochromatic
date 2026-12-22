//! What:
//!  Replays `fixtures/latency-statistics/lines.json` against the human report and violation lines.
//! Why:
//!  The fixture pins column width,
//!  field order,
//!  JavaScript rounding and optional round suffixes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const testCase of linesFixture.cases) assert.equal(run(testCase), testCase.expected);
//! ```

/// Shared fixture reading and typed expected values.
use crate::support::{
    case_id,
    cases_with_operation,
    expected_value,
    input_as,
    load_fixture,
};
/// The record shapes the printed lines accept.
use git_policy_cli_bench::latency_judging::BoundViolation;
/// The printed line builders under replay.
use git_policy_cli_bench::latency_report_lines::{
    report_line,
    violation_line,
};
/// The scenario report shape a report line prints.
use git_policy_cli_bench::latency_scenario_report::ScenarioReport;

/// The committed report line fixture document.
const LINES_FIXTURE: &str = include_str!("../../fixtures/latency-statistics/lines.json");

/// Every captured report line matches its recorded text.
#[test]
fn report_line_matches_captured_cases() {
    let fixture = load_fixture(LINES_FIXTURE);
    for case in cases_with_operation(&fixture, "reportLine") {
        let report: ScenarioReport = input_as(case);
        assert_eq!(
            report_line(&report),
            expected_value::<String>(case),
            "{}",
            case_id(case)
        );
    }
}

/// Every captured violation line matches its recorded text.
#[test]
fn violation_line_matches_captured_cases() {
    let fixture = load_fixture(LINES_FIXTURE);
    for case in cases_with_operation(&fixture, "violationLine") {
        let violation: BoundViolation = input_as(case);
        assert_eq!(
            violation_line(&violation),
            expected_value::<String>(case),
            "{}",
            case_id(case)
        );
    }
}

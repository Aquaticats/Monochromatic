//! What:
//!  Feeds the captured over-bound commit judge case through the judge and prints
//!  its violation line.
//! Why:
//!  The direct violation line fixture alone does not prove the judge produces a
//!  complete round and native time for the printed line to name.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const lines = judge([commitArmOf({ native: [3000], added: [6001] })]).map(violationLine);
//! expect(lines[0]).toContain('round 0');
//! expect(lines[0]).toContain('3000.0');
//! ```

/// Shared fixture readers.
use crate::fixture_support::{
    case_by_id,
    expected_value,
    input_as,
    load_fixture,
};
/// The requirement judge and its violation record.
use git_policy_cli_bench::latency_judging::{
    BoundViolation,
    judge,
};
/// The printed violation line builder.
use git_policy_cli_bench::latency_report_lines::violation_line;
/// The report record the judge reads.
use git_policy_cli_bench::latency_scenario_report::ScenarioReport;
/// Typed deserialization of the captured line expectation.
use serde::Deserialize;

/// The committed judge fixture holding the over-bound commit case.
const JUDGE_FIXTURE: &str = include_str!("../../fixtures/latency-statistics/judge.json");
/// The captured derived results holding the TypeScript violation line.
const DERIVED_FIXTURE: &str =
    include_str!("../../fixtures/complete-measurement-controls/derived-judge-cases.json");

/// The captured line output fields needed by the chain control.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CapturedLines {
    /// Printed line for each captured violation.
    violation_lines: Vec<String>,
}

/// The over-bound judge fixture supplies the round and native time its line names.
#[test]
fn judge_over_bound_commit_violation_line_names_the_round_and_native_time() {
    let judge_fixture = load_fixture(JUDGE_FIXTURE);
    let judge_case = case_by_id(&judge_fixture, "judge-commit-factor-over-bound");
    let reports: Vec<ScenarioReport> = input_as(judge_case);
    let violations: Vec<BoundViolation> = judge(reports.as_slice());
    assert_eq!(violations.len(), 1);
    let violation: &BoundViolation = &violations[0];
    let line: String = violation_line(violation);
    let derived_fixture = load_fixture(DERIVED_FIXTURE);
    let line_case = case_by_id(&derived_fixture, "commit-native-3000-added-6001");
    let expected: CapturedLines = expected_value(line_case);
    assert_eq!(expected.violation_lines, vec![line.clone()]);
    let round = violation.round.expect("a commit violation names its round");
    let native = violation
        .native_milliseconds
        .expect("a commit violation names its native time");
    assert!(line.contains(format!("round {round}").as_str()));
    assert!(line.contains(format!("{native:.1}").as_str()));
}

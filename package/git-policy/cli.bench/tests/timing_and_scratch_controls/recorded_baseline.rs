//! What:
//!  Replays the actual checked-in native latency baseline through the pure report
//!  aggregation and judge.
//! Why:
//!  The baseline must break neither requirement and its intermediate reports must
//!  match the current TypeScript results captured in the companion fixture.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const recorded = JSON.parse(await readFile('../perf/native-latency-2026-10-20.json', 'utf8')).report;
//! expect(judge(recorded.map(asReport))).toEqual([]);
//! ```

/// Shared fixture readers.
use crate::fixture_support::{
    RecordedScenario,
    assert_report_matches,
    assert_violations_match,
    case_by_id,
    expected_value,
    load_baseline,
    load_fixture,
};
/// The requirement judge under replay.
use git_policy_cli_bench::latency_judging::{
    BoundViolation,
    commit_delta_bound,
    judge,
};
/// The pure scenario report and records under replay.
use git_policy_cli_bench::latency_scenario_report::{
    ScenarioKind,
    ScenarioReport,
    scenario_report,
};
/// The sample record the report reads.
use git_policy_cli_bench::latency_statistics::RoundSample;
/// Typed deserialization of the captured replay expectation.
use serde::Deserialize;

/// The captured intermediate reports and judge verdict for that baseline.
const BASELINE_REPLAY_FIXTURE: &str =
    include_str!("../../fixtures/complete-measurement-controls/baseline-replay.json");

/// The captured intermediate reports and judge verdict.
#[derive(Debug, Deserialize, PartialEq)]
struct BaselineReplayExpected {
    /// Scenario reports built from the raw samples.
    reports: Vec<ScenarioReport>,
    /// Broken requirements the judge reports.
    violations: Vec<BoundViolation>,
}

/// The requirement each baseline scenario is judged by.
fn kind_of(scenario: &str) -> ScenarioKind {
    if scenario.starts_with("commit") {
        return ScenarioKind::Commit;
    }
    return ScenarioKind::Forwarded;
}

/// Rebuild one recorded scenario report from its raw samples.
fn report_of(scenario: &RecordedScenario) -> ScenarioReport {
    let mut direct: Vec<RoundSample> = Vec::<RoundSample>::new();
    for (sample, elapsed) in scenario.raw_direct.iter().enumerate() {
        direct.push(RoundSample {
            sample: sample as i64,
            elapsed: *elapsed,
        });
    }
    let mut wrapped: Vec<RoundSample> = Vec::<RoundSample>::new();
    for (sample, elapsed) in scenario.raw_wrapped.iter().enumerate() {
        wrapped.push(RoundSample {
            sample: sample as i64,
            elapsed: *elapsed,
        });
    }
    return scenario_report(
        scenario.scenario.as_str(),
        kind_of(scenario.scenario.as_str()),
        direct.as_slice(),
        wrapped.as_slice(),
    )
    .expect("the recorded baseline scenario has paired samples");
}

/// Every captured baseline report matches its intermediate TypeScript result and
/// the judge accepts the whole recorded baseline.
#[test]
fn judge_matches_captured_cases() {
    let baseline = load_baseline();
    assert!(
        !baseline.report.is_empty(),
        "the recorded baseline holds scenarios"
    );
    let mut reports: Vec<ScenarioReport> = Vec::<ScenarioReport>::new();
    for scenario in baseline.report.as_slice() {
        reports.push(report_of(scenario));
    }
    let replay_fixture = load_fixture(BASELINE_REPLAY_FIXTURE);
    let case = case_by_id(&replay_fixture, "recorded-baseline-as-recorded");
    let expected: BaselineReplayExpected = expected_value(case);
    assert_eq!(reports.len(), expected.reports.len());
    for (position, report) in reports.iter().enumerate() {
        assert_report_matches(
            report,
            &expected.reports[position],
            "rebuilt baseline report",
        );
    }
    let violations: Vec<BoundViolation> = judge(reports.as_slice());
    assert_violations_match(&violations, &expected.violations, "baseline violations");
    assert!(
        violations.is_empty(),
        "the recorded baseline breaks neither requirement"
    );
    let mut broken: Vec<ScenarioReport> = reports.clone();
    let mut broken_round: Option<(String, f64)> = None;
    for report in broken.as_mut_slice() {
        if report.kind == ScenarioKind::Commit && !report.paired_rounds.is_empty() {
            let round = &mut report.paired_rounds[0];
            let added: f64 = commit_delta_bound(round.direct) + 1.0;
            round.wrapped = round.direct + added;
            broken_round = Some((report.scenario.clone(), added));
            break;
        }
    }
    let Some((scenario, added)) = broken_round else {
        panic!("the recorded baseline holds a commit round");
    };
    let rejected: Vec<BoundViolation> = judge(broken.as_slice());
    assert_eq!(rejected.len(), 1);
    assert_eq!(rejected[0].scenario, scenario);
    assert_eq!(rejected[0].value, added);
    assert_eq!(rejected[0].round, Some(0));
}

//! What:
//!  Replays the derived scenario report,
//!  judge,
//!  report line and violation line
//!  cases captured from the current TypeScript against the pure Rust modules.
//! Why:
//!  The remaining TypeScript controls lift real baseline commit rounds to their
//!  bound and check the whole judge chain without starting Git or clocks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const single = rebuilt({ scenario: commitArm, edit: ({ direct, sample }) => sample === 0 ? direct + 5000 : wrapped });
//! expect(single.pairedDelta.p95).toBeLessThan(5000);
//! expect(single.pairedDelta.maximum).toBe(5000);
//! expect(judge([single]).map((violation) => violation.round)).toEqual([0]);
//! ```

/// Shared fixture readers.
use crate::fixture_support::{
    RecordedScenario,
    assert_report_matches,
    assert_violations_match,
    case_by_id,
    case_id,
    expected_value,
    input_as,
    load_baseline,
    load_fixture,
    operation,
};
/// The requirement judge and its bounds.
use git_policy_cli_bench::latency_judging::{
    BoundViolation,
    COMMIT_DELTA_BOUND_MILLISECONDS,
    commit_delta_bound,
    judge,
};
/// The printed report and violation lines under replay.
use git_policy_cli_bench::latency_report_lines::{
    report_line,
    violation_line,
};
/// The pure scenario report and records under replay.
use git_policy_cli_bench::latency_scenario_report::{
    ScenarioKind,
    ScenarioReport,
    scenario_report,
};
/// The sample record the report reads.
use git_policy_cli_bench::latency_statistics::RoundSample;
/// Typed deserialization of the derived case inputs and expectations.
use serde::Deserialize;

/// The captured derived judge cases.
const DERIVED_FIXTURE: &str =
    include_str!("../../fixtures/complete-measurement-controls/derived-judge-cases.json");

/// The input shape of a baseline edit case.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BaselineEditInput {
    /// Name of the recorded scenario to rebuild.
    scenario: String,
    /// Round to lift,
    /// or absent to lift every round.
    lifted_round: Option<usize>,
    /// Added milliseconds placed over each lifted round's direct time.
    offset_milliseconds: f64,
}

/// The input shape of a made-up commit arm case.
#[derive(Debug, Deserialize)]
struct CommitArmInput {
    /// Scenario name to place in the report.
    scenario: String,
    /// What real Git took in each round.
    native: Vec<f64>,
    /// What the wrapper added in each round.
    added: Vec<f64>,
}

/// The captured results of one derived case.
#[derive(Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
struct DerivedExpected {
    /// Scenario report built from the samples.
    report: ScenarioReport,
    /// Broken requirements the judge found.
    violations: Vec<BoundViolation>,
    /// Printed scenario report line.
    report_line: String,
    /// Printed line for each violation.
    violation_lines: Vec<String>,
}

/// The actual results computed by the Rust implementation.
struct DerivedActual {
    /// Scenario report built from the samples.
    report: ScenarioReport,
    /// Broken requirements the judge found.
    violations: Vec<BoundViolation>,
    /// Printed scenario report line.
    report_line: String,
    /// Printed line for each violation.
    violation_lines: Vec<String>,
}

/// The requirement each commit or forwarded arm is judged by.
fn kind_of(scenario: &str) -> ScenarioKind {
    if scenario.starts_with("commit") {
        return ScenarioKind::Commit;
    }
    return ScenarioKind::Forwarded;
}

/// Turn elapsed millisecond samples into numbered samples in input order.
fn samples_of(values: &[f64]) -> Vec<RoundSample> {
    let mut samples: Vec<RoundSample> = Vec::<RoundSample>::with_capacity(values.len());
    for (sample, elapsed) in values.iter().enumerate() {
        samples.push(RoundSample {
            sample: sample as i64,
            elapsed: *elapsed,
        });
    }
    return samples;
}

/// Build one scenario report from a recorded direct side and chosen wrapped samples.
fn report_of_samples(
    scenario: &RecordedScenario,
    wrapped: Vec<RoundSample>,
) -> ScenarioReport {
    let direct: Vec<RoundSample> = samples_of(scenario.raw_direct.as_slice());
    return scenario_report(
        scenario.scenario.as_str(),
        kind_of(scenario.scenario.as_str()),
        direct.as_slice(),
        wrapped.as_slice(),
    )
    .expect("the derived scenario has paired samples");
}

/// Rebuild one recorded baseline scenario with its wrapped samples unchanged.
fn baseline_as_recorded_report(scenario: &RecordedScenario) -> ScenarioReport {
    let wrapped: Vec<RoundSample> = samples_of(scenario.raw_wrapped.as_slice());
    return report_of_samples(scenario, wrapped);
}

/// Rebuild one recorded baseline scenario with one or every wrapped round lifted.
fn baseline_edited_report(
    scenario: &RecordedScenario,
    lifted_round: Option<usize>,
    offset_milliseconds: f64,
) -> ScenarioReport {
    let mut wrapped: Vec<RoundSample> = samples_of(scenario.raw_wrapped.as_slice());
    for (sample, round) in wrapped.iter_mut().enumerate() {
        if lifted_round.is_none() || lifted_round == Some(sample) {
            let direct_milliseconds: f64 = scenario.raw_direct[sample];
            round.elapsed = direct_milliseconds + offset_milliseconds;
        }
    }
    return report_of_samples(scenario, wrapped);
}

/// Build one made-up commit arm from native and added times.
fn commit_arm_report(input: &CommitArmInput) -> ScenarioReport {
    let direct: Vec<RoundSample> = samples_of(input.native.as_slice());
    let mut wrapped: Vec<RoundSample> = Vec::<RoundSample>::with_capacity(input.native.len());
    for (sample, direct_milliseconds) in input.native.iter().enumerate() {
        let added_milliseconds: f64 = input.added[sample];
        wrapped.push(RoundSample {
            sample: sample as i64,
            elapsed: direct_milliseconds + added_milliseconds,
        });
    }
    return scenario_report(
        input.scenario.as_str(),
        ScenarioKind::Commit,
        direct.as_slice(),
        wrapped.as_slice(),
    )
    .expect("the made-up commit arm has paired samples");
}

/// Find one recorded scenario by its name.
fn baseline_scenario(baseline: &[RecordedScenario], wanted: &str) -> RecordedScenario {
    for scenario in baseline {
        if scenario.scenario == wanted {
            return RecordedScenario {
                scenario: scenario.scenario.clone(),
                raw_direct: scenario.raw_direct.clone(),
                raw_wrapped: scenario.raw_wrapped.clone(),
            };
        }
    }
    panic!("recorded baseline holds scenario {wanted}");
}

/// Run one derived fixture case and compare every captured output.
fn run_case(wanted_id: &str) -> DerivedActual {
    let fixture = load_fixture(DERIVED_FIXTURE);
    let case = case_by_id(&fixture, wanted_id);
    let id: &str = case_id(case);
    let report: ScenarioReport = match operation(case) {
        "baselineEdit" => {
            let input: BaselineEditInput = input_as(case);
            let baseline = load_baseline();
            let scenario = baseline_scenario(
                baseline.report.as_slice(),
                input.scenario.as_str(),
            );
            baseline_edited_report(
                &scenario,
                input.lifted_round,
                input.offset_milliseconds,
            )
        }
        "commitArm" => {
            let input: CommitArmInput = input_as(case);
            commit_arm_report(&input)
        }
        other => panic!("derived case {id} holds unknown operation {other}"),
    };
    let expected: DerivedExpected = expected_value(case);
    assert_report_matches(&report, &expected.report, id);
    let violations: Vec<BoundViolation> = judge(std::slice::from_ref(&report));
    assert_violations_match(&violations, &expected.violations, id);
    let printed_line: String = report_line(&report);
    assert_eq!(printed_line, expected.report_line, "{id} report line");
    let mut printed_violations: Vec<String> = Vec::<String>::new();
    for violation in violations.as_slice() {
        printed_violations.push(violation_line(violation));
    }
    assert_eq!(
        printed_violations, expected.violation_lines,
        "{id} violation lines"
    );
    return DerivedActual {
        report,
        violations,
        report_line: printed_line,
        violation_lines: printed_violations,
    };
}

/// Every round of a baseline commit arm lifted to its own bound is named in round order.
#[test]
fn every_round_of_a_commit_arm_whose_paired_delta_equals_the_bound_is_named() {
    let actual: DerivedActual = run_case("baseline-all-rounds-at-bound");
    assert_eq!(
        actual.violations.len(),
        actual.report.paired_rounds.len(),
        "one violation for each lifted round"
    );
    assert_eq!(
        actual.violations.len(),
        actual.report.raw_direct.len(),
        "one violation for each recorded sample"
    );
    for (index, violation) in actual.violations.iter().enumerate() {
        let round = actual.report.paired_rounds[index];
        assert_eq!(violation.scenario, actual.report.scenario);
        assert_eq!(
            violation.round,
            Some(round.round),
            "violation {} names its round",
            index
        );
        assert_eq!(violation.value, COMMIT_DELTA_BOUND_MILLISECONDS);
        assert_eq!(violation.limit, commit_delta_bound(round.direct));
        assert_eq!(violation.native_milliseconds, Some(round.direct));
    }
}

/// Every baseline commit delta one millisecond under the bound is not named.
#[test]
fn a_commit_arm_whose_every_paired_delta_is_one_millisecond_under_the_bound_is_not_named() {
    let actual: DerivedActual = run_case("baseline-all-rounds-one-millisecond-under-bound");
    assert!(actual.violations.is_empty());
    assert_eq!(
        actual.report.paired_delta.maximum,
        COMMIT_DELTA_BOUND_MILLISECONDS - 1.0
    );
}

/// A three-second commit with six seconds and one millisecond added is named.
#[test]
fn a_commit_real_git_took_three_seconds_for_and_the_wrapper_added_six_seconds_to_is_named() {
    let actual: DerivedActual = run_case("commit-native-3000-added-6001");
    assert_eq!(actual.violations.len(), 1);
    let violation: &BoundViolation = &actual.violations[0];
    assert_eq!(violation.scenario, "commit-service");
    assert_eq!(violation.value, 6001.0);
    assert_eq!(violation.limit, 6000.0);
    assert_eq!(violation.round, Some(0));
    assert_eq!(violation.native_milliseconds, Some(3000.0));
}

/// A short second round that broke its own floor is named beside a long first round that held.
#[test]
fn a_short_second_round_that_broke_its_own_floor_is_named_beside_a_long_first_round_that_did_not() {
    let actual: DerivedActual = run_case("short-second-round-breaks-floor");
    assert_eq!(actual.violations.len(), 1);
    let violation: &BoundViolation = &actual.violations[0];
    assert_eq!(violation.round, Some(1));
    assert_eq!(violation.limit, COMMIT_DELTA_BOUND_MILLISECONDS);
    assert_eq!(violation.native_milliseconds, Some(50.0));
}

/// One round at the bound is named even though the p95 stays under the bound.
#[test]
fn one_commit_round_whose_paired_delta_equals_the_bound_is_named_although_the_p95_stays_under_it() {
    let actual: DerivedActual = run_case("baseline-round-zero-at-bound");
    assert!(
        actual.report.paired_delta.p95 < COMMIT_DELTA_BOUND_MILLISECONDS,
        "the paired delta p95 stays under the commit bound"
    );
    assert_eq!(
        actual.report.paired_delta.maximum,
        COMMIT_DELTA_BOUND_MILLISECONDS
    );
    assert_eq!(actual.violations.len(), 1);
    let violation: &BoundViolation = &actual.violations[0];
    assert_eq!(violation.scenario, actual.report.scenario);
    assert_eq!(violation.round, Some(0));
    assert_eq!(violation.value, COMMIT_DELTA_BOUND_MILLISECONDS);
    assert_eq!(violation.limit, COMMIT_DELTA_BOUND_MILLISECONDS);
}

/// One round one millisecond under the bound is not named.
#[test]
fn one_commit_round_one_millisecond_under_the_bound_is_not_named() {
    let actual: DerivedActual = run_case("baseline-round-zero-one-millisecond-under-bound");
    assert!(actual.violations.is_empty());
    assert_eq!(
        actual.report.paired_delta.maximum,
        COMMIT_DELTA_BOUND_MILLISECONDS - 1.0
    );
}

/// Printed lines carry commit paired figures and every broken round,
/// and omit them for forwarded commands.
#[test]
fn the_printed_lines_carry_the_paired_figures_of_a_commit_and_every_round_whose_added_time_broke_its_bound()
{
    let actual: DerivedActual = run_case("baseline-all-rounds-at-bound");
    assert!(actual.report_line.contains("max"));
    assert_eq!(actual.violation_lines.len(), actual.report.paired_rounds.len());
    assert!(actual.violation_lines[0].contains("round "));
    let joined: String = actual.violation_lines.join("\n");
    let formatted_bound: String = format!("{:.1}", COMMIT_DELTA_BOUND_MILLISECONDS);
    assert!(
        joined.contains(formatted_bound.as_str()),
        "the violation lines print the bound"
    );
    let baseline = load_baseline();
    let mut forwarded_line: Option<String> = None;
    for scenario in baseline.report.as_slice() {
        if kind_of(scenario.scenario.as_str()) == ScenarioKind::Forwarded {
            forwarded_line = Some(report_line(&baseline_as_recorded_report(scenario)));
            break;
        }
    }
    let Some(line) = forwarded_line else {
        panic!("the recorded baseline holds a forwarded scenario");
    };
    assert!(!line.contains("paired delta"));
}

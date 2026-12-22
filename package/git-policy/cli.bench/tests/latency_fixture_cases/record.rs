//! What:
//!  Replays `fixtures/latency-statistics/record.json` against the ordered scenario recorder.
//! Why:
//!  The fixture pins scenario order,
//!  failure accumulation and skipping a measurement without an entry.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // for (const step of recordFixture.cases[0].input) run(step); assert.deepEqual(recorded(), recordFixture.cases[0].expected.value);
//! ```

/// Shared fixture reading and typed expected values.
use crate::support::{
    case_id,
    cases_with_operation,
    expected_value,
    input,
    input_as,
    load_fixture,
    operation,
};
/// The recorder and its snapshot record under replay.
use git_policy_cli_bench::latency_recording::{
    LatencyRecord,
    RecordedScenarios,
};
/// The measurement shape a `record` step carries.
use git_policy_cli_bench::latency_scenario_report::ScenarioMeasurement;

/// The committed record fixture document.
const RECORD_FIXTURE: &str = include_str!("../../fixtures/latency-statistics/record.json");

/// The recorded sequence keeps failures and reports in scenario order.
#[test]
fn record_sequence_matches_captured_cases() {
    let fixture = load_fixture(RECORD_FIXTURE);
    for case in cases_with_operation(&fixture, "recordSequence") {
        let Some(steps) = input(case).as_array() else {
            panic!("record sequence {} holds a steps array", case_id(case));
        };
        let mut recorder: LatencyRecord = LatencyRecord::new();
        let mut snapshot: Option<RecordedScenarios> = None;
        for step in steps {
            match operation(step) {
                "record" => {
                    let measurement: ScenarioMeasurement = input_as(step);
                    recorder.record(measurement);
                }
                "recorded" => {
                    snapshot = Some(recorder.recorded());
                }
                other => {
                    panic!(
                        "record sequence {} holds unknown operation {other}",
                        case_id(case)
                    );
                }
            }
        }
        let actual: RecordedScenarios = snapshot.expect("the sequence records one snapshot");
        assert_eq!(
            actual,
            expected_value::<RecordedScenarios>(case),
            "{}",
            case_id(case)
        );
    }
}

//! What:
//!  Controls for the ordered per-run scenario record.
//! Why:
//!  They cover an empty record,
//!  failures without a report entry and the recorded snapshot shape.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // record({ failures: [] }); expect(recorded().report).toEqual([]);
//! ```

/// The recorder and its snapshot record under control.
use super::{
    LatencyRecord,
    RecordedScenarios,
};
/// The measurement and sample shapes the recorder keeps.
use crate::latency_scenario_report::{
    SampleFailure,
    ScenarioMeasurement,
};

/// A fresh recorder is empty,
/// keeps failures without a report,
/// and snapshots independently.
#[test]
fn fresh_record_is_empty_and_skips_missing_entry() {
    let mut recorder: LatencyRecord = LatencyRecord::new();
    assert_eq!(
        recorder.recorded(),
        RecordedScenarios {
            failures: Vec::<SampleFailure>::new(),
            report: Vec::<crate::latency_scenario_report::ScenarioReport>::new(),
        }
    );
    let failure: SampleFailure = SampleFailure {
        scenario: String::from("status"),
        wrapped: false,
        sample: 1,
        status: None,
        stderr: String::from("boom"),
    };
    recorder.record(ScenarioMeasurement {
        failures: vec![failure.clone()],
        entry: None,
    });
    let snapshot: RecordedScenarios = recorder.recorded();
    assert_eq!(snapshot.failures, vec![failure]);
    assert!(snapshot.report.is_empty());
    let json = serde_json::to_value(&snapshot).expect("recorded snapshot serializes");
    assert!(json.get("failures").is_some());
    assert_eq!(
        json.get("report")
            .and_then(serde_json::Value::as_array)
            .map(Vec::len),
        Some(0)
    );
}

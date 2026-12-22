//! What:
//!  Controls for the pure scenario report aggregation.
//! Why:
//!  They cover the report's accepted and rejected inputs,
//!  raw order and the exact error class an empty side or empty paired set raises.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(() => scenarioReport({ scenario: 'status', kind: 'forwarded', direct: [], wrapped: [] })).toThrow(SampleSetError);
//! ```

/// The scenario report function,
/// kinds and sample records under control.
use super::{
    ScenarioKind,
    ScenarioReport,
    scenario_report,
};
/// The paired sample record the report accepts.
use crate::latency_statistics::{
    RoundSample,
    SampleSetError,
};

/// A report rejected by an empty side or an unpaired set uses the exact set error.
#[test]
fn scenario_report_rejects_empty_sides_and_unpaired_samples() {
    let expected_message: &str = "Sample index -1 is outside a set of 0 samples.";
    let one_direct: Vec<RoundSample> = vec![RoundSample {
        sample: 3,
        elapsed: 100.0,
    }];
    let one_wrapped: Vec<RoundSample> = vec![RoundSample {
        sample: 3,
        elapsed: 150.0,
    }];
    let empty_direct: SampleSetError = scenario_report(
        "status",
        ScenarioKind::Forwarded,
        &[],
        one_wrapped.as_slice(),
    )
    .expect_err("empty direct must reject");
    assert_eq!(empty_direct.to_string(), expected_message);
    let empty_wrapped: SampleSetError = scenario_report(
        "status",
        ScenarioKind::Forwarded,
        one_direct.as_slice(),
        &[],
    )
    .expect_err("empty wrapped must reject");
    assert_eq!(empty_wrapped.to_string(), expected_message);
    let both_empty: SampleSetError = scenario_report("status", ScenarioKind::Forwarded, &[], &[])
        .expect_err("both empty must reject");
    assert_eq!(both_empty.to_string(), expected_message);
    let unmatched_direct: Vec<RoundSample> = vec![RoundSample {
        sample: 0,
        elapsed: 1.0,
    }];
    let unmatched_wrapped: Vec<RoundSample> = vec![RoundSample {
        sample: 1,
        elapsed: 2.0,
    }];
    let unpaired: SampleSetError = scenario_report(
        "status",
        ScenarioKind::Commit,
        unmatched_direct.as_slice(),
        unmatched_wrapped.as_slice(),
    )
    .expect_err("unpaired samples must reject");
    assert_eq!(unpaired.to_string(), expected_message);
}

/// A single paired round keeps fractional values and preserves the report shape.
#[test]
fn scenario_report_keeps_fractional_single_pair_values() {
    let direct: Vec<RoundSample> = vec![RoundSample {
        sample: 7,
        elapsed: 100.5,
    }];
    let wrapped: Vec<RoundSample> = vec![RoundSample {
        sample: 7,
        elapsed: 150.25,
    }];
    let report: ScenarioReport = scenario_report(
        "status",
        ScenarioKind::Forwarded,
        direct.as_slice(),
        wrapped.as_slice(),
    )
    .expect("one paired round reports");
    assert_eq!(report.scenario, "status");
    assert_eq!(report.kind, ScenarioKind::Forwarded);
    assert_eq!(report.direct.median, 100.5);
    assert_eq!(report.wrapped.median, 150.25);
    assert_eq!(report.added_median_milliseconds, 49.75);
    assert_eq!(report.added_p95_milliseconds, 49.75);
    assert_eq!(report.paired_delta.maximum, 49.75);
    assert_eq!(report.raw_direct, vec![100.5]);
    assert_eq!(report.raw_wrapped, vec![150.25]);
    assert_eq!(report.raw_paired_deltas, vec![49.75]);
    assert_eq!(report.paired_rounds.len(), 1);
    assert_eq!(report.paired_rounds[0].round, 7);
}

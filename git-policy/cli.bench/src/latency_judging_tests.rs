//! What:
//!  Controls for the commit bound and the pure report judge.
//! Why:
//!  They cover fractional switch-over,
//!  boundary equality,
//!  report order and absent round keys.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(commitDeltaBound(2500.5)).toBe(5001);
//! ```

/// The judge,
/// constants and violation record under control.
use super::{
    BoundViolation,
    COMMIT_DELTA_BOUND_MILLISECONDS,
    COMMIT_DELTA_NATIVE_FACTOR,
    FORWARDED_BOUND_MILLISECONDS,
    commit_delta_bound,
    judge,
};
/// The report records the judge reads.
use crate::latency_scenario_report::{
    ScenarioKind,
    ScenarioReport,
};
/// The statistic helper that builds a complete report.
use crate::latency_statistics::{
    PairedDeltaSummary,
    PairedRound,
    SampleSummary,
};

/// The commit bound switches from its five-second floor to twice native time above 2500 ms.
#[test]
fn commit_delta_bound_switches_on_fractional_direct_time() {
    assert_eq!(COMMIT_DELTA_BOUND_MILLISECONDS, 5_000.0);
    assert_eq!(COMMIT_DELTA_NATIVE_FACTOR, 2.0);
    assert_eq!(commit_delta_bound(0.0), 5_000.0);
    assert_eq!(commit_delta_bound(2_499.5), 5_000.0);
    assert_eq!(commit_delta_bound(2_500.0), 5_000.0);
    assert_eq!(commit_delta_bound(2_500.5), 5_001.0);
    assert_eq!(commit_delta_bound(3_000.0), 6_000.0);
}

/// A forwarded violation omits round keys while a commit violation keeps both.
#[test]
fn judge_violation_shape_keeps_optional_round_fields_absent_or_present() {
    let report: Vec<ScenarioReport> = vec![
        ScenarioReport {
            scenario: String::from("status"),
            kind: ScenarioKind::Forwarded,
            direct: SampleSummary {
                median: 100.0,
                p95: 100.0,
                median_absolute_deviation: 0.0,
            },
            wrapped: SampleSummary {
                median: 2_100.0,
                p95: 2_100.0,
                median_absolute_deviation: 0.0,
            },
            added_median_milliseconds: FORWARDED_BOUND_MILLISECONDS,
            added_p95_milliseconds: FORWARDED_BOUND_MILLISECONDS,
            paired_delta: PairedDeltaSummary {
                median: 2_000.0,
                p95: 2_000.0,
                maximum: 2_000.0,
            },
            paired_rounds: vec![PairedRound {
                round: 0,
                direct: 100.0,
                wrapped: 2_100.0,
            }],
            raw_direct: vec![100.0],
            raw_wrapped: vec![2_100.0],
            raw_paired_deltas: vec![2_000.0],
        },
        ScenarioReport {
            scenario: String::from("commit-service"),
            kind: ScenarioKind::Commit,
            direct: SampleSummary {
                median: 50.0,
                p95: 50.0,
                median_absolute_deviation: 0.0,
            },
            wrapped: SampleSummary {
                median: 5_050.0,
                p95: 5_050.0,
                median_absolute_deviation: 0.0,
            },
            added_median_milliseconds: 5_000.0,
            added_p95_milliseconds: 5_000.0,
            paired_delta: PairedDeltaSummary {
                median: 5_000.0,
                p95: 5_000.0,
                maximum: 5_000.0,
            },
            paired_rounds: vec![PairedRound {
                round: 3,
                direct: 50.0,
                wrapped: 5_050.0,
            }],
            raw_direct: vec![50.0],
            raw_wrapped: vec![5_050.0],
            raw_paired_deltas: vec![5_000.0],
        },
    ];
    let violations: Vec<BoundViolation> = judge(report.as_slice());
    assert_eq!(violations.len(), 2);
    assert_eq!(violations[0].scenario, "status");
    assert_eq!(violations[0].statistic, "added p95");
    assert_eq!(violations[0].round, None);
    assert_eq!(violations[0].native_milliseconds, None);
    assert_eq!(violations[1].scenario, "commit-service");
    assert_eq!(violations[1].statistic, "paired commit delta");
    assert_eq!(violations[1].round, Some(3));
    assert_eq!(violations[1].native_milliseconds, Some(50.0));
    let forwarded_json = serde_json::to_value(&violations[0]).expect("forwarded value");
    assert!(forwarded_json.get("round").is_none());
    assert!(forwarded_json.get("nativeMilliseconds").is_none());
    let commit_json = serde_json::to_value(&violations[1]).expect("commit value");
    assert_eq!(
        commit_json.get("round").and_then(serde_json::Value::as_i64),
        Some(3)
    );
    assert_eq!(
        commit_json
            .get("nativeMilliseconds")
            .and_then(serde_json::Value::as_f64),
        Some(50.0)
    );
}

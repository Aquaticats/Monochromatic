//! What:
//!  Controls for the pure sample statistics and paired-round calculations.
//! Why:
//!  They cover finite,
//!  fractional,
//!  negative,
//!  single-sample and empty inputs,
//!  including the exact error class and the last-direct-sample pairing rule.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // expect(median([7.25])).toBe(7.25); expect(() => median([])).toThrow(SampleSetError);
//! ```

/// The statistic functions and records under control.
use super::{
    PairedDeltaSummary,
    PairedRound,
    RoundSample,
    SampleSetError,
    SampleSummary,
    median,
    median_absolute_deviation,
    paired_delta_summary,
    paired_deltas,
    paired_rounds,
    percentile95,
    summary,
};

/// Empty sets reject with the exact class name and recorded message.
#[test]
fn empty_sets_reject_every_statistic() {
    let expected_message: &str = "Sample index -1 is outside a set of 0 samples.";
    let median_error: SampleSetError = median(&[]).expect_err("empty median must reject");
    assert_eq!(median_error.name(), "SampleSetError");
    assert_eq!(median_error.to_string(), expected_message);
    assert_eq!(
        median_error,
        SampleSetError::IndexOutsideSet {
            index: -1,
            sample_count: 0,
        }
    );
    let percentile_error: SampleSetError =
        percentile95(&[]).expect_err("empty percentile must reject");
    assert_eq!(percentile_error.to_string(), expected_message);
    let deviation_error: SampleSetError =
        median_absolute_deviation(&[]).expect_err("empty deviation must reject");
    assert_eq!(deviation_error.to_string(), expected_message);
    let summary_error: SampleSetError = summary(&[]).expect_err("empty summary must reject");
    assert_eq!(summary_error.to_string(), expected_message);
    let delta_error: SampleSetError =
        paired_delta_summary(&[]).expect_err("empty delta summary must reject");
    assert_eq!(delta_error.to_string(), expected_message);
}

/// Finite fractional and negative samples keep their exact floating-point values.
#[test]
fn finite_fractional_and_single_samples_keep_decimal_values() {
    assert_eq!(median(&[7.25]).expect("single median"), 7.25);
    assert_eq!(percentile95(&[4.5]).expect("single p95"), 4.5);
    assert_eq!(
        summary(&[2.5]).expect("single summary"),
        SampleSummary {
            median: 2.5,
            p95: 2.5,
            median_absolute_deviation: 0.0,
        }
    );
    assert_eq!(
        median(&[-5.0, -1.0, -10.0, 2.0]).expect("negative even median"),
        -3.0
    );
    assert_eq!(
        paired_delta_summary(&[-5.0]).expect("single negative delta"),
        PairedDeltaSummary {
            median: -5.0,
            p95: -5.0,
            maximum: -5.0,
        }
    );
}

/// Pairing matches by round number and keeps the last direct duplicate like JavaScript's Map.
#[test]
fn paired_rounds_match_by_round_and_keep_wrapped_order() {
    let direct: Vec<RoundSample> = vec![
        RoundSample {
            sample: 0,
            elapsed: 1.0,
        },
        RoundSample {
            sample: 0,
            elapsed: 5.0,
        },
        RoundSample {
            sample: 2,
            elapsed: 30.0,
        },
    ];
    let wrapped: Vec<RoundSample> = vec![
        RoundSample {
            sample: 2,
            elapsed: 36.0,
        },
        RoundSample {
            sample: 1,
            elapsed: 20.0,
        },
        RoundSample {
            sample: 0,
            elapsed: 12.0,
        },
    ];
    assert_eq!(
        paired_rounds(direct.as_slice(), wrapped.as_slice()),
        vec![
            PairedRound {
                round: 2,
                direct: 30.0,
                wrapped: 36.0,
            },
            PairedRound {
                round: 0,
                direct: 5.0,
                wrapped: 12.0,
            },
        ]
    );
    assert_eq!(
        paired_deltas(direct.as_slice(), wrapped.as_slice()),
        vec![6.0, 7.0]
    );
}

/// A single sample's spread is zero and its p95 is itself.
#[test]
fn single_sample_summary_has_zero_spread() {
    let single: SampleSummary = summary(&[9.0]).expect("single summary");
    assert_eq!(single.median, 9.0);
    assert_eq!(single.p95, 9.0);
    assert_eq!(single.median_absolute_deviation, 0.0);
}

//! What:
//!  Controls for the verdict errors and the failed-samples-before-bounds decision.
//! Why:
//!  They cover clean runs,
//!  both error classifications,
//!  exact messages and the error source chain.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // assertPerfVerdict({ failures: [], violations: [] }); expect(() => assertPerfVerdict({ failures: [sample], violations: [violation] })).toThrow(PerfSamplesFailedError);
//! ```

/// The verdict decision and error enum under control.
use super::{
    PerfSamplesFailedError,
    PerfVerdictError,
    assert_perf_verdict,
};
/// The violation record a bounds error carries.
use crate::latency_judging::BoundViolation;
/// The failed sample record a sample error carries.
use crate::latency_scenario_report::SampleFailure;
/// The standard error trait that supplies `source()`.
use std::error::Error;

/// A clean run is accepted,
/// and each failure class keeps its exact name,
/// message and source.
#[test]
fn verdict_error_classifications_and_sources() {
    let clean: Result<(), PerfVerdictError> = assert_perf_verdict(&[], &[]);
    assert_eq!(clean, Ok(()));
    let sample: SampleFailure = SampleFailure {
        scenario: String::from("forward"),
        wrapped: true,
        sample: 3,
        status: Some(128),
        stderr: String::from("fatal: not a git repository"),
    };
    let violation: BoundViolation = BoundViolation {
        scenario: String::from("forward"),
        statistic: String::from("added p95"),
        value: 2_500.0,
        limit: 2_000.0,
        round: None,
        native_milliseconds: None,
    };
    let samples_error: PerfVerdictError = assert_perf_verdict(
        std::slice::from_ref(&sample),
        std::slice::from_ref(&violation),
    )
    .expect_err("failed sample wins over a bound violation");
    assert_eq!(samples_error.name(), "PerfSamplesFailedError");
    assert_eq!(
        samples_error.to_string(),
        "1 sample failed, so the run measured too little to judge:\nforward (wrapped) round 3 exited 128: fatal: not a git repository"
    );
    let Some(samples_source) = samples_error.source() else {
        panic!("samples error has an inner source");
    };
    let samples_inner = samples_source
        .downcast_ref::<PerfSamplesFailedError>()
        .expect("samples source is the samples error");
    assert_eq!(samples_inner.failures(), &[sample]);
    let bounds_error: PerfVerdictError = assert_perf_verdict(&[], std::slice::from_ref(&violation))
        .expect_err("broken requirement rejects");
    assert_eq!(bounds_error.name(), "PerfBoundsExceededError");
    assert_eq!(
        bounds_error.to_string(),
        "1 requirement was not met:\nOVER BOUND: forward added p95 2500.0 ms >= 2000.0 ms"
    );
    let Some(bounds_source) = bounds_error.source() else {
        panic!("bounds error has an inner source");
    };
    let bounds_inner = bounds_source.downcast_ref::<PerfSamplesFailedError>();
    assert!(bounds_inner.is_none());
    assert!(bounds_source.is::<super::PerfBoundsExceededError>());
}

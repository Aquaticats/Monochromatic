//! Tests for the corpus track invariants the loader enforces.

use super::*;

/// A track that satisfies every corpus invariant.
fn valid_track() -> Track {
    return Track {
        path: "/music/valid.flac".to_owned(),
        duration_secs: 100.0,
        rate: 44_100,
        decoded_frames: 4_410_000,
        full_peak: 0.5,
        bin_seconds: 0.1,
        bin_peaks: vec![0.5],
    };
}

/// What:
///  a track with finite positive width,
///  positive rate,
///  and one bin passes validation.
#[test]
fn a_valid_track_passes_validation() {
    assert!(validate_track(&valid_track()).is_ok());
}

/// What:
///  zero,
///  negative,
///  NaN,
///  and infinite bin widths are all rejected by name.
#[test]
fn nonfinite_or_nonpositive_bin_widths_are_rejected() {
    for width in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut track = valid_track();
        track.bin_seconds = width;
        let error = validate_track(&track).expect_err("an invalid width must fail");
        assert!(
            error.to_string().contains("bin_seconds"),
            "width {width}: {error}"
        );
    }
}

/// What:
///  a zero sample rate is rejected by name.
#[test]
fn a_zero_rate_is_rejected() {
    let mut track = valid_track();
    track.rate = 0;
    let error = validate_track(&track).expect_err("a zero rate must fail");
    assert!(error.to_string().contains("rate"), "{error}");
}

/// What:
///  an empty bin list is rejected by name.
#[test]
fn an_empty_bin_list_is_rejected() {
    let mut track = valid_track();
    track.bin_peaks.clear();
    let error = validate_track(&track).expect_err("an empty bin list must fail");
    assert!(error.to_string().contains("bin_peaks"), "{error}");
}

// Unit tests for `track_measure.rs`, pulled in by
// `#[cfg(test)] #[path = "track_measure_tests.rs"] mod tests;`.
//
// The cases cover each formatted peak sign, the exact and sampled peak
// branches, and the length and peak fill of the template fields.

use super::*;

// What: `fn fields() -> TrackFields` builds empty template fields for the fill cases.
// Why: the fill only overwrites `len` and `peak`, so the other fields can stay blank.
fn fields() -> TrackFields {
    return TrackFields {
        title: "Song".to_string(),
        file: "Song".to_string(),
        ext: "flac".to_string(),
        folder: String::new(),
        path: "Song.flac".to_string(),
        len: None,
        peak: None,
    };
}

// What: `fn formats_negative_peak_with_u_plus_2212_minus()` checks a negative peak.
// Why: the rows draw a negative peak with the Unicode minus sign.
#[test]
fn formats_negative_peak_with_u_plus_2212_minus() {
    assert_eq!(format_peak_dbtp(-21.1), "\u{2212}21.1 dBTP");
}

// What: `fn formats_positive_peak_with_plus_sign()` checks a peak above zero.
// Why: the plus sign makes the direction plain.
#[test]
fn formats_positive_peak_with_plus_sign() {
    assert_eq!(format_peak_dbtp(1.26), "+1.3 dBTP");
}

// What: `fn formats_zero_and_near_zero_without_sign()` checks zero and a tiny negative peak.
// Why: both round to zero and show no sign.
#[test]
fn formats_zero_and_near_zero_without_sign() {
    assert_eq!(format_peak_dbtp(0.0), "0.0 dBTP");
    assert_eq!(format_peak_dbtp(-0.04), "0.0 dBTP");
}

// What: `fn formats_minus_infinity_as_infinity_mark_with_minus()` checks a silent track.
// Why: silence has no finite peak and shows the infinity mark.
#[test]
fn formats_minus_infinity_as_infinity_mark_with_minus() {
    assert_eq!(format_peak_dbtp(f64::NEG_INFINITY), "\u{2212}\u{221E} dBTP");
}

// What: `fn formats_plus_infinity_as_infinity_mark_with_plus()` checks the positive infinite branch.
// Why: the sign branch is shared with finite values.
#[test]
fn formats_plus_infinity_as_infinity_mark_with_plus() {
    assert_eq!(format_peak_dbtp(f64::INFINITY), "+\u{221E} dBTP");
}

// What: `fn exact_peak_text_formats_a_full_scan_peak()` checks an exact measure.
// Why: a full scan peak reaches the rows formatted.
#[test]
fn exact_peak_text_formats_a_full_scan_peak() {
    let measure = TrackMeasure {
        duration_secs: Some(20.0),
        peak_dbtp: Some(-21.1),
        peak_exact: true,
    };
    assert_eq!(
        exact_peak_text(Some(&measure)),
        Some("\u{2212}21.1 dBTP".to_string())
    );
}

// What: `fn exact_peak_text_drops_a_sampled_peak()` checks a sampled estimate.
// Why: a sampled peak sits at or below the true peak and stays out of the rows.
#[test]
fn exact_peak_text_drops_a_sampled_peak() {
    let measure = TrackMeasure {
        duration_secs: Some(20.0),
        peak_dbtp: Some(-21.1),
        peak_exact: false,
    };
    assert_eq!(exact_peak_text(Some(&measure)), None);
}

// What: `fn exact_peak_text_is_none_without_a_peak_or_a_measure()` checks missing inputs.
// Why: an exact flag without a peak and no measure both stay empty.
#[test]
fn exact_peak_text_is_none_without_a_peak_or_a_measure() {
    let no_peak = TrackMeasure {
        duration_secs: Some(20.0),
        peak_dbtp: None,
        peak_exact: true,
    };
    assert_eq!(exact_peak_text(Some(&no_peak)), None);
    assert_eq!(exact_peak_text(None), None);
}

// What: `fn exact_peak_text_drops_a_nan_peak()` checks an exact measure with NaN.
// Why: NaN is not a peak to print.
#[test]
fn exact_peak_text_drops_a_nan_peak() {
    let measure = TrackMeasure {
        duration_secs: None,
        peak_dbtp: Some(f64::NAN),
        peak_exact: true,
    };
    assert_eq!(exact_peak_text(Some(&measure)), None);
}

// What: `fn fields_with_exact_measure_carry_length_and_peak()` checks a full measure fill.
// Why: templates read `len` and `peak` from these fields.
#[test]
fn fields_with_exact_measure_carry_length_and_peak() {
    let measure = TrackMeasure {
        duration_secs: Some(20.0),
        peak_dbtp: Some(-21.1),
        peak_exact: true,
    };
    let filled = fields_with_measure(fields(), Some(&measure));
    assert_eq!(filled.len, Some(20.0));
    assert_eq!(filled.peak, Some("\u{2212}21.1 dBTP".to_string()));
    assert_eq!(filled.title, "Song");
}

// What: `fn fields_with_sampled_measure_carry_length_only()` checks a sampled measure fill.
// Why: the length reaches the fields while the sampled peak is left out.
#[test]
fn fields_with_sampled_measure_carry_length_only() {
    let measure = TrackMeasure {
        duration_secs: Some(20.0),
        peak_dbtp: Some(-21.1),
        peak_exact: false,
    };
    let filled = fields_with_measure(fields(), Some(&measure));
    assert_eq!(filled.len, Some(20.0));
    assert_eq!(filled.peak, None);
}

// What: `fn fields_without_measure_stay_unknown()` checks a track with no measure.
// Why: both template fields stay unset.
#[test]
fn fields_without_measure_stay_unknown() {
    let filled = fields_with_measure(fields(), None);
    assert_eq!(filled.len, None);
    assert_eq!(filled.peak, None);
}

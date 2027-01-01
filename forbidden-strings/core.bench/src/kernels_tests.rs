//! Tests that every batch-kernel width the benchmark times agrees with the scalar oracle.

use super::{
    assert_inter_widths_match,
    assert_tight_widths_match,
    rate,
};

/// Pattern whose DFA runs on the table back-end,
/// the same shape the benchmark times.
const TABLE_PATTERN: &str = "[A-Za-z0-9]{8}";

/// Mixed-length fixture lines,
/// matching and non-matching,
/// with a repeated line of each kind.
///
/// What:
///  lines of several byte lengths,
///  some matching the eight-character class run and some not.
///  Why:
///  the interleaved kernel takes any lengths while the tight kernel needs one exact bucket.
fn mixed_length_lines() -> Vec<&'static [u8]> {
    return vec![
        b"ABCD1234",
        b"abcd123",
        b"abcdefgh!",
        b"---------------",
        b"12345678",
        b"1234-5678",
        b"ABCD1234",
        b"--------",
    ];
}

/// Fixture lines that all share one byte length,
/// matching and non-matching.
///
/// What:
///  eight-byte lines forming one exact-length bucket.
///  Why:
///  the tight kernel requires one shared length.
fn exact_length_lines() -> Vec<&'static [u8]> {
    return vec![
        b"ABCD1234",
        b"abcdefgh",
        b"--------",
        b"1234abcd",
        b"1234-567",
        b"ABCD1234",
        b"abcdefgh",
        b"--------",
    ];
}

/// The one timed-loop helper accepts an attribution-returning closure.
///
/// What:
///  times a closure returning `(line, rule)` pairs through [`rate`].
///  Why:
///  `rate` replaces the pair-returning twin,
///  so an attribution closure must still time through it.
#[test]
fn rate_times_an_attribution_closure() {
    let refs: Vec<&[u8]> = vec![b"line"];
    let measured = rate(&refs, |lines| return vec![(0usize, lines.len())]);
    assert!(measured > 0.0, "measured {measured} lines/s");
}

/// Every timed width of the interleaved kernel agrees with the scalar oracle.
///
/// What:
///  checks widths 8,
///  16,
///  32 and 64 against the scalar per-line result.
///  Why:
///  the benchmark times four widths but its oracle check covered only width 16.
#[test]
fn every_timed_interleaved_width_agrees_with_the_scalar_oracle() {
    let re = forbidden_regex::compile(TABLE_PATTERN).expect("pattern compiles");
    assert!(re.is_table(), "the fixture pattern uses the table back-end");
    let lines = mixed_length_lines();
    let oracle = re.is_match_batch_scalar(&lines);
    assert_inter_widths_match(&re, &lines, &oracle, TABLE_PATTERN);
}

/// Every timed width of the tight kernel agrees with the scalar oracle on an exact bucket.
///
/// What:
///  checks widths 16,
///  32 and 64 against the scalar per-line result.
///  Why:
///  the benchmark times three widths but its oracle check covered only width 32.
#[test]
fn every_timed_tight_width_agrees_with_the_scalar_oracle() {
    let re = forbidden_regex::compile(TABLE_PATTERN).expect("pattern compiles");
    assert!(re.is_table(), "the fixture pattern uses the table back-end");
    let buckets = vec![exact_length_lines()];
    assert_tight_widths_match(&re, &buckets, TABLE_PATTERN);
}

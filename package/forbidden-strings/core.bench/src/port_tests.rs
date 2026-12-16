//! Tests for the throughput bench's per-rule porter.

use super::port;

/// A non-ASCII character in a rule body must reach the dialect as the same character.
///
/// What:
///  ports a pattern carrying `é` and checks both outputs keep it.
///  Why:
///  pushing pattern bytes through `as char` casts turned the two UTF-8 bytes into two Latin-1 letters.
#[test]
fn non_ascii_pattern_bytes_survive_porting() {
    let (ours, bare) = port("caf\u{00e9}");
    assert_eq!(ours, "caf\u{00e9}");
    assert_eq!(bare, "caf\u{00e9}");
}

/// The throughput bench expands inline case flags exactly as the scanner's porter does.
///
/// What:
///  ports `(?i)adobe` and checks the three-casing alternation appears.
///  Why:
///  the bench must compare the same predicate the scanner runs,
///  not a case-sensitive string.
#[test]
fn inline_case_flag_expands_as_the_scanner_expands_it() {
    let (ours, _bare) = port("(?i)adobe");
    assert_eq!(ours, "(?:(?:adobe)|(?:Adobe)|(?:ADOBE))");
}

/// An unbalanced group keeps every character instead of losing the last one.
///
/// What:
///  ports `(abc` and checks the `c` survives.
///  Why:
///  the bogus closing index dropped the last byte silently.
#[test]
fn unbalanced_open_group_keeps_every_character() {
    let (ours, bare) = port("(abc");
    // The normalizer rewrites the capturing open to its non-capturing form; the last character stays.
    assert_eq!(ours, "(?:abc");
    assert_eq!(bare, "(?:abc");
}

/// An unmatched complement open does not panic the porter.
///
/// What:
///  ports `a~(` and checks the text survives.
///  Why:
///  the bogus closing index made the slice run backwards and panic.
#[test]
fn unmatched_complement_group_does_not_panic() {
    let (ours, _bare) = port("a~(");
    assert_eq!(ours, "a~(");
}

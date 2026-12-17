//! Tests for the throughput bench's rule-line extractor.

use super::extract_pattern;

/// The pattern ends at the last slash,
/// as the scanner's loader reads it.
///
/// What:
///  extracts a `/PATTERN/` line whose body holds unescaped slashes.
///  Why:
///  ending at the first slash truncated five shipped rules to a URL scheme or userinfo prefix.
#[test]
fn pattern_ends_at_the_last_slash_as_the_scanner_reads_it() {
    assert_eq!(
        extract_pattern("/https://host/path/"),
        Some("https://host/path")
    );
}

/// Escaped and in-class slashes stay inside the pattern.
///
/// What:
///  extracts lines with `\/` and `[/]`.
///  Why:
///  the scanner's delimiter search skips both forms.
#[test]
fn escaped_and_in_class_slashes_are_kept() {
    assert_eq!(extract_pattern("/a\\/b/"), Some("a\\/b"));
    assert_eq!(extract_pattern("/a[/]b/"), Some("a[/]b"));
}

/// The flags slot follows the scanner's loader rule.
///
/// What:
///  checks `mx` flags are dropped,
///  `i` is refused,
///  and a literal line is no regex.
///  Why:
///  the bench must accept and refuse the same lines the scanner's loader does.
#[test]
fn flags_slot_mirrors_the_scanner_loader() {
    assert_eq!(extract_pattern("/foo/mx"), Some("foo"));
    assert_eq!(extract_pattern("/foo/i"), None);
    assert_eq!(extract_pattern("plain-literal"), None);
}

/// Every shipped baseline rule line extracts its whole body.
///
/// What:
///  walks the embedded baseline and asserts each rule body equals the text between the outer slashes.
///  Why:
///  five shipped rules carry unescaped slashes in their body and were truncated before the mend.
#[test]
fn every_shipped_baseline_rule_extracts_its_whole_body() {
    let mut slash_bearing = 0usize;
    for line in forbidden_strings::BUILTIN_RULES.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with('/') {
            continue;
        }
        let Some(last) = trimmed.rfind('/') else {
            continue;
        };
        if last == 0 {
            continue;
        }
        let flags = &trimmed[last + 1..];
        if !flags.chars().all(|c| return c.is_ascii_alphabetic()) {
            continue;
        }
        let expected = &trimmed[1..last];
        assert_eq!(extract_pattern(trimmed), Some(expected), "line {trimmed}");
        if expected.contains('/') {
            slash_bearing += 1;
        }
    }
    assert!(
        slash_bearing > 0,
        "the baseline carries bodies with unescaped slashes"
    );
}

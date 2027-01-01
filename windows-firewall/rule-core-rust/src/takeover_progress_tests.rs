//! Controls for reading one JSON progress line of the take-over.

/// What:
///     `crate::takeover_progress` holds `TakeoverProgressLine` and the parser
///     `parse_takeover_progress_line` for one JSON progress line.
/// Why:
///     The controls read valid,
///     unknown-word and broken progress lines through the parser.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { TakeoverProgressLine, parseTakeoverProgressLine } from './takeover_progress.ts';
/// ```
use crate::takeover_progress::{
    TakeoverProgressLine,
    parse_takeover_progress_line,
};

/// A valid JSON line gives the what,
/// count and total values.
#[test]
fn valid_progress_line_parses_what_count_and_total() {
    let parsed: TakeoverProgressLine =
        parse_takeover_progress_line(r#"{"what":"added","count":1200,"of":1906}"#)
            .expect("a valid line");
    assert_eq!(parsed.what, "added");
    assert_eq!(parsed.count, 1200);
    assert_eq!(parsed.of, 1906);
}

/// Unknown what words still parse so the display can ignore them.
#[test]
fn unknown_what_word_still_parses() {
    let parsed: TakeoverProgressLine =
        parse_takeover_progress_line(r#"{"what":"later","count":1,"of":2}"#).expect("a valid line");
    assert_eq!(parsed.what, "later");
}

/// Broken JSON,
/// empty lines and missing fields are not progress lines.
#[test]
fn broken_or_incomplete_lines_are_not_progress() {
    assert_eq!(parse_takeover_progress_line(""), None);
    assert_eq!(parse_takeover_progress_line("not json"), None);
    assert_eq!(parse_takeover_progress_line("{}"), None);
    assert_eq!(
        parse_takeover_progress_line(r#"{"what":"added","count":1}"#),
        None
    );
    assert_eq!(
        parse_takeover_progress_line(r#"{"what":"added","count":"1","of":2}"#),
        None
    );
}

/// One line with leading and trailing whitespace still parses.
#[test]
fn progress_line_is_trimmed_before_parsing() {
    let parsed: TakeoverProgressLine =
        parse_takeover_progress_line("  {\"what\":\"prepared\",\"count\":1,\"of\":8}\r\n")
            .expect("a trimmed line");
    assert_eq!(parsed.what, "prepared");
    assert_eq!(parsed.of, 8);
}

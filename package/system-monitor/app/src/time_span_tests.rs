//! What:
//!     The controls of `time_span.rs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('spanText', () => { ... });
//! ```

/// Everything of the file under test;
/// `super` is that file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as underTest from './time_span.ts';
/// ```
use super::*;

/// `#[test]` marks a test.
/// `assert_eq!` fails when the two differ,
/// like `expect(a).toEqual(b)`.
#[test]
fn a_span_is_written_in_the_units_a_person_says() {
    for (seconds, text) in [
        (0, "0 s"),
        (45, "45 s"),
        (300, "5 min"),
        (330, "5 min 30 s"),
        (3_600, "1 h"),
        (5_400, "1 h 30 min"),
        (86_400, "24 h"),
    ] {
        assert_eq!(span_text(seconds), text);
    }
}

#[test]
fn the_age_of_the_newest_moment_is_now() {
    assert_eq!(age_text(0, false), "Now");
    assert_eq!(age_text(61, false), "1 min 1 s ago");
    // What a frozen view shows is not now, however short ago it was frozen.
    assert_eq!(age_text(0, true), "When frozen");
    assert_eq!(age_text(61, true), "1 min 1 s before");
}

#[test]
fn a_span_can_be_written_in_many_ways() {
    for (written, seconds) in [
        ("300", 300),
        (" 5m ", 300),
        ("5 min", 300),
        ("5 Minutes", 300),
        ("1h", 3_600),
        ("1h30m", 5_400),
        ("1 h 30 min", 5_400),
        ("90s", 90),
        ("24h", 86_400),
    ] {
        assert_eq!(parse_span(written), Ok(seconds), "{written}");
    }
}

#[test]
fn what_the_program_writes_can_be_read_again() {
    for seconds in [10, 45, 300, 330, 3_600, 5_400, 86_400] {
        assert_eq!(parse_span(&span_text(seconds)), Ok(seconds));
    }
}

#[test]
fn a_span_without_a_meaning_gets_a_sentence() {
    for written in [
        "",
        "m",
        "five",
        "5x",
        "5m!",
        "-5",
        "1.5h",
        "99999999999",
        "4000000h",
    ] {
        assert_eq!(
            parse_span(written),
            Err("Write seconds like 300, or 5m or 1h.".to_string()),
            "{written}"
        );
    }
}

#[test]
fn a_span_has_a_shortest_and_a_longest() {
    for written in ["9", "0", "25h"] {
        assert_eq!(
            parse_span(written),
            Err("A time span is between 10 s and 24 h.".to_string()),
            "{written}"
        );
    }
}

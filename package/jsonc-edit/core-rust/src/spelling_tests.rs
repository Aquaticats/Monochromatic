//! What:
//! Tests for texts and numbers that keep only their spelling.
//! Why:
//! Every reader goes through these,
//! and the short way for a text without escapes must say the same as the long one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! describe('JsoncText', () => { /* ... */ });
//! ```

/// What:
/// The types under test.
/// Why:
/// Callers reach them in the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { JsoncNumber, JsoncText } from './index';
/// ```
use crate::{
    JsoncNumber,
    JsoncText,
};

/// The same text can be spelled with and without escapes.
#[test]
fn a_text_says_the_same_in_every_spelling() {
    for (spelling, says) in [
        (r#""""#, ""),
        (r#""plain""#, "plain"),
        (r#""pl\u0061in""#, "plain"),
        (r#""a\"b\\c\n""#, "a\"b\\c\n"),
        ("\"\u{5bff}\u{1f363}\"", "\u{5bff}\u{1f363}"),
        (r#""\u5bff\ud83c\udf63""#, "\u{5bff}\u{1f363}"),
    ] {
        let text = JsoncText::from_token(spelling).expect("a JSON text");
        assert_eq!(text.spelling(), spelling);
        assert_eq!(text.decoded().expect("a Rust text"), says);
        let units: Vec<u16> = says.encode_utf16().collect();
        assert_eq!(text.units(), units);
        assert!(text.is(says), "{spelling}");
        assert!(!text.is("something else"), "{spelling}");
        let made = JsoncText::from_decoded(says);
        assert_eq!(made.decoded().expect("a Rust text"), says);
    }
}

/// Half of a pair has code units and no Rust text.
#[test]
fn half_of_a_surrogate_pair_has_no_rust_text() {
    let half = JsoncText::from_units(&[0x61, 0xD800]);
    assert_eq!(half.units(), [0x61, 0xD800]);
    assert!(half.decoded().is_err());
    assert!(!half.is("a"));
}

/// A wrong spelling must not get into a document.
#[test]
fn a_wrong_spelling_is_refused() {
    for spelling in ["", "plain", "\"", "\"open", "\"a\"b", r#""\x""#, "\"\n\""] {
        assert!(JsoncText::from_token(spelling).is_err(), "{spelling:?}");
    }
    for spelling in ["", "+1", "01", "1.", ".5", "1e", "1 ", "-"] {
        assert!(JsoncNumber::from_token(spelling).is_err(), "{spelling:?}");
    }
}

/// A number is compared by its value and written back by its spelling.
#[test]
fn a_number_has_a_value_and_a_spelling() {
    let long = JsoncNumber::from_token("1.50e1").expect("a number");
    let short = JsoncNumber::from_token("15").expect("a number");
    assert_eq!(long.spelling(), "1.50e1");
    assert_eq!(long.identity(), short.identity());
    assert_ne!(long, short);
}

/// Strings are looked at several bytes at a time,
/// and the end of a run can be anywhere in such a step.
#[test]
fn a_run_of_plain_characters_ends_at_the_right_byte_wherever_it_ends() {
    for length in 0..40 {
        for plain in ["a", "\u{e9}", "\u{7f}", "\u{1f363}"] {
            let run: String = plain.repeat(length);
            let says: String = format!("{run}\"{run}");
            let escaped = JsoncText::from_token(&format!("\"{run}\\\"{run}\"")).expect("a text");
            assert_eq!(escaped.decoded().expect("a Rust text"), says);
            assert!(JsoncText::from_token(&format!("\"{run}\"{run}x\"")).is_err());
            let control: String = format!("\"{run}\u{1f}{run}\"");
            let error = JsoncText::from_token(&control).expect_err("a control character");
            assert_eq!(error.offset, 1 + run.len(), "{plain} {length}");
        }
    }
}

/// A key is compared without decoding it where its length already tells,
/// and that must never change the answer.
#[test]
fn a_text_is_equal_to_exactly_what_it_decodes_to() {
    let spellings = [
        r#""""#,
        r#""a""#,
        r#""ab""#,
        r#""\n""#,
        r#""\\n""#,
        r#""\\""#,
        r#""\u0061""#,
        r#""\u0061b""#,
        r#""\u00e9""#,
        r#""\ud83c\udf63""#,
        r#""\ud800""#,
        "\"\u{e9}\"",
        "\"\u{1f363}\"",
    ];
    let texts = [
        "",
        "a",
        "ab",
        "\n",
        "\\n",
        "\\",
        "\\u0061",
        "\u{e9}",
        "\u{1f363}",
        "\u{fffd}",
    ];
    for spelling in spellings {
        let text = JsoncText::from_token(spelling).expect("a text");
        for other in texts {
            let decoded_is_equal = text.decoded().is_ok_and(|decoded| return decoded == other);
            assert_eq!(text.is(other), decoded_is_equal, "{spelling} {other:?}");
        }
    }
}

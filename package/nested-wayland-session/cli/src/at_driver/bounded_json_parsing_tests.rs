//! Unit tests for the bounded JSON reader.

/// The production parser and depth bound under test.
use super::*;

/// Malformed documents are rejected with a message.
#[test]
fn rejects_malformed_json() {
    for text in [
        "",
        "{",
        r#"{"a":}"#,
        r#"{"a":01}"#,
        r#"{"a":1} trailing"#,
        r#""\ud800""#,
        r#""raw
newline""#,
    ] {
        assert!(
            parse_json(text).is_err(),
            "accepted malformed JSON: {text:?}"
        );
    }
}

/// Deep nesting stops at the documented bound instead of overflowing the stack.
#[test]
fn rejects_nesting_beyond_the_bound() {
    let mut text = String::new();
    for _ in 0..(MAXIMUM_DEPTH + 1) {
        text.push('[');
    }
    for _ in 0..(MAXIMUM_DEPTH + 1) {
        text.push(']');
    }
    assert!(parse_json(&text).is_err());
}

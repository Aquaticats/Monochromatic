//! Unit tests for the AT Driver JSON reader and writer.

/// The production parser and value types under test.
use super::*;

/// Object and array fields are readable and resolve to their JSON types.
#[test]
fn parses_objects_arrays_and_typed_fields() {
    let parsed = parse_json(r#"{"id":7,"method":"session.new","params":{},"items":[true,null,"x"]}"#)
        .expect("parse object");
    assert_eq!(parsed.get("id").and_then(JsonValue::as_u64), Some(7));
    assert_eq!(parsed.get("method").and_then(JsonValue::as_str), Some("session.new"));
    assert_eq!(parsed.get("id").and_then(JsonValue::as_str), None);
    let items = parsed.get("items").and_then(JsonValue::as_array).expect("items array");
    assert_eq!(items.len(), 3);
    assert_eq!(items[0], JsonValue::Bool(true));
    assert_eq!(items[1], JsonValue::Null);
    assert_eq!(items[2].as_str(), Some("x"));
    assert!(parsed.get("params").and_then(JsonValue::as_entries).is_some());
}

/// Escapes and surrogate pairs decode to UTF-8 characters and re-serialize safely.
#[test]
fn decodes_escapes_and_surrogate_pairs() {
    let parsed = parse_json(r#""line\nquote\"slash\\emoji\ud83d\ude00""#)
        .expect("parse string");
    assert_eq!(parsed.as_str(), Some("line\nquote\"slash\\emoji😀"));
    let serialized = JsonValue::String("a\nb\"c".to_string()).serialize();
    assert_eq!(serialized, r#""a\nb\"c""#);
}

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
        assert!(parse_json(text).is_err(), "accepted malformed JSON: {text:?}");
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

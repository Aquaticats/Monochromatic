//! Captured-fixture and invariant controls for synthetic content generation.

use super::*;
use crate::seeded_random::SeededRandom;
use crate::trace_replay_fixture_reading::{
    array,
    assert_error_matches,
    assert_next_after,
    field,
    fixture,
    hex_bytes,
    number,
    source_from_row,
    text,
};
use serde_json::Value;

fn hex_text(bytes: &[u8]) -> String {
    let mut encoded: String = String::new();
    for byte in bytes {
        encoded.push_str(&format!("{byte:02x}"));
    }
    return encoded;
}

fn string_list(value: &Value) -> Vec<String> {
    let mut strings: Vec<String> = Vec::new();
    for item in value.as_array().expect("a string array") {
        strings.push(item.as_str().expect("a string entry").to_owned());
    }
    return strings;
}

fn assert_string_lists_equal(
    actual: &[String],
    expected: &[String],
) {
    assert_eq!(
        actual.len(),
        expected.len(),
        "string list length"
    );
    for (index, item) in actual.iter().enumerate() {
        assert_eq!(
            item, &expected[index],
            "string list item {index}"
        );
    }
}

#[test]
fn synthesize_line_rows_match_captured_text_and_draw_state() {
    let root: Value = fixture();
    let content: &Value = field(&root, "content");
    for row in array(content, "synthesizeLine") {
        let mut random: SeededRandom = source_from_row(row);
        let result: String = synthesize_line(&mut random)
            .expect("a captured line row is accepted");
        assert_eq!(
            result,
            text(row, "result"),
            "{}",
            text(row, "id")
        );
        assert_next_after(&mut random, row);
    }
}

#[test]
fn join_lines_rows_match_captured_bytes() {
    let root: Value = fixture();
    let content: &Value = field(&root, "content");
    for row in array(content, "joinLines") {
        let lines: Vec<String> = string_list(field(row, "lines"));
        let result: Vec<u8> = join_lines(&lines);
        assert_eq!(
            hex_text(&result),
            text(row, "resultHex"),
            "{}",
            text(row, "id")
        );
        assert_eq!(
            String::from_utf8(result).expect("joined lines are UTF-8"),
            text(row, "resultUtf8"),
            "{} utf8",
            text(row, "id")
        );
    }
}

#[test]
fn split_lines_rows_match_captured_lines() {
    let root: Value = fixture();
    let content: &Value = field(&root, "content");
    for row in array(content, "splitLines") {
        let bytes: Vec<u8> = hex_bytes(text(row, "hex"));
        let result: Vec<String> = split_lines(&bytes);
        let expected: Vec<String> = string_list(field(row, "lines"));
        assert_string_lists_equal(
            &result,
            &expected,
        );
    }
}

#[test]
fn synthesize_text_rows_match_captured_bytes_and_draw_state() {
    let root: Value = fixture();
    let content: &Value = field(&root, "content");
    for row in array(content, "synthesizeText") {
        let mut random: SeededRandom = source_from_row(row);
        let size: f64 = number(field(row, "size"));
        match synthesize_text(&mut random, size) {
            Ok(bytes) => {
                assert!(
                    row.get("error").is_none(),
                    "{} expected an error",
                    text(row, "id")
                );
                assert_eq!(
                    hex_text(&bytes),
                    text(row, "resultHex"),
                    "{}",
                    text(row, "id")
                );
                assert_eq!(
                    bytes.len() as f64,
                    number(field(row, "resultByteLength")),
                    "{} length",
                    text(row, "id")
                );
            }
            Err(error) => {
                assert_error_matches(&error, field(row, "error"));
            }
        }
        assert_next_after(&mut random, row);
    }
}

#[test]
fn edit_text_rows_match_captured_bytes_errors_and_draw_state() {
    let root: Value = fixture();
    let content: &Value = field(&root, "content");
    for row in array(content, "editText") {
        let mut random: SeededRandom = source_from_row(row);
        let current: Vec<u8> = hex_bytes(text(row, "currentHex"));
        let added: f64 = number(field(row, "added"));
        let deleted: f64 = number(field(row, "deleted"));
        match edit_text(&mut random, &current, added, deleted) {
            Ok(bytes) => {
                assert!(
                    row.get("error").is_none(),
                    "{} expected an error",
                    text(row, "id")
                );
                assert_eq!(
                    hex_text(&bytes),
                    text(row, "resultHex"),
                    "{}",
                    text(row, "id")
                );
                assert_eq!(
                    bytes.len() as f64,
                    number(field(row, "resultByteLength")),
                    "{} length",
                    text(row, "id")
                );
            }
            Err(error) => {
                assert_error_matches(&error, field(row, "error"));
            }
        }
        assert_next_after(&mut random, row);
    }
}

#[test]
fn synthesize_binary_rows_match_captured_bytes_and_draw_state() {
    let root: Value = fixture();
    let content: &Value = field(&root, "content");
    for row in array(content, "synthesizeBinary") {
        let mut random: SeededRandom = source_from_row(row);
        let size: f64 = number(field(row, "size"));
        match synthesize_binary(&mut random, size) {
            Ok(bytes) => {
                assert!(
                    row.get("error").is_none(),
                    "{} expected an error",
                    text(row, "id")
                );
                assert_eq!(
                    hex_text(&bytes),
                    text(row, "resultHex"),
                    "{}",
                    text(row, "id")
                );
                assert_eq!(
                    bytes.len() as f64,
                    number(field(row, "resultByteLength")),
                    "{} length",
                    text(row, "id")
                );
            }
            Err(error) => {
                assert_error_matches(&error, field(row, "error"));
            }
        }
        assert_next_after(&mut random, row);
    }
}

#[test]
fn synthesize_text_produces_canonical_text_that_final_newline_normalization_leaves_unchanged() {
    let mut random: SeededRandom = SeededRandom::new(1);
    let text_bytes: Vec<u8> = synthesize_text(&mut random, 500.0)
        .expect("a valid size synthesizes text");
    assert!(text_bytes.ends_with(b"\n"));
    assert!(!text_bytes.ends_with(b"\n\n"));
    assert!(!text_bytes.contains(&b'\r'));
    let mut large_random: SeededRandom = SeededRandom::new(1);
    let large: Vec<u8> = synthesize_text(
        &mut large_random,
        10.0 * MAX_TEXT_BYTES as f64,
    )
    .expect("a huge size is capped");
    assert!(large.len() < 2 * MAX_TEXT_BYTES);
}

#[test]
fn edit_text_edits_text_into_different_canonical_text_and_round_trips_lines() {
    let lines: Vec<String> = vec![
        String::from("a"),
        String::from("b"),
        String::from("c"),
    ];
    let current: Vec<u8> = join_lines(&lines);
    let mut random: SeededRandom = SeededRandom::new(2);
    let edited: Vec<u8> = edit_text(&mut random, &current, 0.0, 3.0)
        .expect("the edit range is valid");
    assert_ne!(edited, current);
    assert!(!split_lines(&edited).is_empty());
    assert_eq!(
        split_lines(&current),
        vec![
            String::from("a"),
            String::from("b"),
            String::from("c")
        ]
    );
    let empty: Vec<String> = Vec::new();
    assert_eq!(join_lines(&empty), b"empty\n".to_vec());
}

#[test]
fn synthesize_binary_produces_binary_bytes_that_start_with_nul() {
    let mut random: SeededRandom = SeededRandom::new(3);
    let bytes: Vec<u8> = synthesize_binary(&mut random, 0.0)
        .expect("the minimum binary size is accepted");
    assert_eq!(bytes[0], 0);
    assert_eq!(bytes.len(), 2);
}

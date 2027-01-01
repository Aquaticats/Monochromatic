//! What:
//!  Tests for JSON string quoting with JavaScript's escapes.
//! Why:
//!  They pin the exact bytes Node's `JSON.stringify` writes for quotes,
//!  backslashes,
//!  control characters and the characters it leaves literal.

use crate::json_string::{
    javascript_json_string,
    push_javascript_json_string,
};

#[test]
fn json_string_matches_node_json_stringify() {
    // Node.js v26.15.1 printed this for
    // "a\"b\\c\n\r\t\b\f\u0000\u001f\u2028\u2029\u0085\uFEFF":
    // "a\"b\\c\n\r\t\b\f\u0000\u001f<U+2028><U+2029><U+0085><U+FEFF>"
    let hostile: &str =
        "a\"b\\c\n\r\t\u{0008}\u{000c}\u{0000}\u{001f}\u{2028}\u{2029}\u{0085}\u{feff}";
    let expected: &str =
        "\"a\\\"b\\\\c\\n\\r\\t\\b\\f\\u0000\\u001f\u{2028}\u{2029}\u{0085}\u{feff}\"";
    assert_eq!(javascript_json_string(hostile), expected);
    let mut pushed: String = String::from("prefix:");
    push_javascript_json_string(&mut pushed, hostile);
    assert_eq!(pushed, format!("prefix:{expected}"));
}

#[test]
fn json_string_leaves_ordinary_text_and_utf8_whole() {
    assert_eq!(javascript_json_string(""), "\"\"");
    assert_eq!(javascript_json_string("plain"), "\"plain\"");
    assert_eq!(
        javascript_json_string("caf\u{e9} \u{1f600} \u{0085} \u{feff}"),
        "\"caf\u{e9} \u{1f600} \u{0085} \u{feff}\""
    );
    assert_eq!(javascript_json_string("\u{001f}"), "\"\\u001f\"");
}

//! What:
//!  Quote strings as `JSON.stringify` does.
//! Why:
//!  Captured error messages,
//!  records and JSON lines quote text with `JSON.stringify`,
//!  which escapes quotes,
//!  backslashes and every control character under U+0020 and leaves
//!  every other character,
//!  including U+2028,
//!  U+2029 and the byte-order mark,
//!  literal.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! JSON.stringify(text);
//! ```

/// What:
///  Append the JSON string literal of `text`,
///  quoted as `JSON.stringify` quotes a string.
/// Why:
///  A caller that builds a line from pieces avoids one allocation for every quoted value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// output += JSON.stringify(text);
/// ```
pub fn push_javascript_json_string(
    output: &mut String,
    text: &str,
) {
    output.push('"');
    for character in text.chars() {
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000C}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                output.push_str(format!("\\u{:04x}", control as u32).as_str());
            }
            other => output.push(other),
        }
    }
    output.push('"');
}

/// What:
///  Quote `text` as the JSON string literal `JSON.stringify` writes for a string.
/// Why:
///  Messages and records that interpolate `JSON.stringify(value)` must keep its exact bytes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(text);
/// ```
pub fn javascript_json_string(text: &str) -> String {
    let mut output: String = String::with_capacity(text.len() + 2);
    push_javascript_json_string(&mut output, text);
    return output;
}

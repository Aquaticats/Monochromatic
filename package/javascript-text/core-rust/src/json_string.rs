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
    let _ = (output, text);
    todo!("the implementation lands after the red test run");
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
    let _ = text;
    todo!("the implementation lands after the red test run");
}

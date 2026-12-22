//! What:
//!  JavaScript-compatible text rendering used inside captured error messages.
//! Why:
//!  The TypeScript messages interpolate `JSON.stringify(value)` and optional values,
//!  and rejected inputs in the fixture corpus pin those bytes.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // JSON.stringify(value); value ?? 'undefined'
//! ```

/// What:
///  Quote one Rust string the way `JSON.stringify` quotes a JavaScript string.
/// Why:
///  Validators name the rejected value in their messages,
///  and quotes,
///  newlines and control characters must be escaped identically.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// JSON.stringify(value)
/// ```
pub fn javascript_json_string(value: &str) -> String {
    // What: Start the output with the opening quote in a mutable owned string.
    // Why: The result is one complete JSON string literal.
    let mut output = String::from("\"");
    for character in value.chars() {
        // What: Match the few characters JSON escapes and leave all others unchanged.
        // Why: JSON.stringify leaves ordinary Unicode text literal in current JavaScript.
        match character {
            '"' => output.push_str("\\\""),
            '\\' => output.push_str("\\\\"),
            '\u{0008}' => output.push_str("\\b"),
            '\u{000C}' => output.push_str("\\f"),
            '\n' => output.push_str("\\n"),
            '\r' => output.push_str("\\r"),
            '\t' => output.push_str("\\t"),
            control if (control as u32) < 0x20 => {
                // What: Render the remaining control characters as four-digit lowercase escapes.
                // Why: JSON.stringify spells those code points `\u00xx`.
                let code: u32 = control as u32;
                output.push_str(format!("\\u{code:04x}").as_str());
            }
            other => output.push(other),
        }
    }
    output.push('"');
    return output;
}

/// What:
///  Render an optional text as the TypeScript template interpolation did.
/// Why:
///  The campaign option messages print `undefined` for an absent value and the raw text otherwise.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// String(value)
/// ```
pub fn optional_text(value: Option<&str>) -> &str {
    return match value {
        Some(text) => text,
        None => "undefined",
    };
}

//! What:
//!     Escapes text for a double-quoted TOML string.
//! Why:
//!     Paths enter both the generated manifest and Cargo's `--config` value,
//!     where a quote,
//!     backslash or control character would end the string early.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function escapeTomlString(text: string): string
//! ```

/// What:
///     `Write` is the trait that gives `write!` its formatting into a `String`.
///     Its sibling `Display` is what a formatted value reads.
/// Why:
///     Control characters are appended as `\uXXXX` without allocating another buffer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: strings have no separate writer.
/// ```
use std::fmt::Write as _;

/// What:
///     `escape_toml_string` turns text into the body of a TOML basic string,
///     leaving out the surrounding quotes.
/// Why:
///     A path containing a backslash or quote must stay one TOML string value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapeTomlString(text: string): string {
///   return text.replaceAll('\\', '\\\\').replaceAll('"', '\\"');
/// }
/// ```
pub(crate) fn escape_toml_string(text: &str) -> String {
    // `String::new()` is an empty growable string that the escapes are appended to.
    let mut escaped: String = String::new();
    for character in text.chars() {
        // `match` picks the escape for each character class.
        match character {
            '\\' => escaped.push_str("\\\\"),
            '"' => escaped.push_str("\\\""),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            control if control.is_control() => {
                // `u32::from` gives the Unicode scalar value written in hexadecimal.
                let code: u32 = u32::from(control);
                write!(escaped, "\\u{code:04x}").expect("writing to a String cannot fail");
            }
            ordinary => escaped.push(ordinary),
        }
    }
    // The escaped body is complete.
    return escaped;
}

/// The controls of this file,
/// compiled only for a test run.
#[cfg(test)]
#[path = "toml_string_tests.rs"]
mod tests;

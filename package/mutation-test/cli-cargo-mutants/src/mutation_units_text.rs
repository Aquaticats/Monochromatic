//! What:
//!  Text trimming that matches JavaScript's `String.trim` for captured diagnostics.
//! Why:
//!  The TypeScript image and start-line helpers trim program output before printing it,
//!  and the captured corpus includes a non-breaking space that Rust's default trim would
//!  not remove in the same set.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! text.trim()
//! ```

/// What:
///  `javascript_whitespace` reports whether one character is whitespace by JavaScript's
///  `String.trim` rules.
/// Why:
///  Rust's `char::is_whitespace` includes NEL and omits the byte-order mark,
///  which differs from the ECMAScript whitespace set.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// /[\s\uFEFF]/.test(character)
/// ```
fn javascript_whitespace(character: char) -> bool {
    // What: Match the ECMAScript white-space and line-terminator code points.
    // Why: `String.prototype.trim` removes exactly this set from both ends.
    return matches!(
        character,
        '\u{0009}'
            | '\u{000A}'
            | '\u{000B}'
            | '\u{000C}'
            | '\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'
            ..='\u{200A}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202F}'
                | '\u{205F}'
                | '\u{3000}'
                | '\u{FEFF}'
    );
}

/// What:
///  Remove JavaScript-trimmed whitespace from both ends of borrowed text.
/// Why:
///  Program stderr and Podman stdout are compared and printed after this trim.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// text.trim()
/// ```
pub fn javascript_trim(text: &str) -> &str {
    // What: Trim from the start using the JavaScript character rule.
    // Why: Leading whitespace must not survive into a diagnostic line.
    let start_trimmed: &str = text.trim_start_matches(javascript_whitespace);
    // What: Trim from the end using the same JavaScript character rule.
    // Why: Trailing newlines and spaces are removed while inner text stays.
    return start_trimmed.trim_end_matches(javascript_whitespace);
}

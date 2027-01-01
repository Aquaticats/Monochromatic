//! What:
//!     Controls for TOML string escaping.
//! Why:
//!     Paths must stay inside one TOML string in the generated manifest and config value.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import * as tomlString from './toml_string.ts';
//! ```

/// What:
///     Every item in `toml_string.rs`.
/// Why:
///     The controls call `escape_toml_string` directly.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import * as tomlString from './toml_string.ts';
/// ```
use super::*;

/// What:
///     Checks that backslash,
///     quote,
///     newline,
///     carriage return and tab are escaped.
/// Why:
///     Any of them would otherwise end or change the TOML string value.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(escapeTomlString('a\\b"c\nd\re\tf')).toBe('a\\\\b\\"c\\nd\\re\\tf');
/// ```
#[test]
fn backslash_quote_and_whitespace_controls_are_escaped() {
    assert_eq!(
        escape_toml_string("a\\b\"c\nd\re\tf"),
        "a\\\\b\\\"c\\nd\\re\\tf"
    );
}

/// What:
///     Checks that controls below space become `\uXXXX` and ordinary text stays unchanged.
/// Why:
///     A control character could break the TOML string even when it is not a known escape.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(escapeTomlString('a\u0001b/é')).toBe('a\\u0001b/é');
/// ```
#[test]
fn other_controls_are_written_as_unicode_escapes_and_ordinary_text_stays() {
    assert_eq!(escape_toml_string("a\u{1}b/é"), "a\\u0001b/é");
}

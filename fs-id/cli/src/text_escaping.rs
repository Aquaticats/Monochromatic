//! What:
//!     Turns a path or any other text into one line of printable escapes.
//! Why:
//!     A record must stay one line,
//!     and two different paths must never print the same text.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function escapedPath(path: string): string;
//! export function escapedText(text: string): string;
//! ```

/// What:
///     `Write` is the trait that gives `write!` its formatting into a `String`.
///     Its sibling `Display` is what a formatted value reads.
/// Why:
///     Escapes are appended without making a temporary `String` for every byte or control character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in, so there is nothing to import: strings have no separate writer.
/// ```
use std::fmt::Write as _;
/// What:
///     `Path` is a borrowed filesystem path.
///     Its sibling `PathBuf` owns the same path.
/// Why:
///     The command escapes the path exactly as the user typed it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // A plain string.
/// ```
use std::path::Path;

/// What:
///     The path as one printable line.
///     `String` owns the result,
///     where `&str` could only borrow it.
/// Why:
///     It becomes the first field of a stdout record or part of a stderr line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapedPath(path: string): string
/// ```
pub(crate) fn escaped_path(path: &Path) -> String {
    // `as_encoded_bytes` lends the platform's own bytes for the path without changing them.
    return escaped_bytes(path.as_os_str().as_encoded_bytes());
}

/// What:
///     Text as one printable line.
/// Why:
///     A reason or an error message can hold line breaks and tabs of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapedText(text: string): string
/// ```
pub(crate) fn escaped_text(text: &str) -> String {
    // `as_bytes` lends the UTF-8 bytes of the text.
    return escaped_bytes(text.as_bytes());
}

/// What:
///     The escaped form of raw bytes,
///     valid UTF-8 characters printed as themselves except for controls and backslash,
///     and every byte outside valid UTF-8 as `\xNN`.
/// Why:
///     A Unix path is arbitrary bytes,
///     and Windows keeps unpaired UTF-16 code units as invalid bytes in its encoded path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function escapedBytes(bytes: Uint8Array): string
/// ```
fn escaped_bytes(bytes: &[u8]) -> String {
    let mut escaped: String = String::new();
    let mut rest: &[u8] = bytes;
    while !rest.is_empty() {
        // `from_utf8` checks whether the rest is valid UTF-8 and reports where invalid bytes start.
        match std::str::from_utf8(rest) {
            Ok(valid) => {
                for character in valid.chars() {
                    push_escaped_character(&mut escaped, character);
                }
                return escaped;
            }
            Err(error) => {
                // `valid_up_to()` is the number of valid bytes before the first invalid byte.
                let (valid_bytes, after_valid): (&[u8], &[u8]) = rest.split_at(error.valid_up_to());
                // `expect` is safe here because `valid_up_to()` always ends on valid UTF-8.
                let valid: &str =
                    std::str::from_utf8(valid_bytes).expect("valid_up_to ends on valid UTF-8");
                for character in valid.chars() {
                    push_escaped_character(&mut escaped, character);
                }
                // `error_len()` is the length of the invalid byte sequence,
                // or `None` when the bytes end inside one.
                match error.error_len() {
                    Some(length) => {
                        for byte in &after_valid[..length] {
                            push_hex_byte(&mut escaped, *byte);
                        }
                        rest = &after_valid[length..];
                    }
                    None => {
                        for byte in after_valid {
                            push_hex_byte(&mut escaped, *byte);
                        }
                        return escaped;
                    }
                }
            }
        }
    }
    return escaped;
}

/// What:
///     Appends one character in escaped or plain form to `escaped`.
/// Why:
///     Backslash,
///     tab,
///     line breaks,
///     controls and Unicode line separators would break a record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushEscapedCharacter(escaped: string[], character: string): void
/// ```
fn push_escaped_character(
    escaped: &mut String,
    character: char,
) {
    // `match` picks the first arm that fits the character.
    match character {
        '\\' => escaped.push_str("\\\\"),
        '\t' => escaped.push_str("\\t"),
        '\n' => escaped.push_str("\\n"),
        '\r' => escaped.push_str("\\r"),
        '\u{2028}' => escaped.push_str("\\u{2028}"),
        '\u{2029}' => escaped.push_str("\\u{2029}"),
        control if control.is_control() => {
            // `u32::from` gives the numeric code of the character.
            let code: u32 = u32::from(control);
            if code <= 0x7f {
                // `write!` appends through the `Write` trait; `expect` says a `String` cannot fail.
                write!(escaped, "\\x{code:02x}").expect("writing to a String cannot fail");
            } else {
                write!(escaped, "\\u{{{code:x}}}").expect("writing to a String cannot fail");
            }
        }
        ordinary => escaped.push(ordinary),
    }
}

/// What:
///     Appends one byte that is not valid UTF-8 as `\xNN` in lowercase hexadecimal.
/// Why:
///     Two different byte sequences must keep different printed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function pushHexByte(escaped: string[], byte: number): void
/// ```
fn push_hex_byte(
    escaped: &mut String,
    byte: u8,
) {
    // `write!` appends the two hexadecimal digits of the byte.
    write!(escaped, "\\x{byte:02x}").expect("writing to a String cannot fail");
}

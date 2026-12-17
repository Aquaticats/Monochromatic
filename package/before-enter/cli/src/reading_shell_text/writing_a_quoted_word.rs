//! What:
//! Writes a value as one word of a shell.
//! Why:
//! A value with quotes,
//! spaces,
//! dollar signs or line ends has to reach the program byte for byte.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function quoteValue(shell: Shell, value: string): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// The same value is written as `$'...'` for bash and zsh and with backslashes for fish.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Writes a value as one shell word for the shell the line runs in.
/// Why:
/// Bash and zsh accept `$'...'`,
/// which spells newline and quote escapes without breaking the line;
/// fish has no such form,
/// so an escaped unquoted word is used,
/// which fish reads back byte for byte.
pub fn quote_value(
    shell: Shell,
    value: &str,
) -> String {
    if shell == Shell::Fish {
        return quote_fish_word(value);
    }
    if !value.is_empty() && value.chars().all(is_posix_safe) {
        return value.to_string();
    }
    return quote_ansi_c_word(value);
}

/// What:
/// Whether bash or zsh reads this character inside an assignment value as itself.
/// Why:
/// A plain value such as `0` stays readable in the line and history,
/// while spaces and punctuation are quoted.
fn is_posix_safe(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || matches!(
            character,
            '_' | '-' | '.' | '/' | ':' | '@' | '%' | '+' | ','
        );
}

/// What:
/// The bash and zsh spelling `$'...'`.
/// Why:
/// `$` is literal inside it,
/// backslashes are escaped,
/// and a newline stays two characters in the history.
fn quote_ansi_c_word(value: &str) -> String {
    let mut out: String = String::from("$'");
    for character in value.chars() {
        match character {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            other if other.is_control() => {
                let code: u32 = other as u32;
                if code <= 0x7f {
                    out.push_str(&format!("\\x{code:02x}"));
                } else {
                    out.push_str(&format!("\\u{code:04x}"));
                }
            }
            other => out.push(other),
        }
    }
    out.push('\'');
    return out;
}

/// What:
/// The fish spelling:
/// an escaped unquoted word,
/// or `''` for the empty value.
/// Why:
/// Fish reads `\n`,
/// `\t`,
/// `\r` and backslash-escaped punctuation in an unquoted word back to the exact bytes.
fn quote_fish_word(value: &str) -> String {
    if value.is_empty() {
        return String::from("''");
    }
    let mut out: String = String::new();
    for character in value.chars() {
        match character {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            other if is_fish_safe(other) => out.push(other),
            other => {
                out.push('\\');
                out.push(other);
            }
        }
    }
    return out;
}

/// What:
/// Whether fish needs no backslash before this character.
/// Why:
/// Keeping letters,
/// digits and path punctuation readable is enough;
/// everything else is escaped.
fn is_fish_safe(character: char) -> bool {
    return character.is_ascii_alphanumeric()
        || matches!(character, '_' | '-' | '.' | '/' | ':' | '+' | ',');
}

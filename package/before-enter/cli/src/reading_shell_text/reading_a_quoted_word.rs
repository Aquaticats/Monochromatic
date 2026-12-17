//! What:
//! Decodes quoted shell words written by the program or by a person for a condition.
//! Why:
//! Values written by the program use `$'...'` for bash and zsh and escaped words for fish;
//! a person may type quotes and backslashes the shell would remove.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function decodeShellWord(shell: Shell, raw: string): string;
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// fish has escapes of its own,
/// so the shell decides which reader runs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// Turns a word as it was typed into the value the shell would pass on.
/// Why:
/// A condition on a variable is about its value,
/// and the quotes around it are not part of that.
pub fn decode_shell_word(
    shell: Shell,
    raw: &str,
) -> String {
    if shell == Shell::Fish {
        return decode_fish_word(raw);
    }
    return decode_posix_word(raw);
}

/// What:
/// Decodes bash and zsh quoting:
/// single quotes,
/// double quotes,
/// `$'...'` and backslash escapes.
/// Why:
/// Values written by the program use `$'...'`;
/// a person may type any of the four forms.
fn decode_posix_word(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        if byte == b'\'' {
            index += 1;
            while index < bytes.len() && bytes[index] != b'\'' {
                let character: char = next_char(raw, &mut index);
                out.push(character);
            }
            if index < bytes.len() {
                index += 1;
            }
            continue;
        }
        if byte == b'"' {
            index += 1;
            while index < bytes.len() && bytes[index] != b'"' {
                if bytes[index] == b'\\' && index + 1 < bytes.len() {
                    let next: u8 = bytes[index + 1];
                    if matches!(next, b'"' | b'$' | b'`' | b'\\' | b'\n') {
                        index += 2;
                        if next != b'\n' {
                            out.push(next as char);
                        }
                        continue;
                    }
                }
                let character: char = next_char(raw, &mut index);
                out.push(character);
            }
            if index < bytes.len() {
                index += 1;
            }
            continue;
        }
        if byte == b'$' && index + 1 < bytes.len() && bytes[index + 1] == b'\'' {
            index += 2;
            decode_ansi_c_body(raw, bytes, &mut index, &mut out);
            continue;
        }
        if byte == b'\\' {
            index += 1;
            if index < bytes.len() {
                if bytes[index] == b'\n' {
                    index += 1;
                    continue;
                }
                let character: char = next_char(raw, &mut index);
                out.push(character);
            }
            continue;
        }
        let character: char = next_char(raw, &mut index);
        out.push(character);
    }
    return out;
}

/// What:
/// Reads the body of a bash `$'...'` string,
/// stopping after its closing quote.
/// Why:
/// This is the one form the program itself writes for bash and zsh values.
fn decode_ansi_c_body(
    raw: &str,
    bytes: &[u8],
    index: &mut usize,
    out: &mut String,
) {
    while *index < bytes.len() {
        if bytes[*index] == b'\'' {
            *index += 1;
            return;
        }
        if bytes[*index] != b'\\' {
            let character: char = next_char(raw, index);
            out.push(character);
            continue;
        }
        *index += 1;
        if *index >= bytes.len() {
            out.push('\\');
            return;
        }
        let escape: u8 = bytes[*index];
        *index += 1;
        match escape {
            b'n' => out.push('\n'),
            b't' => out.push('\t'),
            b'r' => out.push('\r'),
            b'a' => out.push('\x07'),
            b'b' => out.push('\x08'),
            b'e' | b'E' => out.push('\x1b'),
            b'f' => out.push('\x0c'),
            b'v' => out.push('\x0b'),
            b'\\' => out.push('\\'),
            b'\'' => out.push('\''),
            b'"' => out.push('"'),
            b'?' => out.push('?'),
            b'x' => {
                let value: Option<char> = read_hex_escape(bytes, index, 2);
                out.push(value.unwrap_or('x'));
            }
            b'u' => {
                let value: Option<char> = read_hex_escape(bytes, index, 4);
                out.push(value.unwrap_or('u'));
            }
            b'U' => {
                let value: Option<char> = read_hex_escape(bytes, index, 8);
                out.push(value.unwrap_or('U'));
            }
            digit if (b'0'..=b'7').contains(&digit) => {
                let mut value: u32 = u32::from(digit - b'0');
                let mut count: usize = 1;
                while count < 3 && *index < bytes.len() {
                    let next: u8 = bytes[*index];
                    if !(b'0'..=b'7').contains(&next) {
                        break;
                    }
                    value = value * 8 + u32::from(next - b'0');
                    *index += 1;
                    count += 1;
                }
                out.push(char::from_u32(value).unwrap_or('\u{fffd}'));
            }
            other => out.push(other as char),
        }
    }
}

/// What:
/// Reads up to `limit` hexadecimal digits as a character.
/// Why:
/// `\x`,
/// `\u` and `\U` escapes in `$'...'` share this parse.
fn read_hex_escape(
    bytes: &[u8],
    index: &mut usize,
    limit: usize,
) -> Option<char> {
    let start: usize = *index;
    let mut count: usize = 0;
    while count < limit && *index < bytes.len() {
        let byte: u8 = bytes[*index];
        let digit: u8 = match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            b'A'..=b'F' => byte - b'A' + 10,
            _ => break,
        };
        let _ = digit;
        *index += 1;
        count += 1;
    }
    if *index == start {
        return None;
    }
    let text: &str = std::str::from_utf8(&bytes[start..*index]).ok()?;
    let value: u32 = u32::from_str_radix(text, 16).ok()?;
    return char::from_u32(value);
}

/// What:
/// Reads one UTF-8 character at a byte index and advances past it.
/// Why:
/// Values may hold any Unicode character;
/// byte slicing must stay on a character boundary.
fn next_char(
    raw: &str,
    index: &mut usize,
) -> char {
    let character: char = raw[*index..].chars().next().unwrap_or('\u{fffd}');
    *index += character.len_utf8();
    return character;
}

/// What:
/// Decodes fish quoting:
/// single quotes,
/// double quotes and unquoted backslash escapes.
/// Why:
/// Fish reads `\n` unquoted as a newline but inside double quotes as two characters,
/// as measured.
fn decode_fish_word(raw: &str) -> String {
    let bytes: &[u8] = raw.as_bytes();
    let mut out: String = String::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        let byte: u8 = bytes[index];
        if byte == b'\'' {
            index += 1;
            while index < bytes.len() && bytes[index] != b'\'' {
                if bytes[index] == b'\\' && index + 1 < bytes.len() {
                    let next: u8 = bytes[index + 1];
                    if next == b'\\' || next == b'\'' {
                        index += 2;
                        out.push(next as char);
                        continue;
                    }
                }
                let character: char = next_char(raw, &mut index);
                out.push(character);
            }
            if index < bytes.len() {
                index += 1;
            }
            continue;
        }
        if byte == b'"' {
            index += 1;
            while index < bytes.len() && bytes[index] != b'"' {
                if bytes[index] == b'\\' && index + 1 < bytes.len() {
                    let next: u8 = bytes[index + 1];
                    if matches!(next, b'\\' | b'$' | b'"') {
                        index += 2;
                        out.push(next as char);
                        continue;
                    }
                }
                let character: char = next_char(raw, &mut index);
                out.push(character);
            }
            if index < bytes.len() {
                index += 1;
            }
            continue;
        }
        if byte == b'\\' {
            index += 1;
            if index < bytes.len() {
                let escape: u8 = bytes[index];
                index += 1;
                match escape {
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    b'r' => out.push('\r'),
                    other => out.push(other as char),
                }
            }
            continue;
        }
        let character: char = next_char(raw, &mut index);
        out.push(character);
    }
    return out;
}

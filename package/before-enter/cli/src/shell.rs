//! What:
//! The three shells the program checks,
//! how a rule value is written into a line for each one,
//! and how a value written by a person is read back for a condition.
//! Why:
//! A value with quotes,
//! spaces,
//! dollar signs,
//! backslashes or newlines must reach the program with the exact bytes the rule gave,
//! and a condition must see the value the shell would pass.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type Shell = 'bash' | 'zsh' | 'fish';
//! function quoteValue(shell: Shell, value: string): string;
//! ```

/// What:
/// The shell a line is checked for.
/// Why:
/// The grammar and the quoting rules differ per shell,
/// so every entry point carries this choice.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Shell {
    /// The `Bash` variant.
    Bash,
    /// The `Zsh` variant.
    Zsh,
    /// The `Fish` variant.
    Fish,
}

/// What:
/// Reads a shell name from the command line.
/// Why:
/// Only the three shells with a grammar are accepted.
pub fn shell_from_name(name: &str) -> Option<Shell> {
    return match name {
        "bash" => Some(Shell::Bash),
        "zsh" => Some(Shell::Zsh),
        "fish" => Some(Shell::Fish),
        _ => None,
    };
}

/// What:
/// The name used in state file names and messages.
/// Why:
/// Each shell remembers reported mistakes separately.
pub fn shell_name(shell: Shell) -> &'static str {
    return match shell {
        Shell::Bash => "bash",
        Shell::Zsh => "zsh",
        Shell::Fish => "fish",
    };
}

/// What:
/// One whitespace-separated word of shell text,
/// with its byte range in the text it came from.
/// Why:
/// Environment prefixes and `sudo` options are read by position,
/// and quoted spaces must not split a word.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WordToken {
    /// What the `start` field holds.
    pub start: usize,
    /// What the `end` field holds.
    pub end: usize,
    /// What the `raw` field holds.
    pub raw: String,
}

/// What:
/// Splits text into shell words while keeping quoted and backslash-escaped spaces inside a word.
/// Why:
/// The grammar does not mark fish assignments and `sudo` options have values that may be quoted.
pub fn tokenize_words(
    shell: Shell,
    text: &str,
) -> Vec<WordToken> {
    let bytes: &[u8] = text.as_bytes();
    let mut tokens: Vec<WordToken> = Vec::new();
    let mut index: usize = 0;
    while index < bytes.len() {
        while index < bytes.len() && is_blank(bytes[index]) {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let start: usize = index;
        while index < bytes.len() && !is_blank(bytes[index]) {
            let byte: u8 = bytes[index];
            if byte == b'\\' {
                index += 1;
                if index < bytes.len() {
                    index += 1;
                }
                continue;
            }
            if byte == b'\'' {
                index += 1;
                while index < bytes.len() && bytes[index] != b'\'' {
                    index += 1;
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
                        index += 1;
                    }
                    index += 1;
                }
                if index < bytes.len() {
                    index += 1;
                }
                continue;
            }
            if byte == b'$' && index + 1 < bytes.len() && bytes[index + 1] == b'\'' {
                index += 2;
                while index < bytes.len() {
                    if bytes[index] == b'\\' && index + 1 < bytes.len() {
                        index += 2;
                        continue;
                    }
                    if bytes[index] == b'\'' {
                        index += 1;
                        break;
                    }
                    index += 1;
                }
                continue;
            }
            if byte == b'$' && index + 1 < bytes.len() && bytes[index + 1] == b'(' {
                index += 2;
                let mut depth: usize = 1;
                while index < bytes.len() && depth > 0 {
                    if bytes[index] == b'(' {
                        depth += 1;
                    } else if bytes[index] == b')' {
                        depth -= 1;
                    }
                    index += 1;
                }
                continue;
            }
            if shell == Shell::Fish && byte == b'{' {
                index += 1;
                let mut depth: usize = 1;
                while index < bytes.len() && depth > 0 {
                    if bytes[index] == b'{' {
                        depth += 1;
                    } else if bytes[index] == b'}' {
                        depth -= 1;
                    }
                    index += 1;
                }
                continue;
            }
            index += 1;
        }
        if index > start {
            tokens.push(WordToken {
                start,
                end: index,
                raw: text[start..index].to_string(),
            });
        }
    }
    return tokens;
}

/// What:
/// Whether a byte separates words.
/// Why:
/// A typed line never carries its final Enter,
/// so only horizontal blanks separate words here.
fn is_blank(byte: u8) -> bool {
    return byte == b' ' || byte == b'\t';
}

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

/// What:
/// Reads `NAME=value` from one shell word,
/// returning the name and the value the shell would pass.
/// Why:
/// A typed variable keeps its typed text,
/// and a condition compares against its value rather than its quoting.
pub fn parse_assignment(
    shell: Shell,
    raw: &str,
) -> Option<(String, String)> {
    let equals: usize = raw.find('=')?;
    let name: &str = &raw[..equals];
    if !is_variable_name(name) {
        return None;
    }
    let value: String = crate::shell_quoting::decode_shell_word(shell, &raw[equals + 1..]);
    return Some((name.to_string(), value));
}

/// What:
/// Whether a name may be an environment variable name.
/// Why:
/// Shells accept only letters,
/// digits and underscores,
/// starting with a letter or underscore.
pub fn is_variable_name(name: &str) -> bool {
    let mut characters = name.chars();
    let Some(first) = characters.next() else {
        return false;
    };
    if !(first.is_ascii_alphabetic() || first == '_') {
        return false;
    }
    return characters
        .all(|character| return character.is_ascii_alphanumeric() || character == '_');
}

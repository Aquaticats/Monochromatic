//! What:
//! Splits text into words,
//! and keeps a quoted space inside its word.
//! Why:
//! The options of `sudo` and `env` are followed word by word,
//! and splitting at every space would cut `'a b'` in two.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type WordToken = { start: number; end: number; raw: string };
//! function tokenizeWords(shell: Shell, text: string): WordToken[];
//! ```

/// What:
/// Which shell a line belongs to:
/// bash,
/// zsh or fish.
/// Why:
/// In fish,
/// text between `{` and `}` is one word even with spaces in it,
/// and in the other two it is not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Shell } from './shell_names';
/// ```
use crate::reading_shell_text::shell_names::Shell;

/// What:
/// One whitespace-separated word of shell text,
/// with its byte range in the text it came from.
/// Why:
/// Environment prefixes and `sudo` options are read by position,
/// and quoted spaces must not split a word.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WordToken {
    /// Where the word starts in the text that was split.
    pub start: usize,
    /// The byte after the word.
    pub end: usize,
    /// The word as it was typed,
    /// with its quotes.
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

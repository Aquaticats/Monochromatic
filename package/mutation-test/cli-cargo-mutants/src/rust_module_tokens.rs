//! What:
//!  A Rust source file reduced to tokens for the module and import scanners.
//! Why:
//!  The scanners find `mod` declarations and paths without parsing Rust,
//!  so comments,
//!  character literals and lifetimes leave no tokens while string literals stay whole.
//!  The scan makes one linear pass over the source text.
//!  Captured from `package/mutation-test/cli-cargo-mutants/src/rust-tokens.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { isPunct, tokenizeRust, type RustToken } from './rust-tokens.ts';
//! ```

/// Import JSON serialization so fixture tests compare token shapes directly.
use serde::Serialize;

/// Characters an escaped character literal has at least:
/// apostrophe,
/// backslash and the escaped character,
/// so the closing apostrophe is searched for from that far in.
const ESCAPED_LITERAL_MINIMUM_LENGTH: usize = 3;

/// What a token is,
/// matching the TypeScript string union.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TokenKind = 'ident' | 'number' | 'punct' | 'string';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum TokenKind {
    /// A name or keyword,
    /// including a raw identifier's name.
    Ident,
    /// A number with any letter or underscore suffix.
    Number,
    /// One punctuation character,
    /// with `::` as one token.
    Punct,
    /// A string literal's content between its quotes.
    String,
}

/// One token of a Rust source file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RustToken = { readonly kind: TokenKind; readonly text: string };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RustToken {
    /// The token's category.
    pub kind: TokenKind,
    /// The token's text.
    pub text: String,
}

/// Whether a character may continue an identifier.
fn continues_identifier(character: Option<char>) -> bool {
    return match character {
        Some(value) => {
            value.is_ascii_lowercase()
                || value.is_ascii_uppercase()
                || value.is_ascii_digit()
                || value == '_'
                || value > '\u{007f}'
        }
        None => false,
    };
}

/// Whether a character is a decimal digit.
fn is_digit(character: Option<char>) -> bool {
    return match character {
        Some(value) => value.is_ascii_digit(),
        None => false,
    };
}

/// Whether two characters start at an index.
fn starts_with_pair(
    characters: &[char],
    index: usize,
    first: char,
    second: char,
) -> bool {
    return characters.get(index) == Some(&first) && characters.get(index + 1) == Some(&second);
}

/// The text between two character positions.
fn slice_text(
    characters: &[char],
    start: usize,
    end: usize,
) -> String {
    // End clamped to the text length so an unterminated literal still yields its content.
    let clamped_end: usize = end.min(characters.len());
    if start >= clamped_end {
        return String::new();
    }
    return characters[start..clamped_end].iter().collect();
}

/// Find the end of a block comment,
/// which Rust allows to nest.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCommentEnd(text: string, start: number): number {
///   for (let depth = 1, index = start; index < text.length;) {
///     if (text.startsWith('/*', index)) { depth += 1; index += 2; }
///     else if (text.startsWith('*/', index)) { depth -= 1; index += 2; if (depth === 0) return index; }
///     else index += 1;
///   }
///   return text.length;
/// }
/// ```
fn block_comment_end(
    characters: &[char],
    start: usize,
) -> usize {
    // `depth` counts open comments, including the comment being skipped.
    let mut depth: usize = 1;
    // Current scan position.
    let mut index: usize = start;
    while index < characters.len() {
        if starts_with_pair(characters, index, '/', '*') {
            depth += 1;
            index += 2;
        } else if starts_with_pair(characters, index, '*', '/') {
            depth -= 1;
            index += 2;
            if depth == 0 {
                return index;
            }
        } else {
            index += 1;
        }
    }
    return characters.len();
}

/// Find the closing quote of a string literal that escapes with a backslash.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function stringEnd(text: string, start: number): number {
///   for (let index = start; index < text.length; index += text[index] === '\\' ? 2 : 1) {
///     if (text[index] === '"') return index;
///   }
///   return text.length;
/// }
/// ```
fn string_end(
    characters: &[char],
    start: usize,
) -> usize {
    // Current scan position.
    let mut index: usize = start;
    while index < characters.len() {
        if characters[index] == '"' {
            return index;
        }
        if characters[index] == '\\' {
            index += 2;
        } else {
            index += 1;
        }
    }
    return characters.len();
}

/// Find the closing quote of a raw string literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rawStringEnd(text: string, start: number, hashes: number): number {
///   const found = text.indexOf(`"${'#'.repeat(hashes)}`, start);
///   return found === -1 ? text.length : found;
/// }
/// ```
fn raw_string_end(
    characters: &[char],
    start: usize,
    hashes: usize,
) -> usize {
    // Scan position of each possible closing quote.
    let mut index: usize = start;
    while index < characters.len() {
        if characters[index] == '"' {
            // Whether every hash after this quote matches the opening run.
            let mut all_hashes: bool = true;
            for offset in 1..=hashes {
                if characters.get(index + offset) != Some(&'#') {
                    all_hashes = false;
                    break;
                }
            }
            if all_hashes {
                return index;
            }
        }
        index += 1;
    }
    return characters.len();
}

/// Find the end of a character literal or lifetime that starts with an apostrophe.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function apostropheEnd(text: string, start: number): number {
///   if (text[start + 1] === '\\') {
///     const closing = text.indexOf('\'', start + 3);
///     return closing === -1 ? text.length : closing + 1;
///   }
///   const width = String.fromCodePoint(text.codePointAt(start + 1) ?? 0).length;
///   if (text[start + 1 + width] === '\'') return start + width + 2;
///   for (let index = start + 1; ; index += 1) if (!continuesIdentifier(text[index] ?? '')) return index;
/// }
/// ```
fn apostrophe_end(
    characters: &[char],
    start: usize,
) -> usize {
    if characters.get(start + 1) == Some(&'\\') {
        // Scan for the closing apostrophe of an escaped character.
        let mut index: usize = start + ESCAPED_LITERAL_MINIMUM_LENGTH;
        while index < characters.len() {
            if characters[index] == '\'' {
                return index + 1;
            }
            index += 1;
        }
        return characters.len();
    }
    // One scalar character counts as one position here, so the width is always one.
    let width: usize = 1;
    if characters.get(start + 1 + width) == Some(&'\'') {
        return start + width + 2;
    }
    // A lifetime: consume the identifier characters after the apostrophe.
    let mut index: usize = start + 1;
    loop {
        if !continues_identifier(characters.get(index).copied()) {
            return index;
        }
        index += 1;
    }
}

/// Split Rust source text into tokens.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokenizeRust(text: string): RustToken[] { ... }
/// ```
pub fn tokenize_rust(text: &str) -> Vec<RustToken> {
    // Source characters indexed by scalar value.
    let characters: Vec<char> = text.chars().collect();
    // Tokens found so far.
    let mut tokens: Vec<RustToken> = Vec::new();
    // Current scan position.
    let mut index: usize = 0;
    while index < characters.len() {
        // Character at the current position.
        let character: char = characters[index];
        if character == ' ' || character == '\n' || character == '\t' || character == '\r' {
            index += 1;
        } else if starts_with_pair(&characters, index, '/', '/') {
            // Advance to the newline that ends the line comment, or the end of the text.
            let mut newline: usize = index;
            while newline < characters.len() && characters[newline] != '\n' {
                newline += 1;
            }
            index = newline;
        } else if starts_with_pair(&characters, index, '/', '*') {
            index = block_comment_end(&characters, index + 2);
        } else if character == '"' {
            // Index of the closing quote.
            let end: usize = string_end(&characters, index + 1);
            tokens.push(RustToken {
                kind: TokenKind::String,
                text: slice_text(&characters, index + 1, end),
            });
            index = end + 1;
        } else if character == '\'' {
            index = apostrophe_end(&characters, index);
        } else if is_digit(characters.get(index).copied()) {
            // End of the number, including its suffix.
            let mut end: usize = index;
            while continues_identifier(characters.get(end).copied()) {
                end += 1;
            }
            tokens.push(RustToken {
                kind: TokenKind::Number,
                text: slice_text(&characters, index, end),
            });
            index = end;
        } else if continues_identifier(Some(character)) {
            // End of the identifier or literal prefix.
            let mut end: usize = index;
            while continues_identifier(characters.get(end).copied()) {
                end += 1;
            }
            // Identifier text before literal prefix checks.
            let word: String = slice_text(&characters, index, end);
            // Whether the word may prefix a string or character literal.
            let prefixes_literal: bool = ["r", "b", "br", "c", "cr"].contains(&word.as_str());
            if prefixes_literal && characters.get(end) == Some(&'"') {
                // A byte or C string with escapes, or a raw string without hashes.
                let close: usize = if word.contains('r') {
                    raw_string_end(&characters, end + 1, 0)
                } else {
                    string_end(&characters, end + 1)
                };
                tokens.push(RustToken {
                    kind: TokenKind::String,
                    text: slice_text(&characters, end + 1, close),
                });
                index = close + 1;
            } else if prefixes_literal && word.contains('r') && characters.get(end) == Some(&'#') {
                // Index just after the opening hashes.
                let mut after_hashes: usize = end;
                while characters.get(after_hashes) == Some(&'#') {
                    after_hashes += 1;
                }
                // Number of opening hashes.
                let hashes: usize = after_hashes - end;
                if characters.get(after_hashes) == Some(&'"') {
                    // Index of the closing quote of the hashed raw string.
                    let close: usize = raw_string_end(&characters, after_hashes + 1, hashes);
                    tokens.push(RustToken {
                        kind: TokenKind::String,
                        text: slice_text(&characters, after_hashes + 1, close),
                    });
                    index = close + 1 + hashes;
                } else {
                    // A raw identifier such as `r#type`: the name after the hash is the identifier.
                    let mut raw_end: usize = after_hashes;
                    while continues_identifier(characters.get(raw_end).copied()) {
                        raw_end += 1;
                    }
                    tokens.push(RustToken {
                        kind: TokenKind::Ident,
                        text: slice_text(&characters, after_hashes, raw_end),
                    });
                    index = raw_end;
                }
            } else if word == "b" && characters.get(end) == Some(&'\'') {
                index = apostrophe_end(&characters, end);
            } else {
                tokens.push(RustToken {
                    kind: TokenKind::Ident,
                    text: word,
                });
                index = end;
            }
        } else if starts_with_pair(&characters, index, ':', ':') {
            tokens.push(RustToken {
                kind: TokenKind::Punct,
                text: String::from("::"),
            });
            index += 2;
        } else {
            tokens.push(RustToken {
                kind: TokenKind::Punct,
                text: character.to_string(),
            });
            index += 1;
        }
    }
    return tokens;
}

/// Check for a punctuation token at a position;
/// a string with the same text is not one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isPunct({ tokens, index, text }): boolean {
///   return tokens[index]?.kind === 'punct' && tokens[index].text === text;
/// }
/// ```
pub fn is_punct(
    tokens: &[RustToken],
    index: usize,
    text: &str,
) -> bool {
    // Token at the requested position, or nothing past the end.
    let token: Option<&RustToken> = tokens.get(index);
    return match token {
        Some(found) => found.kind == TokenKind::Punct && found.text == text,
        None => false,
    };
}

/// Captured tokenizer fixture cases.
#[cfg(test)]
#[path = "rust_module_token_cases_tests.rs"]
mod tests;

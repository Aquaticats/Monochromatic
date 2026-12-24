//! What:
//!  The readers that step over string,
//!  raw string,
//!  byte string and character literals,
//!  so a path written inside a literal is no use of the crate.
//! Why:
//!  A raw string closes only on its own count of number signs and a quote that opens a lifetime is one character,
//!  so the reader moves one place at a time and never backtracks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-source-literals.ts
//! ```

/// Import the character readers and literal code points.
use crate::crate_loop_source_characters::{
    DOUBLE_QUOTE_CODE,
    LOWERCASE_B_CODE,
    LOWERCASE_R_CODE,
    REVERSE_SOLIDUS_CODE,
    SINGLE_QUOTE_CODE,
    char_at,
    characters_of,
};

/// What:
///  `DOUBLE_QUOTE` is the code point of `"`,
///  copied from `DOUBLE_QUOTE_CODE`.
/// Why:
///  `after_literal_chars` and `after_raw_string_chars` match it to open and close a string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOUBLE_QUOTE = '"'.charCodeAt(0);
/// ```
const DOUBLE_QUOTE: u32 = DOUBLE_QUOTE_CODE;
/// What:
///  `SINGLE_QUOTE` is the code point of `'`,
///  copied from `SINGLE_QUOTE_CODE`.
/// Why:
///  `after_literal_chars` and `after_quote_chars` match it to open a character literal or a lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SINGLE_QUOTE = "'".charCodeAt(0);
/// ```
const SINGLE_QUOTE: u32 = SINGLE_QUOTE_CODE;
/// What:
///  `REVERSE_SOLIDUS` is the code point of `\`,
///  copied from `REVERSE_SOLIDUS_CODE`.
/// Why:
///  `after_quoted_chars` steps over an escaped character and `after_quote_chars` sends an escaped
///  character literal to the quoted reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REVERSE_SOLIDUS = '\\'.charCodeAt(0);
/// ```
const REVERSE_SOLIDUS: u32 = REVERSE_SOLIDUS_CODE;
/// What:
///  `NUMBER_SIGN` is the code point of `#` (35).
/// Why:
///  `after_raw_string_chars` counts the number signs a raw string opens and closes with.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// '#'.charCodeAt(0);
/// ```
const NUMBER_SIGN: u32 = 35;
/// What:
///  `LOWERCASE_R` is the code point of `r`,
///  copied from `LOWERCASE_R_CODE`.
/// Why:
///  `after_literal_chars` sends an `r` to the raw string reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOWERCASE_R = 'r'.charCodeAt(0);
/// ```
const LOWERCASE_R: u32 = LOWERCASE_R_CODE;
/// What:
///  `LOWERCASE_B` is the code point of `b`,
///  copied from `LOWERCASE_B_CODE`.
/// Why:
///  `after_literal_chars` reads the character after a `b` to see whether a string,
///  character or raw string follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOWERCASE_B = 'b'.charCodeAt(0);
/// ```
const LOWERCASE_B: u32 = LOWERCASE_B_CODE;
/// What:
///  `CHARACTER_LITERAL_LENGTH` is how many characters a simple character literal occupies:
///  two quotes and one letter (3).
/// Why:
///  `after_quote_chars` advances by it when the quote is closed two places later.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHARACTER_LITERAL_LENGTH = 3;
/// ```
const CHARACTER_LITERAL_LENGTH: usize = 3;

/// What:
///  answer the index just past a quoted literal whose opening quote stands at `at`,
///  skipping each character a backslash escapes,
///  or the text's length when the literal is unclosed.
/// Why:
///  `after_literal_chars` skips a whole string or character literal,
///  so a path written inside one is no use of the crate.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (let cursor = at + 1; cursor < text.length; cursor++) { if (text[cursor] === '\\') cursor++; else if (text[cursor] === quote) return cursor + 1; }
/// ```
pub(crate) fn after_quoted_chars(
    chars: &[char],
    at: usize,
) -> usize {
    let quote: u32 = char_at(chars, at);
    let mut cursor: usize = at + 1;
    while cursor < chars.len() {
        let code: u32 = char_at(chars, cursor);
        if code == REVERSE_SOLIDUS {
            cursor += 2;
            continue;
        }
        cursor += 1;
        if code == quote {
            return cursor;
        }
    }
    return chars.len();
}

/// The place after one quoted literal,
/// or the text's length when unclosed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterQuoted({ text, at });
/// ```
pub fn after_quoted(
    text: &str,
    at: usize,
) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_quoted_chars(&chars, at);
}

/// What:
///  answer the index just past a raw string whose `r` stands at `at`,
///  matching the same number of number signs before the closing quote as were written after the opening one;
///  `None` when no raw string starts there and the text's length when it is unclosed.
/// Why:
///  a raw string never takes escapes,
///  so it ends only on its own count of `#` and a quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// let hashes = 0; while (text[cursor] === '#') { hashes++; cursor++; }
/// if (text[cursor] !== '"') return undefined; ... return closing ? cursor + 1 + hashes : text.length;
/// ```
pub(crate) fn after_raw_string_chars(
    chars: &[char],
    at: usize,
) -> Option<usize> {
    let mut cursor: usize = at + 1;
    let mut hashes: usize = 0;
    while char_at(chars, cursor) == NUMBER_SIGN {
        hashes += 1;
        cursor += 1;
    }
    if char_at(chars, cursor) != DOUBLE_QUOTE {
        return None;
    }
    cursor += 1;
    while cursor < chars.len() {
        if char_at(chars, cursor) != DOUBLE_QUOTE {
            cursor += 1;
            continue;
        }
        let mut closing: bool = true;
        for counted in 0..hashes {
            if char_at(chars, (cursor + 1) + counted) != NUMBER_SIGN {
                closing = false;
            }
        }
        if closing {
            return Some((cursor + 1) + hashes);
        }
        cursor += 1;
    }
    return Some(chars.len());
}

/// The place after one raw string,
/// and nothing when the r starts no raw string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterRawString({ text, at });
/// ```
pub fn after_raw_string(
    text: &str,
    at: usize,
) -> Option<usize> {
    let chars: Vec<char> = characters_of(text);
    return after_raw_string_chars(&chars, at);
}

/// What:
///  answer the index just past a character literal that begins at the single quote `at`,
///  or just past the quote when what follows is a lifetime's tick and not a literal at all.
/// Why:
///  a lifetime such as `'a` is no literal,
///  and reading it as one would swallow the code after it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text[at + 1] === '\\') return afterQuoted(text, at);
/// if (text[at + 2] === "'") return at + 3; return at + 1;
/// ```
pub(crate) fn after_quote_chars(
    chars: &[char],
    at: usize,
) -> usize {
    if char_at(chars, at + 1) == REVERSE_SOLIDUS {
        return after_quoted_chars(chars, at);
    }
    if char_at(chars, at + 2) == SINGLE_QUOTE {
        return at + CHARACTER_LITERAL_LENGTH;
    }
    return at + 1;
}

/// The place after one character literal,
/// or after a lifetime's quote.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterQuote({ text, at });
/// ```
pub fn after_quote(
    text: &str,
    at: usize,
) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_quote_chars(&chars, at);
}

/// What:
///  answer the index just past the string,
///  raw string,
///  byte string or character literal that begins at `at`,
///  or `None` when none begins there.
/// Why:
///  `scan_chars` asks this at every character before it reads a word,
///  so a path or keyword written inside a literal is skipped whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// if (text[at] === '"') return afterQuoted(...); if (text[at] === "'") return afterQuote(...); if (text[at] === 'r') return afterRawString(...); if (text[at] === 'b') ...; return undefined;
/// ```
pub(crate) fn after_literal_chars(
    chars: &[char],
    at: usize,
) -> Option<usize> {
    let code: u32 = char_at(chars, at);
    if code == DOUBLE_QUOTE {
        return Some(after_quoted_chars(chars, at));
    }
    if code == SINGLE_QUOTE {
        return Some(after_quote_chars(chars, at));
    }
    if code == LOWERCASE_R {
        return after_raw_string_chars(chars, at);
    }
    if code != LOWERCASE_B {
        return None;
    }
    let next: u32 = char_at(chars, at + 1);
    if next == DOUBLE_QUOTE {
        return Some(after_quoted_chars(chars, at + 1));
    }
    if next == SINGLE_QUOTE {
        return Some(after_quote_chars(chars, at + 1));
    }
    if next == LOWERCASE_R {
        return after_raw_string_chars(chars, at + 1);
    }
    return None;
}

/// The place after a literal that begins at one place,
/// and nothing when none begins.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// afterLiteral({ text, at });
/// ```
pub fn after_literal(
    text: &str,
    at: usize,
) -> Option<usize> {
    let chars: Vec<char> = characters_of(text);
    return after_literal_chars(&chars, at);
}

/// What:
///  `MAY_OPEN_DOUBLE_QUOTE` is the code point of `"`,
///  re-exported for the scanner's quick check.
/// Why:
///  `may_open_literal` in the scanner compares against it before it calls the literal reader.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAY_OPEN_DOUBLE_QUOTE = '"'.charCodeAt(0);
/// ```
pub(crate) const MAY_OPEN_DOUBLE_QUOTE: u32 = DOUBLE_QUOTE;
/// What:
///  `MAY_OPEN_SINGLE_QUOTE` is the code point of `'`,
///  re-exported for the scanner's quick check.
/// Why:
///  `may_open_literal` in the scanner compares against it before it calls the literal reader,
///  which then tells a character literal from a lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAY_OPEN_SINGLE_QUOTE = "'".charCodeAt(0);
/// ```
pub(crate) const MAY_OPEN_SINGLE_QUOTE: u32 = SINGLE_QUOTE;
/// What:
///  `MAY_OPEN_LOWERCASE_R` is the code point of `r`,
///  re-exported for the scanner's quick check.
/// Why:
///  `may_open_literal` in the scanner compares against it,
///  and the literal reader then decides whether a raw string follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAY_OPEN_LOWERCASE_R = 'r'.charCodeAt(0);
/// ```
pub(crate) const MAY_OPEN_LOWERCASE_R: u32 = LOWERCASE_R;
/// What:
///  `MAY_OPEN_LOWERCASE_B` is the code point of `b`,
///  re-exported for the scanner's quick check.
/// Why:
///  `may_open_literal` in the scanner compares against it,
///  and the literal reader then decides whether a byte string or character follows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export const MAY_OPEN_LOWERCASE_B = 'b'.charCodeAt(0);
/// ```
pub(crate) const MAY_OPEN_LOWERCASE_B: u32 = LOWERCASE_B;

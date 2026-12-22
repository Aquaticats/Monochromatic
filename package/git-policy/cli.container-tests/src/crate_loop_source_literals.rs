//! What:
//!  The readers that step over string,
//!  raw string,
//!  byte string and character literals,
//!  so a path written inside a literal is no use of the crate.
//! Why:
//!  A raw string closes only on its own count of number signs and a quote that
//!  opens a lifetime is one character,
//!  so the reader moves one place at a time and never backtracks.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // package/git-policy/cli/bin/the-crate-split-loops-source-literals.ts
//! ```

/// Import the character readers and literal code points.
use crate::crate_loop_source_characters::{
    LOWERCASE_B_CODE,
    LOWERCASE_R_CODE,
    REVERSE_SOLIDUS_CODE,
    SINGLE_QUOTE_CODE,
    char_at,
    characters_of,
    DOUBLE_QUOTE_CODE,
};

// The code point of a double quote.
const DOUBLE_QUOTE: u32 = DOUBLE_QUOTE_CODE;
// The code point of a single quote.
const SINGLE_QUOTE: u32 = SINGLE_QUOTE_CODE;
// The code point of a reverse solidus.
const REVERSE_SOLIDUS: u32 = REVERSE_SOLIDUS_CODE;
// The code point of a number sign.
const NUMBER_SIGN: u32 = 35;
// The code point of a lowercase r.
const LOWERCASE_R: u32 = LOWERCASE_R_CODE;
// The code point of a lowercase b.
const LOWERCASE_B: u32 = LOWERCASE_B_CODE;
// How many characters a simple character literal occupies, quotes included.
const CHARACTER_LITERAL_LENGTH: usize = 3;

// The position after a quoted literal whose quotes are escaped by a reverse solidus.
pub(crate) fn after_quoted_chars(chars: &[char], at: usize) -> usize {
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
pub fn after_quoted(text: &str, at: usize) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_quoted_chars(&chars, at);
}

// The position after a raw string, when one begins at the r.
pub(crate) fn after_raw_string_chars(chars: &[char], at: usize) -> Option<usize> {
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
pub fn after_raw_string(text: &str, at: usize) -> Option<usize> {
    let chars: Vec<char> = characters_of(text);
    return after_raw_string_chars(&chars, at);
}

// The position after a character literal, or after a lifetime's quote.
pub(crate) fn after_quote_chars(chars: &[char], at: usize) -> usize {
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
pub fn after_quote(text: &str, at: usize) -> usize {
    let chars: Vec<char> = characters_of(text);
    return after_quote_chars(&chars, at);
}

// The position after a string, raw string or character literal, when one begins here.
pub(crate) fn after_literal_chars(chars: &[char], at: usize) -> Option<usize> {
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
pub fn after_literal(text: &str, at: usize) -> Option<usize> {
    let chars: Vec<char> = characters_of(text);
    return after_literal_chars(&chars, at);
}

// Re-export the code points the scanner checks before asking a literal reader.
pub(crate) const MAY_OPEN_DOUBLE_QUOTE: u32 = DOUBLE_QUOTE;
pub(crate) const MAY_OPEN_SINGLE_QUOTE: u32 = SINGLE_QUOTE;
pub(crate) const MAY_OPEN_LOWERCASE_R: u32 = LOWERCASE_R;
pub(crate) const MAY_OPEN_LOWERCASE_B: u32 = LOWERCASE_B;

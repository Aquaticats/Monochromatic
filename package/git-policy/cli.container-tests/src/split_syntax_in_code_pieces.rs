//! What:
//!  Literal and comment pieces of one text and where a block comment ends.
//! Why:
//!  The split's path readers need every literal,
//!  line comment and block comment with UTF-16 positions,
//!  and Rust block comments may hold another block comment.
//!  The captured TypeScript counts code units and lets literal and comment readers take turns.
//!  Captured from `package/git-policy/cli/bin/the-crate-split-rounds-left-comments-of-a-text.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { blockCommentEndOf, nonCodePiecesIn, type NonCodeKind, type NonCodePiece } from './the-crate-split-rounds-left-comments-of-a-text.ts';
//! ```

/// Import the ASCII piece scanner under a distinct local name.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nonCodePiecesIn as nonCodePiecesInAscii } from './the-crate-split-rounds-left-comments-of-a-text.ts';
/// ```
use crate::source_placement_code_regions::non_code_pieces_in as non_code_pieces_in_ascii;
/// Import the shared comment-piece record and the ASCII-only piece scanner.
/// What:
///     `NonCodePiece` and `NonCodeKind` are the crate's existing record of a literal,
/// line comment or block comment,
///     and `non_code_pieces_in` finds them with byte offsets for ASCII text.
///     A local duplicate record would force consumers to convert between two shapes.
/// Why:
///     Reusing the record and its ASCII path avoids copying a covered helper;
///     non-ASCII text takes the UTF-16 walk below because byte offsets differ from JavaScript positions.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { nonCodePiecesIn, type NonCodeKind, type NonCodePiece } from './the-crate-split-rounds-left-comments-of-a-text.ts';
/// ```
pub use crate::source_placement_code_regions::{
    NonCodeKind,
    NonCodePiece,
};

/// Code unit of a line feed,
/// which ends a line comment and survives blanking.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LINE_FEED = 10;
/// ```
pub(crate) const LINE_FEED: u16 = 10;
/// Code unit of a solidus,
/// which opens a comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SOLIDUS = 47;
/// ```
const SOLIDUS: u16 = 47;
/// Code unit of an asterisk,
/// which closes a block comment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ASTERISK = 42;
/// ```
const ASTERISK: u16 = 42;
/// Code unit of a double quote,
/// which opens a string literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const DOUBLE_QUOTE = 34;
/// ```
const DOUBLE_QUOTE: u16 = 34;
/// Code unit of a single quote,
/// which opens a character literal or lifetime.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SINGLE_QUOTE = 39;
/// ```
const SINGLE_QUOTE: u16 = 39;
/// Code unit of a reverse solidus,
/// which escapes the next code unit in a literal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const REVERSE_SOLIDUS = 92;
/// ```
const REVERSE_SOLIDUS: u16 = 92;
/// Code unit of a number sign,
/// which a raw string's delimiters count.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NUMBER_SIGN = 35;
/// ```
const NUMBER_SIGN: u16 = 35;
/// Code unit of lowercase r,
/// which opens a raw string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOWERCASE_R = 114;
/// ```
const LOWERCASE_R: u16 = 114;
/// Code unit of lowercase b,
/// which prefixes a byte string or byte character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const LOWERCASE_B = 98;
/// ```
const LOWERCASE_B: u16 = 98;
/// How many code units a simple character literal occupies,
/// quotes included.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHARACTER_LITERAL_LENGTH = 3;
/// ```
const CHARACTER_LITERAL_LENGTH: usize = 3;
/// How many code units the block comment's closing marker occupies.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const BLOCK_COMMENT_END_LENGTH = '*/'.length;
/// ```
const BLOCK_COMMENT_END_LENGTH: usize = 2;

/// The code unit at one position,
/// or zero past the text's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeAt(text: string, at: number): number { return text.codePointAt(at) ?? 0; }
/// ```
fn unit_at(
    units: &[u16],
    at: usize,
) -> u16 {
    return match units.get(at) {
        Some(found) => *found,
        None => 0,
    };
}

/// Where one quoted literal ends,
/// past its closing quote or at the text's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterQuoted({ text, at }): number
/// ```
fn after_quoted(
    units: &[u16],
    at: usize,
) -> usize {
    // What: `quote` is the code unit of the opening quote.
    // Why:  the reader stops at the same quote unless a reverse solidus escapes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const quote = codeAt({ text, at });
    // ```
    let quote: u16 = unit_at(units, at);
    // Where the reader stands after the opening quote.
    let mut cursor: usize = at + 1;
    while cursor < units.len() {
        let code: u16 = unit_at(units, cursor);
        if code == REVERSE_SOLIDUS {
            cursor += 2;
            continue;
        }
        cursor += 1;
        if code == quote {
            return cursor;
        }
    }
    return units.len();
}

/// Where one raw string ends,
/// or nothing when the `r` opens no raw string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterRawString({ text, at }): { after?: number }
/// ```
fn after_raw_string(
    units: &[u16],
    at: usize,
) -> Option<usize> {
    // Where the reader stands just after the `r`.
    let mut cursor: usize = at + 1;
    // How many number signs the raw delimiters carry.
    let mut hashes: usize = 0;
    while unit_at(units, cursor) == NUMBER_SIGN {
        hashes += 1;
        cursor += 1;
    }
    if unit_at(units, cursor) != DOUBLE_QUOTE {
        return None;
    }
    cursor += 1;
    while cursor < units.len() {
        if unit_at(units, cursor) != DOUBLE_QUOTE {
            cursor += 1;
            continue;
        }
        // Whether the number signs after this quote close the raw string.
        let mut closing: bool = true;
        let mut counted: usize = 0;
        while counted < hashes {
            if unit_at(units, cursor + 1 + counted) != NUMBER_SIGN {
                closing = false;
            }
            counted += 1;
        }
        if closing {
            return Some(cursor + 1 + hashes);
        }
        cursor += 1;
    }
    return Some(units.len());
}

/// Where one character literal ends,
/// or a lifetime advances one code unit.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterQuote({ text, at }): number
/// ```
fn after_quote(
    units: &[u16],
    at: usize,
) -> usize {
    if unit_at(units, at + 1) == REVERSE_SOLIDUS {
        return after_quoted(units, at);
    }
    if unit_at(units, at + 2) == SINGLE_QUOTE {
        return at + CHARACTER_LITERAL_LENGTH;
    }
    return at + 1;
}

/// Where one string,
/// raw string or character literal ends when one starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterLiteral({ text, at }): { after?: number }
/// ```
fn after_literal(
    units: &[u16],
    at: usize,
) -> Option<usize> {
    // What: `code` is the code-unit candidate for the literal's opening character.
    // Why:  every recognized opening is ASCII, so code-unit comparison sees the same markers as codePointAt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const code = codeAt({ text, at });
    // ```
    let code: u16 = unit_at(units, at);
    if code == DOUBLE_QUOTE {
        return Some(after_quoted(units, at));
    }
    if code == SINGLE_QUOTE {
        return Some(after_quote(units, at));
    }
    if code == LOWERCASE_R {
        return after_raw_string(units, at);
    }
    if code != LOWERCASE_B {
        return None;
    }
    // What: `next` is the code unit right after the byte-string or byte-character prefix `b`.
    // Why:  `b"`, `b'` and `br` open literals while a bare `b` does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const next = codeAt({ text, at: at + 1 });
    // ```
    let next: u16 = unit_at(units, at + 1);
    if next == DOUBLE_QUOTE {
        return Some(after_quoted(units, at + 1));
    }
    if next == SINGLE_QUOTE {
        return Some(after_quote(units, at + 1));
    }
    if next == LOWERCASE_R {
        return after_raw_string(units, at + 1);
    }
    return None;
}

/// Where one block comment ends,
/// following the block comments it holds.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCommentEndOf({ text, open }): number
/// ```
pub fn block_comment_end_of(
    text: &str,
    open: usize,
) -> usize {
    // What: `units` is the text's UTF-16 code units, matching JavaScript string positions.
    // Why:  nested comment markers are ASCII and the returned place must be a code-unit offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // text.length; // positions count UTF-16 code units
    // ```
    let units: Vec<u16> = text.encode_utf16().collect();
    return block_comment_end_of_units(&units, open);
}

/// Where one block comment ends in a code-unit slice.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCommentEndOfUnits(text: string, open: number): number
/// ```
fn block_comment_end_of_units(
    units: &[u16],
    open: usize,
) -> usize {
    // Where the reading has reached and how many inner comments are open.
    let mut at: usize = open + 2;
    let mut held: usize = 0;
    while at < units.len() {
        if unit_at(units, at) == SOLIDUS && unit_at(units, at + 1) == ASTERISK {
            held += 1;
            at += 2;
            continue;
        }
        if unit_at(units, at) == ASTERISK && unit_at(units, at + 1) == SOLIDUS {
            if held == 0 {
                return at;
            }
            held -= 1;
            at += 2;
            continue;
        }
        at += 1;
    }
    return units.len();
}

/// Every piece of one text that is not code,
/// in the order the text writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nonCodePiecesIn({ text }): NonCodePiece[]
/// ```
pub fn non_code_pieces_in(text: &str) -> Vec<NonCodePiece> {
    if text.is_ascii() {
        return non_code_pieces_in_ascii(text);
    }
    // What: `units` is the text's UTF-16 code units for the non-ASCII walk.
    // Why:  the shared byte scanner's offsets diverge from JavaScript after the first non-ASCII character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const units = [...Array(text.length).keys()].map((at) => text.charCodeAt(at));
    // ```
    let units: Vec<u16> = text.encode_utf16().collect();
    return non_code_pieces_in_units(&units);
}

/// Every piece of one text that is not code,
/// walked in UTF-16 code units.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nonCodePiecesInUnits(units: readonly number[]): NonCodePiece[]
/// ```
fn non_code_pieces_in_units(units: &[u16]) -> Vec<NonCodePiece> {
    // The pieces found so far, in text order.
    let mut pieces: Vec<NonCodePiece> = Vec::new();
    // Where the walk has reached.
    let mut at: usize = 0;
    while at < units.len() {
        if unit_at(units, at) == SOLIDUS && unit_at(units, at + 1) == SOLIDUS {
            // Where the line the comment stands on ends.
            let mut line_end: usize = at;
            while line_end < units.len() && unit_at(units, line_end) != LINE_FEED {
                line_end += 1;
            }
            pieces.push(NonCodePiece {
                kind: NonCodeKind::Line,
                start: at,
                end: line_end,
                after: line_end,
            });
            at = line_end;
            continue;
        }
        if unit_at(units, at) == SOLIDUS && unit_at(units, at + 1) == ASTERISK {
            // Where the block comment opening here ends.
            let end: usize = block_comment_end_of_units(units, at);
            // Where the walk continues past its closing characters, or at the text's end.
            let after: usize = if end == units.len() {
                end
            } else {
                end + BLOCK_COMMENT_END_LENGTH
            };
            pieces.push(NonCodePiece {
                kind: NonCodeKind::Block,
                start: at,
                end,
                after,
            });
            at = after;
            continue;
        }
        // The place after the literal starting here, when one starts here.
        let literal: Option<usize> = after_literal(units, at);
        if let Some(after) = literal {
            pieces.push(NonCodePiece {
                kind: NonCodeKind::Literal,
                start: at,
                end: after,
                after,
            });
            at = after;
            continue;
        }
        at += 1;
    }
    return pieces;
}

//! What:
//!  The literal and comment pieces of one Rust text,
//!  and the code left when they are blanked.
//! Why:
//!  An index's `mod` line inside a comment or text literal declares no module,
//!  so the placement reader blanks those pieces through this one byte walk.
//!  The walk has no regular expression and takes one pass over the text.
//!  Captured from `the-crate-split-loops-source-literals.ts`,
//!  `the-crate-split-rounds-left-comments-of-a-text.ts` and
//!  `the-crate-split-rounds-left-byte-test-declarations-the-code-regions.ts`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // import { codeIn } from './the-crate-split-rounds-left-byte-test-declarations.ts';
//! ```

/// What one piece of a text that is not code is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NonCodeKind = 'literal' | 'line' | 'block';
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NonCodeKind {
    /// A string,
    /// raw string,
    /// byte string or character literal.
    Literal,
    /// A line comment from its slashes to the line's end.
    Line,
    /// A block comment from its opening to its closing characters.
    Block,
}

/// One piece of a text that is not code.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type NonCodePiece = { kind: NonCodeKind; start: number; end: number; after: number };
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NonCodePiece {
    /// Whether the piece is a literal,
    /// line comment or block comment.
    pub kind: NonCodeKind,
    /// Where the piece starts in the text.
    pub start: usize,
    /// Where the piece's own text ends.
    pub end: usize,
    /// Where the walk continues after the piece.
    pub after: usize,
}

/// The byte at one place,
/// or 0 past the text's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeAt(text: string, at: number): number { return text.codePointAt(at) ?? 0; }
/// ```
fn code_at(
    bytes: &[u8],
    at: usize,
) -> u8 {
    return bytes.get(at).copied().unwrap_or(0);
}

/// Where one quoted literal ends,
/// past its closing quote or at the text's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterQuoted(text: string, at: number): number
/// ```
fn after_quoted(
    bytes: &[u8],
    at: usize,
) -> usize {
    // The code point of the quote that opened the literal.
    let quote: u8 = code_at(bytes, at);
    // Where the reader stands.
    let mut cursor: usize = at + 1;
    while cursor < bytes.len() {
        // The byte at this place.
        let code: u8 = code_at(bytes, cursor);
        if code == b'\\' {
            cursor += 2;
            continue;
        }
        cursor += 1;
        if code == quote {
            return cursor;
        }
    }
    return bytes.len();
}

/// Where one raw string ends,
/// or None when the `r` opens no raw string.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterRawString(text: string, at: number): number | undefined
/// ```
fn after_raw_string(
    bytes: &[u8],
    at: usize,
) -> Option<usize> {
    // Where the reader stands just after the `r`.
    let mut cursor: usize = at + 1;
    // How many number signs the delimiters carry.
    let mut hashes: usize = 0;
    while code_at(bytes, cursor) == b'#' {
        hashes += 1;
        cursor += 1;
    }
    if code_at(bytes, cursor) != b'"' {
        return None;
    }
    cursor += 1;
    while cursor < bytes.len() {
        if code_at(bytes, cursor) != b'"' {
            cursor += 1;
            continue;
        }
        // Whether the number signs after this quote close the string.
        let mut closing: bool = true;
        let mut counted: usize = 0;
        while counted < hashes {
            if code_at(bytes, cursor + 1 + counted) != b'#' {
                closing = false;
            }
            counted += 1;
        }
        if closing {
            return Some(cursor + 1 + hashes);
        }
        cursor += 1;
    }
    return Some(bytes.len());
}

/// Where one character literal ends,
/// or a lifetime advances one byte.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterQuote(text: string, at: number): number
/// ```
fn after_quote(
    bytes: &[u8],
    at: usize,
) -> usize {
    if code_at(bytes, at + 1) == b'\\' {
        return after_quoted(bytes, at);
    }
    if code_at(bytes, at + 2) == b'\'' {
        return at + 3;
    }
    return at + 1;
}

/// Where one string,
/// raw string or character literal ends,
/// when one starts here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function afterLiteral(text: string, at: number): number | undefined
/// ```
fn after_literal(
    bytes: &[u8],
    at: usize,
) -> Option<usize> {
    // The byte at this place.
    let code: u8 = code_at(bytes, at);
    if code == b'"' {
        return Some(after_quoted(bytes, at));
    }
    if code == b'\'' {
        return Some(after_quote(bytes, at));
    }
    if code == b'r' {
        return after_raw_string(bytes, at);
    }
    if code != b'b' {
        return None;
    }
    // The byte just after the `b`.
    let next: u8 = code_at(bytes, at + 1);
    if next == b'"' {
        return Some(after_quoted(bytes, at + 1));
    }
    if next == b'\'' {
        return Some(after_quote(bytes, at + 1));
    }
    if next == b'r' {
        return after_raw_string(bytes, at + 1);
    }
    return None;
}

/// Where one block comment ends,
/// following nested block comments.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function blockCommentEndOf(text: string, open: number): number
/// ```
fn block_comment_end_of(
    bytes: &[u8],
    open: usize,
) -> usize {
    // Where the reading has reached and how many inner comments are open.
    let mut at: usize = open + 2;
    let mut held: usize = 0;
    while at < bytes.len() {
        if code_at(bytes, at) == b'/' && code_at(bytes, at + 1) == b'*' {
            held += 1;
            at += 2;
            continue;
        }
        if code_at(bytes, at) == b'*' && code_at(bytes, at + 1) == b'/' {
            if held == 0 {
                return at;
            }
            held -= 1;
            at += 2;
            continue;
        }
        at += 1;
    }
    return bytes.len();
}

/// Every piece of one text that is not code,
/// in the order the text writes them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function nonCodePiecesIn(text: string): NonCodePiece[]
/// ```
pub fn non_code_pieces_in(text: &str) -> Vec<NonCodePiece> {
    // The pieces found so far.
    let mut pieces: Vec<NonCodePiece> = Vec::new();
    let bytes: &[u8] = text.as_bytes();
    // Where the walk has reached.
    let mut at: usize = 0;
    while at < bytes.len() {
        if code_at(bytes, at) == b'/' && code_at(bytes, at + 1) == b'/' {
            // The end of the line the comment stands on.
            let line_end: usize = match text[at..].find('\n') {
                Some(offset) => at + offset,
                None => bytes.len(),
            };
            pieces.push(NonCodePiece {
                kind: NonCodeKind::Line,
                start: at,
                end: line_end,
                after: line_end,
            });
            at = line_end;
            continue;
        }
        if code_at(bytes, at) == b'/' && code_at(bytes, at + 1) == b'*' {
            // The end of the block comment opening here.
            let end: usize = block_comment_end_of(bytes, at);
            // Where the walk continues past the closing characters.
            let after: usize = if end == bytes.len() { end } else { end + 2 };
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
        let literal: Option<usize> = after_literal(bytes, at);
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

/// One text with every non-code piece replaced by one space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function codeIn(text: string): string
/// ```
pub fn code_in(text: &str) -> String {
    // The code text built so far and where the reading resumes.
    let mut code: String = String::new();
    let mut at: usize = 0;
    for piece in non_code_pieces_in(text) {
        code.push_str(&text[at..piece.start]);
        code.push(' ');
        at = piece.after;
    }
    code.push_str(&text[at..]);
    return code;
}

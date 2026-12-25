//! Finds a space or a raw tab in a one-line `/PATTERN/` that the always-verbose engine would skip.
//!
//! The engine ignores whitespace outside character classes,
//! so a space or a tab written to be matched is lost and the rule matches something else than what was written.
//! The only ones written for reading that stay are those beside a set operator,
//! as in `(?:a) & ~(b)`,
//! which the README shows.
//! The walk follows the engine's own grammar only as far as this question needs:
//! a backslash takes the byte after it,
//! and a character class keeps every byte it lists.

/// What:
///     `Peekable` wraps an iterator so the next item can be looked at before it is taken.
///     It comes from Rust's standard library.
/// Why:
///     A `^` right after `[` negates the class,
///     so it is taken only when it is there.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: read text[index] without adding one to index.
/// ```
use std::iter::Peekable;
/// What:
///     `Bytes` is the iterator that hands out a string's raw bytes one by one.
///     Its sibling `Chars` hands out whole characters.
/// Why:
///     Every byte this walk looks for is ASCII,
///     and the engine reads bytes too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // const bytes: Uint8Array = new TextEncoder().encode(text);
/// ```
use std::str::Bytes;

/// What:
///     Which of the two the engine would skip.
///     An `enum` is one of a fixed list of values;
///     `#[derive(...)]` gives it copying,
///     printing for debugging and `==`.
/// Why:
///     The loader words a space and a tab differently,
///     because they are written differently to be matched.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type SkippedBlank = 'space' | 'tab';
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SkippedBlank {
    /// A plain space.
    Space,
    /// A raw tab.
    Tab,
}

/// What:
///     Takes the rest of a character class from `bytes`,
///     whose opening `[` was just read,
///     up to and including its closing `]`.
///     `&mut` lends the iterator so that the caller goes on after the class;
///     `'_` leaves the lifetime of the borrowed text for the compiler to fill in.
/// Why:
///     A space inside a class is a byte of the class and is matched.
/// Gotcha:
///     A `]` that is the first member does not close the class,
///     as in the engine's `parse_class`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function skipClass(bytes: Cursor): void
/// ```
fn skip_class(bytes: &mut Peekable<Bytes<'_>>) {
    // What:     `next_if_eq` takes the next byte only when it equals `^`.
    //           `&b'^'` lends the byte literal `^` for the comparison.
    // Why:      `[^...]` negates, and the `^` is then not the first member.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (bytes.peek() === '^') bytes.next();
    // ```
    bytes.next_if_eq(&b'^');
    // `bool` is true or false; this one is true until a member has been read
    let mut first_member: bool = true;
    // What:     `while let Some(byte) = bytes.next()` loops while the iterator still hands out a byte.
    //           `Some` is the "there is one" variant of `Option`.
    // Why:      A class ends at its `]`, or at the end of a pattern that the engine will refuse.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let byte = bytes.next(); byte !== undefined; byte = bytes.next()) {
    // ```
    while let Some(byte) = bytes.next() {
        if byte == b']' && !first_member {
            return;
        }
        if byte == b'\\' {
            bytes.next();
        }
        first_member = false;
    }
}

/// What:
///     The first space or raw tab of `pattern`,
///     the text between the slashes of a one-line rule,
///     that is skipped and is not beside a set operator `&` or `|`,
///     or `None` when there is none.
///     `&str` is borrowed text;
///     its sibling `String` owns its bytes,
///     which a question about them does not need.
/// Why:
///     The loader refuses such a line instead of loading a rule that matches something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstSkippedBlank(pattern: string): SkippedBlank | undefined
/// ```
pub(super) fn first_skipped_blank(pattern: &str) -> Option<SkippedBlank> {
    // What:     `.bytes()` hands out the bytes of the text, and `.peekable()` allows a look ahead.
    // Why:      One walk from left to right answers the question.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const bytes = new Cursor(new TextEncoder().encode(pattern));
    // ```
    let mut bytes: Peekable<Bytes<'_>> = pattern.bytes().peekable();
    // Whether the last thing read that is not whitespace was `&` or `|`
    let mut after_operator: bool = false;
    // The first space or tab still waiting for a `&` or `|` after it to account for it
    let mut waiting: Option<SkippedBlank> = None;
    // One turn per byte that is not part of an escape or a class
    while let Some(byte) = bytes.next() {
        // What:     `match` picks the value for the byte: `b' '` is a space, `b'\t'` a tab, `_` any other.
        // Why:      Both are treated alike, and the answer says which it was.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const blank = byte === ' ' ? 'space' : byte === '\t' ? 'tab' : undefined;
        // ```
        let blank: Option<SkippedBlank> = match byte {
            b' ' => Some(SkippedBlank::Space),
            b'\t' => Some(SkippedBlank::Tab),
            _ => None,
        };
        if blank.is_some() {
            if !after_operator {
                // `.or(blank)` keeps the one already waiting and takes this one only when there is none
                waiting = waiting.or(blank);
            }
            continue;
        }
        // What:     `is_ascii_whitespace` is also true for newline, form feed and carriage return.
        // Why:      The engine skips these as well, and they change nothing about a waiting space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (/[\n\f\r]/.test(byte)) continue;
        // ```
        if byte.is_ascii_whitespace() {
            continue;
        }
        let operator: bool = byte == b'&' || byte == b'|';
        if waiting.is_some() && !operator {
            return waiting;
        }
        waiting = None;
        after_operator = operator;
        if byte == b'\\' {
            // The escaped byte is matched as written, a space included
            bytes.next();
        } else if byte == b'[' {
            // `&mut bytes` lends the iterator, which comes back past the class
            skip_class(&mut bytes);
        }
    }
    return waiting;
}

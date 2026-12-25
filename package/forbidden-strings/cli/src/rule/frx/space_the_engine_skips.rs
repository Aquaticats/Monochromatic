//! Finds a space in a one-line `/PATTERN/` that the always-verbose engine would skip.
//!
//! The engine ignores whitespace outside character classes,
//! so a space written to be matched is lost and the rule matches something else than what was written.
//! The one space written for reading that stays is the space beside a set operator,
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
///     Whether `pattern`,
///     the text between the slashes of a one-line rule,
///     holds a space that is skipped and is not beside a set operator `&` or `|`.
///     `&str` is borrowed text;
///     its sibling `String` owns its bytes,
///     which a question about them does not need.
/// Why:
///     The loader refuses such a line instead of loading a rule that matches something else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function hasSkippedSpace(pattern: string): boolean
/// ```
pub(super) fn has_skipped_space(pattern: &str) -> bool {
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
    // Whether a space is waiting for a `&` or `|` after it to account for it
    let mut waiting_space: bool = false;
    // One turn per byte that is not part of an escape or a class
    while let Some(byte) = bytes.next() {
        if byte == b' ' {
            waiting_space = waiting_space || !after_operator;
            continue;
        }
        // What:     `is_ascii_whitespace` is true for tab, newline, form feed, carriage return and space.
        // Why:      The other ones are skipped by the engine as well and change nothing about a space.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (/[\t\n\f\r]/.test(byte)) continue;
        // ```
        if byte.is_ascii_whitespace() {
            continue;
        }
        let operator: bool = byte == b'&' || byte == b'|';
        if waiting_space && !operator {
            return true;
        }
        waiting_space = false;
        after_operator = operator;
        if byte == b'\\' {
            // The escaped byte is matched as written, a space included
            bytes.next();
        } else if byte == b'[' {
            // `&mut bytes` lends the iterator, which comes back past the class
            skip_class(&mut bytes);
        }
    }
    return waiting_space;
}

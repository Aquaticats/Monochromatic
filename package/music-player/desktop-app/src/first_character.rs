//! The first character of a name as a reader counts characters,
//! for the round button that stands for the deck (D162).

/// What:
///     `use icu_segmenter::GraphemeClusterSegmenter` imports the object that finds where one character ends
///     and the next begins,
///     as Unicode's text segmentation rules (UAX #29) define a character.
///     `icu_segmenter` is the Unicode project's own Rust library for that,
///     and Slint already brings it into this program to break lines.
/// Why:
///     `é` written as a letter and an accent,
///     a Korean syllable and an emoji family are each one character to a reader
///     and several code points to the computer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
/// ```
use icu_segmenter::GraphemeClusterSegmenter;

/// What:
///     `pub(crate) fn first_character(shown: &str) -> &str` takes a borrowed view of a name (`&str`,
///     not the owned
///     `String`) and returns a borrowed view of part of it:
///     the first character that shows,
///     or the empty view when none does.
/// Why:
///     The button draws it in a quarter.
///     Nothing is copied here,
///     so the sibling `String` is not needed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function firstCharacter(shown: string): string
/// ```
pub(crate) fn first_character(shown: &str) -> &str {
    // What:     `segment_str` yields the byte positions where characters begin and end, the first always 0.
    //           `let mut start: usize` is a changeable position in the text (`usize`, not `u32`: Rust indexes with it).
    // Why:      Each pair of neighbouring positions is one character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let start = 0;
    // ```
    let mut start: usize = 0;
    // Walk the character ends in order.
    for end in GraphemeClusterSegmenter::new().segment_str(shown) {
        // What:     `&shown[start..end]` borrows the bytes from `start` up to `end` without copying.
        // Why:      This is one whole character.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = shown.slice(start, end);
        // ```
        let character: &str = &shown[start..end];
        // Skip what would leave the quarter blank: spaces, controls and marks of no width.
        if character.chars().any(shows) {
            return character;
        }
        start = end;
    }
    // What:     `""` as the last expression, with no semicolon, is what the function returns.
    // Why:      A name with nothing to show has no first character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return '';
    // ```
    return "";
}

/// What:
///     `fn shows(code: char) -> bool` answers whether one code point (`char`,
///     not a byte) puts ink on the screen.
/// Why:
///     A name that starts with a space or a zero-width mark shows its next character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function shows(code: string): boolean
/// ```
fn shows(code: char) -> bool {
    // What:     `matches!(code, ...)` is true when `code` is one of the listed values or ranges; `'\u{200B}'` is the
    //           code point written by its number. `!` negates.
    // Why:      These are the zero-width space, joiners, direction marks, word joiner and byte order mark.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return !/\s|\p{Cc}|[\u200B-\u200F\u2060\uFEFF]/u.test(code);
    // ```
    return !(code.is_whitespace()
        || code.is_control()
        || matches!(code, '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}'));
}

/// What:
///     `#[cfg(test)]` builds the next item only for tests,
///     and `#[path]` names its file.
/// Why:
///     The tests sit beside this file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // first-character.test.ts beside this module
/// ```
#[cfg(test)]
#[path = "first_character_tests.rs"]
mod tests;

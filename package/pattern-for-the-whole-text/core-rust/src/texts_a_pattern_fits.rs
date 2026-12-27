//! What:
//! Whether the meaning of a pattern fits every text or every single character.
//! Why:
//! A value pattern such as `.*` or `.+` allows any value,
//! and a person should be told so.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! import { RegExpParser, visitRegExpAST } from '@eslint-community/regexpp';
//! ```

/// Import the parsed meaning of a pattern.
/// What:
/// `Hir` is a pattern taken apart into its meaning,
/// `HirKind` is what one part is,
/// `Class` is a set of characters,
/// `Repetition` repeats a part and `Capture` groups one.
/// Why:
/// The question is about every text that can fit,
/// which the text of the pattern alone cannot show.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type CharSet } from 'regexpp';
/// ```
use regex_syntax::hir::{
    Class,
    Hir,
    HirKind,
};

/// What:
/// Whether a pattern fits every text,
/// also the empty one.
/// Why:
/// `.*` is the usual value pattern that allows anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyText(pattern: Hir): boolean
/// ```
pub fn every_text(pattern: &Hir) -> bool {
    return match pattern.kind() {
        // A look asserts a place and takes no characters,
        // so it fits no text by itself.
        HirKind::Look(_) => false,
        HirKind::Empty | HirKind::Literal(_) | HirKind::Class(_) => false,
        // A repetition that may be empty fits every text when its part fits every character.
        HirKind::Repetition(repetition) => {
            let sub: &Hir = &repetition.sub;
            return repetition.min == 0
                && repetition.max.is_none()
                && (covers_every_character(sub) || every_text(sub));
        }
        HirKind::Capture(capture) => return every_text(&capture.sub),
        HirKind::Concat(parts) => {
            let mut one_covers: bool = false;
            for part in parts {
                if every_text(part) {
                    one_covers = true;
                } else if !matches_empty(part) {
                    return false;
                }
            }
            return one_covers;
        }
        HirKind::Alternation(parts) => {
            for part in parts {
                if every_text(part) {
                    return true;
                }
            }
            return false;
        }
    };
}

/// What:
/// Whether a pattern fits every text that is not empty.
/// Why:
/// `.+` allows any value that has content,
/// which is as open as `.*` for most variables.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function everyNonEmptyText(pattern: Hir): boolean
/// ```
pub fn every_non_empty_text(pattern: &Hir) -> bool {
    return match pattern.kind() {
        HirKind::Look(_) | HirKind::Empty | HirKind::Literal(_) | HirKind::Class(_) => false,
        HirKind::Repetition(repetition) => {
            let sub: &Hir = &repetition.sub;
            return repetition.min <= 1
                && repetition.max.is_none()
                && (covers_every_character(sub) || every_text(sub) || every_non_empty_text(sub));
        }
        HirKind::Capture(capture) => return every_non_empty_text(&capture.sub),
        HirKind::Concat(parts) => {
            let mut one_covers: bool = false;
            for part in parts {
                if every_non_empty_text(part) {
                    one_covers = true;
                } else if !matches_empty(part) {
                    return false;
                }
            }
            return one_covers;
        }
        HirKind::Alternation(parts) => {
            for part in parts {
                if every_non_empty_text(part) {
                    return true;
                }
            }
            return false;
        }
    };
}

/// What:
/// Whether a pattern can match the empty text.
/// Why:
/// A part beside the part that allows every text may take nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function matchesEmpty(pattern: Hir): boolean
/// ```
fn matches_empty(pattern: &Hir) -> bool {
    return match pattern.kind() {
        // A look takes no character, so it can match the empty text.
        HirKind::Look(_) | HirKind::Empty => true,
        HirKind::Literal(literal) => return literal.0.is_empty(),
        HirKind::Class(_) => false,
        HirKind::Repetition(repetition) => {
            return repetition.min == 0 || matches_empty(&repetition.sub);
        }
        HirKind::Capture(capture) => return matches_empty(&capture.sub),
        HirKind::Concat(parts) => {
            for part in parts {
                if !matches_empty(part) {
                    return false;
                }
            }
            return true;
        }
        HirKind::Alternation(parts) => {
            for part in parts {
                if matches_empty(part) {
                    return true;
                }
            }
            return false;
        }
    };
}

/// What:
/// Whether a pattern fits every single character.
/// Why:
/// Repeating such a part any number of times fits every text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function coversEveryCharacter(pattern: Hir): boolean
/// ```
fn covers_every_character(pattern: &Hir) -> bool {
    return match pattern.kind() {
        HirKind::Class(class) => return class_covers_every_character(class),
        HirKind::Repetition(repetition) => {
            let sub: &Hir = &repetition.sub;
            return repetition.min <= 1 && repetition.max.is_none() && covers_every_character(sub);
        }
        HirKind::Capture(capture) => return covers_every_character(&capture.sub),
        HirKind::Concat(parts) => {
            let mut one_covers: bool = false;
            for part in parts {
                if covers_every_character(part) {
                    one_covers = true;
                } else if !matches_empty(part) {
                    return false;
                }
            }
            return one_covers;
        }
        HirKind::Alternation(parts) => {
            for part in parts {
                if covers_every_character(part) {
                    return true;
                }
            }
            return false;
        }
        HirKind::Look(_) | HirKind::Empty | HirKind::Literal(_) => false,
    };
}

/// What:
/// Whether a character class fits every character a text can hold,
/// except a line break.
/// Why:
/// A dot stands for any character but has no flag for line breaks here,
/// and `.*` is exactly the pattern people write to allow anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function classCoversEveryCharacter(class: Class): boolean
/// ```
fn class_covers_every_character(class: &Class) -> bool {
    let Class::Unicode(unicode) = class else {
        return false;
    };
    // What:
    // The next character that still has to be covered.
    // Why:
    // The ranges are sorted,
    // so each one can be walked over once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let next = 0;
    // ```
    let mut next: u32 = 0;
    for range in unicode.iter() {
        let start: u32 = range.start() as u32;
        let end: u32 = range.end() as u32;
        if start > next {
            // A gap that holds only a line break is what `.*` has.
            if !gap_is_line_breaks(next, start) {
                return false;
            }
        }
        if end >= next {
            next = end + 1;
            // A surrogate is no character Rust can hold, so it is no gap.
            if (0xD800..=0xDFFF).contains(&next) {
                next = 0xE000;
            }
        }
        if next > 0x10FFFF {
            return true;
        }
    }
    // What is left after the last range is the surrogate gap or nothing.
    if next > 0xDFFF && next <= 0xE000 {
        return true;
    }
    return next > 0x10FFFF;
}

/// What:
/// Whether every code point in a half-open range is a line break.
/// Why:
/// A character class for a dot leaves out the line and paragraph breaks.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const gapIsLineBreaks = (from: number, to: number) => from >= to || [...].every(...);
/// ```
fn gap_is_line_breaks(
    from: u32,
    to: u32,
) -> bool {
    for point in from..to {
        let Some(character) = char::from_u32(point) else {
            continue;
        };
        if !matches!(
            character,
            '\n' | '\r' | '\u{0B}' | '\u{0C}' | '\u{85}' | '\u{2028}' | '\u{2029}'
        ) {
            return false;
        }
    }
    return true;
}

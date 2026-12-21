//! What:
//! Cuts a segment or a row that is wider than the window and marks the cut with `…`.
//! Why:
//! A segment wider than the window must still fit one row,
//! and a row cut to the reserved count must show that its text goes on.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function cutSegment(text: string, windowWidth: number, cut: CutEnd): string;
//! function markRowCut(row: string, windowWidth: number): string;
//! ```

/// Import the width of single characters.
/// What:
/// `unicode-width` is the library terminal programs in Rust use for this.
/// It follows the tables of the Unicode standard:
/// a letter takes one column,
/// a Chinese character two,
/// and an accent that sits on the letter before it none.
/// `UnicodeWidthChar` adds that to single characters.
/// Why:
/// A cut must stop at a character boundary and never take half of a wide character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthChar;

/// Import the width of whole texts.
/// What:
/// `UnicodeWidthStr` adds the same character widths to a whole text.
/// Why:
/// A segment fits the window,
/// or needs a cut,
/// according to the width of its whole text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::UnicodeWidthStr;

/// Import the two ends a cut setting can name.
/// What:
/// `CutEnd` says whether the start or the end of a segment is removed.
/// Why:
/// The over-wide segment cut puts `…` at the end that `CutEnd` names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { CutEnd } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::CutEnd;

/// Import the mark a cut leaves behind.
/// What:
/// `ELLIPSIS` is the one-character text `…`.
/// Why:
/// Every cut here marks the place where text was removed with this same text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ELLIPSIS } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::ELLIPSIS;

/// What:
/// Cuts a text that is wider than `window_width` down to the window,
/// removing the end `cut` names and placing `…` at that end.
/// A text that already fits is returned unchanged.
/// Why:
/// One segment wider than the window stays on one row,
/// with its readable end kept and the cut visible.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function cutSegment(text: string, windowWidth: number, cut: CutEnd): string {
///   if (width(text) <= windowWidth) return text;
///   if (windowWidth < width(ELLIPSIS)) return '';
///   const keep = windowWidth - width(ELLIPSIS);
///   return cut === 'end'
///     ? longestPrefixThatFits(text, keep) + ELLIPSIS
///     : ELLIPSIS + longestSuffixThatFits(text, keep);
/// }
/// ```
pub fn cut_segment(
    text: &str,
    window_width: usize,
    cut: CutEnd,
) -> String {
    // What:
    // `text.width()` needs the `UnicodeWidthStr` trait imported in this file;
    // it counts columns, not characters.
    // `text.to_string()` allocates an owned `String` copied from the borrowed `&str` `text`.
    // Why:
    // A segment that already fits must be kept whole and handed back as owned text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stringWidth(text) <= windowWidth) return text;
    // ```
    if text.width() <= window_width {
        return text.to_string();
    }
    // What:
    // `ELLIPSIS.width()` is one column in the Unicode width tables.
    // Why:
    // With no room for the mark there is no room to show any text either.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markWidth = stringWidth(ELLIPSIS);
    // ```
    let mark_width: usize = ELLIPSIS.width();
    // What:
    // `window_width < mark_width` compares two `usize` counts.
    // `String::new()` builds an empty owned `String`;
    // its sibling `String::from("")` does the same but spells a literal it does not need.
    // Why:
    // At width 0 even `…` is too wide, and a row wider than the window is not allowed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (windowWidth < markWidth) return '';
    // ```
    if window_width < mark_width {
        return String::new();
    }
    // What:
    // `window_width - mark_width` is the number of columns left for the kept text
    // after the ellipsis takes its column.
    // Why:
    // Keeping that many columns keeps the whole result at or under the window width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const keep = windowWidth - markWidth;
    // ```
    let keep: usize = window_width - mark_width;
    // What:
    // `match cut { ... }` reads which variant of the `CutEnd` enum this setting holds.
    // Why:
    // The end removed decides whether the kept part is a prefix or a suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return cut === CutEnd.End ? ... : ...;
    // ```
    match cut {
        CutEnd::End => {
            // What:
            // `longest_prefix_that_fits` returns an owned `String`
            // holding the start of `text` that fits in `keep` columns.
            // `kept.push_str(ELLIPSIS)` appends the borrowed mark to that owned text.
            // Why:
            // Removing the end keeps the readable start and marks the missing end.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept = longestPrefixThatFits(text, keep);
            // kept += ELLIPSIS;
            // return kept;
            // ```
            let mut kept: String = longest_prefix_that_fits(text, keep);
            kept.push_str(ELLIPSIS);
            return kept;
        }
        CutEnd::Start => {
            // What:
            // `longest_suffix_that_fits` returns an owned `String`
            // holding the end of `text` that fits in `keep` columns.
            // `kept.insert_str(0, ELLIPSIS)` puts the borrowed mark in front of it.
            // Why:
            // Removing the start keeps the end that tells branch names apart,
            // and marks the missing start.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const kept = longestSuffixThatFits(text, keep);
            // return ELLIPSIS + kept;
            // ```
            let mut kept: String = longest_suffix_that_fits(text, keep);
            kept.insert_str(0, ELLIPSIS);
            return kept;
        }
    }
}

/// What:
/// Marks a finished row as cut by putting `…` at its end,
/// cutting its last characters only when the mark does not fit after the whole row.
/// Why:
/// When a layout needs more rows than were reserved,
/// the last row it returns shows that later segments are missing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function markRowCut(row: string, windowWidth: number): string {
///   const markWidth = width(ELLIPSIS);
///   if (windowWidth < markWidth) return '';
///   if (width(row) + markWidth <= windowWidth) return row + ELLIPSIS;
///   return longestPrefixThatFits(row, windowWidth - markWidth) + ELLIPSIS;
/// }
/// ```
pub fn mark_row_cut(
    row: &str,
    window_width: usize,
) -> String {
    // What:
    // `ELLIPSIS.width()` counts the columns the mark itself takes.
    // Why:
    // The row must keep room for the mark so the result still fits the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const markWidth = stringWidth(ELLIPSIS);
    // ```
    let mark_width: usize = ELLIPSIS.width();
    // What:
    // `String::new()` builds the empty owned text a width-0 window can show.
    // Why:
    // A window with no column cannot hold the mark, and no row may be wider than it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (windowWidth < markWidth) return '';
    // ```
    if window_width < mark_width {
        return String::new();
    }
    // What:
    // `row.width() + mark_width <= window_width` compares the row plus the mark with the window.
    // Why:
    // When the mark fits after the row, the row keeps all its characters.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (stringWidth(row) + markWidth <= windowWidth) return row + ELLIPSIS;
    // ```
    if row.width() + mark_width <= window_width {
        // What:
        // `String::new()` starts an owned text, and the two `push_str` calls append
        // the borrowed row and the borrowed mark to it.
        // Why:
        // `mark_row_cut` returns an owned `String` like `cut_segment` does.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const marked = row + ELLIPSIS;
        // return marked;
        // ```
        let mut marked: String = String::new();
        marked.push_str(row);
        marked.push_str(ELLIPSIS);
        return marked;
    }
    // What:
    // `window_width - mark_width` is the space left for the row's start.
    // `longest_prefix_that_fits` builds an owned `String` from its first characters.
    // Why:
    // The end of a full row is cut so the mark fits inside the window.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const marked = longestPrefixThatFits(row, windowWidth - markWidth) + ELLIPSIS;
    // return marked;
    // ```
    let mut marked: String = longest_prefix_that_fits(row, window_width - mark_width);
    marked.push_str(ELLIPSIS);
    return marked;
}

/// What:
/// Builds an owned text from the longest start of `text` whose columns fit `width`.
/// Why:
/// A cut removes the end of a text without ever putting a character past the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longestPrefixThatFits(text: string, width: number): string {
///   let kept = '';
///   let used = 0;
///   for (const character of text) {
///     const columns = stringWidth(character);
///     if (used + columns > width) break;
///     kept += character;
///     used += columns;
///   }
///   return kept;
/// }
/// ```
fn longest_prefix_that_fits(
    text: &str,
    width: usize,
) -> String {
    // What:
    // `String::new()` builds the growable owned text this function fills.
    // Why:
    // The kept characters are collected one at a time before returning an owned `String`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string = '';
    // ```
    let mut kept: String = String::new();
    // What:
    // `0` is the column count before any character is kept;
    // `usize` is the unsigned count type `width` already uses.
    // Why:
    // Each character's width is added to it so the next one is checked against the budget.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let used: number = 0;
    // ```
    let mut used: usize = 0;
    // What:
    // `text.chars()` yields each Unicode scalar value of the borrowed text in order.
    // Why:
    // Iterating characters lets a wide character move the column count by its own width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of text) { ... }
    // ```
    for character in text.chars() {
        // What:
        // `character.width()` returns `Option<usize>`;
        // `.unwrap_or(0)` takes the width or falls back to `0` for a character with no width.
        // Why:
        // A combining accent takes no column and still belongs with the character before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const columns: number = stringWidth(character) ?? 0;
        // ```
        let columns: usize = character.width().unwrap_or(0);
        // What:
        // `used + columns > width` asks whether this character would pass the budget.
        // Why:
        // Stopping before it keeps every kept character whole inside the window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (used + columns > width) break;
        // ```
        if used + columns > width {
            break;
        }
        // What:
        // `kept.push(character)` appends one borrowed character to the owned text.
        // Why:
        // This character fits and becomes part of the result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // kept += character;
        // ```
        kept.push(character);
        // What:
        // `used += columns` adds this character's columns to the running count.
        // Why:
        // The next character must be measured against what the earlier ones used.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // used += columns;
        // ```
        used += columns;
    }
    // What:
    // `return kept;` hands the owned `String` back without a trailing semicolon
    // because the clippy settings deny implicit returns;
    // the written `return` makes the function's answer explicit.
    // Why:
    // The caller needs the owned text to append the ellipsis to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

/// What:
/// Builds an owned text from the longest end of `text` whose columns fit `width`.
/// Why:
/// A segment cut at its start keeps the end that matters,
/// without passing the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longestSuffixThatFits(text: string, width: number): string {
///   let kept: string[] = [];
///   let used = 0;
///   for (const character of [...text].reverse()) {
///     const columns = stringWidth(character);
///     if (used + columns > width) break;
///     kept.push(character);
///     used += columns;
///   }
///   kept.reverse();
///   return kept.join('');
/// }
/// ```
fn longest_suffix_that_fits(
    text: &str,
    width: usize,
) -> String {
    // What:
    // `Vec<char>` is a growable owned list of single characters;
    // its siblings are the borrowed slice `&[char]` and the fixed array `[char; N]`.
    // `Vec::new()` starts it empty.
    // Why:
    // Reading from the end finds the characters first, and the list keeps them in reverse
    // until it can be reversed back and joined into one owned `String`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept: string[] = [];
    // ```
    let mut kept: Vec<char> = Vec::new();
    // What:
    // `0` is the column count before any character is kept.
    // Why:
    // Each kept character adds its width to it before the next one is tested.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let used: number = 0;
    // ```
    let mut used: usize = 0;
    // What:
    // `text.chars()` yields the characters from the start, and `.rev()` walks them from the end.
    // Why:
    // The end of the segment is what `CutEnd::Start` keeps.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const character of [...text].reverse()) { ... }
    // ```
    for character in text.chars().rev() {
        // What:
        // `character.width()` gives `Option<usize>`, and `.unwrap_or(0)` substitutes `0` when absent.
        // Why:
        // Zero-width marks still belong to the characters beside them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const columns: number = stringWidth(character) ?? 0;
        // ```
        let columns: usize = character.width().unwrap_or(0);
        // What:
        // `used + columns > width` tests whether this character would exceed the budget.
        // Why:
        // The cut must stop before the first character that does not fit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (used + columns > width) break;
        // ```
        if used + columns > width {
            break;
        }
        // What:
        // `kept.push(character)` adds one character to the owned list.
        // Why:
        // It is part of the suffix that will be returned.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // kept.push(character);
        // ```
        kept.push(character);
        // What:
        // `used += columns` adds this character's columns to the running count.
        // Why:
        // The next character must fit the columns that remain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // used += columns;
        // ```
        used += columns;
    }
    // What:
    // `kept.reverse()` puts the characters back in their reading order.
    // Why:
    // They were collected from the end, so their order is backwards until reversed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.reverse();
    // ```
    kept.reverse();
    // What:
    // `kept.into_iter()` turns the owned list into an iterator of owned characters,
    // and `.collect()` builds an owned `String` from that iterator.
    // Why:
    // The caller needs one owned text to place in front of the ellipsis.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const suffix: string = kept.join('');
    // return suffix;
    // ```
    let suffix: String = kept.into_iter().collect();
    return suffix;
}

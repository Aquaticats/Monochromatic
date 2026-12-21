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

/// Import the visible-column width of styled text.
/// What:
/// `visible_width` counts screen columns while skipping ANSI SGR style bytes.
/// Why:
/// The renderer styles segments before layout, and style bytes take no columns.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visibleWidth } from './visible_width_of_styled_text.ts';
/// ```
use crate::laying_out_the_lines::visible_width_of_styled_text::visible_width;

/// Import the prefix cut that keeps style sequences whole.
/// What:
/// `longest_prefix_that_fits` returns the longest start of styled text within a column budget.
/// Why:
/// Cutting the end of an over-wide segment or row must not split a style sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { longestPrefixThatFits } from './visible_width_of_styled_text.ts';
/// ```
use crate::laying_out_the_lines::visible_width_of_styled_text::longest_prefix_that_fits;

/// Import the suffix cut that keeps style sequences whole.
/// What:
/// `longest_suffix_that_fits` returns the longest end of styled text within a column budget.
/// Why:
/// Cutting the start of a branch segment keeps the end that tells branches apart.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { longestSuffixThatFits } from './visible_width_of_styled_text.ts';
/// ```
use crate::laying_out_the_lines::visible_width_of_styled_text::longest_suffix_that_fits;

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
    if visible_width(text) <= window_width {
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
    let mark_width: usize = visible_width(ELLIPSIS);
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
            // What:
            // `if text.contains('\x1b') && !kept.ends_with("\x1b[0m")` checks whether this cut
            // stopped inside a styled run without its reset.
            // Why:
            // Resetting before the ellipsis keeps the mark and anything after it unstyled.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (text.includes('\x1b') && !kept.endsWith('\x1b[0m')) kept += '\x1b[0m';
            // ```
            if text.contains('\x1b') && !kept.ends_with("\x1b[0m") {
                // `kept.push_str("\x1b[0m")` ends the still-open style before the mark.
                kept.push_str("\x1b[0m");
            }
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
    let mark_width: usize = visible_width(ELLIPSIS);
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
    if visible_width(row) + mark_width <= window_width {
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
    // What:
    // `if row.contains('\x1b') && !marked.ends_with("\x1b[0m")` checks whether cutting this row
    // left a style run open before the mark.
    // Why:
    // Resetting before the ellipsis keeps the cut mark and later rows unstyled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (row.includes('\x1b') && !marked.endsWith('\x1b[0m')) marked += '\x1b[0m';
    // ```
    if row.contains('\x1b') && !marked.ends_with("\x1b[0m") {
        // `marked.push_str("\x1b[0m")` ends the still-open style before the mark.
        marked.push_str("\x1b[0m");
    }
    marked.push_str(ELLIPSIS);
    return marked;
}

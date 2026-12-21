//! What:
//! Counts the screen columns of text that may hold ANSI SGR style sequences,
//! and keeps a prefix or suffix of it within a column budget.
//! Why:
//! The layout counts and cuts text after the renderer styled it:
//! style bytes take no columns, must never be split, and should stay attached to the characters they style.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // visible_width_of_styled_text.ts
//! export function visibleWidth(text: string): number;
//! export function longestPrefixThatFits(text: string, width: number): string;
//! export function longestSuffixThatFits(text: string, width: number): string;
//! ```

/// Import the width of single characters.
/// What:
/// `unicode-width` is the library terminal programs in Rust use for cell widths:
/// a letter takes one column, a Chinese character two, and a combining mark none.
/// `UnicodeWidthChar` adds that to single characters.
/// Its sibling `UnicodeWidthStr` measures a whole string but would count SGR style bytes.
/// Why:
/// A cut must stop at a character boundary and never take half of a wide character.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import stringWidth from 'string-width';
/// ```
use unicode_width::{
    UnicodeWidthChar,
    UnicodeWidthStr,
};

/// Import the SGR sequence finder.
/// What:
/// `style_sequence_length` gives the byte length of one ANSI SGR sequence at the start of text.
/// Why:
/// The tokenizer treats those bytes as zero columns and keeps them whole.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { styleSequenceLength } from '../making_text_safe_for_a_shell_and_a_terminal/style_sequence_in_prompt_text.ts';
/// ```
use crate::making_text_safe_for_a_shell_and_a_terminal::style_sequence_in_prompt_text::style_sequence_length;

/// What:
/// One byte range of a text, either one SGR style sequence or one visible character.
/// `usize` indexes bytes because string slicing takes byte offsets
/// (siblings: `u32`, `u64`, which would need conversions at each slice).
/// Why:
/// Walking the same ranges forward and backward lets width and suffix cuts skip style bytes without splitting them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TextToken =
///   | { kind: 'style'; start: number; end: number }
///   | { kind: 'visible'; start: number; end: number; columns: number };
/// ```
enum TextToken {
    /// One SGR style sequence covering bytes `start..end`.
    Style {
        /// Byte index where the sequence starts.
        start: usize,
        /// Byte index just after the sequence.
        end: usize,
    },
    /// One visible character covering bytes `start..end` and `columns` screen columns.
    Visible {
        /// Byte index where the character starts.
        start: usize,
        /// Byte index just after the character.
        end: usize,
        /// Screen columns the character takes.
        columns: usize,
    },
}

/// What:
/// Splits styled text into its SGR sequences and visible characters.
/// `&str` is borrowed text (sibling: `String`, owned);
/// `Vec<TextToken>` owns the index ranges (sibling slice `&[TextToken]` would borrow a list that must outlive the call).
/// Why:
/// Both width counting and both cut directions need the same view of which bytes are zero-width styles.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function tokensOf(text: string): TextToken[] {
///   const tokens: TextToken[] = [];
///   let index = 0;
///   while (index < text.length) {
///     const style = styleSequenceLength(text.slice(index));
///     if (style !== undefined) { tokens.push({ kind: 'style', start: index, end: index + style }); index += style; continue; }
///     const character = [...text.slice(index)][0];
///     tokens.push({ kind: 'visible', start: index, end: index + character.length, columns: stringWidth(character) });
///     index += character.length;
///   }
///   return tokens;
/// }
/// ```
fn tokens_of(text: &str) -> Vec<TextToken> {
    // `Vec::new()` starts an empty owned list of tokens.
    // Its sibling `&[TextToken]` cannot grow while the text is walked.
    // Why:
    // The list holds one token per style sequence or character.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokens: TextToken[] = [];
    // ```
    let mut tokens: Vec<TextToken> = Vec::new();
    // `0` is the byte index of the text's start.
    // `usize` is used because string slices take a byte index (siblings: `u32`, `u64`).
    // Why:
    // Each token records where it starts and ends in the original text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let index = 0;
    // ```
    let mut index: usize = 0;
    // `while index < text.len()` repeats until every byte is tokenized.
    // Why:
    // The loop consumes one style sequence or one character each turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // while (index < text.length) { ... }
    // ```
    while index < text.len() {
        // What:
        // `style_sequence_length(&text[index..])` returns `Option<usize>`
        // for the bytes from `index` onward; `if let Some(length)` enters when that text starts with SGR.
        // Why:
        // A style sequence is one zero-width token and must never be split.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const styleLength = styleSequenceLength(text.slice(index));
        // if (styleLength !== undefined) { ... }
        // ```
        if let Some(length) = style_sequence_length(&text[index..]) {
            // `TextToken::Style { start: index, end: index + length }` records the sequence's byte range.
            // Why:
            // Width counting skips it and cut functions copy it whole.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // tokens.push({ kind: 'style', start: index, end: index + length });
            // ```
            tokens.push(TextToken::Style {
                start: index,
                end: index + length,
            });
            // `index += length` moves past the style sequence's bytes.
            index += length;
            // `continue` goes to the next token without reading a character.
            continue;
        }
        // What:
        // `text[index..].chars().next()` reads the one character at `index`.
        // `let Some(character) = ... else { break; }` binds it or ends the loop,
        // though the non-empty remainder always has one.
        // Why:
        // Visible characters are grouped with their zero-width marks so an emoji or accented letter measures as one grapheme cluster.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const character = [...text.slice(index)][0];
        // ```
        let Some(character) = text[index..].chars().next() else {
            break;
        };
        // `start` is the byte index where this visible cluster begins.
        let start: usize = index;
        // `end` is the byte index just after the base character.
        let mut end: usize = index + character.len_utf8();
        // What:
        // `if character.width().unwrap_or(1) > 0` groups only marks that follow a visible base character.
        // Why:
        // A variation selector or combining accent takes no columns itself but changes the width or shape of the character before it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (nextChar.width() === 0) end += nextChar.length;
        // ```
        if character.width().unwrap_or(1) > 0 {
            loop {
                // `style_sequence_length(&text[end..])` stops grouping at an SGR sequence.
                if style_sequence_length(&text[end..]).is_some() {
                    break;
                }
                // `text[end..].chars().next()` reads the next character to check.
                let Some(following) = text[end..].chars().next() else {
                    break;
                };
                // `following.width() == Some(0)` tests for a zero-width mark or variation selector.
                if following.width() != Some(0) {
                    break;
                }
                end += following.len_utf8();
            }
        }
        // What:
        // `text[index..end].width()` measures the whole visible cluster with `UnicodeWidthStr`.
        // Why:
        // `UnicodeWidthStr` accounts for emoji presentation sequences and combining marks across the cluster.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const columns = stringWidth(text.slice(index, end));
        // ```
        let columns: usize = text[start..end].width();
        // `TextToken::Visible { ... }` records the visible cluster's byte range and column width.
        // Why:
        // Both width and cuts use the same record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // tokens.push({ kind: 'visible', start, end, columns });
        // ```
        tokens.push(TextToken::Visible {
            start,
            end,
            columns,
        });
        // `index = end` advances past the whole visible cluster.
        index = end;
    }
    // `return tokens;` hands the owned token list to the caller explicitly.
    // Why:
    // The caller walks the list to count columns or keep a prefix or suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return tokens;
    // ```
    return tokens;
}

/// What:
/// `fn visible_width(text: &str) -> usize` returns the screen columns `text` draws,
/// skipping every SGR style sequence.
/// `&str` is borrowed text; `usize` is the column count the layout compares with `window_width`
/// (siblings: `u32`, `u64`, which would need conversions at that comparison).
/// Why:
/// The shell's line editor counts only visible columns, so the layout must too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function visibleWidth(text: string): number {
///   return tokensOf(text).reduce((sum, token) => sum + (token.kind === 'visible' ? token.columns : 0), 0);
/// }
/// ```
pub fn visible_width(text: &str) -> usize {
    // `0` is the column count before any token is read.
    // `usize` is used because each token's columns are `usize`.
    // Why:
    // The loop adds each visible character's columns to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let total = 0;
    // ```
    let mut total: usize = 0;
    // `for token in tokens_of(text)` walks the borrowed token list by value.
    // Why:
    // Every token either contributes its columns or contributes none.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const token of tokensOf(text)) { ... }
    // ```
    for token in tokens_of(text) {
        // What:
        // `match token` adds the columns only for the visible variant.
        // `TextToken::Visible { columns, .. }` copies the `usize` field out;
        // `TextToken::Style { .. }` adds nothing.
        // Why:
        // Style bytes draw no columns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (token.kind === 'visible') total += token.columns;
        // ```
        match token {
            // What: reads the visible token's column count.
            // Why: Only visible characters take screen columns.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // total += columns;
            // ```
            TextToken::Visible {
                columns,
                ..
            } => {
                // `total += columns` adds this character's width to the sum.
                total += columns;
            }
            // What: `TextToken::Style { .. }` matches a style sequence, which has width 0.
            // Why: Escape bytes do not move the terminal cursor.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // add nothing
            // ```
            TextToken::Style {
                ..
            } => {}
        }
    }
    // `return total;` hands the column count back explicitly.
    // Why:
    // The layout compares it with the window width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return total;
    // ```
    return total;
}

/// What:
/// Builds an owned text from the longest start of `text` whose visible columns fit `width`,
/// keeping every SGR style sequence it passes as whole bytes.
/// `&str` is borrowed text; `String` is the owned result (sibling: `&str`, which would borrow `text`).
/// `usize` is the column budget (siblings: `u32`, `u64`).
/// Why:
/// A cut removes the end of styled text without splitting a style sequence or passing the window.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longestPrefixThatFits(text: string, width: number): string {
///   let kept = '';
///   let used = 0;
///   for (const token of tokensOf(text)) {
///     if (token.kind === 'style') { kept += text.slice(token.start, token.end); continue; }
///     if (used + token.columns > width) break;
///     kept += text.slice(token.start, token.end);
///     used += token.columns;
///   }
///   return kept;
/// }
/// ```
pub fn longest_prefix_that_fits(
    text: &str,
    width: usize,
) -> String {
    // `String::new()` starts the growable owned result.
    // Its sibling `&str` cannot be built by appending pieces.
    // Why:
    // Kept tokens are copied into it in reading order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let kept = '';
    // ```
    let mut kept: String = String::new();
    // `0` is the column count before any visible token is kept.
    // `usize` matches `width` so the fit test needs no conversion.
    // Why:
    // The loop adds each kept character's columns to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let used = 0;
    // ```
    let mut used: usize = 0;
    // `for token in tokens_of(text)` walks tokens from the start in reading order.
    // Why:
    // A prefix keeps tokens from the beginning until the budget runs out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const token of tokensOf(text)) { ... }
    // ```
    for token in tokens_of(text) {
        // What:
        // `match token` either copies a style sequence or checks a visible character against the budget.
        // `TextToken::Style { start, end }` and `TextToken::Visible { start, end, columns }`
        // copy the range indices and column count.
        // Why:
        // Style bytes always fit and stay whole; a visible character fits only while columns remain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (token.kind === 'style') { kept += text.slice(token.start, token.end); continue; }
        // if (used + token.columns > width) break;
        // kept += text.slice(token.start, token.end); used += token.columns;
        // ```
        match token {
            // What:
            // `TextToken::Style { start, end }` carries the byte range of one SGR sequence.
            // `&text[start..end]` borrows those bytes; `kept.push_str(...)` copies them whole.
            // Why:
            // Keeping the sequence whole preserves the character styling around the cut.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept += text.slice(start, end);
            // ```
            TextToken::Style {
                start,
                end,
            } => {
                // `kept.push_str(&text[start..end])` copies the borrowed style bytes into the result.
                kept.push_str(&text[start..end]);
            }
            // What:
            // `TextToken::Visible { start, end, columns }` carries one visible character's byte range and width.
            // Why:
            // It joins the prefix only when its columns still fit the budget.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (used + columns > width) break;
            // kept += text.slice(start, end);
            // used += columns;
            // ```
            TextToken::Visible {
                start,
                end,
                columns,
            } => {
                // `if used + columns > width` tests whether this character would exceed the budget.
                if used + columns > width {
                    // `break` leaves the loop before adding an over-wide character.
                    break;
                }
                // `kept.push_str(&text[start..end])` copies the character's bytes into the result.
                kept.push_str(&text[start..end]);
                // `used += columns` adds this character's width to the row's used columns.
                used += columns;
            }
        }
    }
    // `return kept;` hands the owned prefix back explicitly.
    // Why:
    // The caller appends the ellipsis mark to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

/// What:
/// Builds an owned text from the longest end of `text` whose visible columns fit `width`,
/// keeping the SGR style sequences that belong with it.
/// `&str` is borrowed text; `String` is the owned suffix (sibling: `&str`, borrowed).
/// `usize` is the column budget.
/// Why:
/// A segment cut at its start keeps the end that matters without splitting a style sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function longestSuffixThatFits(text: string, width: number): string {
///   const tokens = tokensOf(text);
///   let used = 0;
///   let firstVisible = tokens.length;
///   for (let index = tokens.length - 1; index >= 0; index--) {
///     const token = tokens[index];
///     if (token.kind !== 'visible') continue;
///     if (used + token.columns > width) break;
///     used += token.columns;
///     firstVisible = index;
///   }
///   let kept = '';
///   tokens.forEach((token, index) => {
///     if (token.kind === 'style') kept += text.slice(token.start, token.end);
///     else if (index >= firstVisible) kept += text.slice(token.start, token.end);
///   });
///   return kept;
/// }
/// ```
pub fn longest_suffix_that_fits(
    text: &str,
    width: usize,
) -> String {
    // `tokens_of(text)` builds the owned token list once for both walks.
    // Why:
    // The backward walk chooses which visible characters stay and the forward walk rebuilds the suffix.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokens = tokensOf(text);
    // ```
    let tokens: Vec<TextToken> = tokens_of(text);
    // `0` is the column count before any trailing character is kept.
    // `usize` matches `width` so the fit check needs no conversion.
    // Why:
    // The backward walk adds each kept character's width to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let used = 0;
    // ```
    let mut used: usize = 0;
    // `first_visible_index` starts at `tokens.len()`, meaning no visible token is kept yet.
    // `usize` indexes the token list (siblings: `u32`, `u64`).
    // Why:
    // The forward walk later keeps visible tokens from this index onward.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let firstVisible = tokens.length;
    // ```
    let mut first_visible_index: usize = tokens.len();
    // `for index in (0..tokens.len()).rev()` walks token indices from the end to the start.
    // Why:
    // A suffix starts at the end, so the tail's columns must be counted first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = tokens.length - 1; index >= 0; index--) { ... }
    // ```
    for index in (0..tokens.len()).rev() {
        // What:
        // `match &tokens[index]` borrows the token at this index.
        // `TextToken::Visible { columns, .. }` reads its width; `TextToken::Style { .. }` has no width.
        // Why:
        // Only visible characters use up the column budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const token = tokens[index];
        // if (token.kind !== 'visible') continue;
        // ```
        match &tokens[index] {
            // What:
            // `TextToken::Visible { columns, .. }` borrows the character's column count.
            // Why:
            // The suffix may include this character only while its columns fit.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (used + columns > width) break;
            // used += columns;
            // firstVisible = index;
            // ```
            TextToken::Visible {
                columns,
                ..
            } => {
                // `*columns` reads the copied `usize` behind the borrow.
                let character_columns: usize = *columns;
                // `if used + character_columns > width` tests whether adding this character exceeds the budget.
                if used + character_columns > width {
                    // `break` leaves the backward walk before keeping this too-wide character.
                    break;
                }
                // `used += character_columns` adds the kept character's columns to the total.
                used += character_columns;
                // `first_visible_index = index` records that visible characters from this index stay.
                first_visible_index = index;
            }
            // What: `TextToken::Style { .. }` matches a style sequence, which has no columns.
            // Why: It never limits how much visible text a suffix can hold.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            TextToken::Style {
                ..
            } => {}
        }
    }
    // `String::new()` starts the growable owned suffix.
    // Why:
    // The forward walk copies style sequences and the kept visible characters into it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let kept = '';
    // ```
    let mut kept: String = String::new();
    // `for (index, token) in tokens.iter().enumerate()` walks the tokens with their indices.
    // Why:
    // The index decides which visible tokens belong to the suffix; style sequences are all kept.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let index = 0; index < tokens.length; index++) { ... }
    // ```
    for (index, token) in tokens.iter().enumerate() {
        // What:
        // `match token` copies every style sequence and visible tokens at or after `first_visible_index`.
        // Why:
        // Earlier style sequences may style the kept suffix, so they stay in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (token.kind === 'style') kept += text.slice(token.start, token.end);
        // else if (index >= firstVisible) kept += text.slice(token.start, token.end);
        // ```
        match token {
            // What:
            // `TextToken::Style { start, end }` borrows the style sequence's byte range.
            // `&text[*start..*end]` dereferences the borrowed indices to slice the original text.
            // Why:
            // The style bytes surround the kept characters as they did before the cut.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept += text.slice(start, end);
            // ```
            TextToken::Style {
                start,
                end,
            } => {
                // `kept.push_str(&text[*start..*end])` copies the borrowed style bytes into the suffix.
                kept.push_str(&text[*start..*end]);
            }
            // What:
            // `TextToken::Visible { start, end, .. }` borrows one visible character's byte range.
            // Why:
            // It joins the suffix only when it is at or after the first kept visible token.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (index >= firstVisible) kept += text.slice(start, end);
            // ```
            TextToken::Visible {
                start,
                end,
                ..
            } => {
                // `if index >= first_visible_index` tests whether this character is inside the kept end.
                if index >= first_visible_index {
                    // `kept.push_str(&text[*start..*end])` copies this kept character's bytes.
                    kept.push_str(&text[*start..*end]);
                }
            }
        }
    }
    // `return kept;` hands the owned suffix back explicitly.
    // Why:
    // The caller places the ellipsis before it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

/// What:
/// Builds an owned text with every run of ASCII spaces collapsed to one space
/// and spaces removed from both ends, keeping every SGR style sequence whole.
/// `&str` is borrowed text; `String` is the owned result (sibling: `&str`, which would borrow `text`).
/// Why:
/// Starship formats already end with their trailing space and one symbol may carry two,
/// so normalizing a segment keeps single spaces between segments and no space at a row's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function textWithSpacesCollapsedToSingle(text: string): string {
///   const tokens = tokensOf(text);
///   let lastContent = -1;
///   tokens.forEach((token, index) => {
///     if (token.kind === 'visible' && text.slice(token.start, token.end) !== ' ') lastContent = index;
///   });
///   let kept = '';
///   let seenContent = false;
///   let previousWasSpace = false;
///   tokens.forEach((token, index) => {
///     if (token.kind === 'style') { kept += text.slice(token.start, token.end); return; }
///     const piece = text.slice(token.start, token.end);
///     if (piece === ' ') {
///       if (!seenContent || index > lastContent || previousWasSpace) return;
///       kept += ' ';
///       previousWasSpace = true;
///       return;
///     }
///     kept += piece;
///     seenContent = true;
///     previousWasSpace = false;
///   });
///   return kept;
/// }
/// ```
pub fn text_with_spaces_collapsed_to_single(text: &str) -> String {
    // `tokens_of(text)` builds the owned token list for both walks.
    // Why:
    // The first walk finds where content ends and the second rebuilds the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tokens = tokensOf(text);
    // ```
    let tokens: Vec<TextToken> = tokens_of(text);
    // What:
    // `last_content_index` is either the index of the last visible token that is not a space or `None`.
    // `Option<usize>` is used because `0` is a valid index and a plain `usize` cannot mean "no content".
    // Why:
    // Spaces after that index are trailing spaces the caller wants removed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lastContent = -1;
    // ```
    let mut last_content_index: Option<usize> = None;
    // `for (index, token) in tokens.iter().enumerate()` walks every token with its index.
    // Why:
    // The backward rule needs the index of the last token that draws something other than a space.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tokens.forEach((token, index) => { ... });
    // ```
    for (index, token) in tokens.iter().enumerate() {
        // `match token` handles visible characters; style sequences draw no character.
        // Why:
        // Only visible non-space characters count as content.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (token.kind !== 'visible') continue;
        // ```
        match token {
            // What: `TextToken::Visible { start, end, .. }` borrows one visible character's byte range.
            // Why: Its text decides whether the token is content or a space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const character = text.slice(token.start, token.end);
            // ```
            TextToken::Visible {
                start,
                end,
                ..
            } => {
                // `&text[*start..*end]` dereferences the borrowed indices to borrow this character's text.
                let character: &str = &text[*start..*end];
                // `if character != " "` asks whether the character is not an ASCII space.
                if character != " " {
                    // `Some(index)` records the present index of this content token.
                    last_content_index = Some(index);
                }
            }
            // What: `TextToken::Style { .. }` matches a style sequence.
            // Why: Style sequences draw no character and never count as content.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // // not content
            // ```
            TextToken::Style {
                ..
            } => {}
        }
    }
    // `String::new()` starts the growable owned result.
    // Why:
    // Kept style sequences and characters are copied into it in reading order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let kept = '';
    // ```
    let mut kept: String = String::new();
    // What:
    // `seen_content` is true once a visible non-space character was kept.
    // Why:
    // Spaces before the first content character are leading spaces to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let seenContent = false;
    // ```
    let mut seen_content: bool = false;
    // What:
    // `previous_was_space` is true while the last visible character kept was a space.
    // Why:
    // A second space in a run is dropped even when style sequences stand between them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let previousWasSpace = false;
    // ```
    let mut previous_was_space: bool = false;
    // `for (index, token) in tokens.iter().enumerate()` walks the tokens forward to rebuild the text.
    // Why:
    // Keeping tokens in order preserves the styling of the characters that stay.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tokens.forEach((token, index) => { ... });
    // ```
    for (index, token) in tokens.iter().enumerate() {
        // `match token` copies style sequences whole and decides whether a visible character stays.
        // Why:
        // Style bytes must stay attached to the characters around them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (token.kind === 'style') kept += text.slice(token.start, token.end);
        // ```
        match token {
            // What: `TextToken::Style { start, end }` borrows the style sequence's byte range.
            // Why: The sequence is copied whole so styling is unchanged.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // kept += text.slice(token.start, token.end);
            // ```
            TextToken::Style {
                start,
                end,
            } => {
                // `kept.push_str(&text[*start..*end])` copies the borrowed style bytes into the result.
                kept.push_str(&text[*start..*end]);
            }
            // What:
            // `TextToken::Visible { start, end, .. }` borrows one visible character's byte range.
            // Why:
            // The character either stays once or is dropped as a duplicate or end space.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const character = text.slice(token.start, token.end);
            // ```
            TextToken::Visible {
                start,
                end,
                ..
            } => {
                // `&text[*start..*end]` borrows this character's text.
                let character: &str = &text[*start..*end];
                // `if character == " "` checks for an ASCII space.
                if character == " " {
                    // What:
                    // `is_trailing` matches `last_content_index` to ask whether this space comes after all content.
                    // `Some(last_index)` and `None` cover content present and no content at all.
                    // Why:
                    // Trailing spaces are removed so a row never ends with one.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const isTrailing = index > lastContent;
                    // ```
                    let is_trailing: bool = match last_content_index {
                        // `Some(last_index)` is the index of the last content token.
                        Some(last_index) => index > last_index,
                        // `None` means there was no content at all, so every space is trailing.
                        None => true,
                    };
                    // What:
                    // `if !seen_content || is_trailing || previous_was_space` drops a leading space,
                    // a trailing space or a second space of a run.
                    // Why:
                    // Only one inner space between content characters stays.
                    if !seen_content || is_trailing || previous_was_space {
                        // `continue` skips this space without changing the kept flags.
                        continue;
                    }
                    // `kept.push(' ')` keeps one space of the run.
                    kept.push(' ');
                    // `previous_was_space = true` marks the next space as a duplicate.
                    previous_was_space = true;
                    // `continue` moves to the next token.
                    continue;
                }
                // `kept.push_str(character)` copies this non-space character into the result.
                kept.push_str(character);
                // `seen_content = true` records that content has started.
                seen_content = true;
                // `previous_was_space = false` ends any space run.
                previous_was_space = false;
            }
        }
    }
    // `return kept;` hands the owned collapsed text back explicitly.
    // Why:
    // The layout measures and cuts this text instead of the raw segment text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return kept;
    // ```
    return kept;
}

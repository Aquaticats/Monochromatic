//! What:
//! Counts the screen columns of text that may hold ANSI SGR style sequences,
//! and wraps that text into rows at a column budget without splitting a character or style sequence.
//! Why:
//! The layout measures and wraps text after the renderer styled it:
//! style bytes take no columns,
//! must never be split,
//! and each wrapped row stays whole and independently styled.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // visible_width_of_styled_text.ts
//! export function visibleWidth(text: string): number;
//! export function wrapStyledText(text: string, width: number): string[];
//! ```

/// Import the width of single characters.
/// What:
/// `unicode-width` is the library terminal programs in Rust use for cell widths:
/// a letter takes one column,
/// a Chinese character two,
/// and a combining mark none.
/// `UnicodeWidthChar` adds that to single characters.
/// Its sibling `UnicodeWidthStr` measures a whole string but would count SGR style bytes.
/// Why:
/// Wrapping must stop at a character boundary and never take half of a wide character.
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
/// One byte range of a text,
/// either one SGR style sequence or one visible character.
/// `usize` indexes bytes because string slicing takes byte offsets
/// (siblings:
/// `u32`,
/// `u64`,
/// which would need conversions at each slice).
/// Why:
/// Walking these ranges lets width counting and wrapping skip style bytes without splitting them.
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
/// `&str` is borrowed text (sibling:
/// `String`,
/// owned);
/// `Vec<TextToken>` owns the index ranges (sibling slice `&[TextToken]` would borrow a list that must outlive the call).
/// Why:
/// Both width counting and wrapping need the same view of which bytes are zero-width styles.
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
            // Width counting skips it and wrapping copies it whole.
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
        // Both width and wrapping use the same record.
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
/// `&str` is borrowed text;
/// `usize` is the column count the layout compares with `window_width`
/// (siblings:
/// `u32`,
/// `u64`,
/// which would need conversions at that comparison).
/// Why:
/// The shell's line editor counts only visible columns,
/// so the layout must too.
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
/// `SGR_RESET` is the ANSI SGR sequence that turns every style off again.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// A wrapped row ends any style it leaves open and the next row reopens the same style,
/// so each row stands alone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const SGR_RESET = '\x1b[0m';
/// ```
const SGR_RESET: &str = "\x1b[0m";

/// What:
/// Says whether one SGR style sequence turns styles off.
/// `sequence` is borrowed style text;
/// `bool` is true for a reset such as `\x1b[0m` or `\x1b[m`.
/// Why:
/// Wrapping reopens only styles that are still active after a row break.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function isResetStyle(sequence: string): boolean {
///   const params = sequence.slice(2, -1);
///   return params === '' || params.split(';').every((part) => part === '' || part === '0');
/// }
/// ```
fn is_reset_style(sequence: &str) -> bool {
    // `strip_prefix("\x1b[")` borrows the parameters after the introducer, or gives `None`.
    let Some(without_prefix) = sequence.strip_prefix("\x1b[") else {
        return false;
    };
    // `strip_suffix('m')` borrows the parameters before the final letter, or gives `None`.
    let Some(parameters) = without_prefix.strip_suffix('m') else {
        return false;
    };
    // `if parameters.is_empty()` treats `\x1b[m` as a reset.
    if parameters.is_empty() {
        return true;
    }
    // `parameters.split(';')` visits each semicolon-separated code.
    for part in parameters.split(';') {
        // `part != "" && part != "0"` means this code turns some attribute on, so the sequence is not a reset.
        if !part.is_empty() && part != "0" {
            return false;
        }
    }
    return true;
}

/// What:
/// Wraps styled `text` into owned rows of at most `width` visible columns,
/// never splitting one character or one SGR style sequence.
/// A single character wider than `width` stands alone on its row.
/// Each row closes an open style and the next row reopens it,
/// so every row can be painted alone.
/// `text` is borrowed styled text;
/// `width` is the copied column budget (siblings:
/// `u32`,
/// `u64`,
/// which would need conversions before width comparisons);
/// `Vec<String>` owns the resulting rows (sibling `&[String]` cannot be built here).
/// Why:
/// A segment wider than the window must wrap across rows without hiding text or losing its colour.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapStyledText(text: string, width: number): string[] {
///   if (width === 0) return [];
///   const rows: string[] = [];
///   let current = '';
///   let currentWidth = 0;
///   let activeStyles: string[] = [];
///   for (const token of tokensOf(text)) {
///     if (token.kind === 'style') {
///       const sequence = text.slice(token.start, token.end);
///       current += sequence;
///       if (isResetStyle(sequence)) activeStyles = [];
///       else activeStyles.push(sequence);
///       continue;
///     }
///     if (currentWidth > 0 && currentWidth + token.columns > width) {
///       if (activeStyles.length > 0) current += SGR_RESET;
///       rows.push(current);
///       current = activeStyles.join('');
///       currentWidth = 0;
///     }
///     current += text.slice(token.start, token.end);
///     currentWidth += token.columns;
///   }
///   if (currentWidth > 0) rows.push(current);
///   return rows;
/// }
/// ```
pub fn wrap_styled_text(
    text: &str,
    width: usize,
) -> Vec<String> {
    // `Vec::new()` starts the owned list of finished rows.
    // Its sibling `&[String]` cannot grow while rows are built.
    // Why:
    // Each wrapped chunk becomes one owned row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: string[] = [];
    // ```
    let mut rows: Vec<String> = Vec::new();
    // `width == 0` means no character can fit on any row, so no row is returned.
    if width == 0 {
        return rows;
    }
    // `String::new()` starts the row being built as an owned empty text.
    let mut current: String = String::new();
    // `current_width` is the visible columns in the row being built (`usize` matches `width`).
    let mut current_width: usize = 0;
    // `Vec::new()` starts the list of SGR sequences still active from earlier rows.
    // Why:
    // When a row breaks inside a styled run, the next row must reopen the same sequences.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let activeStyles: string[] = [];
    // ```
    let mut active_styles: Vec<String> = Vec::new();
    // `tokens_of(text)` builds the one token list walked below.
    let tokens: Vec<TextToken> = tokens_of(text);
    // `for token in tokens` walks each borrowed token in reading order.
    for token in &tokens {
        // What:
        // `match token` handles an SGR sequence and a visible character differently.
        // Why:
        // Styles take no columns and are copied whole, while characters fill the row budget.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (token.kind === 'style') { ... } else { ... }
        // ```
        match token {
            // What:
            // `TextToken::Style { start, end }` borrows one style sequence's byte range.
            // `&text[*start..*end]` borrows its bytes; `current.push_str(...)` copies them whole.
            // Why:
            // The sequence stays with the characters it styles and keeps its row self-contained.
            TextToken::Style {
                start,
                end,
            } => {
                // `sequence` borrows the style bytes from the original text.
                let sequence: &str = &text[*start..*end];
                // `current.push_str(sequence)` copies the whole style sequence into the current row.
                current.push_str(sequence);
                // `if is_reset_style(sequence)` clears or records the active style list.
                if is_reset_style(sequence) {
                    active_styles.clear();
                } else {
                    // `.to_string()` copies the borrowed style sequence into an owned `String` stored for later rows.
                    active_styles.push(sequence.to_string());
                }
            }
            // What:
            // `TextToken::Visible { start, end, columns }` borrows one character's byte range and column width.
            // Why:
            // It joins the current row only while its columns fit, and never splits the character.
            TextToken::Visible {
                start,
                end,
                columns,
            } => {
                // `character_columns` copies the width out of the borrowed token; `*columns` reads it behind the borrow.
                let character_columns: usize = *columns;
                // What:
                // `current_width > 0 && current_width + character_columns > width` asks whether this character
                // would pass the window edge after text already stands on the row.
                // Why:
                // When it would, the row ends before this character and the character starts the next row.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (currentWidth > 0 && currentWidth + character_columns > width) { ... }
                // ```
                if current_width > 0 && current_width + character_columns > width {
                    // `if !active_styles.is_empty()` asks whether a style still needs closing before the break.
                    if !active_styles.is_empty() {
                        // `current.push_str(SGR_RESET)` closes the style at the end of this row.
                        current.push_str(SGR_RESET);
                    }
                    // `std::mem::take(&mut current)` moves the finished row out and leaves an empty owned text.
                    // `rows.push(...)` adds it to the finished rows.
                    rows.push(std::mem::take(&mut current));
                    // `for style in &active_styles` reopens each active style at the start of the new row.
                    for style in &active_styles {
                        // `current.push_str(style)` copies one active style sequence into the new row.
                        current.push_str(style);
                    }
                    // `current_width = 0` starts the new row with no columns used.
                    current_width = 0;
                }
                // `current.push_str(&text[*start..*end])` copies this whole character cluster into the row.
                current.push_str(&text[*start..*end]);
                // `current_width += character_columns` adds the character's columns to the row.
                current_width += character_columns;
            }
        }
    }
    // `if current_width > 0` keeps a final row holding visible text, ignoring style-only leftovers.
    if current_width > 0 {
        // `rows.push(current)` moves the last owned row into the list.
        rows.push(current);
    }
    // `return rows;` hands the owned rows back explicitly.
    return rows;
}

/// What:
/// Builds an owned text with every run of ASCII spaces collapsed to one space
/// and spaces removed from both ends,
/// keeping every SGR style sequence whole.
/// `&str` is borrowed text;
/// `String` is the owned result (sibling:
/// `&str`,
/// which would borrow `text`).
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

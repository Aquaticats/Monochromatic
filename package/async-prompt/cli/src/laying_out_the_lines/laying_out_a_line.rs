//! What:
//! Resolves segment names to their texts and places one configured line into rows.
//! Why:
//! The start segments fill rows from the left and whole segments move to a new row,
//! a segment wider than the window wraps across rows at its edge,
//! and the end segments sit at the right edge of the last row or on rows of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolveLines(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>): ResolvedLine[];
//! function layOutResolvedLine(line: ResolvedLine, windowWidth: number): string[];
//! ```

/// Import the ordered map of segment names to their texts.
/// What:
/// `BTreeMap` is a sorted map from keys to values;
/// its unordered sibling is `HashMap`,
/// and the borrowed slice of pairs is `&[(K, V)]`.
/// Why:
/// A `BTreeMap` gives a stable lookup from segment name to its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segments: Map<string, SegmentForLayout> = new Map();
/// ```
use std::collections::BTreeMap;

/// Import the visible-column width of styled text.
/// What:
/// `visible_width` counts the screen columns of text while skipping ANSI SGR style bytes.
/// Its sibling `UnicodeWidthStr` would also count escape bytes as columns.
/// Why:
/// The layout must know how many columns a styled segment and a finished row take.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { visibleWidth } from './visible_width_of_styled_text.ts';
/// ```
use crate::laying_out_the_lines::visible_width_of_styled_text::visible_width;

/// Import the space normalizer.
/// What:
/// `text_with_spaces_collapsed_to_single` returns owned text with runs of ASCII spaces collapsed to one
/// and spaces removed from both ends.
/// Why:
/// Each segment's Starship format already ends with its trailing space,
/// so normalizing before layout keeps one space between segments and no space at a row's end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { textWithSpacesCollapsedToSingle } from './visible_width_of_styled_text.ts';
/// ```
use crate::laying_out_the_lines::visible_width_of_styled_text::text_with_spaces_collapsed_to_single;

/// Import the styled-text wrapper.
/// What:
/// `wrap_styled_text` splits styled text into owned rows of at most a column budget.
/// Why:
/// A segment wider than the window wraps across rows without splitting a character or style sequence.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { wrapStyledText } from './visible_width_of_styled_text.ts';
/// ```
use crate::laying_out_the_lines::visible_width_of_styled_text::wrap_styled_text;

/// Import the configuration line type.
/// What:
/// `LineOfTheConfiguration` names each line's start and end segments.
/// Why:
/// Resolution reads these input types to build the rows of one line.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LineOfTheConfiguration } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::LineOfTheConfiguration;

/// Import the segment setting type.
/// What:
/// `SegmentForLayout` holds one segment's styled text.
/// Why:
/// The resolver reads a segment by its configured name to find its text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SegmentForLayout } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::SegmentForLayout;

/// Import the gap between two segments on one row.
/// What:
/// `SEGMENT_GAP` is the one-space text placed between segments.
/// Why:
/// Both the wrapping of segments and the right-aligned end group use this same gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SEGMENT_GAP } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::SEGMENT_GAP;

/// What:
/// `CHARACTER_SEGMENT_NAME` is the configured name of the prompt character segment.
/// `&str` is borrowed fixed text (sibling:
/// `String`,
/// owned and growable).
/// Why:
/// Starship's character format ends with a space before typed text,
/// so the layout keeps that one trailing space when this segment ends the prompt's last row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const CHARACTER_SEGMENT_NAME = 'character';
/// ```
const CHARACTER_SEGMENT_NAME: &str = "character";

/// What:
/// `ResolvedLine` holds one configured line's resolved start and end texts.
/// `Vec<String>` is a growable owned list;
/// its sibling slice `&[String]` is borrowed and cannot own the pieces here.
/// Why:
/// A line has a count of segments its configuration decides,
/// and its start and end groups are kept apart for layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedLine = { start: string[]; end: string[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedLine {
    /// What:
    /// The start segments of this line in configuration order.
    /// Why:
    /// They are placed from the left and may wrap onto further rows.
    pub(crate) start: Vec<String>,
    /// What:
    /// The end segments of this line in configuration order.
    /// Why:
    /// They are placed together at the right edge of the last row or on rows of their own.
    pub(crate) end: Vec<String>,
}

/// What:
/// Finds the name of the last segment on one side that has visible text.
/// `Option<&str>` is the borrowed segment name or `None` when every name on this side is absent or empty.
/// Why:
/// The layout must know whether the prompt's last row ends with the character segment,
/// whose Starship format keeps one trailing space before typed text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function lastActiveSegmentName(names: string[], segments: Map<string, SegmentForLayout>): string | undefined {
///   for (const name of [...names].reverse()) {
///     const text = segments.get(name)?.text;
///     if (text === undefined) continue;
///     if (visibleWidth(textWithSpacesCollapsedToSingle(text)) === 0) continue;
///     return name;
///   }
///   return undefined;
/// }
/// ```
fn last_active_segment_name<'a>(
    names: &'a [String],
    segments: &'a BTreeMap<String, SegmentForLayout>,
) -> Option<&'a str> {
    // What:
    // `names.iter().rev()` walks the borrowed names from the last configured one back to the first.
    // Why:
    // The last segment with a visible value is the one that ends the side's row.
    for name in names.iter().rev() {
        // `segments.get(name)` borrows the segment setting for this name, or `None` when missing.
        let Some(segment) = segments.get(name) else {
            continue;
        };
        // `segment.text.as_deref()` borrows the owned segment text as a `&str`, or `None` when absent.
        let Some(text) = segment.text.as_deref() else {
            continue;
        };
        // `text_with_spaces_collapsed_to_single(text)` normalizes the segment the same way resolve_side does.
        let normalized: String = text_with_spaces_collapsed_to_single(text);
        // `if visible_width(&normalized) == 0` skips a segment with no visible columns.
        if visible_width(&normalized) == 0 {
            continue;
        }
        // `Some(name.as_str())` wraps the borrowed active name as the present answer.
        return Some(name.as_str());
    }
    // `None` means this side has no segment with visible text.
    return None;
}

/// What:
/// Turns every configured line's segment names into resolved segment texts.
/// Why:
/// Looking names up and dropping valueless segments happens once before the rows are built,
/// and the prompt character on the last row keeps its one trailing space.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveLines(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>): ResolvedLine[] {
///   const resolved = lines.map((line) => ({
///     start: resolveSide(line.start, segments),
///     end: resolveSide(line.end, segments),
///   }));
///   const last = resolved.findLastIndex((line) => line.start.length > 0 || line.end.length > 0);
///   if (last !== -1) {
///     const line = lines[last];
///     const lastEnd = lastActiveSegmentName(line.end, segments);
///     const lastName = lastEnd ?? lastActiveSegmentName(line.start, segments);
///     if (lastName === CHARACTER_SEGMENT_NAME) {
///       const row = resolved[last];
///       (row.end.length > 0 ? row.end : row.start).at(-1) += SEGMENT_GAP;
///     }
///   }
///   return resolved;
/// }
/// ```
pub(crate) fn resolve_lines(
    lines: &[LineOfTheConfiguration],
    segments: &BTreeMap<String, SegmentForLayout>,
) -> Vec<ResolvedLine> {
    // What:
    // `Vec::new()` starts an empty growable list of resolved lines.
    // Why:
    // The result holds one resolved line per configuration line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: ResolvedLine[] = [];
    // ```
    let mut resolved: Vec<ResolvedLine> = Vec::new();
    // `for line in lines` walks each borrowed configuration line.
    for line in lines {
        // What:
        // `resolve_side(&line.start, segments)` returns the owned texts of this line's start segments.
        // Why:
        // The start list is laid out from the left and is resolved before the end list.
        let start: Vec<String> = resolve_side(&line.start, segments);
        // `resolve_side(&line.end, segments)` returns the owned texts of this line's end segments.
        let end: Vec<String> = resolve_side(&line.end, segments);
        // `resolved.push(ResolvedLine { start, end })` adds one owned line record to the result list.
        resolved.push(ResolvedLine {
            start,
            end,
        });
    }
    // What:
    // `last_non_empty_index` is the index of the last resolved line with any segment, or `None` when every line is empty.
    // `Option<usize>` is used because `0` is a valid line index and a plain `usize` cannot mean "no line".
    // Why:
    // The last row of the prompt is where typing happens, so only its character segment keeps a trailing space.
    let mut last_non_empty_index: Option<usize> = None;
    // `for (index, line) in resolved.iter().enumerate()` walks every resolved line with its index.
    for (index, line) in resolved.iter().enumerate() {
        // `if !line.start.is_empty() || !line.end.is_empty()` records this line when it holds any segment.
        if !line.start.is_empty() || !line.end.is_empty() {
            last_non_empty_index = Some(index);
        }
    }
    // `if let Some(index) = last_non_empty_index` runs only when at least one line produced rows.
    if let Some(index) = last_non_empty_index {
        // What:
        // `ends_with_character` is true when the last active segment on that line is the prompt character.
        // `bool` is the copied answer (sibling: `&bool`, borrowed).
        // Why:
        // Only that segment's Starship trailing space stands before typed text.
        let ends_with_character: bool = lines.get(index).is_some_and(|line| {
            // `last_active_segment_name(&line.end, segments)` checks the end group first,
            // because its segments are drawn after the start group.
            let last_name: Option<&str> = match last_active_segment_name(&line.end, segments) {
                // `Some(name)` is the last active end segment.
                Some(name) => Some(name),
                // `None` means the end group had no active segment, so the start group decides.
                None => last_active_segment_name(&line.start, segments),
            };
            // `last_name == Some(CHARACTER_SEGMENT_NAME)` compares the borrowed name with the prompt character's name.
            return last_name == Some(CHARACTER_SEGMENT_NAME);
        });
        // `if ends_with_character` adds the one trailing space to the last segment of that line.
        if ends_with_character
            && let Some(resolved_line) = resolved.get_mut(index)
        {
            // What:
            // `if let Some(last_end) = resolved_line.end.last_mut()` borrows the last end segment mutably.
            // Why:
            // An end group is drawn after the start group, so its last segment ends the row.
            if let Some(last_end) = resolved_line.end.last_mut() {
                // `last_end.push_str(SEGMENT_GAP)` appends the one borrowed space.
                last_end.push_str(SEGMENT_GAP);
            } else if let Some(last_start) = resolved_line.start.last_mut() {
                // `last_start.push_str(SEGMENT_GAP)` appends the space when the line has no active end segment.
                last_start.push_str(SEGMENT_GAP);
            }
        }
    }
    // `return resolved;` hands the owned list back explicitly.
    return resolved;
}

/// What:
/// Resolves the names of one side of a line into their styled texts.
/// A name missing from `segments`,
/// a segment with no value
/// and a segment with no visible columns takes no place in the result.
/// Why:
/// A segment with no value takes no room,
/// and an empty segment would still add a gap.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveSide(names: string[], segments: Map<string, SegmentForLayout>): string[] {
///   const resolved: string[] = [];
///   for (const name of names) {
///     const text = segments.get(name)?.text;
///     if (text === undefined || stringWidth(text) === 0) continue;
///     resolved.push(text);
///   }
///   return resolved;
/// }
/// ```
fn resolve_side(
    names: &[String],
    segments: &BTreeMap<String, SegmentForLayout>,
) -> Vec<String> {
    // What:
    // `Vec::new()` starts the owned list of resolved segment texts for this side.
    // Why:
    // Only segments with a visible value are added to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: string[] = [];
    // ```
    let mut resolved: Vec<String> = Vec::new();
    // `for name in names` walks the borrowed segment names in configuration order.
    for name in names {
        // What:
        // `segments.get(name)` returns `Option<&SegmentForLayout>`;
        // `let Some(segment) = ... else { continue; }` skips a name the caller gave no setting for.
        // Why:
        // A line may name a segment the caller omitted, and that segment takes no room.
        let Some(segment) = segments.get(name) else {
            continue;
        };
        // What:
        // `segment.text.as_deref()` borrows the owned text as a `&str` when present;
        // `let Some(text) = ... else { continue; }` skips a segment with no value.
        // Why:
        // A segment with no value shows nothing and takes no gap either.
        let Some(text) = segment.text.as_deref() else {
            continue;
        };
        // What:
        // `text_with_spaces_collapsed_to_single(text)` returns an owned copy of the segment text
        // with every run of spaces collapsed to one and spaces removed from both ends.
        // Why:
        // Starship formats already carry their trailing space and a symbol may carry two,
        // so normalizing here keeps one space between segments and no stray space at a row's end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const normalized: string = textWithSpacesCollapsedToSingle(text);
        // ```
        let normalized: String = text_with_spaces_collapsed_to_single(text);
        // What:
        // `visible_width(&normalized)` counts screen columns while skipping style bytes.
        // `== 0` compares that count with zero.
        // Why:
        // An empty or zero-width text would take no columns but would still add a gap,
        // so it takes no place like a segment with no value.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (visibleWidth(normalized) === 0) continue;
        // ```
        if visible_width(&normalized) == 0 {
            continue;
        }
        // What:
        // `resolved.push(normalized)` moves the owned normalized text into the resolved list.
        // Why:
        // The resolved line owns its texts after `segments` is dropped.
        resolved.push(normalized);
    }
    // `return resolved;` hands the owned list back to the caller explicitly.
    return resolved;
}

/// What:
/// Places one resolved line's segments into rows of at most `window_width` columns.
/// Start segments fill from the left and wrap whole to a new row,
/// a segment wider than the window wraps across rows at its edge,
/// and end segments sit at the right edge of the last row or on rows of their own there.
/// A line with no segment returns no rows.
/// Why:
/// This turns one configuration line into the rows a shell paints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layOutResolvedLine(line: ResolvedLine, windowWidth: number): string[] {
///   if (line.start.length === 0 && line.end.length === 0) return [];
///   let rows = wrapPieces(line.start, windowWidth);
///   if (line.end.length > 0) {
///     const endWidth = widthOfPieces(line.end);
///     const last = rows.at(-1);
///     if (last !== undefined && stringWidth(last) + gapWidth + endWidth <= windowWidth) {
///       const missing = windowWidth - stringWidth(last) - endWidth;
///       rows[rows.length - 1] = last + gap.repeat(missing) + line.end.join(gap);
///     } else {
///       for (const row of wrapPieces(line.end, windowWidth)) rows.push(rightAligned(row, windowWidth));
///     }
///   }
///   return rows;
/// }
/// ```
pub(crate) fn lay_out_resolved_line(
    line: &ResolvedLine,
    window_width: usize,
) -> Vec<String> {
    // What:
    // `Vec::new()` starts the borrowed start-text list empty.
    // Why:
    // The row builder reads the resolved line's texts without owning them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startPieces: string[] = [];
    // ```
    let mut start_pieces: Vec<&str> = Vec::new();
    // `for text in &line.start` walks this line's start texts by borrowed reference.
    for text in &line.start {
        // `text.as_str()` borrows each owned text as a `&str` for the row builder.
        start_pieces.push(text.as_str());
    }
    // `Vec::new()` starts the borrowed end-text list empty.
    let mut end_pieces: Vec<&str> = Vec::new();
    // `for text in &line.end` walks this line's end texts by borrowed reference.
    for text in &line.end {
        // `text.as_str()` borrows each owned end text as a `&str`.
        end_pieces.push(text.as_str());
    }
    // What:
    // `start_pieces.is_empty() && end_pieces.is_empty()` checks that the line has no segment.
    // Why:
    // A line with no valued segment takes no row.
    if start_pieces.is_empty() && end_pieces.is_empty() {
        return Vec::new();
    }
    // What:
    // `wrap_pieces(&start_pieces, window_width)` builds the left-aligned start rows as owned texts.
    // Why:
    // The start segments fill the rows from the left in their configuration order.
    let mut rows: Vec<String> = wrap_pieces(&start_pieces, window_width);
    // `if !end_pieces.is_empty()` runs only when this line has an active end segment.
    if !end_pieces.is_empty() {
        // What:
        // `width_of_pieces(&end_pieces)` returns the width of the end group with its gaps.
        // Why:
        // Whether the group fits the last row depends on its width.
        let end_width: usize = width_of_pieces(&end_pieces);
        // What:
        // `if let Some(last) = rows.last_mut() && visible_width(last) + gap + end_width <= window_width`
        // checks that a last start row exists and has room for the gap and the whole end group.
        // Why:
        // The end group joins that row when it fits and otherwise gets rows of its own at the right edge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rows.length > 0 && visibleWidth(rows.at(-1)) + gapWidth + endWidth <= windowWidth) { ... }
        // ```
        if let Some(last) = rows.last_mut()
            && visible_width(last) + visible_width(SEGMENT_GAP) + end_width <= window_width
        {
            // What:
            // `window_width - visible_width(last) - end_width` is the number of columns between
            // the end of the last row's start content and the start of the right group.
            // Why:
            // Filling that space with the gap puts the end group against the right edge.
            let missing: usize = window_width - visible_width(last) - end_width;
            // `for _ in 0..missing` adds one gap column each turn.
            for _ in 0..missing {
                // `last.push_str(SEGMENT_GAP)` appends one blank column to the owned row.
                last.push_str(SEGMENT_GAP);
            }
            // What:
            // `append_pieces(last, &end_pieces)` writes the end group into the borrowed row.
            // Why:
            // The end segments now stand at the row's right edge in their order.
            append_pieces(last, &end_pieces);
        } else {
            // What:
            // `wrap_pieces(&end_pieces, window_width)` builds the end group's rows
            // as owned texts without right alignment.
            // Why:
            // An end group that cannot join the last row flows onto rows of its own, wrapping any over-wide segment.
            let end_rows: Vec<String> = wrap_pieces(&end_pieces, window_width);
            // `for end_row in end_rows` walks each owned end row.
            for end_row in end_rows {
                // What:
                // `right_aligned(&end_row, window_width)` pads the row on its left to reach the right edge.
                // `rows.push(...)` adds that owned row after the start rows.
                // Why:
                // Each end row stands at the right edge in its configuration order.
                rows.push(right_aligned(&end_row, window_width));
            }
        }
    }
    // `return rows;` hands the owned rows of this line back explicitly.
    return rows;
}

/// What:
/// Packs whole pieces into rows of at most `window_width` columns,
/// with `SEGMENT_GAP` between two pieces on the same row,
/// and wraps a piece wider than the window across rows at its edge.
/// A piece that fits the window but not the rest of the current row starts a new row whole.
/// Why:
/// Neither a start group nor an end group cuts or splits a segment that fits a row,
/// while a segment wider than the row wraps instead of hiding text.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapPieces(pieces: string[], windowWidth: number): string[] {
///   const rows: string[] = [];
///   if (pieces.length === 0 || windowWidth === 0) return rows;
///   let current = '';
///   let currentWidth = 0;
///   for (const piece of pieces) {
///     const pieceWidth = stringWidth(piece);
///     if (pieceWidth > windowWidth) {
///       if (current !== '') {
///         rows.push(current);
///         current = '';
///         currentWidth = 0;
///       }
///       const chunks = wrapStyledText(piece, windowWidth);
///       for (const chunk of chunks.slice(0, -1)) rows.push(chunk);
///       const last = chunks.at(-1);
///       if (last !== undefined) { current = last; currentWidth = stringWidth(last); }
///       continue;
///     }
///     if (current === '') { current = piece; currentWidth = pieceWidth; continue; }
///     if (currentWidth + stringWidth(SEGMENT_GAP) + pieceWidth <= windowWidth) {
///       current += SEGMENT_GAP + piece;
///       currentWidth += stringWidth(SEGMENT_GAP) + pieceWidth;
///       continue;
///     }
///     rows.push(current);
///     current = piece;
///     currentWidth = pieceWidth;
///   }
///   rows.push(current);
///   return rows;
/// }
/// ```
fn wrap_pieces(
    pieces: &[&str],
    window_width: usize,
) -> Vec<String> {
    // What:
    // `Vec::new()` starts the owned list of finished rows.
    // Why:
    // Each row is returned as owned text for the shell to print or paint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: string[] = [];
    // ```
    let mut rows: Vec<String> = Vec::new();
    // What:
    // `pieces.is_empty() || window_width == 0` asks whether there is nothing to place.
    // Why:
    // An empty group or a zero-column window makes no rows.
    if pieces.is_empty() || window_width == 0 {
        return rows;
    }
    // `String::new()` starts the row being built as an owned empty text.
    let mut current: String = String::new();
    // `current_width` is the visible columns in the row being built (`usize` matches `window_width`).
    let mut current_width: usize = 0;
    // `for piece in pieces` walks the borrowed pieces in configuration order.
    for piece in pieces {
        // What:
        // `visible_width(piece)` counts this borrowed piece's screen columns.
        // Why:
        // Whether the piece fits whole or must wrap depends on its own width.
        let piece_width: usize = visible_width(piece);
        // What:
        // `piece_width > window_width` asks whether this one piece is wider than a whole row.
        // Why:
        // Such a piece cannot fit any row whole, so it wraps across rows at the window edge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (pieceWidth > windowWidth) { ... }
        // ```
        if piece_width > window_width {
            // What:
            // `if !current.is_empty()` asks whether earlier pieces already fill part of a row.
            // Why:
            // The over-wide segment begins a new row whole and then wraps across following rows.
            if !current.is_empty() {
                // `std::mem::take(&mut current)` moves the finished row out into `rows`.
                rows.push(std::mem::take(&mut current));
                // `current_width = 0` marks the new row empty.
                current_width = 0;
            }
            // What:
            // `wrap_styled_text(piece, window_width)` returns the owned chunks of this over-wide piece.
            // Why:
            // Each chunk fits the window and never splits a character or style sequence.
            let chunks: Vec<String> = wrap_styled_text(piece, window_width);
            // What:
            // `chunks.len().saturating_sub(1)` is how many chunks are finished rows before the last.
            // Why:
            // Every chunk except the last ends its row, while the last chunk may share its row with later pieces.
            let finished_count: usize = chunks.len().saturating_sub(1);
            // `0..finished_count` visits each finished chunk index; `usize` indexes the chunk list.
            for index in 0..finished_count {
                // What:
                // `chunks.get(index)` borrows the finished chunk at this index; `String::clone` copies it into rows.
                // Why:
                // The chunk owns its text and must outlive the chunk list.
                if let Some(chunk) = chunks.get(index) {
                    // `chunk.clone()` duplicates the owned chunk text into the finished row list.
                    rows.push(chunk.clone());
                }
            }
            // What:
            // `chunks.last()` borrows the last chunk, the one left for the current row.
            // Why:
            // A later piece may still join that partial row after one gap.
            if let Some(last_chunk) = chunks.last() {
                // `last_chunk.clone()` copies the last chunk into the row being built.
                current = last_chunk.clone();
                // `current_width = visible_width(&current)` records the last chunk's columns.
                current_width = visible_width(&current);
            }
            // `continue` moves to the next piece after placing this whole over-wide piece.
            continue;
        }
        // What:
        // `current.is_empty()` asks whether the row being built holds no text yet.
        // Why:
        // A piece that starts a row takes it whole even when it fills the window.
        if current.is_empty() {
            // `current.push_str(piece)` copies the borrowed piece into the owned row.
            current.push_str(piece);
            // `current_width = piece_width` records the columns the row now holds.
            current_width = piece_width;
            // `continue` moves to the next piece; this one is placed.
            continue;
        }
        // What:
        // `current_width + gap + piece_width <= window_width` asks whether the whole piece
        // with its one-column gap still fits the current row.
        // Why:
        // A whole segment that does not fit the remaining space flows to the next row.
        if current_width + visible_width(SEGMENT_GAP) + piece_width <= window_width {
            // `current.push_str(SEGMENT_GAP)` adds the gap before the piece.
            current.push_str(SEGMENT_GAP);
            // `current.push_str(piece)` adds the whole piece to the row.
            current.push_str(piece);
            // `current_width += visible_width(SEGMENT_GAP) + piece_width` updates the row's width.
            current_width += visible_width(SEGMENT_GAP) + piece_width;
            // `continue` moves to the next piece.
            continue;
        }
        // What:
        // `std::mem::take(&mut current)` moves the finished row out and leaves an empty owned text.
        // Why:
        // The piece did not fit this row, so that row ends before the piece starts the next one.
        let finished: String = std::mem::take(&mut current);
        // `rows.push(finished)` adds the finished owned row to the list.
        rows.push(finished);
        // `current.push_str(piece)` starts the new row with this whole piece.
        current.push_str(piece);
        // `current_width = piece_width` records the new row's columns.
        current_width = piece_width;
    }
    // What:
    // `rows.push(current)` moves the last row into the list.
    // Why:
    // The early return guarantees at least one piece started a row, so the last row belongs in the result.
    rows.push(current);
    // `return rows;` hands the owned rows back explicitly.
    return rows;
}

/// What:
/// Returns the total width of pieces joined with `SEGMENT_GAP`.
/// Why:
/// Whether the end group fits the last row needs the width of the whole group.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function widthOfPieces(pieces: string[]): number {
///   let total = 0;
///   pieces.forEach((piece, place) => {
///     if (place > 0) total += stringWidth(SEGMENT_GAP);
///     total += stringWidth(piece);
///   });
///   return total;
/// }
/// ```
fn width_of_pieces(pieces: &[&str]) -> usize {
    // `total` starts at zero columns for an empty group (`usize` matches `visible_width`).
    let mut total: usize = 0;
    // `for (place, piece) in pieces.iter().enumerate()` pairs each piece with its zero-based position.
    for (place, piece) in pieces.iter().enumerate() {
        // `if place > 0` adds the gap before every piece after the first.
        if place > 0 {
            // `total += visible_width(SEGMENT_GAP)` adds one gap column.
            total += visible_width(SEGMENT_GAP);
        }
        // `total += visible_width(piece)` adds this piece's columns.
        total += visible_width(piece);
    }
    // `return total;` hands the count back explicitly.
    return total;
}

/// What:
/// Appends the pieces of a group to an owned row,
/// separated by `SEGMENT_GAP`.
/// Why:
/// The end group joins the last start row after its padding is added.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function appendPieces(row: { value: string }, pieces: string[]): void {
///   pieces.forEach((piece, place) => {
///     if (place > 0) row.value += SEGMENT_GAP;
///     row.value += piece;
///   });
/// }
/// ```
fn append_pieces(
    row: &mut String,
    pieces: &[&str],
) {
    // `for (place, piece) in pieces.iter().enumerate()` walks each piece with its position.
    for (place, piece) in pieces.iter().enumerate() {
        // `if place > 0` puts a gap before every piece after the first.
        if place > 0 {
            // `row.push_str(SEGMENT_GAP)` appends the gap to the borrowed mutable row.
            row.push_str(SEGMENT_GAP);
        }
        // `row.push_str(piece)` appends this borrowed piece to the row.
        row.push_str(piece);
    }
}

/// What:
/// Pads an owned row on its left with spaces until its width equals `window_width`.
/// Why:
/// A right-hand group sits at the right edge of its row.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function rightAligned(row: string, windowWidth: number): string {
///   const padding = Math.max(0, windowWidth - stringWidth(row));
///   return SEGMENT_GAP.repeat(padding) + row;
/// }
/// ```
fn right_aligned(
    row: &str,
    window_width: usize,
) -> String {
    // What:
    // `visible_width(row)` counts the borrowed row's screen columns,
    // and `window_width.saturating_sub(...)` subtracts them without going below zero.
    // Why:
    // The difference is the number of blank columns to put before the row.
    let padding: usize = window_width.saturating_sub(visible_width(row));
    // `String::new()` starts the padded row as an owned empty text.
    let mut aligned: String = String::new();
    // `for _ in 0..padding` adds one blank column each turn.
    for _ in 0..padding {
        // `aligned.push_str(SEGMENT_GAP)` appends one borrowed blank column.
        aligned.push_str(SEGMENT_GAP);
    }
    // `aligned.push_str(row)` appends the borrowed row after the padding.
    aligned.push_str(row);
    // `return aligned;` hands the owned padded row back explicitly.
    return aligned;
}

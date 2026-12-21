//! What:
//! Resolves segment names to their texts and places one configured line into rows.
//! Why:
//! The start segments fill rows from the left and whole segments move to a new row,
//! while the end segments sit at the right edge of the last row or on a row of their own.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function resolveLines(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>, windowWidth: number): ResolvedLine[];
//! function layOutResolvedLine(line: ResolvedLine, activeOrders: Set<number>, windowWidth: number): string[];
//! ```

/// Import the ordered maps of segment names and active segment orders.
/// What:
/// `BTreeMap` is a sorted map from keys to values;
/// its unordered sibling is `HashMap`,
/// and the borrowed slice of pairs is `&[(K, V)]`.
/// `BTreeSet` is a sorted set of unique keys;
/// its siblings are `HashSet` and the borrowed slice `&[T]`.
/// Why:
/// A `BTreeMap` gives a stable lookup from segment name to its text,
/// and a `BTreeSet` keeps the active configuration orders in a stable order.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const active: Set<number> = new Set();
/// const segments: Map<string, SegmentForLayout> = new Map();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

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

/// Import the segment cut function.
/// What:
/// `cut_segment` returns an owned text that fits the window,
/// removing the end named by its `CutEnd` when needed.
/// Why:
/// A single segment wider than the window is cut before the rows are placed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { cutSegment } from './cutting_a_segment.ts';
/// ```
use crate::laying_out_the_lines::cutting_a_segment::cut_segment;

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
/// `SegmentForLayout` holds one segment's text and which end its cut removes.
/// Why:
/// The resolver reads a segment by its configured name to find its text and cut end.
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
/// `ResolvedSegment` is one segment with its final text and its place in the configuration's order.
/// `String` is an owned text,
/// its sibling `&str` cannot hold the cut text after this function returns.
/// `usize` is the unsigned count type an index uses;
/// its siblings `u32` and `u64` would need casts in list indexing.
/// Why:
/// The reserved-row cut removes segments from the latest configuration order first,
/// so each resolved piece remembers where it sat in the configuration.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedSegment = { text: string; order: number };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedSegment {
    /// What:
    /// The segment's text after it has been cut to fit the window.
    /// Why:
    /// The row builder places this text directly without measuring the window again.
    pub(crate) text: String,
    /// What:
    /// The zero-based place this segment held in the configuration's order.
    /// Why:
    /// The reserved-row cut drops the highest active order first.
    pub(crate) order: usize,
}

/// What:
/// `ResolvedLine` holds one configured line's resolved start and end segments.
/// `Vec<ResolvedSegment>` is a growable owned list;
/// its sibling slice `&[ResolvedSegment]` is borrowed and cannot own the pieces here.
/// Why:
/// A line has a count of segments its configuration decides,
/// and its start and end groups are kept apart for layout.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ResolvedLine = { start: ResolvedSegment[]; end: ResolvedSegment[] };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct ResolvedLine {
    /// What:
    /// The start segments of this line in configuration order.
    /// Why:
    /// They are placed from the left and may wrap onto further rows.
    pub(crate) start: Vec<ResolvedSegment>,
    /// What:
    /// The end segments of this line in configuration order.
    /// Why:
    /// They are placed together at the right edge of the last row or a row of their own.
    pub(crate) end: Vec<ResolvedSegment>,
}

/// What:
/// Turns every configured line's segment names into resolved segments with their final text.
/// Why:
/// Looking names up and cutting wide segments happens once before the rows are built
/// and again whenever the reserved-row cut removes a segment.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveLines(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>, windowWidth: number): ResolvedLine[] {
///   let nextOrder = 0;
///   return lines.map((line) => ({
///     start: resolveSide(line.start, segments, windowWidth, () => nextOrder++),
///     end: resolveSide(line.end, segments, windowWidth, () => nextOrder++),
///   }));
/// }
/// ```
pub(crate) fn resolve_lines(
    lines: &[LineOfTheConfiguration],
    segments: &BTreeMap<String, SegmentForLayout>,
    window_width: usize,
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
    // What:
    // `0` is the order given to the first configuration segment;
    // `usize` matches the `order` field of `ResolvedSegment`.
    // Why:
    // Every configuration slot gets a unique increasing order so the latest one can be removed first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let nextOrder: number = 0;
    // ```
    let mut next_order: usize = 0;
    // What:
    // `lines` is a borrowed slice of configuration lines, and `for line in lines`
    // visits each one without taking ownership from the caller.
    // Why:
    // Every configured line becomes one `ResolvedLine`, including a line whose segments have no value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of lines) { ... }
    // ```
    for line in lines {
        // What:
        // `resolve_side` returns a growable owned list of resolved start segments.
        // `&line.start` borrows the start names read-only, and `&mut next_order` lets the call advance the counter.
        // Why:
        // The start list is laid out from the left and is resolved before the end list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const start = resolveSide(line.start, segments, windowWidth, nextOrder);
        // ```
        let start: Vec<ResolvedSegment> =
            resolve_side(&line.start, segments, window_width, &mut next_order);
        // What:
        // `resolve_side` returns the owned list of resolved end segments.
        // Why:
        // The end list is laid out at the right edge after all start segments of its line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const end = resolveSide(line.end, segments, windowWidth, nextOrder);
        // ```
        let end: Vec<ResolvedSegment> =
            resolve_side(&line.end, segments, window_width, &mut next_order);
        // What:
        // `resolved.push(ResolvedLine { ... })` adds one owned line record to the result list.
        // Why:
        // The row builder later reads both sides of each configured line in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // resolved.push({ start, end });
        // ```
        resolved.push(ResolvedLine {
            start,
            end,
        });
    }
    // What:
    // `return resolved;` hands the owned list back explicitly as the clippy settings require.
    // Why:
    // The caller builds rows from this resolved configuration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return resolved;
}

/// What:
/// Resolves the names of one side of a line into segments that carry text and an order.
/// A name missing from `segments`,
/// a segment with no value,
/// and a segment that is empty after cutting all take no place in the result.
/// Why:
/// A segment with no value takes no room,
/// and a segment's text is cut to the window once before rows are built.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function resolveSide(names: string[], segments: Map<string, SegmentForLayout>, windowWidth: number, nextOrder: Box<number>): ResolvedSegment[] {
///   const resolved: ResolvedSegment[] = [];
///   for (const name of names) {
///     const order = nextOrder.value++;
///     const segment = segments.get(name);
///     if (segment?.text === undefined) continue;
///     if (stringWidth(segment.text) === 0) continue;
///     const text = cutSegment(segment.text, windowWidth, segment.cut);
///     if (stringWidth(text) === 0) continue;
///     resolved.push({ text, order });
///   }
///   return resolved;
/// }
/// ```
fn resolve_side(
    names: &[String],
    segments: &BTreeMap<String, SegmentForLayout>,
    window_width: usize,
    next_order: &mut usize,
) -> Vec<ResolvedSegment> {
    // What:
    // `Vec::new()` starts the owned list of resolved segments for this side.
    // Why:
    // Only segments with a value are added to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: ResolvedSegment[] = [];
    // ```
    let mut resolved: Vec<ResolvedSegment> = Vec::new();
    // What:
    // `names` is a borrowed slice of segment names, and the loop reads each name in order.
    // Why:
    // Configuration order decides which segment the reserved-row cut removes first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const name of names) { ... }
    // ```
    for name in names {
        // What:
        // `*next_order` reads the `usize` behind the borrowed `&mut usize`.
        // `order` holds a copy of that number for this configuration slot.
        // Why:
        // Every slot, even one without a value, advances the order so later slots stay later.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const order: number = nextOrder.value;
        // ```
        let order: usize = *next_order;
        // What:
        // `*next_order += 1` writes the next count behind the borrowed reference.
        // Why:
        // The next configuration slot gets a higher order than this one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // nextOrder.value += 1;
        // ```
        *next_order += 1;
        // What:
        // `segments.get(name)` returns `Option<&SegmentForLayout>`.
        // `let Some(segment) = ... else { continue; }` binds the found segment;
        // when it is `None`, the slot has no configured entry and is skipped.
        // Why:
        // A line may name a segment the caller gave no text for, and that segment takes no room.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const segment = segments.get(name);
        // if (segment === undefined) continue;
        // ```
        let Some(segment) = segments.get(name) else {
            continue;
        };
        // What:
        // `segment.text.as_deref()` borrows the owned text as a `&str` when it is present,
        // and gives `None` when the segment has no value.
        // `let Some(text) = ... else { continue; }` skips the `None` case.
        // Why:
        // A segment with no value shows nothing and takes no gap either.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const text = segment.text;
        // if (text === undefined) continue;
        // ```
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
        // `cut_segment` returns an owned `String` that fits `window_width`,
        // using `segment.cut` to choose which end to remove.
        // Why:
        // A segment wider than the window is cut before it is placed on any row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cutText: string = cutSegment(normalized, windowWidth, segment.cut);
        // ```
        let cut_text: String = cut_segment(&normalized, window_width, segment.cut);
        // What:
        // `visible_width(&cut_text) == 0` asks whether the cut left nothing visible,
        // as at a window width of zero.
        // Why:
        // A result with no columns takes no room and adds no empty row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (visibleWidth(cutText) === 0) continue;
        // ```
        if visible_width(&cut_text) == 0 {
            continue;
        }
        // What:
        // `resolved.push(ResolvedSegment { text, order })` adds an owned resolved segment to the list.
        // The `text` field takes the owned `String`, and `order` copies the slot's place.
        // Why:
        // The row builder places this text and the reserved-row cut reads its order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // resolved.push({ text: cutText, order });
        // ```
        resolved.push(ResolvedSegment {
            text: cut_text,
            order,
        });
    }
    // What:
    // `return resolved;` hands the owned list back to the caller explicitly.
    // Why:
    // The resolved line needs the list to build rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return resolved;
    // ```
    return resolved;
}

/// What:
/// Places one resolved line's active segments into rows of at most `window_width` columns.
/// Start segments fill from the left and wrap whole to a new row.
/// End segments sit at the right edge of the last row,
/// or on rows of their own at the right edge.
/// A line with no active segment returns no rows.
/// Why:
/// This turns one configuration line into the rows a shell paints.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layOutResolvedLine(line: ResolvedLine, activeOrders: Set<number>, windowWidth: number): string[] {
///   const start = line.start.filter((s) => activeOrders.has(s.order)).map((s) => s.text);
///   const end = line.end.filter((s) => activeOrders.has(s.order)).map((s) => s.text);
///   if (start.length === 0 && end.length === 0) return [];
///   let rows = wrapPieces(start, windowWidth);
///   if (end.length > 0) {
///     const endWidth = widthOfPieces(end);
///     const last = rows.at(-1);
///     if (last !== undefined && stringWidth(last) + gapWidth + endWidth <= windowWidth) {
///       const missing = windowWidth - stringWidth(last) - endWidth;
///       rows[rows.length - 1] = last + gap.repeat(missing) + end.join(gap);
///     } else {
///       for (const row of wrapPieces(end, windowWidth)) rows.push(rightAligned(row, windowWidth));
///     }
///   }
///   return rows;
/// }
/// ```
pub(crate) fn lay_out_resolved_line(
    line: &ResolvedLine,
    active_orders: &BTreeSet<usize>,
    window_width: usize,
) -> Vec<String> {
    // What:
    // `Vec<&str>` is a growable list of borrowed text slices;
    // its sibling `Vec<String>` would own copies of texts that the resolved line already owns.
    // `Vec::new()` starts the start-segment list empty.
    // Why:
    // The row builder only reads the active segments' text and does not need to own it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startPieces: string[] = [];
    // ```
    let mut start_pieces: Vec<&str> = Vec::new();
    // What:
    // The loop walks the line's owned start segments by borrowed reference.
    // Why:
    // Only the segments still active take room on this layout.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const segment of line.start) { ... }
    // ```
    for segment in &line.start {
        // What:
        // `active_orders.contains(&segment.order)` asks the ordered set whether this order is still active;
        // `&segment.order` borrows the field so the set can look it up without taking it.
        // Why:
        // The reserved-row cut removes the latest active segments and rebuilds the line.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!activeOrders.has(segment.order)) continue;
        // ```
        if !active_orders.contains(&segment.order) {
            continue;
        }
        // What:
        // `segment.text.as_str()` borrows the owned `String` as a `&str`.
        // `start_pieces.push(...)` adds that borrowed slice to the list.
        // Why:
        // The row builder needs the text of every active start segment in order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // startPieces.push(segment.text);
        // ```
        start_pieces.push(segment.text.as_str());
    }
    // What:
    // `Vec::new()` starts the borrowed end-segment list empty.
    // Why:
    // The end segments are placed together at the right edge of the last row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endPieces: string[] = [];
    // ```
    let mut end_pieces: Vec<&str> = Vec::new();
    // What:
    // The loop walks the line's owned end segments by borrowed reference.
    // Why:
    // Only active end segments take room in the right-hand group.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const segment of line.end) { ... }
    // ```
    for segment in &line.end {
        // What:
        // `active_orders.contains(&segment.order)` checks whether this end segment is active.
        // Why:
        // A segment removed by the reserved-row cut must not appear in the right group.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!activeOrders.has(segment.order)) continue;
        // ```
        if !active_orders.contains(&segment.order) {
            continue;
        }
        // What:
        // `segment.text.as_str()` borrows this end segment's owned text as a `&str`.
        // Why:
        // The right-aligned group is built from borrowed pieces without copying them yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // endPieces.push(segment.text);
        // ```
        end_pieces.push(segment.text.as_str());
    }
    // What:
    // `start_pieces.is_empty() && end_pieces.is_empty()` checks that the line has no active segment.
    // `return Vec::new();` builds an empty owned list of rows.
    // Why:
    // A segment with no value takes no room, so a line with none of them takes no row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startPieces.length === 0 && endPieces.length === 0) return [];
    // ```
    if start_pieces.is_empty() && end_pieces.is_empty() {
        return Vec::new();
    }
    // What:
    // `wrap_pieces(&start_pieces, window_width)` builds the left-aligned start rows as owned texts.
    // Why:
    // The start segments fill the rows from the left in their configuration order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rows: string[] = wrapPieces(startPieces, windowWidth);
    // ```
    let mut rows: Vec<String> = wrap_pieces(&start_pieces, window_width);
    // What:
    // `end_pieces.is_empty()` asks whether this line has no active end segment.
    // Why:
    // A line with no end group keeps its start rows untouched.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (endPieces.length > 0) { ... }
    // ```
    if !end_pieces.is_empty() {
        // What:
        // `width_of_pieces(&end_pieces)` returns the width of the end group with its gaps.
        // Why:
        // Whether the group fits the last row depends on its width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const endWidth: number = widthOfPieces(endPieces);
        // ```
        let end_width: usize = width_of_pieces(&end_pieces);
        // What:
        // `if let Some(last) = rows.last_mut() && ...` is a let-chain:
        // `rows.last_mut()` gives `Option<&mut String>`, the last row as a mutable loan;
        // `Some(last)` binds it;
        // and `visible_width(last) + visible_width(SEGMENT_GAP) + end_width <= window_width`
        // checks that the gap and the end group still fit that row.
        // Why:
        // The end group joins the last start row when the row exists and has room,
        // and otherwise gets rows of its own at the right edge.
        // Choice where the design is open:
        // the gap between the start content and the end group is the same one-column gap,
        // and an end group wider than the window flows whole segments onto right-aligned rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (rows.length > 0 && visibleWidth(rows[rows.length - 1]) + gapWidth + endWidth <= windowWidth) { ... }
        // ```
        if let Some(last) = rows.last_mut()
            && visible_width(last) + visible_width(SEGMENT_GAP) + end_width <= window_width
        {
            // What:
            // `window_width - visible_width(last) - end_width` is the number of columns between
            // the end of the last row's start content and the start of the right group.
            // Why:
            // Filling that space with the gap puts the end group against the right edge.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const missing: number = windowWidth - visibleWidth(last) - endWidth;
            // ```
            let missing: usize = window_width - visible_width(last) - end_width;
            // What:
            // `0..missing` is a half-open range of that many counts;
            // `for _ in 0..missing` repeats the block and discards each count.
            // Why:
            // Each repetition adds one gap's worth of columns between the two groups.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (let i = 0; i < missing; i += gapWidth) last += SEGMENT_GAP;
            // ```
            for _ in 0..missing {
                // What:
                // `last.push_str(SEGMENT_GAP)` appends the borrowed gap text to the owned row.
                // Why:
                // This adds the columns that separate the start and end groups.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // last += SEGMENT_GAP;
                // ```
                last.push_str(SEGMENT_GAP);
            }
            // What:
            // `append_pieces(last, &end_pieces)` writes the end group into the borrowed row.
            // Why:
            // The end segments now stand at the row's right edge in their order.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // last += endPieces.join(SEGMENT_GAP);
            // ```
            append_pieces(last, &end_pieces);
        } else {
            // What:
            // `wrap_pieces(&end_pieces, window_width)` builds the end group's rows
            // as owned texts without right alignment.
            // Why:
            // An end group wider than the last row flows whole segments onto rows of its own.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const endRows: string[] = wrapPieces(endPieces, windowWidth);
            // ```
            let end_rows: Vec<String> = wrap_pieces(&end_pieces, window_width);
            // What:
            // The loop walks each owned end row.
            // Why:
            // Each row of the right-hand group must be padded on its left to reach the right edge.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const endRow of endRows) rows.push(rightAligned(endRow, windowWidth));
            // ```
            for end_row in end_rows {
                // What:
                // `right_aligned(&end_row, window_width)` returns an owned row
                // padded on its left to end at the window's right edge.
                // `rows.push(...)` adds that owned row after the start rows.
                // Why:
                // The end group stands at the right edge of each row of its own.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // rows.push(rightAligned(endRow, windowWidth));
                // ```
                rows.push(right_aligned(&end_row, window_width));
            }
        }
    }
    // What:
    // `return rows;` hands the owned rows of this line back explicitly.
    // Why:
    // The caller appends these rows after the rows of earlier lines.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
    return rows;
}

/// What:
/// Packs whole pieces into rows of at most `window_width` columns,
/// with `SEGMENT_GAP` between two pieces on the same row.
/// A piece that does not fit the current row starts a new row.
/// Why:
/// Neither a start group nor an end group splits a segment across rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function wrapPieces(pieces: string[], windowWidth: number): string[] {
///   const rows: string[] = [];
///   if (pieces.length === 0) return rows;
///   let current = '';
///   let currentWidth = 0;
///   for (const piece of pieces) {
///     const pieceWidth = stringWidth(piece);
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
    // Each row is returned as owned text for the shell to print.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: string[] = [];
    // ```
    let mut rows: Vec<String> = Vec::new();
    // What:
    // `pieces.is_empty()` asks whether the borrowed slice holds no piece.
    // Why:
    // An empty group makes no rows, so the loop can assume at least one piece starts a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pieces.length === 0) return rows;
    // ```
    if pieces.is_empty() {
        return rows;
    }
    // What:
    // `String::new()` starts the row being built as an owned empty text.
    // Why:
    // Pieces are appended to it until the next piece does not fit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let current: string = '';
    // ```
    let mut current: String = String::new();
    // What:
    // `0` is the width of the empty row before any piece is added.
    // Why:
    // The width is checked against the window before a piece joins the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let currentWidth: number = 0;
    // ```
    let mut current_width: usize = 0;
    // What:
    // The loop walks the borrowed pieces in order.
    // Why:
    // Pieces keep their configuration order when they wrap to another row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const piece of pieces) { ... }
    // ```
    for piece in pieces {
        // What:
        // `visible_width(piece)` counts this borrowed piece's screen columns.
        // Why:
        // Whether the piece joins the current row depends on its own width.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pieceWidth: number = visibleWidth(piece);
        // ```
        let piece_width: usize = visible_width(piece);
        // What:
        // `current.is_empty()` asks whether the row being built holds no text yet.
        // Why:
        // A piece that starts a row takes it even when it fills the whole window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (current === '') { ... }
        // ```
        if current.is_empty() {
            // What:
            // `current.push_str(piece)` copies the borrowed piece into the owned row.
            // Why:
            // The first piece begins the row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // current += piece;
            // ```
            current.push_str(piece);
            // What:
            // `current_width = piece_width` records the columns the row now holds.
            // Why:
            // The next piece is measured against the remaining window width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // currentWidth = pieceWidth;
            // ```
            current_width = piece_width;
            // What:
            // `continue` jumps to the next iteration of the loop.
            // Why:
            // This piece is already placed, so the fit check below must not run for it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:
        // `current_width + visible_width(SEGMENT_GAP) + piece_width <= window_width`
        // adds the current row, the one-column gap and the next piece and compares with the window.
        // Why:
        // A piece joins the row only when the gap and the whole piece fit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (currentWidth + stringWidth(SEGMENT_GAP) + pieceWidth <= windowWidth) { ... }
        // ```
        if current_width + visible_width(SEGMENT_GAP) + piece_width <= window_width {
            // What:
            // `current.push_str(SEGMENT_GAP)` adds the space between the two pieces.
            // Why:
            // Segments on one row are separated by one column.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // current += SEGMENT_GAP;
            // ```
            current.push_str(SEGMENT_GAP);
            // What:
            // `current.push_str(piece)` adds the next whole piece to the row.
            // Why:
            // The piece fits here, so it does not move to a new row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // current += piece;
            // ```
            current.push_str(piece);
            // What:
            // `current_width += visible_width(SEGMENT_GAP) + piece_width` adds the gap and the piece's columns.
            // Why:
            // The next piece must be measured against the row's new width.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // currentWidth += stringWidth(SEGMENT_GAP) + pieceWidth;
            // ```
            current_width += visible_width(SEGMENT_GAP) + piece_width;
            // What:
            // `continue` moves to the next piece.
            // Why:
            // This piece has already been appended and needs no new row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // continue;
            // ```
            continue;
        }
        // What:
        // `std::mem::take(&mut current)` moves the finished owned row out and leaves
        // an empty owned `String` in its place;
        // `&mut current` lends the variable to `take` so it can be replaced.
        // Why:
        // The finished row goes into the row list while the next row starts empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const finished = current;
        // current = '';
        // ```
        let finished: String = std::mem::take(&mut current);
        // What:
        // `rows.push(finished)` adds the finished owned row to the list.
        // Why:
        // The row is complete and will be returned with the others.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push(finished);
        // ```
        rows.push(finished);
        // What:
        // `current.push_str(piece)` starts the new row with this piece.
        // Why:
        // The piece did not fit the old row and begins the next one from its left edge.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // current += piece;
        // ```
        current.push_str(piece);
        // What:
        // `current_width = piece_width` records the new row's columns.
        // Why:
        // The next piece needs the row's updated width to decide whether it joins.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // currentWidth = pieceWidth;
        // ```
        current_width = piece_width;
    }
    // What:
    // `rows.push(current)` moves the last owned row into the list.
    // Why:
    // The empty-slice return at the top guarantees at least one piece reached the row,
    // so the final row is never empty and always belongs in the returned list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rows.push(current);
    // ```
    rows.push(current);
    // What:
    // `return rows;` hands the owned rows back explicitly.
    // Why:
    // The caller places these rows or pads them to the right edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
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
    // What:
    // `0` is the width of an empty group.
    // Why:
    // Each piece and each gap between pieces adds its columns to it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let total: number = 0;
    // ```
    let mut total: usize = 0;
    // What:
    // `enumerate()` pairs each borrowed piece with its zero-based position.
    // Why:
    // The first piece has no gap before it, while every later piece follows one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [place, piece] of pieces.entries()) { ... }
    // ```
    for (place, piece) in pieces.iter().enumerate() {
        // What:
        // `place > 0` asks whether a piece stands before this one.
        // Why:
        // Only pieces after the first have a gap before them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (place > 0) total += stringWidth(SEGMENT_GAP);
        // ```
        if place > 0 {
            // What:
            // `total += visible_width(SEGMENT_GAP)` adds the gap's columns.
            // Why:
            // The group's width includes the space between two pieces.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // total += stringWidth(SEGMENT_GAP);
            // ```
            total += visible_width(SEGMENT_GAP);
        }
        // What:
        // `total += visible_width(piece)` adds this borrowed piece's screen columns.
        // Why:
        // The group's width is the sum of every piece and gap.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // total += stringWidth(piece);
        // ```
        total += visible_width(piece);
    }
    // What:
    // `return total;` hands the count back explicitly.
    // Why:
    // The caller compares it with the free width of the last row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return total;
    // ```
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
    // What:
    // `enumerate()` pairs each borrowed piece with its position in the group.
    // Why:
    // The first piece follows the existing padding, and later pieces follow a gap.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const [place, piece] of pieces.entries()) { ... }
    // ```
    for (place, piece) in pieces.iter().enumerate() {
        // What:
        // `place > 0` asks whether this piece is not the first one.
        // Why:
        // Only later pieces need a gap before them.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (place > 0) row += SEGMENT_GAP;
        // ```
        if place > 0 {
            // What:
            // `row.push_str(SEGMENT_GAP)` appends the gap to the borrowed mutable row.
            // Why:
            // This separates the two end pieces by one column.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // row += SEGMENT_GAP;
            // ```
            row.push_str(SEGMENT_GAP);
        }
        // What:
        // `row.push_str(piece)` appends this borrowed piece to the row.
        // Why:
        // The end group's text now stands in the row in its order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // row += piece;
        // ```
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
    // `visible_width(row)` counts the borrowed row's screen columns, and
    // `window_width.saturating_sub(...)` subtracts them without going below zero.
    // Why:
    // The difference is the number of blank columns to put before the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const padding: number = Math.max(0, windowWidth - visibleWidth(row));
    // ```
    let padding: usize = window_width.saturating_sub(visible_width(row));
    // What:
    // `String::new()` starts the padded row as an owned empty text.
    // Why:
    // The padding is added first, followed by the borrowed row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let aligned: string = '';
    // ```
    let mut aligned: String = String::new();
    // What:
    // `0..padding` counts the blank columns to add, and `_` discards each count.
    // Why:
    // Each turn adds one gap's worth of columns before the row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let i = 0; i < padding; i += 1) aligned += SEGMENT_GAP;
    // ```
    for _ in 0..padding {
        // What:
        // `aligned.push_str(SEGMENT_GAP)` appends one borrowed blank column.
        // Why:
        // The repeated gap fills the space to the left of the row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // aligned += SEGMENT_GAP;
        // ```
        aligned.push_str(SEGMENT_GAP);
    }
    // What:
    // `aligned.push_str(row)` appends the borrowed row after the padding.
    // Why:
    // The row's text then ends at the window's right edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // aligned += row;
    // ```
    aligned.push_str(row);
    // What:
    // `return aligned;` hands the owned padded row back explicitly.
    // Why:
    // The caller places it among the line's rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return aligned;
    // ```
    return aligned;
}

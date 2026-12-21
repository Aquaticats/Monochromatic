//! What:
//! Lays out every configured line and cuts the result to a reserved row count.
//! Why:
//! This is the one entry point a prompt renderer calls:
//! it gives rows that fit the window,
//! at most the reserved count,
//! and reports how many would fit.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function layOutLines(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>, windowWidth: number, reservedRows?: number): LaidOutLines;
//! ```

/// Import the ordered map of segment names and active segment orders.
/// What:
/// `BTreeMap` is a sorted map from keys to values;
/// its unordered sibling is `HashMap`,
/// and the borrowed slice of pairs is `&[(K, V)]`.
/// `BTreeSet` is a sorted set of unique keys;
/// its siblings are `HashSet` and the borrowed slice `&[T]`.
/// Why:
/// Segment text is looked up by name in a `BTreeMap`,
/// and the active configuration orders are kept in a `BTreeSet` so the latest is last.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const activeOrders: Set<number> = new Set();
/// const segments: Map<string, SegmentForLayout> = new Map();
/// ```
use std::collections::{
    BTreeMap,
    BTreeSet,
};

/// Import the function that marks a cut row with the mark.
/// What:
/// `mark_row_cut` returns an owned row ending with `…`,
/// trimming the row only if the mark does not fit.
/// Why:
/// The last reserved row is cut with this mark when segments had to be dropped.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { markRowCut } from './cutting_a_segment.ts';
/// ```
use crate::laying_out_the_lines::cutting_a_segment::mark_row_cut;

/// Import the function that lays out one resolved line.
/// What:
/// `lay_out_resolved_line` returns the owned rows of one line for the active segments.
/// Why:
/// The orchestrator builds every resolved line into rows through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { layOutResolvedLine } from './laying_out_a_line.ts';
/// ```
use crate::laying_out_the_lines::laying_out_a_line::lay_out_resolved_line;

/// Import the resolved line type.
/// What:
/// `ResolvedLine` holds one configured line's resolved start and end segments.
/// Why:
/// The orchestrator builds every resolved line into rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { ResolvedLine } from './laying_out_a_line.ts';
/// ```
use crate::laying_out_the_lines::laying_out_a_line::ResolvedLine;

/// Import the name-to-text resolver.
/// What:
/// `resolve_lines` turns configuration names into resolved segments with final texts and orders.
/// Why:
/// The layout resolves the configuration once before building or cutting rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { resolveLines } from './laying_out_a_line.ts';
/// ```
use crate::laying_out_the_lines::laying_out_a_line::resolve_lines;

/// Import the layout answer type.
/// What:
/// `LaidOutLines` carries the returned rows and the count of rows the layout needed.
/// Why:
/// The public entry point returns this answer to its caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { LaidOutLines } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::LaidOutLines;

/// Import the configuration line type.
/// What:
/// `LineOfTheConfiguration` names each configured line's start and end segments.
/// Why:
/// The public layout entry point accepts these lines from the caller.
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
/// The public layout entry point looks up configured segment names in a map of these settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SegmentForLayout } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::SegmentForLayout;

/// What:
/// Lays out the configured lines into rows that fit `window_width`,
/// cutting the result to `reserved_rows` when that count is given.
/// A segment with no value takes no room;
/// one segment wider than the window is cut with `…` at the end its `CutEnd` names;
/// start segments wrap whole onto new rows with a one-column gap;
/// end segments sit at the right edge of the last row or on rows of their own there.
/// When the layout needs more rows than reserved,
/// the segments latest in configuration order are dropped first,
/// and the last returned row is marked with `…`.
/// Why:
/// A prompt renderer needs rows that never exceed the window or the shell's reserved rows,
/// and the state file needs the larger row count for the next prompt in this folder.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layOutLines(
///   lines: LineOfTheConfiguration[],
///   segments: Map<string, SegmentForLayout>,
///   windowWidth: number,
///   reservedRows?: number,
/// ): LaidOutLines {
///   const resolved = resolveLines(lines, segments, windowWidth);
///   const active = new Set<number>(allResolvedOrders(resolved));
///   let rows = layOutAll(resolved, active, windowWidth);
///   const neededRows = rows.length;
///   if (reservedRows !== undefined && rows.length > reservedRows) {
///     while (rows.length > reservedRows) {
///       const last = [...active].at(-1);
///       if (last === undefined) break;
///       active.delete(last);
///       rows = layOutAll(resolved, active, windowWidth);
///     }
///     const lastRow = rows.at(-1);
///     if (lastRow !== undefined) rows[rows.length - 1] = markRowCut(lastRow, windowWidth);
///   }
///   return { rows, neededRows };
/// }
/// ```
pub fn lay_out_lines(
    lines: &[LineOfTheConfiguration],
    segments: &BTreeMap<String, SegmentForLayout>,
    window_width: usize,
    reserved_rows: Option<usize>,
) -> LaidOutLines {
    // What:
    // `resolve_lines` returns an owned list of lines whose segments carry cut text and orders.
    // The borrowed `lines`, `segments` and the copied `window_width` are what it reads.
    // Why:
    // Names are looked up and wide segments are cut once before any rows are built.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolved: ResolvedLine[] = resolveLines(lines, segments, windowWidth);
    // ```
    let resolved: Vec<ResolvedLine> = resolve_lines(lines, segments, window_width);
    // What:
    // `BTreeSet::new()` starts an empty ordered set of active orders.
    // Why:
    // Every resolved segment starts active, and the reserved-row cut removes orders from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const activeOrders: Set<number> = new Set();
    // ```
    let mut active_orders: BTreeSet<usize> = BTreeSet::new();
    // What:
    // The loop walks each resolved line to collect its segments' orders.
    // Why:
    // A fresh layout starts with every segment that has a value active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of resolved) { ... }
    // ```
    for line in &resolved {
        // What:
        // The loop walks the line's borrowed start segments.
        // Why:
        // Every start segment's order belongs in the active set.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const segment of line.start) activeOrders.add(segment.order);
        // ```
        for segment in &line.start {
            // What:
            // `active_orders.insert(segment.order)` adds the copied order to the ordered set.
            // Why:
            // The reserved-row cut will delete the largest order first.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // activeOrders.add(segment.order);
            // ```
            active_orders.insert(segment.order);
        }
        // What:
        // The loop walks the line's borrowed end segments.
        // Why:
        // End segments are part of the configuration order too and can be removed first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const segment of line.end) activeOrders.add(segment.order);
        // ```
        for segment in &line.end {
            // What:
            // `active_orders.insert(segment.order)` adds the copied end segment's order.
            // Why:
            // An active end segment must appear in the right-aligned group.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // activeOrders.add(segment.order);
            // ```
            active_orders.insert(segment.order);
        }
    }
    // What:
    // `lay_out_all` returns the owned rows of every resolved line at the active orders.
    // Why:
    // The first layout gives the full row count and the rows when everything fits.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let rows: string[] = layOutAll(resolved, activeOrders, windowWidth);
    // ```
    let mut rows: Vec<String> = lay_out_all(&resolved, &active_orders, window_width);
    // What:
    // `rows.len()` counts the rows this full layout took;
    // `needed_rows` keeps that count for the answer.
    // Why:
    // The state file records how many rows the layout would have needed even when rows are cut.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const neededRows: number = rows.length;
    // ```
    let needed_rows: usize = rows.len();
    // What:
    // `if let Some(limit) = reserved_rows` binds the given reserved count and skips the block when none was given;
    // `&& rows.len() > limit` enters only when the full layout needs more rows than that count.
    // Why:
    // A shell with reserved rows paints no more than them, while a shell without a limit keeps every row.
    // Choice where the design is open:
    // a layout cut to reserved rows drops whole segments latest in configuration order
    // until the row count fits,
    // then marks the last remaining row with `…`,
    // shortening that row's own end only when the mark does not fit after it;
    // a reserved count of zero returns no rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reservedRows !== undefined && rows.length > reservedRows) { ... }
    // ```
    if let Some(limit) = reserved_rows
        && rows.len() > limit
    {
        // What:
        // `active_orders.iter().copied().collect()` copies every active order into an owned `Vec<usize>`,
        // so the loop can borrow `active_orders` while removing an order from it.
        // Why:
        // Each turn removes one active segment and rebuilds until the rows fit.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const removableOrders: number[] = [...activeOrders];
        // ```
        let removable_orders: Vec<usize> = active_orders.iter().copied().collect();
        // What:
        // `.iter().rev()` walks the copied orders from the largest to the smallest;
        // `order` borrows each `usize` from that list.
        // Why:
        // The segment latest in the configuration's order goes first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const order of removableOrders.slice().reverse()) { ... }
        // ```
        for order in removable_orders.iter().rev() {
            // What:
            // `rows.len() <= limit` asks whether the rebuilt layout now fits the reserved count.
            // Why:
            // The loop stops removing segments as soon as the layout fits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (rows.length <= limit) break;
            // ```
            if rows.len() <= limit {
                break;
            }
            // What:
            // `active_orders.remove(order)` deletes that borrowed order from the ordered set.
            // Why:
            // The removed segment must no longer take room in the rebuilt layout.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // activeOrders.delete(order);
            // ```
            active_orders.remove(order);
            // What:
            // `lay_out_all` returns the owned rows built from the remaining active segments.
            // `rows = ...` replaces the previous rows with the rebuilt ones.
            // Why:
            // Dropping a segment can change where the other segments wrap and where the end group sits.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rows = layOutAll(resolved, activeOrders, windowWidth);
            // ```
            rows = lay_out_all(&resolved, &active_orders, window_width);
        }
        // What:
        // `rows.last_mut()` gives `Option<&mut String>`, a mutable loan of the last returned row.
        // `if let Some(last_row) = ...` runs only when at least one row remains.
        // Why:
        // The last returned row is marked with `…` to show that segments were left out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lastRow = rows.at(-1);
        // if (lastRow !== undefined) rows[rows.length - 1] = markRowCut(lastRow, windowWidth);
        // ```
        if let Some(last_row) = rows.last_mut() {
            // What:
            // `mark_row_cut` returns an owned marked row;
            // `last_row.as_str()` lends the row's text to it without moving the row.
            // Why:
            // The new marked text replaces the old last row in the returned list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // *lastRow = markRowCut(lastRow, windowWidth);
            // ```
            let marked: String = mark_row_cut(last_row.as_str(), window_width);
            // What:
            // `*last_row = marked` writes the owned marked text back through the mutable loan.
            // Why:
            // The caller sees the cut mark on the row that fits the reserved count.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // rows[rows.length - 1] = marked;
            // ```
            *last_row = marked;
        }
    }
    // What:
    // `return LaidOutLines { rows, needed_rows };` builds the answer record from the owned rows
    // and the copied row count, and returns it explicitly as the clippy settings require.
    // Why:
    // The caller reads both the rows to show and the count the next prompt should reserve.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { rows, neededRows };
    // ```
    return LaidOutLines {
        rows,
        needed_rows,
    };
}

/// What:
/// Builds the rows of every resolved line with the given active orders.
/// Why:
/// Both the full layout and every reserved-row rebuild place the lines the same way.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layOutAll(resolved: ResolvedLine[], activeOrders: Set<number>, windowWidth: number): string[] {
///   const rows: string[] = [];
///   for (const line of resolved) rows.push(...layOutResolvedLine(line, activeOrders, windowWidth));
///   return rows;
/// }
/// ```
fn lay_out_all(
    resolved: &[ResolvedLine],
    active_orders: &BTreeSet<usize>,
    window_width: usize,
) -> Vec<String> {
    // What:
    // `Vec::new()` starts the owned list of rows for all lines.
    // Why:
    // Each line's rows are appended to it in configuration order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: string[] = [];
    // ```
    let mut rows: Vec<String> = Vec::new();
    // What:
    // The loop walks the borrowed resolved lines in order.
    // Why:
    // Later lines appear below earlier lines in the prompt.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const line of resolved) { ... }
    // ```
    for line in resolved {
        // What:
        // `lay_out_resolved_line` returns the owned rows of one line.
        // Why:
        // The orchestrator appends these rows to the full list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const lineRows: string[] = layOutResolvedLine(line, activeOrders, windowWidth);
        // ```
        let line_rows: Vec<String> = lay_out_resolved_line(line, active_orders, window_width);
        // What:
        // `rows.extend(line_rows)` moves every owned row of the line into the full list.
        // Why:
        // The returned list holds all lines' rows in configuration order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rows.push(...lineRows);
        // ```
        rows.extend(line_rows);
    }
    // What:
    // `return rows;` hands the owned list back explicitly.
    // Why:
    // The caller either returns it or rebuilds after removing a segment.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows;
    // ```
    return rows;
}

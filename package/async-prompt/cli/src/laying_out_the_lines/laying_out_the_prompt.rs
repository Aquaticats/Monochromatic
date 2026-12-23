//! What:
//! Lays out every configured line into rows without cutting any of them,
//! and pads with blank rows above the content when the shell reserved more rows.
//! Why:
//! This is the one entry point a prompt renderer calls:
//! it gives every row the window needs,
//! with segments that are too wide wrapped instead of hidden,
//! and reports how many rows it produced.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! function layOutLines(lines: LineOfTheConfiguration[], segments: Map<string, SegmentForLayout>, windowWidth: number, reservedRows?: number): LaidOutLines;
//! ```

/// Import the ordered map of segment names.
/// What:
/// `BTreeMap` is a sorted map from keys to values;
/// its unordered sibling is `HashMap`,
/// and the borrowed slice of pairs is `&[(K, V)]`.
/// Why:
/// Segment text is looked up by name in a `BTreeMap`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const segments: Map<string, SegmentForLayout> = new Map();
/// ```
use std::collections::BTreeMap;

/// Import the function that lays out one resolved line.
/// What:
/// `lay_out_resolved_line` returns the owned rows of one line.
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
/// `ResolvedLine` holds one configured line's resolved start and end texts.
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
/// `resolve_lines` turns configuration names into resolved segments with final texts.
/// Why:
/// The layout resolves the configuration once before building rows.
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
/// `SegmentForLayout` holds one segment's styled text.
/// Why:
/// The public layout entry point looks up configured segment names in a map of these settings.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { SegmentForLayout } from './what_the_layout_takes_and_gives.ts';
/// ```
use crate::laying_out_the_lines::what_the_layout_takes_and_gives::SegmentForLayout;

/// What:
/// Lays out the configured lines into rows that fit `window_width`.
/// A segment with no value takes no room;
/// start segments wrap whole onto new rows with a one-column gap;
/// a segment wider than the window wraps across rows at its edge without splitting a character or style;
/// end segments sit at the right edge of the last row or on rows of their own there.
/// No row is ever cut with `…` and no segment is dropped;
/// when `reserved_rows` is larger than the content,
/// blank rows stand above the content to reserve the count.
/// Why:
/// The owner ruled that a narrow window never hides information:
/// the layout returns every row so a shell can redraw a grown prompt and the worker can insert missing rows.
/// Remembered rows are reserved above the content so late results fill reserved rows instead of inserting them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layOutLines(
///   lines: LineOfTheConfiguration[],
///   segments: Map<string, SegmentForLayout>,
///   windowWidth: number,
///   reservedRows?: number,
/// ): LaidOutLines {
///   if (windowWidth === 0) return { rows: [], neededRows: 0 };
///   const resolved = resolveLines(lines, segments);
///   let rows = layOutAll(resolved, windowWidth);
///   const neededRows = rows.length;
///   if (reservedRows !== undefined && rows.length < reservedRows) {
///     rows = [...Array(reservedRows - rows.length).fill(''), ...rows];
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
    // `window_width == 0` means no column can hold any character, so the layout returns no rows.
    // Why:
    // A zero-column window has no row to paint and nothing can fit without splitting a character.
    if window_width == 0 {
        // `Vec::new()` starts the empty owned row list returned for a zero-column window.
        return LaidOutLines {
            rows: Vec::new(),
            needed_rows: 0,
        };
    }
    // What:
    // `resolve_lines(lines, segments)` returns an owned list of lines with their segment texts.
    // Why:
    // Names are looked up once before any rows are built.
    let resolved: Vec<ResolvedLine> = resolve_lines(lines, segments);
    // What:
    // `lay_out_all(&resolved, window_width)` builds the owned rows of every resolved line.
    // Why:
    // Every configured line contributes its rows in configuration order.
    let mut rows: Vec<String> = lay_out_all(&resolved, window_width);
    // What:
    // `needed_rows` is the count of content rows before any blank reserved rows are added.
    // `usize` is the row count type the layout and state map use (siblings: `u32`, `u64`).
    // Why:
    // The state file records what the prompt actually needed, not the blank rows it inherited.
    let needed_rows: usize = rows.len();
    // What:
    // `if let Some(reserved) = reserved_rows && rows.len() < reserved` runs only when a shell
    // remembered more rows than this layout's content takes, and `reserved - rows.len()` is the shortfall.
    // Why:
    // Blank rows above the content make the prompt occupy the rows the shell reserved.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (reservedRows !== undefined && rows.length < reservedRows) { ... }
    // ```
    if let Some(reserved) = reserved_rows
        && rows.len() < reserved
    {
        // What:
        // `reserved - rows.len()` counts the blank rows to add above the content.
        // `usize` is the row and column count type here (siblings: `u32`, `u64`).
        // Why:
        // Each blank row takes one of the reserved rows the content does not fill.
        let blank_row_count: usize = reserved - rows.len();
        // What:
        // `Vec::with_capacity(reserved)` starts an owned row list with room for every reserved row.
        // `String::new()` builds each empty blank row, and `extend(rows)` moves the content rows after them.
        // Why:
        // Building the padded list once avoids moving rows for each blank row added.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const padded: string[] = [];
        // for (let i = 0; i < blankRowCount; i++) padded.push('');
        // padded.push(...rows);
        // rows = padded;
        // ```
        let mut padded: Vec<String> = Vec::with_capacity(reserved);
        // `for _ in 0..blank_row_count` adds one empty row per reserved row the content leaves free.
        for _ in 0..blank_row_count {
            // `String::new()` starts one empty owned blank row.
            padded.push(String::new());
        }
        // `padded.extend(rows)` moves every content row after the blank rows.
        padded.extend(rows);
        // `rows = padded` replaces the content-only rows with the reserved row list.
        rows = padded;
    }
    // `return LaidOutLines { rows, needed_rows };` builds the answer record and returns it explicitly.
    return LaidOutLines {
        rows,
        needed_rows,
    };
}

/// What:
/// Builds the rows of every resolved line in configuration order.
/// Why:
/// The entry point lays out each line the same way and concatenates their rows.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function layOutAll(resolved: ResolvedLine[], windowWidth: number): string[] {
///   const rows: string[] = [];
///   for (const line of resolved) rows.push(...layOutResolvedLine(line, windowWidth));
///   return rows;
/// }
/// ```
fn lay_out_all(
    resolved: &[ResolvedLine],
    window_width: usize,
) -> Vec<String> {
    // `Vec::new()` starts the owned list of rows for all lines.
    let mut rows: Vec<String> = Vec::new();
    // `for line in resolved` walks the borrowed resolved lines in configuration order.
    for line in resolved {
        // What:
        // `lay_out_resolved_line(line, window_width)` returns the owned rows of one line.
        // Why:
        // The orchestrator appends these rows to the full list.
        let line_rows: Vec<String> = lay_out_resolved_line(line, window_width);
        // `rows.extend(line_rows)` moves every owned row of the line into the full list.
        rows.extend(line_rows);
    }
    // `return rows;` hands the owned list back explicitly.
    return rows;
}

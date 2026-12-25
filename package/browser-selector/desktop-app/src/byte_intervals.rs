//! Adds and subtracts byte intervals for the file page keeper.
//!
//! Intervals are pairs of a start and an end byte offset,
//! kept sorted and non-overlapping so one can be merged into or subtracted from another.

/// What:
///     Adds a byte interval to sorted non-overlapping intervals,
///     merging any it touches or overlaps.
///     `intervals` is lent to change;
///     `start` and `end` are the new interval's ends.
/// Why:
///     The held ranges of one file stay sorted and disjoint so subtracting them is simple.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function addInterval(intervals: [number, number][], start: number, end: number): void;
/// ```
pub(crate) fn add_interval(
    intervals: &mut Vec<(u64, u64)>,
    start: u64,
    end: u64,
) {
    // What:     `let mut merged_start = start; let mut merged_end = end;` are the interval being inserted;
    //           `let mut kept: Vec<(u64, u64)> = Vec::new();` holds intervals that do not touch it.
    // Why:      An interval may bridge several existing ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let mergedStart = start; let mergedEnd = end; const kept = [];
    // ```
    let mut merged_start = start;
    let mut merged_end = end;
    let mut kept: Vec<(u64, u64)> = Vec::new();
    // `for &(held_start, held_end) in intervals.iter()` visits the existing intervals.
    for &(held_start, held_end) in intervals.iter() {
        // What:     `if held_end < merged_start || held_start > merged_end` keeps an interval that is wholly
        //           before or after the new one; otherwise it touches, so the new one is widened to cover both.
        // Why:      Touching intervals merge into one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (heldEnd < mergedStart || heldStart > mergedEnd) kept.push([heldStart, heldEnd]);
        // else { mergedStart = Math.min(mergedStart, heldStart); mergedEnd = Math.max(mergedEnd, heldEnd); }
        // ```
        if held_end < merged_start || held_start > merged_end {
            kept.push((held_start, held_end));
        } else {
            merged_start = std::cmp::min(merged_start, held_start);
            merged_end = std::cmp::max(merged_end, held_end);
        }
    }
    // What:     `kept.push((merged_start, merged_end)); kept.sort_unstable();` adds the merged interval and sorts
    //           the list; `*intervals = kept;` replaces the old list.
    // Why:      Later subtractions expect sorted intervals.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // kept.push([mergedStart, mergedEnd]); kept.sort((a, b) => a[0] - b[0]); intervals.splice(0, intervals.length, ...kept);
    // ```
    kept.push((merged_start, merged_end));
    kept.sort_unstable();
    *intervals = kept;
}

/// What:
///     Answers the parts of `start..end` that `held` does not cover.
///     `held` is a sorted list of intervals and `start` and `end` are the queried interval's ends.
///     Answers pairs of an unheld part's start and end.
/// Why:
///     Only file pages no helper holds yet are asked for again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function subtractIntervals(held: [number, number][], start: number, end: number): [number, number][];
/// ```
pub(crate) fn subtract_intervals(
    held: &[(u64, u64)],
    start: u64,
    end: u64,
) -> Vec<(u64, u64)> {
    // What:     `let mut parts = Vec::new();` holds the unheld parts; `let mut cursor = start;` is where the
    //           next part would begin.
    // Why:      The held intervals are walked in order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const parts = []; let cursor = start;
    // ```
    let mut parts = Vec::new();
    let mut cursor = start;
    // `for &(held_start, held_end) in held` visits each held interval.
    for &(held_start, held_end) in held {
        // `if held_end <= cursor { continue; }` skips an interval that ends before the cursor.
        if held_end <= cursor {
            continue;
        }
        // `if held_start >= end { break; }` stops at an interval past the queried one.
        if held_start >= end {
            break;
        }
        // What:     `if held_start > cursor` records the gap before the held interval, ending at the interval's
        //           start or the queried end, whichever is earlier; then the cursor moves past the held interval
        //           or to the queried end.
        // Why:      What lies between held intervals is what helpers do not hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (heldStart > cursor) parts.push([cursor, Math.min(heldStart, end)]);
        // cursor = Math.max(cursor, Math.min(heldEnd, end));
        // ```
        if held_start > cursor {
            parts.push((cursor, std::cmp::min(held_start, end)));
        }
        cursor = std::cmp::max(cursor, std::cmp::min(held_end, end));
        // `if cursor >= end { break; }` stops when the queried interval is covered.
        if cursor >= end {
            break;
        }
    }
    // `if cursor < end` records the last gap.
    if cursor < end {
        parts.push((cursor, end));
    }
    return parts;
}

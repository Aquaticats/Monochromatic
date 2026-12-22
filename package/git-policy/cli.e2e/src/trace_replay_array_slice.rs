//! What:
//!  JavaScript array slice index rules shared by the trace replay planners.
//! Why:
//!  Both content editing and trace window selection call TypeScript's `Array.prototype.slice`
//!  with integer and negative or fractional arguments,
//!  which truncates toward zero and counts negative indices from the end.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // Array.prototype.slice(start, end) index clamping
//! ```

/// Import the range type both indices form.
/// What:
///     `Range<usize>` is one half-open interval from a start index to an end index,
///     a sibling of `(usize, usize)` pairs and inclusive `RangeInclusive<usize>`.
/// Why:
///     `Range<usize>` is the standard shape a slice is indexed with,
///     unlike a tuple which would need manual extraction at every caller.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Range = { start: number; end: number };
/// ```
use std::ops::Range;

/// What:
///  Convert one finite JavaScript slice argument into a clamped array index.
/// Why:
///  ECMAScript truncates a finite number toward zero,
///  clamps a negative index from the array length,
///  and clamps a positive index at the array length.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function relativeSliceIndex(value: number, length: number): number {
///   const integer = Math.trunc(value);
///   if (integer < 0) return Math.max(length + integer, 0);
///   return Math.min(integer, length);
/// }
/// ```
fn relative_slice_index(
    value: f64,
    length: usize,
) -> usize {
    // What: `length as f64` widens the length so the negative-index addition stays in double arithmetic.
    // Why: JavaScript slice does its arithmetic on numbers, and this conversion keeps that same operation order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lengthNumber = length;
    // ```
    let length_number: f64 = length as f64;
    // What: `.trunc()` drops the fractional part toward zero, matching JavaScript `ToIntegerOrInfinity`.
    // Why: A fractional slice endpoint such as `5.5` addresses index `5`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const truncated = Math.trunc(value);
    // ```
    let truncated: f64 = value.trunc();
    // What: Choose the negative-index or positive-index rule from the truncated value.
    // Why: A negative endpoint counts back from the end of the array while a positive one counts from zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const relative = truncated < 0 ? Math.max(lengthNumber + truncated, 0) : Math.min(truncated, lengthNumber);
    // ```
    let relative: f64 = if truncated < 0.0 {
        // What: Add the array length to a negative endpoint and clamp below at zero.
        // Why: JavaScript `slice(-1)` selects the last element and `slice(-100)` clamps at the first.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.max(lengthNumber + truncated, 0);
        // ```
        (length_number + truncated).max(0.0)
    } else {
        // What: Clamp a non-negative endpoint above at the array length.
        // Why: JavaScript `slice(0, 100)` on a short array stops at its last element.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return Math.min(truncated, lengthNumber);
        // ```
        truncated.min(length_number)
    };
    // What: Cast the clamped non-negative finite double to `usize` for slice addressing.
    // Why: The value is an integer in `0..=length`, and `usize` is the sibling of `u32` and `i64`
    //  that Rust slice indices use; the clamp proves it fits the current array.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return relative;
    // ```
    return relative as usize;
}

/// What:
///  Compute the half-open array range JavaScript `slice(start, end)` would select.
/// Why:
///  Callers copy elements from the returned bounds,
///  and both endpoints follow the truncation and negative-index rules of one shared function.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function javascriptSliceBounds(start: number, end: number, length: number): Range {
///   const startIndex = relativeSliceIndex(start, length);
///   const endIndex = relativeSliceIndex(end, length);
///   return startIndex >= endIndex ? { start: startIndex, end: startIndex } : { start: startIndex, end: endIndex };
/// }
/// ```
pub(crate) fn javascript_slice_bounds(
    start: f64,
    end: f64,
    length: usize,
) -> Range<usize> {
    // What: Resolve the start endpoint to a clamped array index.
    // Why: The start index decides where a non-empty slice begins.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const startIndex = relativeSliceIndex(start, length);
    // ```
    let start_index: usize = relative_slice_index(
        start,
        length,
    );
    // What: Resolve the end endpoint to a clamped array index.
    // Why: The end index decides where the selected elements stop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const endIndex = relativeSliceIndex(end, length);
    // ```
    let end_index: usize = relative_slice_index(
        end,
        length,
    );
    // What: Return an empty range when the end does not lie after the start.
    // Why: JavaScript slice returns an empty array when `start >= end`, and `start..start` iterates nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (startIndex >= endIndex) return { start: startIndex, end: startIndex };
    // ```
    if start_index >= end_index {
        // What: `..` constructs the standard half-open range type from two indices.
        // Why: The returned type is `Range<usize>` and an empty interval is expressed by equal bounds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { start: startIndex, end: startIndex };
        // ```
        return start_index..start_index;
    }
    // What: Return the non-empty half-open range from the resolved start through the resolved end.
    // Why: Iterating this range visits exactly the elements JavaScript slice would copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { start: startIndex, end: endIndex };
    // ```
    return start_index..end_index;
}

// Orders the places of a packed track list by path, with no object made for a comparison or a row.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * What:     returns a new order holding the rows of `sorted` (already in order) and the places `sorted.size` to
 *           `count - 1`. `IntArray` is `Int32Array`.
 * Why:      Kotlin sorts an `IntArray` only by its numbers, and sorting boxed numbers with a comparator would make an
 *           object for each track. A scan's batch is sorted alone and merged into the rows already ordered.
 *           Equal paths keep the order they were added in, as today's stable sort does.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function orderWith(rows: PackedRows, sorted: Int32Array, count: number): Int32Array
 * ```
 */
internal fun orderWith(rows: PackedRows, sorted: IntArray, count: Int): IntArray {
    // What:     `IntArray(n) { i -> ... }` is `Int32Array.from({ length: n }, (_, i) => ...)`.
    // Why:      the places not yet ordered, in the order added.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const added = Int32Array.from({ length: count - sorted.length }, (_, i) => sorted.length + i);
    // ```
    /** Places not yet in the order, in the order added. */
    val added = IntArray(count - sorted.size) { sorted.size + it }
    /** The two paths being compared, refilled each time. */
    val left = PackedPathSpan()
    /** The path from the second run. */
    val right = PackedPathSpan()
    /** Room a merge writes into. */
    var target = IntArray(added.size)
    /** The array being read. */
    var source: IntArray = added
    // What:     a merge sort without recursion: runs of length 1, then 2, 4 and so on are merged pairwise.
    //           `while` repeats as in TS.
    // Why:      stable, and the stack stays flat at any length.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (let width = 1; width < added.length; width *= 2) { /* merge neighbours *\/ }
    // ```
    /** Length of the runs being merged in this round. */
    var width = 1
    while (width < source.size) {
        /** Start of the next pair of runs. */
        var from = 0
        while (from < source.size) {
            /** End of the first run. */
            val middle: Int = minOf(from + width, source.size)
            /** End of the second. */
            val end: Int = minOf(middle + width, source.size)
            /** Next of the first run. */
            var first: Int = from
            /** Next of the second. */
            var second: Int = middle
            // Two runs already in order are copied without comparing further, so a listing that arrives nearly
            // in path order costs little more than one pass.
            if (middle < end) {
                rows.fill(left, source[middle - 1])
                rows.fill(right, source[middle])
                if (left.compareTo(right) <= 0) {
                    source.copyInto(target, from, from, end)
                    from = end
                    continue
                }
            }
            for (out in from until end) {
                /** Whether the first run gives the next place: it does on equality, which keeps the sort stable. */
                var takeFirst: Boolean = first < middle
                if (takeFirst && second < end) {
                    rows.fill(left, source[first])
                    rows.fill(right, source[second])
                    takeFirst = left.compareTo(right) <= 0
                }
                if (takeFirst) {
                    target[out] = source[first++]
                } else {
                    target[out] = source[second++]
                }
            }
            from = end
        }
        // The merged array is read in the next round, and the read one is written over.
        /** The array just read. */
        val read: IntArray = source
        source = target
        target = read
        width *= 2
    }
    if (sorted.isEmpty()) {
        return source
    }
    /** The old order with the new places put in. */
    val merged = IntArray(count)
    /** How many of the old order have been copied. */
    var taken = 0
    /** Next free position. */
    var out = 0
    for (place in source) {
        rows.fill(right, place)
        /** Binary search for the first old row after this path. */
        var low: Int = taken
        /** End of the part still searched. */
        var high: Int = sorted.size
        while (low < high) {
            /** Halfway; `ushr 1` halves. */
            val middle: Int = (low + high) ushr 1
            rows.fill(left, sorted[middle])
            if (left.compareTo(right) <= 0) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        // What:     `copyInto(target, at, from, to)` copies a run in one go.
        // Why:      the old rows before the new one keep their order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // merged.set(sorted.subarray(taken, low), out);
        // ```
        sorted.copyInto(merged, out, taken, low)
        out += low - taken
        taken = low
        merged[out++] = place
    }
    sorted.copyInto(merged, out, taken, sorted.size)
    return merged
}

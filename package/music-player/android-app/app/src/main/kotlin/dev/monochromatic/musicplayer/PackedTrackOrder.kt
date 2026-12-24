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
 * What:     `fun interface` is an interface with one method, which a lambda `{ a, b -> ... }` can stand for. Unlike a
 *           `(Int, Int) -> Int` function, its method takes plain numbers, with no object made for each.
 * Why:      one merge sort orders folders by their paths and the rows of a folder by their names.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type PlaceOrder = (left: number, right: number) => number;
 * ```
 */
private fun interface NumberOrder {
    /** Negative, zero or positive as `left` stands before, with or after `right`. */
    fun compare(left: Int, right: Int): Int
}

/**
 * Sorts the numbers of `values` from `from` up to `to` by `order`, equal ones staying as they stand. `room` is as
 * long as `values` and is written over. A merge sort without recursion, so the stack stays flat at any length; runs
 * already in order are copied without comparing further.
 */
private fun sortStretch(values: IntArray, from: Int, to: Int, room: IntArray, order: NumberOrder) {
    /** The array being read. */
    var source: IntArray = values
    /** The array a round writes into. */
    var target: IntArray = room
    /** Length of the runs being merged in this round. */
    var width = 1
    while (width < to - from) {
        /** Start of the next pair of runs. */
        var start: Int = from
        while (start < to) {
            /** End of the first run. */
            val middle: Int = minOf(start + width, to)
            /** End of the second. */
            val end: Int = minOf(middle + width, to)
            if (middle == end || order.compare(source[middle - 1], source[middle]) <= 0) {
                source.copyInto(target, start, start, end)
                start = end
                continue
            }
            /** Next of the first run. */
            var first: Int = start
            /** Next of the second. */
            var second: Int = middle
            for (out in start until end) {
                /** Whether the first run gives the next number: it does on equality, which keeps the sort stable. */
                val takeFirst: Boolean = first < middle &&
                    (second >= end || order.compare(source[first], source[second]) <= 0)
                target[out] = if (takeFirst) source[first++] else source[second++]
            }
            start = end
        }
        /** The array just read. */
        val read: IntArray = source
        source = target
        target = read
        width *= 2
    }
    if (source !== values) {
        source.copyInto(values, from, from, to)
    }
}

/** Whether the rows at `places` already stand in path order, as a folder walk mostly hands them over. */
private fun alreadyInPathOrder(rows: PackedRows, places: IntArray): Boolean {
    /** The path before. */
    var before = PackedPathSpan()
    /** The path looked at. */
    var here = PackedPathSpan()
    for (at in places.indices) {
        rows.fill(here, places[at])
        if (at > 0 && before.compareTo(here) > 0) {
            return false
        }
        /** The span to fill next. */
        val spare: PackedPathSpan = before
        before = here
        here = spare
    }
    return true
}

/**
 * What:     the places of `places` in path order, equal paths as they were added.
 * Why:      comparing whole paths reads folder and name of two rows at every step, and a library out of order takes
 *           about twenty steps a row. Here each folder is compared once with the others, a row is compared only with
 *           the rows of its own folder, and the folders are then walked in order. A folder's files and its subfolders
 *           stand between one another (`a/b.mp3`, `a/b/c.mp3`, `a/c.mp3`), so the walk keeps the folders it is inside.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function inPathOrder(rows: PackedRows, places: Int32Array): Int32Array
 * ```
 */
private fun inPathOrder(rows: PackedRows, places: IntArray): IntArray {
    if (alreadyInPathOrder(rows, places)) {
        return places
    }
    // What:     `IntArray(n)` is `new Int32Array(n)`, all zeros.
    // Why:      how many of the places each folder has, by folder number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = new Int32Array(folderCount);
    // ```
    /** How many places each folder has, by number. */
    val count = IntArray(rows.folderCount())
    /** How many folders have any. */
    var present = 0
    for (place in places) {
        if (count[rows.folderNumber(place)]++ == 0) {
            present += 1
        }
    }
    /** The numbers of those folders, then sorted by their paths. */
    val folders = IntArray(present)
    /** Next free element of [folders]. */
    var folder = 0
    for (number in count.indices) {
        if (count[number] > 0) {
            folders[folder++] = number
        }
    }
    /** Room the sorts write into. */
    val room = IntArray(maxOf(places.size, present))
    sortStretch(folders, 0, present, room) { left, right -> rows.compareFolders(left, right) }
    /** Where each folder's places begin among all, by folder number. */
    val begin = IntArray(count.size)
    /** Where each folder's places end. */
    val end = IntArray(count.size)
    /** Places counted out so far. */
    var total = 0
    for (number in folders) {
        begin[number] = total
        end[number] = total
        total += count[number]
    }
    /** The places, gathered folder by folder in the order of the folders, each folder's as they were added. */
    val gathered = IntArray(places.size)
    for (place in places) {
        gathered[end[rows.folderNumber(place)]++] = place
    }
    for (number in folders) {
        sortStretch(gathered, begin[number], end[number], room) { left, right -> rows.compareNames(left, right) }
    }
    // What:     `places` is written over with the outcome.
    // Why:      its rows stand in `gathered` now, and a million rows need no fourth array for the result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const out = places;
    // ```
    /** The outcome. */
    val out: IntArray = places
    /** How many of it are written. */
    var written = 0
    /** The folders the walk is inside, outermost first. */
    val inside = IntArray(present)
    /** How many of them there are. */
    var depth = 0
    for (number in folders) {
        // Folders left behind give what they still have.
        while (depth > 0 && !rows.folderHolds(inside[depth - 1], number)) {
            /** The folder left. */
            val left: Int = inside[--depth]
            gathered.copyInto(out, written, begin[left], end[left])
            written += end[left] - begin[left]
        }
        if (depth > 0) {
            /** The folder this one is in. */
            val outer: Int = inside[depth - 1]
            // Its files that sort before everything under this one go first; [begin] moves past them.
            while (begin[outer] < end[outer] &&
                rows.compareNameWithSubfolder(gathered[begin[outer]], outer, number) < 0
            ) {
                out[written++] = gathered[begin[outer]++]
            }
        }
        inside[depth++] = number
    }
    while (depth > 0) {
        /** The folder left. */
        val left: Int = inside[--depth]
        gathered.copyInto(out, written, begin[left], end[left])
        written += end[left] - begin[left]
    }
    return out
}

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
    /** The new places, in path order. */
    val source: IntArray = inPathOrder(rows, added)
    if (sorted.isEmpty()) {
        return source
    }
    /** The two paths being compared, refilled each time. */
    val left = PackedPathSpan()
    /** The path of the row being put in. */
    val right = PackedPathSpan()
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

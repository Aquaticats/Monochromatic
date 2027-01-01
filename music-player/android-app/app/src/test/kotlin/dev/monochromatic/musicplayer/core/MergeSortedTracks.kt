// The merge of a batch into a sorted list of track records, as the ingest did it before its songs were kept in one
// packed list. The cases keep it as the answer the packed list is held to.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track

/** Returns [sorted] with [added] inserted, ordered by display path in code-point order, ties in the order found. */
internal fun mergeSortedTracks(sorted: List<Track>, added: List<Track>): List<Track> {
    /** Order of display paths in code-point order. */
    val order = Comparator<Track> { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }
    /** The new tracks, sorted on their own; equal paths keep the order found. */
    val extra: List<Track> = added.sortedWith(order)
    /** The result, filled in order. */
    val merged = ArrayList<Track>(sorted.size + extra.size)
    /** Number of published tracks copied to the result so far. */
    var taken = 0
    for (item in extra) {
        // First position after every track that is not after the item, which keeps older equals before it.
        /** Lowest position the item may take. */
        var low: Int = taken
        /** One past the highest position the item may take. */
        var high: Int = sorted.size
        while (low < high) {
            /** Middle of the remaining range. */
            val middle: Int = (low + high) ushr 1
            if (order.compare(sorted[middle], item) <= 0) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        merged.addAll(sorted.subList(taken, low))
        taken = low
        merged.add(item)
    }
    merged.addAll(sorted.subList(taken, sorted.size))
    return merged
}

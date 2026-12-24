// How many songs' measures the window reads and holds at once.
//
// A page can be the whole library (a music folder with no folders in it). A read of the whole page, and a map that
// keeps every read, made several objects for every song: at a million songs more than the app's heap.

// What:     `package ...core` is the namespace of the types that need no Android.
// Why:      Both bounds are plain list and map work, tested without a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer.core

/** Most songs of one page that one read asks about; a screen shows some tens. */
internal const val MEASURE_READ_SONGS: Int = 2_000

/** Most measures the window holds: several reads, so that scrolling a little back asks for nothing. */
internal const val MEASURES_HELD: Int = MEASURE_READ_SONGS * 4

/** Share of a read that lies before the first song asked for, so that scrolling up is covered too. */
private const val READ_BEFORE_DIVISOR: Int = 4

/**
 * The places of a page of [size] songs that one read asks about when the screen starts at [start]: all of a short
 * page, else [MEASURE_READ_SONGS] around the start. `IntRange` is a first and a last number.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const measureWindow = (size: number, start: number): [from: number, until: number] => [from, from + 2000];
 * ```
 */
internal fun measureWindow(size: Int, start: Int): IntRange {
    if (size <= MEASURE_READ_SONGS) {
        return 0 until size
    }
    /** First place asked: a little before the start, and never past what leaves a whole read. */
    val from: Int = (start - MEASURE_READ_SONGS / READ_BEFORE_DIVISOR).coerceIn(0, size - MEASURE_READ_SONGS)
    return from until from + MEASURE_READ_SONGS
}

/**
 * [held] with [updates], no larger than [MEASURES_HELD]: the oldest reads go first. The measures of this update and
 * of [keep], the loaded song, stay.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const merged = new Map([...held, ...updates]); // a Map keeps the order its keys came in
 * ```
 */
internal fun <T> boundedMeasures(held: Map<String, T>, updates: Map<String, T>, keep: String?): Map<String, T> {
    /** Both, in the order the addresses first came. */
    val merged: LinkedHashMap<String, T> = LinkedHashMap(held)
    merged.putAll(updates)
    // What:     `keys.iterator()` walks the keys oldest first, and `remove()` drops the one it stands on.
    // Why:      Dropping from the front without a second list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const uri of merged.keys()) { if (merged.size <= MEASURES_HELD) break; merged.delete(uri); }
    // ```
    /** The walk from the oldest. */
    val oldest: MutableIterator<String> = merged.keys.iterator()
    while (merged.size > MEASURES_HELD && oldest.hasNext()) {
        /** The address the walk stands on. */
        val uri: String = oldest.next()
        if (uri != keep && uri !in updates) {
            oldest.remove()
        }
    }
    return merged
}

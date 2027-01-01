// Playback history can name the same track more than once, but the system media timeline needs one distinct id per
// timeline entry.

// What:     `package ...core` places this helper beside Queue, whose playback order it describes.
// Why:      The rule is pure logic, so unit tests reach it without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `private const val OCCURRENCE_SHIFT: Int = 32` is the bit position where the repeat count starts inside a
//           64-bit entry id; the load-order index fills the low 32 bits.
// Why:      A `Long` holds both numbers without collisions, so the first play of a track keeps its plain load index.
//
// In TS you'd write (pseudocode):
// ```ts
// const OCCURRENCE_SHIFT = 32n;
// ```
/** Bit position of the repeat count inside an entry id. */
private const val OCCURRENCE_SHIFT: Int = 32

// What:     `fun playbackEntryIds(order: List<Int>, part: IntRange = order.indices): List<Long>` gives the positions
//           `part` of a playback order (a list of load-order indices that may repeat) an id each that no other position
//           of the whole order shares. `IntRange` is "from this position to that one"; the default is every position.
// Why:      A shuffle history repeats a track once every track has played (a one-track folder repeats at once), and the
//           media timeline rejects two entries with one id (`Duplicate MediaItemData UID in playlist`). The first play
//           of a track keeps its load-order index as id and each later play adds the count of earlier plays in the
//           high bits, so ids stay stable while the history grows at its end and while the part of the queue the
//           session is given moves. Only the tracks of the part are counted, so a queue of a million makes no map of
//           a million.
//
// In TS you'd write (pseudocode):
// ```ts
// function playbackEntryIds(order: readonly number[], part = all(order)): bigint[] {
//   const seen = new Map(part.map((position) => [order[position], 0]));
//   for (let position = 0; position < part.first; position++) { countIfSeen(order[position]); }
//   return part.map((position) => idOf(order[position], seen));
// }
// ```
/**
 * Gives every position of [part] an id that no other position of [order] shares.
 *
 * @param order load-order indices in playback order, repeats allowed because a shuffle history revisits tracks
 * @param part positions of [order] that get an id
 * @return one id per position of [part]; a track's first position in [order] gets its load-order index, later ones add
 *         the earlier count
 */
fun playbackEntryIds(order: List<Int>, part: IntRange = order.indices): List<Long> {
    /** Number of earlier positions of the whole order that name each track of the part. */
    val earlierPlays: HashMap<Int, Int> = HashMap()
    for (position in part) {
        earlierPlays[order[position]] = 0
    }
    // What:     `0 until part.first` counts from 0 up to the position before the part. `?: continue` is "if the map
    //           has no such key, go on with the next turn of the loop".
    // Why:      A track of the part that also played before the part must keep the count it had there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const count = earlierPlays.get(order[position]); if (count === undefined) continue;
    // ```
    for (position in 0 until part.first) {
        /** The track at this earlier position. */
        val loadIndex: Int = order[position]
        /** Its count so far, when the part names it. */
        val count: Int = earlierPlays[loadIndex] ?: continue
        earlierPlays[loadIndex] = count + 1
    }
    return part.map { position ->
        /** The track at this position. */
        val loadIndex: Int = order[position]
        /** How many positions before this one name the same track. */
        val earlier: Int = earlierPlays.getValue(loadIndex)
        earlierPlays[loadIndex] = earlier + 1
        (earlier.toLong() shl OCCURRENCE_SHIFT) or loadIndex.toLong()
    }
}

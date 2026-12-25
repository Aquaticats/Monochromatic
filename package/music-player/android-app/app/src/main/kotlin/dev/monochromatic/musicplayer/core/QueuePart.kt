//! Which part of the playback queue an app that controls the player is given.
//! A queue of a million songs does not fit in the memory Android gives the app when the media session holds a row
//! for each, so it holds rows for at most [QUEUE_PART_SONGS] songs around the one playing.

// What:     `package ...core` puts this file with the other rules that need no Android class.
// Why:      Plain JVM tests reach the rules directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

/**
 * What:
 *     `const val` is a constant fixed while the program is compiled.
 *     `Int` is the 32-bit integer (its sibling `Long` is the 64-bit one), and list positions are `Int`.
 * Why:
 *     Decision D169: other apps see up to 1,000 songs around the one playing, and the part moves with it.
 *     `package/music-player/design/decisions.md` records it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * export const QUEUE_PART_SONGS = 1_000;
 * ```
 */
const val QUEUE_PART_SONGS: Int = 1_000

/**
 * What:
 *     A second constant, seen by this file only (`private`).
 * Why:
 *     The part moves when the current song comes this close to an edge with more queue behind it,
 *     so the next and previous songs are always in the part.
 *     It is also how far the part moves at least when a shuffle history grows at its end,
 *     so that not every new song moves it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const QUEUE_PART_MARGIN = 100;
 * ```
 */
private const val QUEUE_PART_MARGIN: Int = 100

/**
 * What:
 *     `class QueuePartPlace` remembers where the part began last time.
 *     It is an ordinary class with fields that change, not a `data class`.
 * Why:
 *     The part stays where it is while the current song is well inside it, which needs the last answer.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class QueuePartPlace { #start = 0; #size = 0; place(current: number, size: number): Range }
 * ```
 */
class QueuePartPlace {
    /**
     * What:
     *     `private var` is a field that only this class reads and that can be reassigned.
     * Why:
     *     It is the queue position of the first song of the part given out last.
     */
    private var start: Int = 0

    /** Songs in the whole queue when the part was given out last, which tells a queue that grew. */
    private var queueSize: Int = 0

    /**
     * What:
     *     Returns an `IntRange`, Kotlin's "from this whole number to that one, both ends included".
     * Why:
     *     The caller builds rows for these queue positions only.
     *     The range holds [current] and at most [QUEUE_PART_SONGS] positions,
     *     and a queue no longer than that is the whole range.
     *     Near either end of the queue it is as long as the queue allows,
     *     save that a shuffle history growing at its end keeps at least
     *     `QUEUE_PART_SONGS - QUEUE_PART_MARGIN` songs so the part does not move at every new song.
     *
     * @param current queue position of the song the part is around
     * @param size songs in the whole queue
     * @return queue positions of the part, empty for an empty queue
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * place(current: number, size: number): { first: number; last: number }
     * ```
     */
    fun place(current: Int, size: Int): IntRange {
        // What:     `val` is a binding that is not reassigned. The two tests ask whether the current song is far
        //           enough from each edge of the old part; an edge at an end of the queue needs no distance.
        // Why:      While both hold, the part stays, and a controller is sent no new list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const clearOfFirst = start === 0 || current >= start + MARGIN;
        // ```
        /** Whether the current song is far enough from the first song of the old part. */
        val clearOfFirst: Boolean = start == 0 || current >= start + QUEUE_PART_MARGIN
        /** The same for the last song of the old part. */
        val clearOfLast: Boolean = if (start + QUEUE_PART_SONGS >= size) {
            current < size
        } else {
            current < start + QUEUE_PART_SONGS - QUEUE_PART_MARGIN
        }
        /** Whether the old part is still long enough, which a queue that shrank can end. */
        val longEnough: Boolean = size - start >= minOf(size, QUEUE_PART_SONGS - QUEUE_PART_MARGIN + 1)
        if (current < start || !clearOfFirst || !clearOfLast || !longEnough) {
            start = movedStart(current = current, size = size)
        }
        queueSize = size
        // What:     `a until b` is the range from `a` to `b - 1`.
        // Why:      It ends where the queue ends when fewer songs are left than a part holds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { first: start, last: Math.min(size, start + SONGS) - 1 };
        // ```
        return start until minOf(size, start + QUEUE_PART_SONGS)
    }

    /** Where a part that has to move begins: [current] in its middle, pushed inside the ends of the queue. */
    private fun movedStart(current: Int, size: Int): Int {
        // What:     `x.coerceIn(a, b)` is `x` pushed into the range from `a` to `b`.
        // Why:      A part never begins before the queue, nor so late that it could have held more songs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const centred = Math.min(Math.max(current - SONGS / 2, 0), Math.max(0, size - SONGS));
        // ```
        /** Start that puts [current] in the middle, pushed inside the ends of the queue. */
        val centred: Int = (current - QUEUE_PART_SONGS / 2).coerceIn(0, maxOf(0, size - QUEUE_PART_SONGS))
        /** A shuffle history at its end would move the part by one song for each new song. */
        val creeping: Boolean = size > queueSize && centred > start && centred < start + QUEUE_PART_MARGIN
        return if (creeping) start + QUEUE_PART_MARGIN else centred
    }
}

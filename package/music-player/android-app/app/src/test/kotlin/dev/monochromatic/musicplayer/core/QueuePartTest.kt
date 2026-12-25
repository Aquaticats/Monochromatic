//! The part of the queue the media session is given: how large it is, where it lies and when it moves.

// What:     `package ...core` puts the test beside the rule's package.
// Why:      It reaches `QueuePartPlace` without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

/** `assertEquals(expected, actual)`: JUnit's comparison. TS: `import { strictEqual } from 'node:assert';` */
import org.junit.Assert.assertEquals

/** `assertTrue(message, condition)`: JUnit's yes-or-no check. TS: `import { ok } from 'node:assert';` */
import org.junit.Assert.assertTrue

/** `@Test` marks a method JUnit runs. TS: `import { test } from 'node:test';` */
import org.junit.Test

/** Songs of the long queue the rules are tried on. */
private const val MILLION: Int = 1_000_000

/** Songs the current one walks over when a test counts the moves of the part. */
private const val WALKED: Int = 5_000

/** A part moves at most once for this many songs walked in one direction. */
private const val SONGS_A_MOVE_LASTS: Int = 100

class QueuePartTest {
    @Test
    fun aMillionSongsGiveOneThousandAroundTheCurrentOne() {
        val part: IntRange = QueuePartPlace().place(current = MILLION / 2, size = MILLION)
        assertEquals(QUEUE_PART_SONGS, part.count())
        assertEquals(MILLION / 2 - QUEUE_PART_SONGS / 2, part.first)
    }

    @Test
    fun atEitherEndThePartIsAsLargeAsTheQueueAllows() {
        assertEquals(0 until QUEUE_PART_SONGS, QueuePartPlace().place(current = 0, size = MILLION))
        assertEquals(MILLION - QUEUE_PART_SONGS until MILLION, QueuePartPlace().place(MILLION - 1, MILLION))
    }

    @Test
    fun aQueueNoLongerThanAPartIsWhole() {
        assertEquals(0 until QUEUE_PART_SONGS, QueuePartPlace().place(current = 999, size = QUEUE_PART_SONGS))
        assertEquals(0 until 3, QueuePartPlace().place(current = 2, size = 3))
        assertEquals(0, QueuePartPlace().place(current = 0, size = 0).count())
    }

    @Test
    fun walkingForwardAndBackMovesThePartSeldomAndKeepsBothNeighboursInIt() {
        for (step in listOf(1, -1)) {
            val place = QueuePartPlace()
            var moves = 0
            var start = place.place(current = MILLION / 2, size = MILLION).first
            for (walked in 1..WALKED) {
                val current: Int = MILLION / 2 + walked * step
                val part: IntRange = place.place(current = current, size = MILLION)
                assertTrue("$current in $part", current - 1 in part && current + 1 in part)
                assertEquals(QUEUE_PART_SONGS, part.count())
                if (part.first != start) {
                    moves += 1
                    start = part.first
                }
            }
            assertTrue("$moves moves in $WALKED songs", moves in 1..WALKED / SONGS_A_MOVE_LASTS)
        }
    }

    @Test
    fun aShuffleHistoryGrowingAtItsEndDoesNotMoveThePartAtEverySong() {
        val place = QueuePartPlace()
        var moves = 0
        var start = 0
        for (size in 1..WALKED) {
            val part: IntRange = place.place(current = size - 1, size = size)
            assertTrue("${size - 1} in $part", size - 1 in part)
            assertTrue("$part of $size", part.count() in minOf(size, 901)..QUEUE_PART_SONGS)
            if (part.first != start) {
                moves += 1
                start = part.first
            }
        }
        assertTrue("$moves moves in $WALKED songs", moves in 1..WALKED / SONGS_A_MOVE_LASTS)
    }

    @Test
    fun aQueueThatShrankUnderThePartGivesAsManySongsAsItCan() {
        val place = QueuePartPlace()
        place.place(current = MILLION - 1, size = MILLION)
        val shorter: Int = MILLION - 900
        assertEquals(shorter - QUEUE_PART_SONGS until shorter, place.place(current = shorter - 50, size = shorter))
        assertEquals(0 until 20, place.place(current = 10, size = 20))
        // A current song far from both edges of the old part, in a queue that now ends inside that part.
        place.place(current = MILLION - 1, size = MILLION)
        val cut: Int = MILLION - 700
        assertEquals(cut - QUEUE_PART_SONGS until cut, place.place(current = cut - 100, size = cut))
    }
}

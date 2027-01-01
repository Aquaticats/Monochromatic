package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * S1 of the polish review: a shuffle history repeats a track once every track has played, and the media timeline
 * crashed with `Duplicate MediaItemData UID in playlist` because the load-order index doubled as the entry id.
 * The pure cases here pin the id rule; the controller tests drive it through the shared queue.
 */
class PlaybackEntryIdsTest {
    @Test
    fun emptyOrderHasNoIds() {
        assertTrue(playbackEntryIds(emptyList()).isEmpty())
    }

    @Test
    fun firstPlayKeepsTheLoadIndexAndRepeatsGetDistinctIds() {
        val ids = playbackEntryIds(listOf(3, 1, 3, 3, 1))
        assertEquals(3L, ids[0])
        assertEquals(1L, ids[1])
        assertEquals(5, ids.toSet().size)
    }

    @Test
    fun idsStayStableWhileTheHistoryOnlyGrows() {
        val before = playbackEntryIds(listOf(0, 1, 0))
        val after = playbackEntryIds(listOf(0, 1, 0, 1, 0))
        assertEquals(before, after.take(3))
    }

    /** A part of the order keeps the ids its positions have in the whole order, so a moved part keeps them too. */
    @Test
    fun aPartHasTheIdsOfTheWholeOrder() {
        /** An order that repeats tracks before, inside and after the part. */
        val order: List<Int> = listOf(3, 1, 3, 2, 3, 1, 3)
        assertEquals(playbackEntryIds(order).subList(2, 5), playbackEntryIds(order = order, part = 2..4))
    }
}

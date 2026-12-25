package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

/** The track a natural end will play, asked without moving the queue's cursor. */
class QueuePeekNextNaturalTest {
    private fun tracks(count: Int): List<String> = (0 until count).map { it.toString() }

    @Test
    fun anEmptyQueueHasNoNextTrack() {
        val queue = Queue.withRngSeed(1)
        assertNull(queue.peekNextNatural())
    }

    @Test
    fun inOrderPeekNamesTheNextTrackAndStopsAtTheEnd() {
        val queue = Queue.withRngSeed(1)
        queue.setTracks(tracks(3))
        assertEquals(1, queue.peekNextNatural())
        assertEquals(0, queue.currentIndex())
        assertEquals(1, queue.advance(natural = true))
        assertEquals(2, queue.peekNextNatural())
        assertEquals(2, queue.advance(natural = true))
        assertNull(queue.peekNextNatural())
        assertNull(queue.advance(natural = true))
    }

    @Test
    fun repeatPeekNamesThePlayingTrack() {
        val queue = Queue.withRngSeed(1)
        queue.setTracks(tracks(3))
        queue.setPlaybackMode(PlaybackMode.REPEAT)
        assertEquals(0, queue.peekNextNatural())
        assertEquals(0, queue.advance(natural = true))
        assertEquals(0, queue.peekNextNatural())
    }

    @Test
    fun shufflePeekNamesTheSameTrackTheNaturalAdvancePlays() {
        val queue = Queue.withRngSeed(7)
        queue.setTracks(tracks(5))
        queue.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
        repeat(5) {
            val peeked = queue.peekNextNatural()
            assertNotNull(peeked)
            assertEquals(peeked, queue.peekNextNatural())
            assertEquals(peeked, queue.advance(natural = true))
        }
    }
}

package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test

/** The track a natural end or a press on Next will play, asked without moving the queue's cursor. */
class QueuePeekNextTest {
    private fun tracks(count: Int): List<String> = (0 until count).map { it.toString() }

    @Test
    fun anEmptyQueueHasNoNextTrack() {
        val queue = Queue.withRngSeed(1)
        assertNull(queue.peekNext(natural = true))
    }

    @Test
    fun inOrderPeekNamesTheNextTrackAndStopsAtTheEnd() {
        val queue = Queue.withRngSeed(1)
        queue.setTracks(tracks(3))
        assertEquals(1, queue.peekNext(natural = true))
        assertEquals(0, queue.currentIndex())
        assertEquals(1, queue.advance(natural = true))
        assertEquals(2, queue.peekNext(natural = true))
        assertEquals(2, queue.advance(natural = true))
        assertNull(queue.peekNext(natural = true))
        assertNull(queue.advance(natural = true))
    }

    @Test
    fun repeatPeekNamesThePlayingTrack() {
        val queue = Queue.withRngSeed(1)
        queue.setTracks(tracks(3))
        queue.setPlaybackMode(PlaybackMode.REPEAT)
        assertEquals(0, queue.peekNext(natural = true))
        assertEquals(0, queue.advance(natural = true))
        assertEquals(0, queue.peekNext(natural = true))
    }

    @Test
    fun shufflePeekNamesTheSameTrackTheNaturalAdvancePlays() {
        val queue = Queue.withRngSeed(7)
        queue.setTracks(tracks(5))
        queue.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
        repeat(5) {
            val peeked = queue.peekNext(natural = true)
            assertNotNull(peeked)
            assertEquals(peeked, queue.peekNext(natural = true))
            assertEquals(peeked, queue.advance(natural = true))
        }
    }

    /** Where a natural end brings nothing new, the track that Next reaches is the one worth reading ahead. */
    @Test
    fun worthReadingAheadIsWhatCanStartNextAndNeverThePlayingTrack() {
        val queue = Queue.withRngSeed(1)
        assertNull("an empty queue", queue.peekWorthReadingAhead())
        queue.setTracks(tracks(3))
        assertEquals("in order: the next one", 1, queue.peekWorthReadingAhead())
        queue.setPlaybackMode(PlaybackMode.REPEAT)
        assertEquals("a natural end repeats", 0, queue.peekNext(natural = true))
        assertEquals("Next leaves the repeated track", 1, queue.peekWorthReadingAhead())
        assertEquals("peeking does not move the cursor", 0, queue.currentIndex())
        assertEquals(1, queue.advance(natural = false))
        queue.setPlaybackMode(PlaybackMode.IN_ORDER)
        assertEquals(2, queue.advance(natural = true))
        assertNull("in order ends here", queue.peekNext(natural = true))
        assertEquals("Next starts the folder over", 0, queue.peekWorthReadingAhead())
        assertEquals(0, queue.advance(natural = false))
    }
}

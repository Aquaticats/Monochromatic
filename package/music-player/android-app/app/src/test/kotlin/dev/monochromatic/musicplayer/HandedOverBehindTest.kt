package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** A track of a card, heard before another was handed to the worker. */
private const val CARD_URI: String = "content://media/cead-b0b7/audio/media/1"

/** The hand-over window: what is known of the track that was heard until the newer one is told. */
class HandedOverBehindTest {
    private val handed = HandedOverBehind()

    private fun load(number: Long, before: String, second: Double): HandedOverBehind.Load =
        HandedOverBehind.Load(uri = "n", number = number, before = before, secondBefore = second, playedBefore = true)

    @Test
    fun aSecondHandOverStillLeavesTheTrackLastHeard() {
        handed.handedOver(load(number = 1L, before = CARD_URI, second = 26.0))
        handed.handedOver(load(number = 2L, before = "never heard", second = 0.0))
        assertTrue(handed.heardLiesOn("/storage/CEAD-B0B7"))
        assertEquals(LeftBehind(positionSec = 26.0, wasPlaying = true), handed.withdraw())
        assertNull(handed.load)
    }

    @Test
    fun aPauseGivenWhileItIsAwaitedIsKept() {
        handed.handedOver(load(number = 1L, before = CARD_URI, second = 26.0))
        handed.wish(play = false)
        assertEquals(LeftBehind(positionSec = 26.0, wasPlaying = false), handed.withdraw())
    }

    @Test
    fun nothingIsGivenBackOnceTheTakeWasTold() {
        handed.handedOver(load(number = 1L, before = CARD_URI, second = 26.0))
        handed.settled()
        assertNull(handed.withdraw())
    }
}

package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The next track waits for the playing file to be whole, and a leaving card is told before a file stands open. */
class NextTrackAheadTest {
    private val next = NextTrackAhead()

    private fun openedAndHeld(token: Long) {
        next.want("content://x/next")
        assertTrue(next.shouldOpen(playingWhole = true, loading = false, away = false))
        val generation = next.generation
        next.startedOpening(token)
        assertTrue(next.acceptOpen(generation, "content://x/next", token))
        next.noteHeld()
    }

    @Test
    fun nothingOpensBeforeThePlayingFileIsWholeOrWhileALoadOpens() {
        next.want("content://x/next")
        assertFalse(next.shouldOpen(playingWhole = false, loading = false, away = false))
        assertFalse(next.shouldOpen(playingWhole = true, loading = true, away = false))
        assertTrue(next.shouldOpen(playingWhole = true, loading = false, away = false))
    }

    @Test
    fun nothingOpensOnALeavingVolumeUntilItReturns() {
        next.want("content://x/next")
        assertFalse(next.shouldOpen(playingWhole = true, loading = false, away = true))
        assertTrue(next.shouldOpen(playingWhole = true, loading = false, away = false))
    }

    @Test
    fun anOpenInFlightWhenTheCardLeavesAnswersStaleAndOpensAgainAfterReturn() {
        next.want("content://x/next")
        val generation = next.generation
        next.startedOpening(11L)
        val askLetGo = next.leaving { folder -> folder == "content://x/next" }
        assertFalse("nothing was held yet", askLetGo)
        assertFalse("the late answer is stale", next.acceptOpen(generation, "content://x/next", 11L))
        assertFalse(next.shouldOpen(playingWhole = true, loading = false, away = true))
        assertTrue(next.shouldOpen(playingWhole = true, loading = false, away = false))
        next.startedOpening(12L)
        assertTrue(next.acceptOpen(next.generation, "content://x/next", 12L))
    }

    @Test
    fun aHalfReadNextIsLetGoAndReopensAfterTheCardReturns() {
        openedAndHeld(21L)
        val askLetGo = next.leaving { _ -> true }
        assertTrue(askLetGo)
        next.afterLetGo(wholeRemains = false)
        assertFalse(next.held)
        assertEquals(0L, next.token)
        assertFalse(next.shouldOpen(playingWhole = true, loading = false, away = true))
        assertTrue(next.shouldOpen(playingWhole = true, loading = false, away = false))
    }

    @Test
    fun aWholeNextStaysHeldWhenItsCardLeaves() {
        openedAndHeld(31L)
        assertTrue(next.leaving { _ -> true })
        next.afterLetGo(wholeRemains = true)
        assertTrue(next.held)
        assertEquals(31L, next.token)
        assertFalse(next.shouldOpen(playingWhole = true, loading = false, away = false))
    }

    @Test
    fun aLeavingOfAnotherVolumeChangesNothing() {
        openedAndHeld(41L)
        assertFalse(next.leaving { folder -> folder != "content://x/next" })
        assertTrue(next.held)
        assertEquals(41L, next.token)
    }

    @Test
    fun anotherAddressMakesTheEarlierOpenStaleAndLetsAHeldNextGo() {
        openedAndHeld(51L)
        val generation = next.generation
        assertTrue("the engine held the earlier next", next.want("content://x/other"))
        assertFalse(next.acceptOpen(generation, "content://x/next", 51L))
        assertEquals("content://x/other", next.desiredUri)
        assertFalse(next.held)
    }
}

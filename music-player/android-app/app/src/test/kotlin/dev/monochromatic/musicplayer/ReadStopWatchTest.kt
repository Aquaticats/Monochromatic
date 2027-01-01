package dev.monochromatic.musicplayer

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** When a failed read is acted on. */
class ReadStopWatchTest {
    private var now: Long = 0L

    private val watch = ReadStopWatch { now }

    @Test
    fun aStopIsToldOnceAfterItHasStoodForTheGrace() {
        assertFalse(watch.look(stopped = true))
        now = READ_STOP_GRACE_MS - 1L
        assertFalse(watch.look(stopped = true))
        now = READ_STOP_GRACE_MS
        assertTrue(watch.look(stopped = true))
        assertFalse(watch.look(stopped = true))
    }

    /** The announcement of a pulled card pauses the player, and that pause is not walked past. */
    @Test
    fun aPauseWithinTheGraceKeepsTheStopAPause() {
        watch.look(stopped = true)
        watch.hush()
        now = READ_STOP_GRACE_MS * 2L
        assertFalse(watch.look(stopped = true))
    }

    @Test
    fun aPlayThatFailsAgainIsToldAgain() {
        watch.look(stopped = true)
        now = READ_STOP_GRACE_MS
        assertTrue(watch.look(stopped = true))
        watch.restart()
        assertFalse(watch.look(stopped = true))
        now = READ_STOP_GRACE_MS * 2L
        assertTrue(watch.look(stopped = true))
    }
}

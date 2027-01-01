package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** The poller's ordinary step, and the time one load may take, as the engine sets them. */
private const val STEP_MS: Long = 200L

private const val LIMIT_MS: Long = 8_000L

/** A worker that takes a load soon, late or never, with the clock played by the case. */
class TakeOverWatchTest {
    private var now: Long = 0L

    private var next: (() -> Unit)? = null

    private var due: Long = 0L

    private val pauses: MutableList<Long> = mutableListOf()

    private val watch = TakeOverWatch(
        nowMs = { now },
        later = { pause, step ->
            pauses += pause
            due = now + pause
            next = step
        },
        longestPauseMs = STEP_MS,
    )

    private class Worker(private val clock: () -> Long, private val takesAtMs: Long?) : TakeOverWatch.Load {
        var takenAt: Long? = null

        var givenUpAt: Long? = null

        var newerStillOpening: Boolean = false

        override fun dropped(): Boolean = false

        override fun taken(): Boolean = takesAtMs != null && clock() >= takesAtMs

        override fun heldBack(): Boolean = newerStillOpening

        override fun onTaken() {
            takenAt = clock()
        }

        override fun onGivenUp() {
            givenUpAt = clock()
        }
    }

    /** Runs every step posted up to [untilMs]. */
    private fun play(untilMs: Long) {
        while (next != null && due <= untilMs) {
            val step: () -> Unit = next ?: return
            next = null
            now = due
            step()
        }
    }

    @Test
    fun aWorkerThatNeverTakesOverIsGivenUpAtTheLimitAndAskedNoMore() {
        val worker = Worker(clock = { now }, takesAtMs = null)
        watch.watch(worker, deadlineMs = LIMIT_MS)
        play(untilMs = LIMIT_MS * 10)
        assertNull(worker.takenAt)
        val givenUp: Long = worker.givenUpAt ?: error("never given up")
        assertEquals(true, givenUp in LIMIT_MS..(LIMIT_MS + STEP_MS))
        assertNull("still asking after giving up", next)
        assertEquals(listOf(5L, 10L, 20L, 40L, 80L, 160L, STEP_MS), pauses.take(7))
        assertEquals(STEP_MS, pauses.max())
    }

    @Test
    fun aWorkerThatTakesOverSoonIsToldOnce() {
        val worker = Worker(clock = { now }, takesAtMs = 12L)
        watch.watch(worker, deadlineMs = LIMIT_MS)
        play(untilMs = LIMIT_MS * 10)
        assertEquals(15L, worker.takenAt)
        assertNull(worker.givenUpAt)
        assertNull(next)
    }

    @Test
    fun givingUpWaitsWhileANewerRequestOpens() {
        val worker = Worker(clock = { now }, takesAtMs = null)
        worker.newerStillOpening = true
        watch.watch(worker, deadlineMs = LIMIT_MS)
        play(untilMs = LIMIT_MS * 2)
        assertNull(worker.givenUpAt)
        worker.newerStillOpening = false
        play(untilMs = LIMIT_MS * 3)
        assertEquals(true, worker.givenUpAt != null)
    }
}

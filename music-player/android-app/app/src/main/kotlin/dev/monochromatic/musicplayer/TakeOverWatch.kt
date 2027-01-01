package dev.monochromatic.musicplayer

// Waiting for the engine worker to take a load handed to it, without holding any thread: the question is asked
// again on the caller's scheduler, less and less often, and not for ever. Plain code, so the host JVM plays the clock.

/** Pause before the second look; a worker that reads a local file answers within a few of these. */
internal const val TAKE_OVER_FIRST_PAUSE_MS: Long = 5L

/**
 * One wait for a load the engine worker has been handed.
 *
 * @param nowMs reads a clock that only runs forward
 * @param later runs a step after so many milliseconds, on the thread this wait lives on
 * @param longestPauseMs longest pause between two looks
 */
internal class TakeOverWatch(
    private val nowMs: () -> Long,
    private val later: (Long, () -> Unit) -> Unit,
    private val longestPauseMs: Long,
) {
    /** What one wait asks and what it tells. */
    interface Load {
        /** Whether the answer is no longer of use to anybody. */
        fun dropped(): Boolean

        /** Whether the worker has taken the load. */
        fun taken(): Boolean

        /** Whether giving up has to wait, as a newer request is still opening. */
        fun heldBack(): Boolean

        /** Told once when the worker has taken the load. */
        fun onTaken()

        /** Told once when the time is over and the worker has not taken the load. */
        fun onGivenUp()
    }

    /**
     * Looks now and then until [load] is taken or dropped, or the clock reaches [deadlineMs].
     *
     * @param load the load waited for
     * @param deadlineMs reading of the clock at which the wait ends
     */
    fun watch(load: Load, deadlineMs: Long) {
        look(load = load, deadlineMs = deadlineMs, pauseMs = TAKE_OVER_FIRST_PAUSE_MS)
    }

    /** One look: tells, gives up, or posts the next one after [pauseMs]. */
    private fun look(load: Load, deadlineMs: Long, pauseMs: Long) {
        if (load.dropped()) {
            return
        }
        if (load.taken()) {
            load.onTaken()
            return
        }
        if (nowMs() >= deadlineMs && !load.heldBack()) {
            load.onGivenUp()
            return
        }
        later(pauseMs) {
            look(load = load, deadlineMs = deadlineMs, pauseMs = (pauseMs * 2L).coerceAtMost(longestPauseMs))
        }
    }
}

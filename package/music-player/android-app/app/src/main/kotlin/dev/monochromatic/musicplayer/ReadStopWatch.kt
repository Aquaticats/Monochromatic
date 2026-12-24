// When a stop of the sound for a failed read is to be acted on. A card being pulled makes reads fail a moment before
// the system announces it, so the answer waits that moment. Plain code, so the host JVM plays the clock.

package dev.monochromatic.musicplayer

/**
 * Milliseconds a failed read stays a plain pause before the player goes on to the next track. In that time the
 * announcement of a leaving volume can still arrive and hold the track instead. Nothing was measured about how long
 * after the first failed read the announcement comes; this is a choice that keeps the silence short.
 */
internal const val READ_STOP_GRACE_MS: Long = 1_500L

/**
 * Says once, after [READ_STOP_GRACE_MS], that a stop for a failed read still stands.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class ReadStopWatch { constructor(nowMs: () => number) {} }
 * ```
 *
 * @param nowMs reads a clock that only runs forward
 */
internal class ReadStopWatch(private val nowMs: () -> Long) {
    // What:     `Long?` is a 64-bit whole number or null (not the 32-bit `Int?`); `var` can be reassigned.
    // Why:      the clock reading is 64-bit, and null says no stop is standing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private sinceMs: number | null = null;
    // ```
    /** When the standing stop was first seen, or null. */
    private var sinceMs: Long? = null

    /** Whether the standing stop has been told, or is not to be. */
    private var spent: Boolean = false

    /**
     * One look of the poller.
     *
     * @param stopped whether the sound stands stopped for a failed read
     * @return true once per stop, when it has stood long enough
     */
    fun look(stopped: Boolean): Boolean {
        if (!stopped) {
            restart()
            return false
        }
        if (spent) {
            return false
        }
        // What:     `sinceMs ?: nowMs().also { sinceMs = it }` takes the stored reading, or else reads the clock and
        //           stores it; `also` runs the block and hands the value on.
        // Why:      the first look that sees the stop starts the wait.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const since = this.sinceMs ?? (this.sinceMs = this.nowMs());
        // ```
        /** When this stop was first seen. */
        val since: Long = sinceMs ?: nowMs().also { sinceMs = it }
        if (nowMs() - since < READ_STOP_GRACE_MS) {
            return false
        }
        spent = true
        return true
    }

    /** A pause, asked for or made by the phone: the stop that stands now is left as a pause. */
    fun hush() {
        spent = true
    }

    /** A play tries the read again, so a new failure is a new stop. */
    fun restart() {
        sinceMs = null
        spent = false
    }
}

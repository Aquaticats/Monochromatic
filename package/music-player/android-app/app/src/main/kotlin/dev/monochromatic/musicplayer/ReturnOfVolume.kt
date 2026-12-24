// What is done once a card or drive is mounted again: its provider is waited for, the waiting track is loaded, the
// facts that could not be written are written, and the measuring that was skipped is asked for again.
//
// A volume is mounted before its provider answers, so everything here waits for that. No Android types: a JVM test
// drives it with its own clock.

package dev.monochromatic.musicplayer

import android.util.Log
// What:     brings in `delay`, which waits without blocking the thread.
// Why:      the waits between tries must not hold the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// const delay = (ms: number) => new Promise(r => setTimeout(r, ms));
// ```
import kotlinx.coroutines.delay

/** Log tag of the return. */
private const val RETURN_TAG: String = "LeavingVolume"

/**
 * Milliseconds waited before each further try, growing, about twelve seconds in all: a provider that lists a card
 * does so within a few seconds of the mount, and a longer wait would leave a press of Play unanswered.
 */
internal val PROVIDER_WAITS_MS: List<Long> = listOf(100L, 200L, 400L, 800L, 1_600L, 3_200L, 6_400L)

// What:     a class whose constructor parameters are `private val` fields; `suspend (A) -> B` is an async function
//           type.
// Why:      each outside effect is passed in, so a test replaces it.
//
// In TS you'd write (pseudocode):
// ```ts
// class ReturnOfVolume { constructor(private controller, private answers: (f) => Promise<boolean>, ...) {} }
// ```
/**
 * Brings back what a leaving volume stopped.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class ReturnOfVolume {
 *   returned(folder: string, ejected: boolean): Promise<void>;
 * }
 * ```
 *
 * @param controller holds the waiting track
 * @param answers whether the provider answers for the volume at a folder, and for a track when one waits
 * @param writeFacts writes what the music folder's file could not take meanwhile
 * @param measureAgain asks for the measuring of whatever has no level yet
 * @param pause waits some milliseconds
 */
internal class ReturnOfVolume(
    private val controller: PlayerController,
    private val answers: suspend (folder: String, track: String?) -> Boolean,
    private val writeFacts: () -> Unit,
    private val measureAgain: () -> Unit,
    private val pause: suspend (Long) -> Unit = { milliseconds -> delay(milliseconds) },
) {
    // What:     `MutableSet` can be changed; plain `Set` cannot.
    // Why:      one wait per volume.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private waiting = new Set<string>();
    // ```
    /** Volumes being waited for now, so a press during the wait starts no second one. Main thread only. */
    private val waiting: MutableSet<String> = mutableSetOf()

    // What:     `suspend` is `async`: it may pause and go on later.
    // Why:      the provider is asked repeatedly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async returned(folder: string, ejected: boolean): Promise<void>
    // ```
    /**
     * The volume at [folder] is mounted: [ejected] says whether it had gone. Called on the main thread.
     *
     * A provider that does not answer in time changes nothing: the track keeps waiting with its place, and the next
     * press of Play asks again.
     */
    suspend fun returned(folder: String, ejected: Boolean) {
        // `add` answers false when it is there already.
        if (!waiting.add(folder)) {
            return
        }
        try {
            if (!answersInTime(folder)) {
                Log.w(RETURN_TAG, "the volume is mounted and its provider does not answer")
                controller.heldTrackStayedAway()
                return
            }
            controller.volumeReturned(folder, ejected)
            writeFacts()
            measureAgain()
        } finally {
            // `finally` runs however the block was left, so the volume can be waited for again.
            waiting.remove(folder)
        }
    }

    /** Asks until the provider answers, the waits run out, or the volume leaves once more. */
    private suspend fun answersInTime(folder: String): Boolean {
        // What:     `listOf(0L) + list` is a new list with a zero wait in front.
        // Why:      the first try is immediate.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const wait of [0, ...PROVIDER_WAITS_MS]) {
        // ```
        for (wait in listOf(0L) + PROVIDER_WAITS_MS) {
            pause(wait)
            if (LeavingVolumes.isLeaving(folder)) {
                return false
            }
            if (answers(folder, controller.trackHeldFor(folder))) {
                return true
            }
        }
        return false
    }
}

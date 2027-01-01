// What:     `package dev.monochromatic.musicplayer.core` places these values beside the code that uses them.
// Why:      The rule of when to write needs no Android type; the clock, the timer and the folder are passed in.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `private const val` is a file-local compile-time constant; `60_000L` is the 64-bit number 60000.
// Why:      Android can end the app in the middle of a long track; then at most a minute of its position is lost.
//           Each save writes the whole preference file and forces it to the flash, so not more often than needed.
//
// In TS you'd write (pseudocode):
// ```ts
// const POSITION_SAVE_MILLIS = 60_000;
// ```
/** Time between two saves of the position while audio plays on without anything else that saves it. */
private const val POSITION_SAVE_MILLIS: Long = 60_000L

// What:     A private immutable record.
// Why:      An unchanged place is recognized by comparing these three, and answers with the same time.
//
// In TS you'd write (pseudocode):
// ```ts
// type Written = { track: string; second: number; atNanos: bigint };
// ```
/** The place the folder was last asked to hold. */
private data class Written(val trackUri: String, val second: Long, val atNanos: Long)

// What:     `class Name(private val x: (A) -> Unit)` takes functions as constructor fields; `Unit` is `void`.
// Why:      Host tests replace the folder, the clock and the timer.
// Gotcha:   It is used from the main thread only, so its mutable fields have no lock.
//
// In TS you'd write (pseudocode):
// ```ts
// class LastPlaceKeeper { constructor(keepInFolder, nowNanos, later, saveAgain) {} }
// ```
/**
 * Decides when the music folder is written and gives every save its library and time.
 *
 * The folder is written when playback pauses or stops, when the track changes and when the app leaves the front,
 * never by the second, and not for an unchanged place.
 */
class LastPlaceKeeper(
    private val keepInFolder: (folder: String, trackUri: String, positionSecs: Double, writtenAtNanos: Long) -> Unit,
    private val nowNanos: () -> Long,
    private val later: (delayMillis: Long, task: () -> Unit) -> Unit,
    private val saveAgain: () -> Unit,
) {
    // What:     `var` is a reassignable field, like `let`.
    // Why:      While the folder's answer is awaited, a save must not remove the stored selection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // awaiting = false;
    // ```
    /** Whether the folder's place is still awaited. */
    var awaiting: Boolean = false

    /** The last place written or restored from the folder. */
    private var written: Written? = null

    /** The latest time of writing this keeper has stamped or been told of. */
    private var latestNanos: Long = 0L

    /** The track of the previous save. */
    private var previousTrack: String? = null

    /** Whether audio played at the previous save. */
    private var wasPlaying: Boolean = false

    /** Whether the next save while playing is already asked for. */
    private var tickAsked: Boolean = false

    // What:     `if (...) return` leaves early.
    // Why:      A second play of the same stretch needs one pending timer, not one per save.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (playing && !this.tickAsked) setTimeout(...);
    // ```
    /** Asks for one later save while audio plays. */
    private fun askForTheNextSave(playing: Boolean) {
        if (!playing || tickAsked) {
            return
        }
        tickAsked = true
        later(POSITION_SAVE_MILLIS) {
            tickAsked = false
            saveAgain()
        }
    }

    // What:     `session.copy(...)` makes a changed copy of an immutable record, like `{ ...session, a }`.
    //           `val x = a ?: return session` leaves early when `a` is null.
    // Why:      The store writes what it is given, so the library and time travel with the track they belong to.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stamp(session: Session, playing: boolean, leavingFront: boolean): Session
    // ```
    /**
     * Stamps one save and writes the folder when the place changed at a moment that writes.
     *
     * @param session what is about to be saved
     * @param playing whether audio plays now
     * @param leavingFront whether the app is leaving the front, or the service is ending
     * @return the save with its library and time
     */
    fun stamp(session: Session, playing: Boolean, leavingFront: Boolean): Session {
        /** Whether playback has just paused or stopped. */
        val stopped: Boolean = wasPlaying && !playing
        wasPlaying = playing
        askForTheNextSave(playing)
        /** Selected track of this save. */
        val trackUri: String = session.selected ?: return session
        /** Whether another track is selected than at the previous save. */
        val changedTrack: Boolean = previousTrack != trackUri
        previousTrack = trackUri
        /** Library the track lies in. */
        val library: String = libraryOfTrackUri(trackUri)
        /** Position in whole seconds. */
        val second: Long = wholeSeconds(session.positionSecs)
        /** Place last written or restored. */
        val last: Written? = written
        // What:     Compares the present place with the last written one.
        // Why:      An unchanged place keeps its time, so both places tie and a start needs no key store.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const unchanged = last?.track === trackUri && last.second === second;
        // ```
        /** Whether that place is the present one. */
        val unchanged: Boolean = last != null && last.trackUri == trackUri && last.second == second
        /** Time this save carries. */
        val atNanos: Long = if (unchanged && last != null) last.atNanos else maxOf(nowNanos(), latestNanos + 1)
        /** Whether this moment is one that writes the folder. */
        val writes: Boolean = stopped || changedTrack || leavingFront
        seen(atNanos)
        if (writes && !unchanged && library != MEDIA_LIBRARY) {
            written = Written(trackUri, second, atNanos)
            // What:     `toDouble` widens the whole second back to a float.
            // Why:      The folder's call takes seconds as a float.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // keepInFolder(library, trackUri, second, atNanos);
            // ```
            keepInFolder(library, trackUri, second.toDouble(), atNanos)
        }
        return session.copy(placeLibrary = libraryMark(trackUri), placeWrittenAtNanos = atNanos)
    }

    // What:     `Long?` may be null; `maxOf` is `Math.max`.
    // Why:      A clock set back must not make a newer place look older than one already stored, which the
    //           music folder's library guards against for its own file in the same way.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seen(atNanos: bigint | null): void { this.latest = max(this.latest, atNanos ?? 0n); }
    // ```
    /** Takes note of the time of a place that is stored somewhere. */
    fun seen(atNanos: Long?) {
        latestNanos = maxOf(latestNanos, atNanos ?: 0L)
    }

    // What:     Plain assignments.
    // Why:      A restored place is already in the folder: loading it is no track change to write, and the next
    //           save must carry the folder's time, not a newer one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // restored(trackUri, positionSecs, writtenAtNanos): void
    // ```
    /** Records that [trackUri] was restored from the folder's place. */
    fun restored(trackUri: String, positionSecs: Double, writtenAtNanos: Long) {
        written = Written(trackUri, wholeSeconds(positionSecs), writtenAtNanos)
        seen(writtenAtNanos)
        previousTrack = trackUri
    }
}

// The time between handing a track to the engine worker, behind the one that was heard, and being told that the
// worker took it. The worker closes the earlier track's output before it reads the new file, which can take seconds,
// and all that while the screen still names the earlier track. Plain code, so the host JVM checks it without the
// native engine.

package dev.monochromatic.musicplayer

// What:     `data class` is a record; `Double` is a 64-bit number with a
//           fraction (not the 32-bit `Float`), `Boolean` a yes or no.
// Why:      what was given up to get the earlier track back must be handed to whoever asks for that track again.
//
// In TS you'd write (pseudocode):
// ```ts
// type LeftBehind = { positionSec: number; wasPlaying: boolean };
// ```
/** Where the earlier track stood, and whether it was wanted playing, when the newer one was handed to the worker. */
data class LeftBehind(val positionSec: Double, val wasPlaying: Boolean)

/**
 * The load handed over behind a playing track that nobody has been told about yet, if any.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class HandedOverBehind {}
 * ```
 */
internal class HandedOverBehind {
    // What:     `data class` again; `Long` is a 64-bit whole number (not the 32-bit `Int`), `String?` a string or
    //           null; `var` can be reassigned, `val` cannot.
    // Why:      `number` is the worker's own 64-bit count of loads.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type Load = { uri: string; number: bigint; before: string | null; secondBefore: number; playedBefore: boolean };
    // ```
    /** One hand-over: the new track, its load number, and the track that was heard with its second and wish. */
    data class Load(
        val uri: String,
        val number: Long,
        val before: String?,
        val secondBefore: Double,
        var playedBefore: Boolean,
    )

    // What:     `var load: Load? = null` is a field holding a record or nothing; `private set` lets only this class
    //           assign it.
    // Why:      one hand-over is awaited at a time, the newest.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // load: Load | null = null;
    // ```
    /** The awaited hand-over, or null. */
    var load: Load? = null
        private set

    // What:     `load?.let { ... } ?: newer` runs the block when a hand-over is awaited, else keeps `newer`; `copy`
    //           makes a changed duplicate of a record, like TS's `{ ...newer, before }`.
    // Why:      a second hand-over before the first was told still leaves the same track as the one last heard: the
    //           one in between never was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // this.load = this.load ? { ...newer, before: this.load.before, ... } : newer;
    // ```
    /** Notes the hand-over [newer]. */
    fun handedOver(newer: Load) {
        this.load = this.load?.let { earlier ->
            newer.copy(
                before = earlier.before,
                secondBefore = earlier.secondBefore,
                playedBefore = earlier.playedBefore,
            )
        } ?: newer
    }

    /** Stops awaiting: the worker's take was told, or nobody wants it any more. */
    fun settled() {
        load = null
    }

    /** Stops awaiting and answers where the earlier track stood, or null when nothing was awaited. */
    fun withdraw(): LeftBehind? {
        /** The hand-over given up, if any. */
        val awaited: Load = load ?: return null
        load = null
        return LeftBehind(positionSec = awaited.secondBefore, wasPlaying = awaited.playedBefore)
    }

    /** A pause or a play reaches the earlier track too, which is the one a withdrawal brings back. */
    fun wish(play: Boolean) {
        load?.playedBefore = play
    }

    /** Whether the track that was heard before the hand-over lies on the volume mounted at [folder]. */
    fun heardLiesOn(folder: String): Boolean =
        // `?.let { }` answers null when there is no earlier track, and `== true` turns that into no.
        load?.before?.let { uri -> LeavingVolumes.liesOn(uri, folder) } == true
}

package dev.monochromatic.musicplayer

// What:     `Context` is Android's handle to the app; `runBlocking` runs a suspend function on this thread.
// Why:      the held tracks are registered later, from a plain background thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: await.
// ```
import android.content.Context
import kotlinx.coroutines.runBlocking

/**
 * Keeps the private cache from being asked about the tracks of a folder that holds its own levels, and tells it
 * about them when that folder turns out not to take them.
 *
 * `object` is a single instance for the process.
 */
internal object MusicFolderPrivateViews {
    /** The tracks of the last registration that was held back; `@Volatile` makes other threads see the write. */
    @Volatile
    private var held: List<Track> = emptyList()

    /** Folder [held] belongs to, to tell a new opening's held tracks from the same list. */
    @Volatile
    private var heldFolder: String? = null

    /** The tracks already registered with the private cache, so a second wake does not register them again. */
    @Volatile
    private var registeredFor: List<Track>? = null

    /**
     * The calls that register views; a test puts its own here. `var` can be assigned again, and `suspend` marks an
     * async function.
     */
    var registerViews: suspend (Context, List<Track>) -> Unit = { context, tracks ->
        TruePeakGain.registerViews(context, tracks)
    }

    /**
     * Runs [register] unless [tracks] belong to a folder that holds its own levels for now.
     *
     * Rows of a chosen folder read before its private views stood show no peak, so they are read again after.
     * `inline` pastes the body where it is called, so [register] may suspend there.
     */
    inline fun unlessHeld(context: Context, tracks: List<Track>, register: () -> Unit) {
        if (holdBack(context, tracks)) {
            return
        }
        register()
        if (folderOf(context, tracks) != null) {
            // `map` is TS's `Array.map`.
            MeasureInvalidation.report(tracks.namedBy { track -> track.uri })
        }
    }

    /** Chosen folder of the first track; a library comes from one source. */
    fun folderOf(context: Context, tracks: List<Track>): String? =
        tracks.firstOrNull()?.let { track -> MusicFolderMeasuring.folderOf(context, track.uri) }

    /** Whether [tracks] stay out of the private cache for now; when so they are remembered. */
    fun holdBack(context: Context, tracks: List<Track>): Boolean {
        /** Chosen folder of the tracks, without which nothing is held. */
        val folder: String = folderOf(context, tracks) ?: return false
        // Remembered before the place is asked: a folder that refuses between the two then finds them.
        if (folder != heldFolder || held !== tracks) {
            heldFolder = folder
            registeredFor = null
        }
        held = tracks
        return MusicFolderProcessOwner.of(context).known.placeOf(folder) != MusicFolderPlace.PRIVATE
    }

    /** Registers what was held back, once for the same held list. */
    @Synchronized
    fun register(context: Context) {
        /** Tracks to tell the private cache about. */
        val tracks: List<Track> = held
        if (tracks.isNotEmpty() && registeredFor !== tracks) {
            runBlocking { registerViews(context, tracks) }
            registeredFor = tracks
        }
    }
}

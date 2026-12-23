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

    /** Whether [tracks] stay out of the private cache for now; when so they are remembered. */
    fun holdBack(context: Context, tracks: List<Track>): Boolean {
        /** Chosen folder of the first track; a library comes from one source. */
        val folder: String = tracks.firstOrNull()
            ?.let { track -> MusicFolderMeasuring.folderOf(context, track.uri) } ?: return false
        if (MusicFolderProcessOwner.of(context).known.placeOf(folder) == MusicFolderPlace.PRIVATE) {
            return false
        }
        held = tracks
        return true
    }

    /** Registers what was held back. */
    fun register(context: Context) {
        /** Tracks to tell the private cache about. */
        val tracks: List<Track> = held
        if (tracks.isNotEmpty()) {
            runBlocking { TruePeakGain.registerViews(context, tracks) }
        }
    }
}

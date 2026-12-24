// Whether a volume that was just mounted can be read through the providers yet.

package dev.monochromatic.musicplayer

import android.content.Context
import android.net.Uri
import android.util.Log
import java.io.File

/** Log tag of the question. */
private const val ANSWERS_TAG: String = "LeavingVolume"

/**
 * Says whether the volume at [folder] answers: the waiting [track] opens, or, with none waiting, the mount folder can
 * be listed. Blocks, so it runs off the main thread.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function volumeAnswers(app: App, folder: string, track: string | null): boolean
 * ```
 */
internal fun volumeAnswers(context: Context, folder: String, track: String?): Boolean {
    if (track == null) {
        return File(folder).list() != null
    }
    return try {
        // The same call a load makes; `use` closes the file again at the end of the block.
        context.contentResolver.openFileDescriptor(Uri.parse(track), "r")?.use { true } ?: false
    } catch (expectedFailure: Exception) {
        Log.i(ANSWERS_TAG, "the waiting track does not open yet", expectedFailure)
        false
    }
}

// Whether a volume that was just mounted can be read through the providers yet.

package dev.monochromatic.musicplayer

import android.content.Context
// What:     brings in Android's address type.
// Why:      the provider takes a parsed address, not a string.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: URL
// ```
import android.net.Uri
import android.util.Log
// What:     brings in Java's path type.
// Why:      a mount folder is listed to see whether it answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readdirSync } from "node:fs";
// ```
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
        // What:     asks the provider for an open file; `?.use` closes it after the block; `?: false` answers false
        //           for no file.
        // Why:      only an open that works proves a load will.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { const f = await open(track); await f.close(); return true; } catch { return false; }
        // ```
        context.contentResolver.openFileDescriptor(Uri.parse(track), "r")?.use { true } ?: false
    } catch (expectedFailure: Exception) {
        Log.i(ANSWERS_TAG, "the waiting track does not open yet", expectedFailure)
        false
    }
}

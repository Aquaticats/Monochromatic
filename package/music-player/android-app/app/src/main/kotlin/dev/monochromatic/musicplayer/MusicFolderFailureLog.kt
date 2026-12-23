// The one warning line the music-folder cache writes for a caught failure, carrying only its class and operation.

// What:     `package dev.monochromatic.musicplayer` places the logger beside the cache code that calls it.
// Why:      Kotlin and Rust log the same operation names that identify a failed folder call.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.util.Log` writes to Android's logcat and Robolectric's ShadowLog.
// Why:      failure lines must be readable in logcat without ever containing provider words.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

/** Logcat tag of this store's failure lines. */
internal const val MUSIC_FOLDER_CACHE_LOG_TAG: String = "MusicFolderCache"

/**
 * Writes one operational failure line naming the operation and the caught exception class only.
 *
 * What:
 * `logMusicFolderFailure` logs the operation name, mapped result code and `failure.javaClass.name` without its message.
 * Why:
 * provider messages can hold folder and track names, so only the class and operation may leave the app.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function logMusicFolderFailure(operation: string, code: number, failure: Error): void {
 *   Log.w("MusicFolderCache", `operation ${operation} failed with code ${code} after ${failure.constructor.name}`);
 * }
 * ```
 *
 * @param operation short operation name written beside the failure
 * @param code mapped folder result code
 * @param failure caught exception whose class is logged
 */
internal fun logMusicFolderFailure(operation: String, code: Int, failure: Throwable) {
    Log.w(
        MUSIC_FOLDER_CACHE_LOG_TAG,
        "operation $operation failed with code $code after ${failure.javaClass.name}",
    )
}

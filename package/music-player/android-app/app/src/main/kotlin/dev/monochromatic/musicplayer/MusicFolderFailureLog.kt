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
/**
 * Keeps the first exception a provider operation caught, per thread, until Rust takes it.
 *
 * What:
 * `ThreadLocal` is one variable with a separate value for each thread.
 * Why:
 * the exception, not only a code, tells a read-only drive from another failure.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * let caught: Error | undefined; // TS has one thread
 * ```
 */
internal class MusicFolderCaughtFailure {
    /** The kept exception of the calling thread. */
    private val kept = ThreadLocal<Throwable>()

    /** Keeps [failure] unless an earlier one of this operation is kept: the first is the cause. */
    fun record(failure: Throwable) {
        if (kept.get() == null) {
            kept.set(failure)
        }
    }

    /** Forgets an earlier operation's exception, then runs [operation]. */
    fun <T> during(operation: () -> T): T {
        kept.remove()
        return operation()
    }

    /** Returns the kept exception and forgets it. */
    fun take(): Throwable? {
        /** The exception to hand over, or null. */
        val failure: Throwable? = kept.get()
        kept.remove()
        return failure
    }
}

internal fun logMusicFolderFailure(operation: String, code: Int, failure: Throwable) {
    Log.w(
        MUSIC_FOLDER_CACHE_LOG_TAG,
        "operation $operation failed with code $code after ${failure.javaClass.name}",
    )
}

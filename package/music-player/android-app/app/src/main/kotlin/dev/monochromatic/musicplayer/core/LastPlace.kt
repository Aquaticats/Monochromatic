// What:     `package dev.monochromatic.musicplayer.core` places these values beside the code that uses them.
// Why:      These rules need no Android type, so plain JVM tests reach every branch.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `floor` cuts a number down to its whole part.
// Why:      A position is compared and written in whole seconds, as the music folder keeps it.
//
// In TS you'd write (pseudocode):
// ```ts
// const floor = Math.floor;
// ```
import kotlin.math.floor

// What:     `const val` is a compile-time constant; the value is a made-up library name.
// Why:      Android's media library has no tree address, and its saves still need a library of their own, or a
//           save made there would count for the next chosen folder.
//
// In TS you'd write (pseudocode):
// ```ts
// const MEDIA_LIBRARY = "media library";
// ```
/** Library name of every track that lies in no chosen folder. */
const val MEDIA_LIBRARY: String = "media library"

// What:     `data class` is an immutable record with equality by value. `String?` is a string or null.
//           `Double` is a 64-bit float like a TS number, and `Long` a 64-bit integer (not the 32-bit `Int`).
// Why:      The music folder's file answers one of these; `trackUri` is null until the path is turned into an
//           address, and nanoseconds since 1970 need the 64 bits.
//
// In TS you'd write (pseudocode):
// ```ts
// type FolderPlace = { trackUri: string | null; path: string; positionSecs: number; writtenAtNanos: bigint };
// ```
/** The last track and position as the music folder holds them. */
data class FolderPlace(
    /** Address of the track, or null while only its path is known. */
    val trackUri: String?,
    /** Path below the opened folder. */
    val path: String,
    /** Position in seconds. */
    val positionSecs: Double,
    /** Time of writing in nanoseconds since 1970. */
    val writtenAtNanos: Long,
)

// What:     `enum class` is a closed list of named values.
// Why:      A start takes exactly one of these.
//
// In TS you'd write (pseudocode):
// ```ts
// type PlaceSource = "FOLDER" | "APP" | "NONE";
// ```
/** Which place a start takes. */
enum class PlaceSource {
    /** The music folder's file. */
    FOLDER,

    /** The app's own storage, whose track is sealed. */
    APP,

    /** No place; nothing is selected. */
    NONE,
}

// What:     A function whose body follows `=` returns that value. `substringBefore` cuts at the first
//           occurrence, and the `if` is an expression like a TS ternary.
// Why:      A track of a chosen folder has an address `<tree>/document/<id>`, so the library of a save is read
//           from the track itself and cannot lag behind a folder switch.
//
// In TS you'd write (pseudocode):
// ```ts
// const libraryOfTrackUri = (uri) => uri.includes("/tree/") ? uri.split("/document/")[0] : MEDIA_LIBRARY;
// ```
/** The chosen folder's tree address that a track address lies in, or [MEDIA_LIBRARY]. */
fun libraryOfTrackUri(trackUri: String): String =
    if (trackUri.contains("/tree/")) trackUri.substringBefore("/document/") else MEDIA_LIBRARY

// What:     Calls the SHA-256 helper of the read-only notice on the library's name.
// Why:      The app's storage must not hold a readable folder name.
//
// In TS you'd write (pseudocode):
// ```ts
// const libraryMark = (trackUri) => sha256(libraryOfTrackUri(trackUri));
// ```
/** The mark a save stores for the library of a track. */
fun libraryMark(trackUri: String): String = readOnlyFolderFingerprint(libraryOfTrackUri(trackUri))

// What:     `toLong` drops the fraction after `floor`.
// Why:      The folder keeps whole seconds, so two positions within one second are one place.
//
// In TS you'd write (pseudocode):
// ```ts
// const wholeSeconds = (secs) => Math.floor(Math.max(0, secs));
// ```
/** A position cut to whole seconds, never negative. */
fun wholeSeconds(positionSecs: Double): Long = floor(maxOf(positionSecs, 0.0)).toLong()

// What:     `?:` gives the right side when the left is null; `Long.MIN_VALUE` is the smallest 64-bit integer.
// Why:      A place without a time, saved before times were kept, loses to any folder place.
//
// In TS you'd write (pseudocode):
// ```ts
// function choosePlace(folder, appBelongs, appHasTrack, appWrittenAt): PlaceSource;
// ```
/**
 * Picks the place written last.
 *
 * @param folder the music folder's place, or null when the folder has none or did not answer
 * @param appCounts whether the app's own place has a track and was not saved for another library
 * @param appWrittenAtNanos time of the app's own save, or null when it carries none
 */
fun choosePlace(folder: FolderPlace?, appCounts: Boolean, appWrittenAtNanos: Long?): PlaceSource {
    // What:     An early `return` of one of two values.
    // Why:      With nothing in the folder only the app's own place is left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (folder === null) return appCounts ? "APP" : "NONE";
    // ```
    if (folder == null) {
        return if (appCounts) PlaceSource.APP else PlaceSource.NONE
    }
    // Equal times come from one write, and then the folder's readable path spares the key store.
    /** Whether the app's own place was written after the folder's. */
    val appIsNewer: Boolean = appCounts && (appWrittenAtNanos ?: Long.MIN_VALUE) > folder.writtenAtNanos
    return if (appIsNewer) PlaceSource.APP else PlaceSource.FOLDER
}

// What:     `package dev.monochromatic.musicplayer.core` places these values beside the code that uses them.
// Why:      These rules need no Android type, so plain JVM tests reach every branch.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `SharedFolderPlace` is the shared UniFFI record the crate's place rule reads.
// Why:      The local `FolderPlace` value crosses to the crate as the same four fields.
import dev.monochromatic.musicplayer.session.FolderPlace as SharedFolderPlace
// What:     `SharedPlaceSource` is the shared enum the crate returns.
// Why:      The app names the same FOLDER, APP and NONE values in Kotlin.
import dev.monochromatic.musicplayer.session.PlaceSource as SharedPlaceSource
// What:     `SharedChoosePlace` is the crate's start-place rule.
// Why:      The app calls one shared timestamp comparison instead of a Kotlin copy.
import dev.monochromatic.musicplayer.session.choosePlace as sharedChoosePlace
// What:     `sharedWholeSeconds` is the crate's whole-second cut.
// Why:      Both apps cut a position to the whole seconds the music folder keeps.
import dev.monochromatic.musicplayer.session.wholeSeconds as sharedWholeSeconds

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
/** Which place a start takes, shared from the crate. */
typealias PlaceSource = SharedPlaceSource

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
fun wholeSeconds(positionSecs: Double): Long = sharedWholeSeconds(positionSecs)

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
    /** The folder's place in the shared record, or null when the folder has none. */
    val sharedFolder: SharedFolderPlace? = folder?.let { place ->
        SharedFolderPlace(place.trackUri, place.path, place.positionSecs, place.writtenAtNanos)
    }
    return sharedChoosePlace(sharedFolder, appCounts, appWrittenAtNanos)
}

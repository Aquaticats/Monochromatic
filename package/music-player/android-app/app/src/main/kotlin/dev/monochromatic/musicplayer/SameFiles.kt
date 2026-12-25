// Whether two packed lists name the same files, so that one of them can be let go of.
//
// What:     `package ...` is this folder's namespace.
// Why:      The folder's owner and the background sweep compare the list they read with the one the app holds.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

// What:     `fun PackedTracks.holdsTheSameFiles` adds a method to `PackedTracks` from outside the class.
// Why:      A list is the same when every row has the same address and path, whatever else its columns hold.
//
// In TS you'd write (pseudocode):
// ```ts
// const holdsTheSameFiles = (a: PackedTracks, b: PackedTracks) => a.size === b.size && a.every(sameAs(b));
// ```
/** Whether [other] holds the same addresses at the same paths, in the same order. */
internal fun PackedTracks.holdsTheSameFiles(other: PackedTracks): Boolean =
    size == other.size && indices.all { at -> pathAt(at) == other.pathAt(at) && uriAt(at) == other.uriAt(at) }

/** Whether [other] holds the same files as this list with the same sizes and times, as a sweep's marks read them. */
internal fun PackedTracks.holdsTheSameSignedFiles(other: PackedTracks): Boolean =
    holdsTheSameFiles(other) && indices.all { at -> signatureAt(at) == other.signatureAt(at) }

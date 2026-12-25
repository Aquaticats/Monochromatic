// What addresses a sweep holds for every song of the library, read from the list the app holds.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

/**
 * What:     `fun sweepAddressesOf(library: List<Track>): List<String>` answers the address of every song of
 *           [library], in the list's order. `List<Track>` is a read-only list of track records, a sibling of
 *           `MutableList<Track>`; `List<String>` is a read-only list of text, a sibling of `MutableList<String>`.
 * Why:      Both sweeps ask the plan and the marks by a song's place, so each needs its address by place.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function sweepAddressesOf(library: readonly Track[]): readonly string[] { /* ... */ }
 * ```
 */
internal fun sweepAddressesOf(library: List<Track>): List<String> {
    // What:     `library.map { track -> track.uri }` calls the block for every track and builds a new
    //           `ArrayList` of the results; each element is the track's URI string.
    // Why:      This is the broken state the failing control sees: every address is held as a string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return library.map((track) => track.uri);
    // ```
    return library.map { track -> track.uri }
}

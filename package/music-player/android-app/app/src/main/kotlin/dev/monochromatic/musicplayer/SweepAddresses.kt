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
    // What:     `library.packedRows()` asks the list for the packed rows behind it, or null when it holds records
    //           only; `PackedTracks?` is the packed list or null, TS's `PackedTracks | undefined`.
    // Why:      the app's list has columns, so each address is made when read and none is held for a song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows: PackedTracks | undefined = library.packedRows();
    // ```
    /** The packed rows of the library, when the list is a view of them. */
    val rows: PackedTracks? = library.packedRows()
    // What:     `if (rows != null) PackedUris(rows) else ...` picks a read-only view over the address column of
    //           [rows], or a new list made by `library.map` when there are no rows.
    // Why:      a view makes each address only when a caller reads that place, so no second list of all addresses
    //           stands beside the packed list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return rows !== undefined ? new PackedUrisView(rows) : library.map((track) => track.uri);
    // ```
    return if (rows != null) PackedUris(rows) else library.map { track -> track.uri }
}

// Sizes and times by path, read out of a packed list only when somebody asks.
//
// What:     `package ...` is this folder's namespace.
// Why:      The folder's list carries each file's size and time in its rows; a map of them beside the list would hold
//           the same again for every song.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

/** The facts of [rows] by path; a row without size and time has none. Built at the first read, if there is one. */
internal class FactsInRows(private val rows: PackedTracks) : AbstractMap<String, FileFacts>() {
    // What:     `by lazy { ... }` runs the block at the first read and keeps its result.
    // Why:      A list whose rows already carry the facts never reads this map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get made() { return this.#made ??= build(); }
    // ```
    /** The whole map, made at the first read that needs one. */
    private val made: Map<String, FileFacts> by lazy {
        rows.indices
            .filter { at -> rows.sizeBytesAt(at) != 0L || rows.modifiedMsAt(at) != 0L }
            .associate { at -> rows.pathAt(at) to FileFacts(rows.sizeBytesAt(at), rows.modifiedMsAt(at)) }
    }

    /** Every path with its facts; reading it makes the map. */
    override val entries: Set<Map.Entry<String, FileFacts>> get() = made.entries

    /** Facts of the file at path [key]; null when the rows hold none for it. */
    override fun get(key: String): FileFacts? = made[key]
}

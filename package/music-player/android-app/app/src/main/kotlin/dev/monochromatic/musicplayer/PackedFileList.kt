package dev.monochromatic.musicplayer

/**
 * What:     `class PackedFileList` is a list of (address, path) pairs that stores no pair:
 *           `AbstractList` is the base that needs only `size` and `get`, and `get` makes the pair when asked.
 *           `<Pair<String, String>>` is the element type, like `Array<[string, string]>`.
 * Why:      The folder's owner keeps the list of its folder's file as long as the folder is open.
 *           Held this way it is the rows the app's own list holds, so it costs nothing more a song.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedFileList { constructor(readonly tracks: PackedTracks) {}
 *   get length() { return this.tracks.length; }
 *   at(i: number): [string, string] { return [this.tracks.uriAt(i), this.tracks.pathAt(i)]; } }
 * ```
 */
internal class PackedFileList(
    /** The rows, in the order of their paths. */
    val tracks: PackedTracks,
) : AbstractList<Pair<String, String>>() {
    /** How many tracks the list has. */
    override val size: Int get() = tracks.size

    /** The pair at a position, made anew on each call; `to` builds a two-part tuple. */
    override fun get(index: Int): Pair<String, String> = tracks.uriAt(index) to tracks.pathAt(index)
}

// The tracks of one page as the measure reads ask for them, each made when it is asked for.
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track

/**
 * What:     a read-only `List<Track>` over a page's entries, each with the address that [uris] holds for it.
 * Why:      the host asks for the page's tracks on every page change, and a list made whole there is an object and a
 *           search key for each track of a folder of a million songs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PageTracks implements ReadonlyArray<Track> {
 *   at(position: number): Track { return { uri: uris[items[position].index], displayPath: items[position].name }; }
 * }
 * ```
 *
 * @param items entries of the page, with load-order indices ascending
 * @param uris address of every track of the library by load-order index
 */
internal class PageTracks(
    private val items: List<PageEntry>,
    val uris: List<String>,
) : AbstractList<Track>(), RandomAccess {
    /** Entries of the page that have an address. */
    override val size: Int = addressed()

    // Indices ascend, so the entries that have an address are the first ones, and halving finds where they end.
    /** Counts the entries that have an address. */
    private fun addressed(): Int {
        /** Fewest entries that may have one. */
        var low = 0
        /** Most entries that may have one. */
        var high: Int = items.size
        while (low < high) {
            /** Entry halfway between the two. */
            val middle: Int = (low + high) ushr 1
            if (items.trackIndexAt(middle) < uris.size) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        return low
    }

    /** The load-order index in the library of the track at [index]. */
    fun libraryIndexAt(index: Int): Int = items.trackIndexAt(index)

    // What:     `uris[items.trackIndexAt(index)]` reads the address of one page row without making a Track.
    // Why:      a scroll check asks whether a row already has a measure and needs no display path for that.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // uriAt(index: number): string { return this.uris[this.items.trackIndexAt(index)]; }
    // ```
    /** The address of the track at [position] in the page. */
    fun uriAt(position: Int): String = uris[items.trackIndexAt(position)]

    /** The track at this position, made now. */
    override fun get(index: Int): Track {
        /** The page entry at this position. */
        val entry: PageEntry = items[index]
        return Track(uri = uris[entry.index], displayPath = entry.name)
    }

    /** Position on the page of the track with this load-order index, or -1. */
    fun positionOfTrack(trackIndex: Int): Int = items.positionOfTrack(trackIndex).takeIf { it < size } ?: -1

    /** Equal without reading for the same page and addresses, and different from another page without reading it. */
    override fun equals(other: Any?): Boolean =
        if (other is PageTracks) items.sharesDataWith(other.items) && uris === other.uris else super.equals(other)

    /** The hash of any list of the same tracks, as equality with one asks. */
    override fun hashCode(): Int = super.hashCode()
}

// What:     `uriAtPosition(tracks, position)` reads a page row's address without making a Track for a page.
// Why:      the scroll's tests count address builds, and reading an address should not also build its display path.
//
// In TS you'd write (pseudocode):
// ```ts
// const uriAtPosition = (tracks: Track[], position: number) =>
//   tracks instanceof PageTracks ? tracks.uriAt(position) : tracks[position].uri;
// ```
/** The address of the track at [position] of [tracks], read without making a track for a page. */
internal fun uriAtPosition(tracks: List<Track>, position: Int): String =
    if (tracks is PageTracks) tracks.uriAt(position) else tracks[position].uri

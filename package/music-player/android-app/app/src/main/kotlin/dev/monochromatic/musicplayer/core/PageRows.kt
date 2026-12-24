// The rows and headings of one page, each made when it is asked for, so that opening a page of a million songs makes
// as little as opening a page of a hundred.
package dev.monochromatic.musicplayer.core

/**
 * What:     a read-only `List<TrackListEntry>` (`AbstractList` supplies iteration and the rest from `size` and
 *           `get`). `RandomAccess` is a marker that says `get` is cheap. Rows carry no supporting line and no playing
 *           flag: the pane adds both to the rows it draws.
 * Why:      the track list asks only for the rows it lays out.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PageRows implements ReadonlyArray<TrackListEntry> {
 *   constructor(private readonly entries: PageEntries) {}
 *   at(position: number): TrackListEntry; // a heading or a row, made now
 * }
 * ```
 */
internal class PageRows(private val entries: PageEntries) : AbstractList<TrackListEntry>(), RandomAccess {
    /** Where this page's rows and headings stand. */
    private val layout: PageLayout = entries.layout

    /** Which page this is (`folder:Name` or `root:A`), or null for a page without tracks. */
    val page: String? = if (entries.isEmpty()) null else pageIdentityForDisplayPath(entries[0].name)

    /** Track rows and headings together. */
    override val size: Int get() = layout.entryCount

    /** The heading or row at this position, made now. */
    override fun get(index: Int): TrackListEntry {
        if (index < 0 || index >= size) {
            throw IndexOutOfBoundsException("entry $index of $size")
        }
        /** Number of the heading here, or -1. */
        val heading: Int = layout.headingAt(index)
        if (heading >= 0) {
            return TrackListEntry.HeaderEntry(layout.headingName(heading), layout.headingCount(heading))
        }
        /** Load-order index of the row's track. */
        val track: Int = layout.trackAt(index)
        /** Display path of the row's track, read once: the title and the supporting line are both made of it. */
        val path: String = entries.pathOfTrack(track)
        return TrackListEntry.RowEntry(
            TrackRowModel(
                indexInLibrary = track,
                title = trackTitleFor(path),
                supportingLine = null,
                isCurrent = false,
                displayPath = path,
            ),
        )
    }

    /** Load-order index of the track row at this position, or null at a heading or outside, reading no path. */
    fun trackIndexAt(position: Int): Int? =
        if (position < 0 || position >= size || isHeading(position)) null else layout.trackAt(position)

    /** Whether a heading stands at this entry position, without making the entry. */
    fun isHeading(position: Int): Boolean = layout.headingAt(position) >= 0

    /** Entry position of the row of the track with this load-order index, or -1. */
    fun positionOfTrack(trackIndex: Int): Int {
        /** Number of the track among the rows. */
        val row: Int = entries.rowOfTrack(trackIndex)
        return if (row < 0) -1 else layout.entryPositionOfRow(row)
    }

    /** Entry position of the nearest heading at or before [position], or -1. */
    fun headingPositionAtOrBefore(position: Int): Int = layout.headingPositionAtOrBefore(position)

    // What:     `equals` is what `==` and Compose's `remember` keys call.
    // Why:      rows of one page of one library are equal without looking at any. Rows of two libraries are told apart
    //           even with equal text, so that nothing kept by this comparison holds the older library alive.
    /** Whether [other] is the rows of the same page of the same library, or a plain list of the same entries. */
    override fun equals(other: Any?): Boolean =
        if (other is PageRows) entries.sharesDataWith(other.entries) else super.equals(other)

    /** The hash of any list of the same entries, as equality with one asks. */
    override fun hashCode(): Int = super.hashCode()
}

/**
 * The load-order indices of a page's track rows in the order the list shows them, read from the layout.
 *
 * Equal to another order of the same page of the same library, as [PageRows] is.
 */
internal class PageRowOrder(private val entries: PageEntries) : AbstractList<Int>(), RandomAccess {
    /** Where this page's rows stand. */
    private val layout: PageLayout = entries.layout

    /** As many as the page has track rows. */
    override val size: Int get() = layout.rowTracks.size

    /** Load-order index of the row with this number. */
    override fun get(index: Int): Int = layout.rowTracks[index]

    /** Number of the row of this track, or -1. */
    override fun indexOf(element: Int): Int = entries.rowOfTrack(element)

    /** Equal without reading for the same page of the same library. */
    override fun equals(other: Any?): Boolean =
        if (other is PageRowOrder) entries.sharesDataWith(other.entries) else super.equals(other)

    /** The hash of any list of the same numbers, as equality with one asks. */
    override fun hashCode(): Int = super.hashCode()
}

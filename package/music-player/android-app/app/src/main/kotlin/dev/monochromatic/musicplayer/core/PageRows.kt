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
    private val layout: PageLayout = entries.layout

    /** Which page this is (`folder:Name` or `root:A`), or null for a page without tracks. */
    val page: String? = if (entries.isEmpty()) null else pageIdentityForDisplayPath(entries[0].name)

    override val size: Int get() = layout.entryCount

    override fun get(index: Int): TrackListEntry {
        if (index < 0 || index >= size) {
            throw IndexOutOfBoundsException("entry $index of $size")
        }
        val heading: Int = layout.headingAt(index)
        if (heading >= 0) {
            return TrackListEntry.HeaderEntry(layout.headingName(heading), layout.headingCount(heading))
        }
        val track: Int = layout.trackAt(index)
        return TrackListEntry.RowEntry(
            TrackRowModel(
                indexInLibrary = track,
                title = trackTitleFor(entries.pathOfTrack(track)),
                supportingLine = null,
                isCurrent = false,
            ),
        )
    }

    /** Whether a heading stands at this entry position, without making the entry. */
    fun isHeading(position: Int): Boolean = layout.headingAt(position) >= 0

    /** Entry position of the row of the track with this load-order index, or -1. */
    fun positionOfTrack(trackIndex: Int): Int {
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

    override fun hashCode(): Int = super.hashCode()
}

/**
 * The load-order indices of a page's track rows in the order the list shows them, read from the layout.
 *
 * Equal to another order of the same page of the same library, as [PageRows] is.
 */
internal class PageRowOrder(private val entries: PageEntries) : AbstractList<Int>(), RandomAccess {
    private val layout: PageLayout = entries.layout

    override val size: Int get() = layout.rowTracks.size

    override fun get(index: Int): Int = layout.rowTracks[index]

    override fun indexOf(element: Int): Int = entries.rowOfTrack(element)

    override fun equals(other: Any?): Boolean =
        if (other is PageRowOrder) entries.sharesDataWith(other.entries) else super.equals(other)

    override fun hashCode(): Int = super.hashCode()
}

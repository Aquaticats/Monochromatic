// Where every track row and subfolder heading of one page stands, held as numbers. A folder of a million songs is one
// page, so what the list draws is worked out when the library is built, off the main thread, and a row is made only
// when somebody asks for it.
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track

private const val SEPARATOR: Char = '/'

/**
 * What:     the layout of one page. `IntArray` is `Int32Array`; `Array<String>?` may be null. [rowTracks] is the
 *           load-order index of each track row in the order the list shows them, and [headingPositions] the place of
 *           each heading among all entries (ascending).
 * Why:      a page whose rows stand in the page's own order shares the page's array and costs nothing here; another
 *           costs four bytes a track, and each heading four. A heading's text is read from the path of its first track
 *           when it is asked for, so no text is kept. Nothing here changes after it is made.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type PageLayout = { rowTracks: Int32Array; headingPositions: Int32Array; written: Heading[] | null };
 * ```
 *
 * @param names display path of every track of the library
 * @param written headings of a page with path segments the folder index drops, or null to read them from paths
 */
internal class PageLayout(
    val rowTracks: IntArray,
    private val headingPositions: IntArray,
    private val names: List<String>,
    private val written: List<TrackListEntry.HeaderEntry>?,
) {
    /** Track rows and headings together. */
    val entryCount: Int get() = rowTracks.size + headingPositions.size

    /** The number of the heading that stands at this entry position, or -1 when a track row does. */
    fun headingAt(position: Int): Int = headingPositions.binarySearch(position).coerceAtLeast(-1)

    /** Text of the heading with this number. */
    fun headingName(number: Int): String = written?.get(number)?.name ?: headingOf(names[rowTracks[firstRow(number)]])

    /** Track count of the heading with this number. */
    fun headingCount(number: Int): Int = written?.get(number)?.trackCount ?: (endRow(number) - firstRow(number))

    /** Number among the track rows of the first row under the heading with this number. */
    private fun firstRow(number: Int): Int = headingPositions[number] - number

    /** Number among the track rows just past the last row under the heading with this number. */
    private fun endRow(number: Int): Int =
        if (number + 1 < headingPositions.size) firstRow(number + 1) else rowTracks.size

    /** How many headings stand before this entry position. */
    private fun headingsBefore(position: Int): Int {
        val found: Int = headingPositions.binarySearch(position)
        return if (found >= 0) found else -(found + 1)
    }

    /** Load-order index of the track row at this entry position, which must not be a heading's. */
    fun trackAt(position: Int): Int = rowTracks[position - headingsBefore(position)]

    /** Entry position of the nearest heading at or before [position], or -1 when none comes before it. */
    fun headingPositionAtOrBefore(position: Int): Int {
        val before: Int = headingsBefore(position + 1)
        return if (before == 0) -1 else headingPositions[before - 1]
    }

    /** Entry position of the track row with this number among the rows. */
    fun entryPositionOfRow(row: Int): Int {
        // Halves the headings for how many stand before this row: heading `h` has `position - h` rows before it.
        var low = 0
        var high: Int = headingPositions.size
        while (low < high) {
            val middle: Int = (low + high) ushr 1
            if (firstRow(middle) <= row) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        return row + low
    }

    /**
     * Number among the track rows of the track with this load-order index, or -1 when the page has no such track.
     *
     * The indices rise within each run of rows, so each run is halved, and most are passed over by their two ends.
     * A page with headings written down (segments the folder index drops) is read through.
     */
    fun rowOf(trackIndex: Int): Int {
        if (written != null) {
            return rowTracks.indexOf(trackIndex)
        }
        // Run -1 is the rows before the first heading.
        for (number in -1 until headingPositions.size) {
            val from: Int = if (number < 0) 0 else firstRow(number)
            val to: Int = if (number < 0) {
                if (headingPositions.isEmpty()) rowTracks.size else headingPositions[0]
            } else {
                endRow(number)
            }
            if (to > from && trackIndex >= rowTracks[from] && trackIndex <= rowTracks[to - 1]) {
                val found: Int = rowTracks.binarySearch(trackIndex, from, to)
                if (found >= 0) {
                    return found
                }
            }
        }
        return -1
    }
}

/** The heading a track of a folder page stands under: the folders between the top one and the file, or empty. */
private fun headingOf(path: String): String {
    val first: Int = path.indexOf(SEPARATOR)
    val last: Int = path.lastIndexOf(SEPARATOR)
    if (first == last) {
        return ""
    }
    return path.substring(first + 1, last).split(SEPARATOR).fold("") { prefix, segment ->
        joinDisplayPath(prefix, segment)
    }
}

/**
 * The order the folder index lists subfolders in. Text with half of a surrogate pair cannot cross into the native
 * library that folds it, so such a page is ordered by code point alone, where it would otherwise end the app.
 */
private fun inHeadingOrder(headings: List<String>): List<String> =
    if (headings.any(::hasLoneSurrogate)) {
        headings.sortedWith(::compareByCodePoint)
    } else {
        headings.inRootOrder(::compareByCodePoint)
    }

/** Whether the text holds a surrogate that is not one of a pair. */
private fun hasLoneSurrogate(text: String): Boolean =
    text.codePoints().anyMatch { point -> point in Character.MIN_SURROGATE.code..Character.MAX_SURROGATE.code }

/** Whether no segment of the path is empty, `.` or `..`, which the folder index would drop. */
private fun isPlainPath(path: String): Boolean {
    var start = 0
    for (end in 0..path.length) {
        if (end == path.length || path[end] == SEPARATOR) {
            val length: Int = end - start
            if (length == 0 || (length <= 2 && path[start] == '.' && path[end - 1] == '.')) {
                return false
            }
            start = end + 1
        }
    }
    return true
}

/**
 * Lays out one page as the folder index does: a folder's own tracks first, then each subfolder's in name order.
 *
 * @param indices load-order indices of the page's tracks, ascending
 * @param names display path of every track of the library
 */
internal fun pageLayoutOf(indices: IntArray, names: List<String>): PageLayout {
    if (indices.any { index -> !isPlainPath(names[index]) }) {
        return layoutByFolderIndex(indices, names)
    }
    if (indices.isEmpty() || names[indices[0]].indexOf(SEPARATOR) < 0) {
        // A page of loose tracks: the rows are the page, in its own order.
        return PageLayout(indices, IntArray(0), names, written = null)
    }
    // Heading of each track of the page, numbered as first met; 0 is the folder's own tracks.
    val labels: MutableList<String> = mutableListOf("")
    val numbers: MutableMap<String, Int> = mutableMapOf("" to 0)
    val sectionOf = IntArray(indices.size)
    var previousPath = ""
    var previousSection = 0
    for (place in indices.indices) {
        val path: String = names[indices[place]]
        val folderEnd: Int = path.lastIndexOf(SEPARATOR) + 1
        // Neighbours mostly share their folder, which then needs no new text.
        val sameFolder: Boolean = previousPath.lastIndexOf(SEPARATOR) + 1 == folderEnd &&
            path.regionMatches(0, previousPath, 0, folderEnd)
        if (!sameFolder) {
            val label: String = headingOf(path)
            previousSection = numbers.getOrPut(label) {
                labels.add(label)
                labels.size - 1
            }
            previousPath = path
        }
        sectionOf[place] = previousSection
    }
    if (labels.size == 1) {
        return PageLayout(indices, IntArray(0), names, written = null)
    }
    val headings: List<String> = inHeadingOrder(labels.drop(1))
    val sizes = IntArray(labels.size)
    for (section in sectionOf) {
        sizes[section] += 1
    }
    // Where each section's next row goes among the rows.
    val next = IntArray(labels.size)
    val positions = IntArray(headings.size)
    var rows: Int = sizes[0]
    for ((heading, label) in headings.withIndex()) {
        val section: Int = numbers.getValue(label)
        next[section] = rows
        positions[heading] = rows + heading
        rows += sizes[section]
    }
    val rowTracks = IntArray(indices.size)
    for (place in indices.indices) {
        val section: Int = sectionOf[place]
        rowTracks[next[section]] = indices[place]
        next[section] += 1
    }
    // A page whose rows stand in its own order keeps no second array of them.
    val order: IntArray = if (rowTracks.contentEquals(indices)) indices else rowTracks
    return PageLayout(order, positions, names, written = null)
}

/** The layout of a page with segments the folder index drops, taken from that index itself. */
private fun layoutByFolderIndex(indices: IntArray, names: List<String>): PageLayout {
    val tracks: List<Track> = indices.map { index -> Track(uri = "", displayPath = names[index]) }
    val rows: MutableList<Int> = mutableListOf()
    val positions: MutableList<Int> = mutableListOf()
    val headings: MutableList<TrackListEntry.HeaderEntry> = mutableListOf()
    var position = 0
    for (item in folderIndex(tracks).flatMap { folder -> folder.items }) {
        when (item) {
            is FolderListItem.TrackItem -> rows.add(indices[item.row.indexInLibrary])
            is FolderListItem.SubfolderHeader -> {
                positions.add(position)
                headings.add(TrackListEntry.HeaderEntry(item.name, item.trackCount))
            }
        }
        position += 1
    }
    return PageLayout(rows.toIntArray(), positions.toIntArray(), names, headings)
}

// The supporting lines of one page's track rows, computed for a block of neighboring rows when its first row is drawn.
// The list of rows keeps its shape while the analysis publishes measures, so a new measure recomposes only that block,
// never the whole list (an ANR on a folder of thousands of tracks). This file is pure logic with no Compose imports, so
// it is unit-tested on the JVM.

// What:     `package dev.monochromatic.musicplayer.core` places the source beside the row entries it complements.
// Why:      The source evaluates the same template fields as the entries, so it shares their package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `class TrackRowLineSource(...)` answers the supporting line of any row of one page.
// Why:      The host builds the rows once per page, playing row and template. Each block of visible rows then asks this
//           source for its lines, so the work per analysis step is the visible blocks, not the page.
//
// In TS you'd write (pseudocode):
// ```ts
// class TrackRowLineSource {
//   constructor(template: string, pathOf: (i: number) => string | null,
//     measureOf: (i: number) => TrackMeasure | null) {}
//   lineOf(index: number): string | null { /* path of the row, its measure, the template */ }
// }
// ```
/**
 * Computes the supporting line of one page's track rows on demand, from each row's display path and its own measure.
 *
 * @param template track-row template text that every line is evaluated with
 * @param pathOf display path of a row of the page by load-order index, or null for a track of another page
 * @param measureOf returns the measure of the track at a load-order index, or null while it is unread; a reader that
 *     tracks state reads (a Compose composition) learns of a change to that measure through this call
 * @param folderNameAt folder a row's song lies in as its provider tells it, or null when that is not part of a
 *     virtual folder; an empty text means the provider told none, which shows nothing invented
 * @param unplayableOf answers whether the track at a load-order index could not be played, so its row says so
 */
class TrackRowLineSource(
    private val template: String,
    private val pathOf: (Int) -> String?,
    private val folderNameAt: ((Int) -> String?)? = null,
    private val unplayableOf: (Int) -> Boolean = { false },
    private val measureOf: (Int) -> TrackMeasure?,
) {
    /** Returns the supporting line of the row at [indexInLibrary], or null when the template shows nothing for it. */
    fun lineOf(indexInLibrary: Int, knownPath: String? = null): String? = linesOf(
        indices = listOf(indexInLibrary),
        knownPaths = if (knownPath == null) emptyMap() else mapOf(indexInLibrary to knownPath),
    )[indexInLibrary]

    /** Returns the supporting lines of the rows at [indices] from one batch call, skipping rows with no path. */
    fun linesOf(
        indices: List<Int>,
        knownPaths: Map<Int, String?> = emptyMap(),
    ): Map<Int, String?> {
        /** Number of requested rows. */
        val count: Int = indices.size
        if (count == 0) {
            return emptyMap()
        }
        /** Index of each live row, in input order. */
        val liveIndices: IntArray = IntArray(count)
        /** Display paths of the live rows. */
        val paths: Array<String> = Array(count) { "" }
        /** Provider-told folder names of the live rows. */
        val toldFolders: Array<String?> = arrayOfNulls(count)
        /** Effective folder names of the live rows. */
        val folders: Array<String> = Array(count) { "" }
        /** Durations of the live rows. */
        val lengths: DoubleArray = DoubleArray(count)
        /** Duration presence flags of the live rows. */
        val lengthPresent: ByteArray = ByteArray(count)
        /** Exact peak values of the live rows. */
        val peakDbtps: DoubleArray = DoubleArray(count)
        /** Peak presence flags of the live rows. */
        val peakPresent: ByteArray = ByteArray(count)
        /** Peak exact flags of the live rows. */
        val peakExact: ByteArray = ByteArray(count)
        /** Unplayable flags of the live rows. */
        val unplayableFlags: ByteArray = ByteArray(count)
        /** Number of rows that carry a display path. */
        var liveCount: Int = 0
        for (position in 0 until count) {
            /** Load-order index of the row at this position. */
            val index: Int = indices[position]
            /** Display path of the row, or null when the index is not on this page. */
            val path: String? = if (knownPaths.containsKey(index)) knownPaths[index] else pathOf(index)
            if (path == null) {
                continue
            }
            /** The row's measure, read once for this batch. */
            val measure: TrackMeasure? = measureOf(index)
            /** Folder the provider told for this row, when this source is a virtual folder. */
            val toldFolder: String? = folderNameAt?.invoke(index)
            liveIndices[liveCount] = index
            paths[liveCount] = path
            toldFolders[liveCount] = toldFolder
            folders[liveCount] = toldFolder ?: folderOf(path)
            /** Duration of this row, or null when unknown. */
            val duration: Double? = measure?.durationSec
            if (duration != null) {
                lengths[liveCount] = duration
                lengthPresent[liveCount] = 1
            }
            /** Peak in dBTP of this row, or null when unknown. */
            val peak: Double? = measure?.peakDbtp
            if (peak != null) {
                peakDbtps[liveCount] = peak
                peakPresent[liveCount] = 1
            }
            if (measure?.peakExact == true) {
                peakExact[liveCount] = 1
            }
            if (unplayableOf(index)) {
                unplayableFlags[liveCount] = 1
            }
            liveCount += 1
        }
        /** Results keyed by each index in input order. */
        val results: MutableMap<Int, String?> = LinkedHashMap(count * 2)
        for (index in indices) {
            results[index] = null
        }
        if (liveCount == 0) {
            return results
        }
        /** Paths trimmed to the live rows. */
        val livePaths: Array<String> =
            if (liveCount == count) paths else Array(liveCount) { position -> paths[position] }
        /** Effective folders trimmed to the live rows. */
        val liveFolders: Array<String> =
            if (liveCount == count) folders else Array(liveCount) { position -> folders[position] }
        /** Lengths trimmed to the live rows. */
        val liveLengths: DoubleArray = if (liveCount == count) lengths else lengths.copyOf(liveCount)
        /** Duration flags trimmed to the live rows. */
        val liveLengthPresent: ByteArray = if (liveCount == count) lengthPresent else lengthPresent.copyOf(liveCount)
        /** Peaks trimmed to the live rows. */
        val livePeakDbtps: DoubleArray = if (liveCount == count) peakDbtps else peakDbtps.copyOf(liveCount)
        /** Peak flags trimmed to the live rows. */
        val livePeakPresent: ByteArray = if (liveCount == count) peakPresent else peakPresent.copyOf(liveCount)
        /** Peak exact flags trimmed to the live rows. */
        val livePeakExact: ByteArray = if (liveCount == count) peakExact else peakExact.copyOf(liveCount)
        /** Unplayable flags trimmed to the live rows. */
        val liveUnplayable: ByteArray = if (liveCount == count) unplayableFlags else unplayableFlags.copyOf(liveCount)
        /** Primary batch lines for the live rows. */
        val primary: Array<String> = TemplateBridge.rowLines(
            template = template,
            paths = livePaths,
            folders = liveFolders,
            lengths = liveLengths,
            lengthPresent = liveLengthPresent,
            peakDbtps = livePeakDbtps,
            peakPresent = livePeakPresent,
            peakExact = livePeakExact,
            unplayable = liveUnplayable,
        )
        /** Whether some virtual-folder row has a folder name to prefix, so a second evaluation is needed. */
        var needsWithoutFolder: Boolean = false
        if (folderNameAt != null) {
            for (position in 0 until liveCount) {
                if (!toldFolders[position]?.trim().isNullOrEmpty()) {
                    needsWithoutFolder = true
                    break
                }
            }
        }
        /** Batch lines of the live rows with an empty folder field, or null when no prefix check needs them. */
        val withoutFolder: Array<String>? = if (needsWithoutFolder) {
            /** Empty folder names passed for the prefix check. */
            val emptyFolders: Array<String> = Array(liveCount) { "" }
            TemplateBridge.rowLines(
                template = template,
                paths = livePaths,
                folders = emptyFolders,
                lengths = liveLengths,
                lengthPresent = liveLengthPresent,
                peakDbtps = livePeakDbtps,
                peakPresent = livePeakPresent,
                peakExact = livePeakExact,
                unplayable = liveUnplayable,
            )
        } else {
            null
        }
        /** Whether this source is a virtual folder whose provider supplies folder names. */
        val virtualFolder: Boolean = folderNameAt != null
        for (position in 0 until liveCount) {
            /** Index of this live row. */
            val index: Int = liveIndices[position]
            /** Primary line of this row, or null when empty. */
            val line: String? = primary[position].ifEmpty { null }
            /** The provider's folder name without surrounding blanks. */
            val folderName: String = toldFolders[position]?.trim().orEmpty()
            /** Line with an empty folder field, compared with [line]. */
            val without: String? = withoutFolder?.get(position)?.ifEmpty { null }
            // A template that already shows the folder field needs no prefix: its own line already names it.
            results[index] = if (unplayableFlags[position] != 0.toByte()) {
                UNPLAYABLE_ROW_TEXT
            } else if (!virtualFolder || folderName.isEmpty() || line != without) {
                line
            } else if (line.isNullOrBlank()) {
                folderName
            } else {
                "$folderName · $line"
            }
        }
        return results
    }

    /** Builds the source of one page. */
    companion object {
        // What:     `fun forPage(...)` builds the source of one page from its entries.
        // Why:      The source needs each row's display path by index, which the page entries already hold.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const forPage = (pageItems, template, measureOf) =>
        //   new TrackRowLineSource(template, (i) => pageItems[positionOfTrack(pageItems, i)]?.name ?? null, measureOf);
        // ```
        /** Builds the source of one page, which looks a row's display path up when the row is drawn. */
        fun forPage(
            pageItems: List<PageEntry>,
            template: String,
            folderNameAt: ((Int) -> String?)? = null,
            unplayableOf: (Int) -> Boolean = { false },
            measureOf: (Int) -> TrackMeasure?,
        ): TrackRowLineSource = TrackRowLineSource(
            template = template,
            pathOf = { index ->
                /** Position of the track on the page, or -1. */
                val position: Int = pageItems.positionOfTrack(index)
                if (position < 0) null else pageItems[position].name
            },
            folderNameAt = folderNameAt,
            unplayableOf = unplayableOf,
            measureOf = measureOf,
        )
    }
}

// The supporting lines of one page's track rows, computed row by row when a row is drawn. The list of rows keeps its
// shape while the analysis publishes measures, so a new measure recomposes only the row it belongs to, never the whole
// list (an ANR on a folder of thousands of tracks). This file is pure logic with no Compose imports, so it is
// unit-tested on the JVM.

// What:     `package dev.monochromatic.musicplayer.core` places the source beside the row entries it complements.
// Why:      The source evaluates the same template fields as the entries, so it shares their package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `class TrackRowLineSource(...)` answers the supporting line of any row of one page.
// Why:      The host builds the rows once per page, playing row and template. Each visible row then asks this source
//           for its own line, reading its own measure, so the work per analysis step is the visible rows, not the page.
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
    fun lineOf(indexInLibrary: Int, knownPath: String? = null): String? {
        /** Display path of the row, or null when the index is not on this page. */
        val displayPath: String = knownPath ?: pathOf(indexInLibrary) ?: return null
        if (unplayableOf(indexInLibrary)) {
            return UNPLAYABLE_ROW_TEXT
        }
        /** The row's measure, read once for every evaluation of its line. */
        val measure: TrackMeasure? = measureOf(indexInLibrary)
        /** Folder the provider told for this row, when this source is a virtual folder. */
        val toldFolder: String? = folderNameAt?.invoke(indexInLibrary)
        /** Template line with the folder the provider told, or with no folder when it told none. */
        val line: String? = supportingLineOf(
            displayPath = displayPath,
            measure = measure,
            template = template,
            folderOverride = toldFolder,
        )
        if (folderNameAt == null) {
            return line
        }
        /** The provider's folder name without surrounding blanks. */
        val folderName: String = toldFolder?.trim().orEmpty()
        if (folderName.isEmpty()) {
            return line
        }
        // A template that already shows the folder field needs no prefix: its own line already names it.
        /** Template line with no folder, to see whether the template itself names the folder. */
        val withoutFolder: String? = supportingLineOf(
            displayPath = displayPath,
            measure = measure,
            template = template,
            folderOverride = "",
        )
        if (line != withoutFolder) {
            return line
        }
        return if (line.isNullOrBlank()) folderName else "$folderName · $line"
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

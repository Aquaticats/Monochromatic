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
 */
class TrackRowLineSource(
    private val template: String,
    private val pathOf: (Int) -> String?,
    private val measureOf: (Int) -> TrackMeasure?,
) {
    /** Returns the supporting line of the row at [indexInLibrary], or null when the template shows nothing for it. */
    fun lineOf(indexInLibrary: Int, knownPath: String? = null): String? {
        /** Display path of the row, or null when the index is not on this page. */
        val displayPath: String = knownPath ?: pathOf(indexInLibrary) ?: return null
        return supportingLineOf(displayPath = displayPath, measure = measureOf(indexInLibrary), template = template)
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
            measureOf: (Int) -> TrackMeasure?,
        ): TrackRowLineSource = TrackRowLineSource(
            template = template,
            pathOf = { index ->
                /** Position of the track on the page, or -1. */
                val position: Int = pageItems.positionOfTrack(index)
                if (position < 0) null else pageItems[position].name
            },
            measureOf = measureOf,
        )
    }
}

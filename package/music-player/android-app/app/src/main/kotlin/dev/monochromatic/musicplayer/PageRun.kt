// The run of a page that one read of measures asks about.

// What:     `package ...` is this folder's namespace.
// Why:      The reads of `TrackMeasures` are its callers.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

// What:     `measureWindow` answers which places of a page one read asks about.
// Why:      The bound is shared with the check that a page still needs a read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { measureWindow } from './core/MeasureBounds';
// ```
import dev.monochromatic.musicplayer.core.measureWindow

// What:     `PageTracks` is the view of one page's songs over the library's addresses.
// Why:      A page over the packed list is cut to a run of its rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PageTracks } from './core/PageTracks';
// ```
import dev.monochromatic.musicplayer.core.PageTracks

/** The songs of one read, and where the screen's first row stands among them (negative when no screen is named). */
internal class PageRun(val songs: List<Track>, val screenStart: Int) {
    // What:     `companion object` holds what is called on the class itself.
    // Why:      A run is made from a page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // static of(page: Track[], screenStart: number): PageRun
    // ```
    /** Makes runs. */
    companion object {
        /**
         * The run of [page] around [screenStart]: the page itself when it is short. A run of a page over the packed
         * list stands over that list's rows, so each song's size and time are read from them.
         */
        fun of(page: List<Track>, screenStart: Int): PageRun {
            /** Places of the page asked about. */
            val window: IntRange = measureWindow(page.size, screenStart.coerceAtLeast(0))
            /** The packed rows behind the page, when it has them. */
            val list: PackedTracks? = ((page as? PageTracks)?.uris as? PackedUris)?.packed
            // A page over packed rows always becomes a slice of those rows, so a read keeps their place and facts.
            if (page is PageTracks && list != null) {
                /** The songs of the run over the packed rows. */
                val songs: List<Track> = LibraryRows(
                    list.slice(IntArray(window.count()) { at -> list.order[page.libraryIndexAt(window.first + at)] }),
                )
                return PageRun(songs, if (screenStart < 0) screenStart else screenStart - window.first)
            }
            if (window.first == 0 && window.last == page.size - 1) {
                return PageRun(page, screenStart)
            }
            /** The songs of the run. */
            val songs: List<Track> = page.subList(window.first, window.last + 1)
            return PageRun(songs, if (screenStart < 0) screenStart else screenStart - window.first)
        }

        // What:     `ofPositions(page, positions)` cuts [page] to the page rows at [positions], in that order.
        // Why:      a scroll asks only for the rows that came into view and need a measure, not a whole window.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // static ofPositions(page: Track[], positions: number[]): PageRun {
        //   const list = (page as PageTracks)?.packed;
        //   const songs = list
        //     ? positions.map((p) => list.row(page.libraryIndexAt(p)))
        //     : positions.map((p) => page[p]);
        //   return new PageRun(songs, -1);
        // }
        // ```
        /** The tracks at [positions] of [page], in the order given, with no screen position among them. */
        fun ofPositions(page: List<Track>, positions: List<Int>): PageRun {
            /** The packed rows behind the page, when it has them. */
            val list: PackedTracks? = ((page as? PageTracks)?.uris as? PackedUris)?.packed
            if (page is PageTracks && list != null) {
                /** The songs of the run over the packed rows. */
                val songs: List<Track> = LibraryRows(
                    list.slice(IntArray(positions.size) { at -> list.order[page.libraryIndexAt(positions[at])] }),
                )
                return PageRun(songs, -1)
            }
            /** The songs of the run, each asked of the plain list. */
            val songs: List<Track> = positions.map { at -> page[at] }
            return PageRun(songs, -1)
        }
    }
}

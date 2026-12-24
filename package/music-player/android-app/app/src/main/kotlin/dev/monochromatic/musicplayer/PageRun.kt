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
            if (window.first == 0 && window.last == page.size - 1) {
                return PageRun(page, screenStart)
            }
            /** The packed rows behind the page, when it has them. */
            val list: PackedTracks? = ((page as? PageTracks)?.uris as? PackedUris)?.packed
            /** The songs of the run. */
            val songs: List<Track> = if (page is PageTracks && list != null) {
                LibraryRows(
                    PackedTracks(
                        list.rows,
                        IntArray(window.count()) { at -> list.order[page.libraryIndexAt(window.first + at)] },
                    ),
                )
            } else {
                page.subList(window.first, window.last + 1)
            }
            return PageRun(songs, if (screenStart < 0) screenStart else screenStart - window.first)
        }
    }
}

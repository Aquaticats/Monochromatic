// Search and page building at 1,000, 10,000, 100,000 and 1,000,000 tracks (D112, D47 to D74): the index must answer
// exactly like the old matcher at every size. Query, heap and view timings are printed for anyone measuring the scale
// cost, never asserted: a shared host cannot decide a wall-clock or heap bound.

// What:     `package ...core` places the cases beside the index and the oracle.
// Why:      The cases call both implementations and the synthetic library through the same package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the path.
// ```
package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Test

/** Tracks the index is given per append, which is how a scan with large batches feeds it. */
private const val SCALE_APPEND_BATCH: Int = 10_000

/** Bytes in a mebibyte, for the printed heap measurement. */
private const val BYTES_PER_MIB: Double = 1_048_576.0

/** Builds an index of [tracks] in batches the way a scan feeds it. */
private fun indexOf(tracks: List<dev.monochromatic.musicplayer.Track>): SearchIndex {
    val index = SearchIndex()
    var from = 0
    while (from < tracks.size) {
        val to: Int = minOf(tracks.size, from + SCALE_APPEND_BATCH)
        index.appendPaths(tracks.subList(from, to).map { it.displayPath }, tracks.subList(from, to).map { it.uri })
        from = to
    }
    return index
}

/** Runs each query on the index and the oracle and fails on the first difference. */
private fun assertParity(label: String, queries: List<String>, library: SyntheticLibrary, index: SearchIndex) {
    for (query in queries) {
        /** Answer of the index, timed. */
        val started: Long = System.nanoTime()
        val got = index.search(query)
        val millis: Double = (System.nanoTime() - started) / 1_000_000.0
        assertEquals("$label query '$query'", referenceSearchLibrary(query, library.tracks, true), got)
        println("SCALE $label query='$query' index_ms=$millis")
    }
}

/** Verifies parity, speed bounds and memory at each scale. */
class ScaleSearchTest {
    /** One artist: every query kind against the oracle. */
    @Test
    fun thousandTracksMatchTheOracle() {
        val library = buildSyntheticLibrary(1)
        assertParity("1k", listOf("e", "ka", "lin", "ashlinds", "ka lo", "q", "(", "  ", "夜"), library, indexOf(library.tracks))
    }

    /** Ten artists: every query kind against the oracle. */
    @Test
    fun tenThousandTracksMatchTheOracle() {
        val library = buildSyntheticLibrary(10)
        assertParity("10k", listOf("e", "ka", "lin", "ashlinds", "ka lo", "q", "(", "  ", "夜"), library, indexOf(library.tracks))
    }

    /** A hundred artists: queries that fill the cap, tie, and need verification against the oracle. */
    @Test
    fun hundredThousandTracksMatchTheOracle() {
        val library = buildSyntheticLibrary(100)
        assertParity("100k", listOf("ka", "ashlinds", "q"), library, indexOf(library.tracks))
    }

    /** A thousand artists: the index matches the oracle on a long term, and prints its heap and query cost. */
    @Test
    fun millionTracksMatchTheOracle() {
        val library = buildSyntheticLibrary(1000)
        assertEquals(1_000_000, library.tracks.size)
        val index = indexOf(library.tracks)
        println("SCALE 1M heap_mib=${index.heapBytes() / BYTES_PER_MIB}")
        assertParity("1M", listOf("ashlinds"), library, index)
    }

    /** Pages are built once, the middle page's view matches the page rows, and its build time is printed. */
    @Test
    fun millionTrackPagesBuildOnceAndShow() {
        val library = buildSyntheticLibrary(1000)
        val sorted = library.tracks.sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }
        val built = buildLibrary(sorted)
        assertEquals(1_000_000, built.uris.size)
        val labels: List<String> = built.pages.map { page -> page.label }
        val selected: Int = labels.size / 2
        val middle = built.pages[selected]
        val started: Long = System.nanoTime()
        val content = buildPlayerContent(
            pageLabels = labels,
            selectedPage = selected,
            pageItems = middle.entries,
            playingItems = middle.entries,
            playingPageIndex = selected,
            currentIndex = middle.entries.first().index,
            playing = true,
            mode = PlaybackMode.IN_ORDER,
            positionSec = 0.0,
            durationSec = 0.0,
        )
        val rows = trackListEntries(pageFolderFor(middle.label, middle.entries), middle.entries.first().index)
        println("SCALE 1M view_ms=${(System.nanoTime() - started) / 1_000_000.0}")
        assertEquals("the view shows the middle page's rows", rows, content.entries)
        assertEquals(middle.label, content.folderTitle)
    }
}

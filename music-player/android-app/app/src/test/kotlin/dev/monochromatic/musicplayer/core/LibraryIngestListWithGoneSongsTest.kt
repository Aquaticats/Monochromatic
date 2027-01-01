// A scan that takes a packed list which has lost songs: its rows are not all songs of it.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.LibraryRows
import dev.monochromatic.musicplayer.PackedTracks
import dev.monochromatic.musicplayer.PackedTracksBuilder
import dev.monochromatic.musicplayer.Track
import java.util.concurrent.Executors
import org.junit.Assert.assertEquals
import org.junit.Test

/** The first batch of a scan is a list whose order is shorter than its rows. */
class LibraryIngestListWithGoneSongsTest {
    /** The library and what Search is told are the songs of the list, and not the row that left it. */
    @Test
    fun theSongThatLeftIsNotTaken() {
        val builder = PackedTracksBuilder()
        for (name in listOf("a", "b", "c", "d")) {
            builder.add(uri = "u-$name-x", displayPath = "A/$name", sizeBytes = 1L, modifiedMs = 1L)
        }
        val whole: PackedTracks = builder.snapshot()
        // The second song is gone: its row stays, and the order passes it by.
        val listed = LibraryRows(PackedTracks(whole.rows, intArrayOf(whole.order[0], whole.order[2], whole.order[3])))
        val expected: List<Track> = listed.toList()
        SearchService(deliver = {}).use { service ->
            val ingest = LibraryIngest(
                feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
                install = { true },
                executor = Executors.newSingleThreadScheduledExecutor(),
                minIntervalNanos = Long.MAX_VALUE / 8,
            )
            try {
                ingest.accept(listed)
                val final: FinalLibrary = ingest.finish()
                assertEquals(expected, final.built.tracks.toList())
                val found: PathsAndAddresses = final.inFoundOrder
                assertEquals(
                    expected.map { track -> track.uri },
                    (0 until found.size).map { at -> found.uriAt(at) }.sorted(),
                )
            } finally {
                ingest.cancel()
            }
        }
    }
}

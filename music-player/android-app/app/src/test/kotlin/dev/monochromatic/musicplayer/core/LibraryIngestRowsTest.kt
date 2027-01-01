// A scan's songs are one packed list: the ingest and the library build read its rows where they lie, so a batch added
// to a list of a million songs makes no record for any row.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.AddedRows
import dev.monochromatic.musicplayer.PackedBacked
import dev.monochromatic.musicplayer.PackedTracks
import dev.monochromatic.musicplayer.PackedTracksBuilder
import dev.monochromatic.musicplayer.PackedUris
import dev.monochromatic.musicplayer.RowBatch
import dev.monochromatic.musicplayer.Track
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** Songs the list holds before the batch under test. */
private const val SONGS: Int = 1_000_000

/** Songs of the batch added to them. */
private const val BATCH: Int = 4_096

/** Longest wait for one publication. */
private const val WAIT_SECONDS: Long = 60L

/** A batch of rows that counts every record asked of it. */
private class CountedBatch(private val batch: AddedRows, private val asked: AtomicInteger) :
    RowBatch by batch {
    override val size: Int get() = batch.size

    override fun get(index: Int): Track {
        asked.incrementAndGet()
        return batch[index]
    }
}

/** A view of a packed list that counts every record asked of it. */
private class CountedList(override val packed: PackedTracks, private val asked: AtomicInteger) :
    AbstractList<Track>(),
    PackedBacked {
    override val size: Int get() = packed.size

    override fun get(index: Int): Track {
        asked.incrementAndGet()
        return packed[index]
    }
}

/** What taking a batch of a scan into a large list makes. */
class LibraryIngestRowsTest {
    /** The path of song [number]; the addresses end in no number, so plain Java can pack them. */
    private fun pathOf(number: Int): String = "Artist " + number / 1_000 + "/Song " + number + ".flac"

    /** Adds the songs from [from] up to [to] to [builder]. */
    private fun add(builder: PackedTracksBuilder, from: Int, to: Int) {
        for (number in from until to) {
            builder.add(uri = "u-" + number + "-x", displayPath = pathOf(number), sizeBytes = 1L, modifiedMs = 1L)
        }
    }

    /** A batch added to a million songs is published and no record is made of any of its rows. */
    @Test
    fun aBatchIntoAMillionSongsMakesNoRow() {
        val asked = AtomicInteger()
        val installed = CopyOnWriteArrayList<BuiltLibrary>()
        SearchService(deliver = {}).use { service ->
            val executor = Executors.newSingleThreadScheduledExecutor()
            val ingest = LibraryIngest(
                feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses())),
                install = { built -> installed.add(built) },
                executor = executor,
                minIntervalNanos = 0L,
                // A clock that stands still: the pause after a publication is a multiple of what that one took, and on
                // a busy machine the pause after a million songs alone would outlast the wait below.
                clock = { 0L },
            )
            try {
                val builder = PackedTracksBuilder()
                add(builder, 0, SONGS)
                ingest.accept(CountedBatch(AddedRows(builder.rowsAdded(), 0, SONGS), asked))
                waitUntilBlocking("the million to be shown", TimeUnit.SECONDS.toMillis(WAIT_SECONDS)) {
                    ingest.shown == SONGS
                }
                add(builder, SONGS, SONGS + BATCH)
                ingest.accept(CountedBatch(AddedRows(builder.rowsAdded(), SONGS, SONGS + BATCH), asked))
                waitUntilBlocking("the batch to be shown", TimeUnit.SECONDS.toMillis(WAIT_SECONDS)) {
                    ingest.shown == SONGS + BATCH
                }
                val final = ingest.finish()
                assertEquals(SONGS + BATCH, final.built.tracks.size)
                assertTrue(final.built.uris is PackedUris)
                assertEquals("records made of the batches' rows", 0, asked.get())
                ingest.complete(final)
            } finally {
                ingest.cancel()
            }
        }
    }

    /** Building a library over a packed list makes no record for a row, and finding an address makes none. */
    @Test
    fun aLibraryOverAPackedListMakesNoRow() {
        val asked = AtomicInteger()
        val builder = PackedTracksBuilder()
        add(builder, 0, BATCH)
        val built = buildLibrary(CountedList(builder.snapshot(), asked), "u-7-x")
        assertEquals(built.hintIndex, built.uris.indexOf("u-7-x"))
        assertEquals("u-7-x", built.uris[built.hintIndex])
        assertTrue(built.uris.contains("u-9-x"))
        assertEquals(-1, built.uris.indexOf("u-nobody-x"))
        assertEquals("records made of the list's rows", 0, asked.get())
    }
}

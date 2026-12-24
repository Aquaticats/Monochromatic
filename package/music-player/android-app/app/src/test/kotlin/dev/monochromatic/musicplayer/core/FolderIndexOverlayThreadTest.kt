// The service records and lays the index-against-walk difference from the main thread, and the lists it passes make
// their rows when read, so neither may read them on the calling thread.

package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.Track
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Test

/** A list that counts the rows read on [watched]. */
private class WatchedList(private val rows: List<Track>, private val watched: Thread, val read: AtomicInteger) :
    AbstractList<Track>() {
    override val size: Int get() = rows.size

    override fun get(index: Int): Track {
        if (Thread.currentThread() === watched) {
            read.incrementAndGet()
        }
        return rows[index]
    }
}

/** Where the overlay reads its listings. */
class FolderIndexOverlayThreadTest {
    /** Returns a listing of one track, watched on the calling thread. */
    private fun watched(uri: String, read: AtomicInteger): List<Track> =
        WatchedList(listOf(Track(uri = uri, displayPath = "Album/$uri.flac")), Thread.currentThread(), read)

    /** Neither recording a walk nor laying its difference over a later listing reads a row on the calling thread. */
    @Test
    fun theOverlayReadsNoRowOnTheCallingThread() {
        FolderIndexWalkOverlay.clear()
        val read = AtomicInteger()
        val indexed: List<Track> = watched("u-index", read)
        val walked: List<Track> = watched("u-walk", read)
        runBlocking {
            FolderIndexWalkOverlay.record(folderKey = "tree", indexed = indexed, walked = walked)
            assertEquals("rows read while recording", 0, read.get())
            /** The later listing with the difference laid over it. */
            val listed: List<Track> = FolderIndexWalkOverlay.apply(folderKey = "tree", indexed = indexed)
            assertEquals("rows read while laying the difference over", 0, read.get())
            assertEquals(listOf("u-walk"), listed.map { track -> track.uri })
        }
    }
}

// What feeding the Search index keeps and holds on the Kotlin heap at 100,000 tracks. The counts are the host's
// JVM, not ART; the index itself is native memory and is not counted.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.LibraryFeed
import dev.monochromatic.musicplayer.core.PathsAndAddresses
import dev.monochromatic.musicplayer.core.ReorderedPathsAndAddresses
import dev.monochromatic.musicplayer.core.SEARCH_INTAKE_BATCH
import dev.monochromatic.musicplayer.core.SearchService
import dev.monochromatic.musicplayer.core.SideBySidePathsAndAddresses
import dev.monochromatic.musicplayer.core.AppendedPathsAndAddresses
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Tracks of the measurement, the size the plan's intake is measured at. */
private const val TRACKS: Int = 100_000

/** Most bytes a track the service may keep after a feed: a place number is four, the rest is collector noise. */
private const val KEPT_CEILING: Long = 8L

/** Most bytes a track on the heap while feeding: one batch of paths of the ten that make this library. */
private const val PEAK_CEILING: Long = 40L

@RunWith(RobolectricTestRunner::class)
class SearchIntakeHeapTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private fun pathOf(index: Int): String =
        "Artist %04d/Album %02d/%02d - A Track Title %07d.flac".format(index / 120, index / 12 % 10, index % 12, index)

    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    /** A packed list is fed without its paths or addresses staying, or ever being there all at once. */
    @Test
    fun feedingFromAPackedListKeepsNoStringsOfIt() {
        val builder = PackedTracksBuilder()
        for (index in 0 until TRACKS) {
            val uri = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/" + pathOf(index)).toString()
            builder.add(uri = uri, displayPath = pathOf(index), sizeBytes = 1L, modifiedMs = 1L)
        }
        val list: PackedTracks = builder.snapshot()
        SearchService(deliver = {}).use { service ->
            service.replaceLibrary(SideBySidePathsAndAddresses(listOf("warm/up.flac"), listOf("u")))
            val before: Long = heapInUse()
            var peak = 0L
            val watched = object : PathsAndAddresses by list {
                override fun pathAt(position: Int): String {
                    // The last path of a batch: all of the batch's other paths are alive.
                    if (position % SEARCH_INTAKE_BATCH == SEARCH_INTAKE_BATCH - 1) {
                        peak = maxOf(peak, heapInUse() - before)
                    }
                    return list.pathAt(position)
                }
            }
            service.replaceLibrary(watched)
            val kept: Long = heapInUse() - before
            println("search intake from a packed list at $TRACKS: peak $peak bytes, kept $kept bytes")
            assertTrue("kept $kept bytes", kept <= KEPT_CEILING * TRACKS)
            assertTrue("peak $peak bytes", peak in 1..PEAK_CEILING * TRACKS)
            assertTrue(list.size == service.trackCount)
        }
    }

    /** After a streamed scan the service keeps a place number a track, not the scan's track records. */
    @Test
    fun aFinishedScanLeavesOneNumberATrack() {
        val paths: List<String> = List(TRACKS, ::pathOf)
        val uris: List<String> = List(TRACKS) { "content://media/external/audio/media/$it" }
        SearchService(deliver = {}).use { service ->
            val feed = LibraryFeed(service, service.replaceLibrary(AppendedPathsAndAddresses()))
            val before: Long = heapInUse()
            for (from in 0 until TRACKS step SEARCH_INTAKE_BATCH) {
                val batchPaths: List<String> = List(SEARCH_INTAKE_BATCH) { paths[from + it] }
                val batchUris: List<String> = List(SEARCH_INTAKE_BATCH) { uris[from + it] }
                feed.accept(SideBySidePathsAndAddresses(batchPaths, batchUris))
            }
            val during: Long = heapInUse() - before
            val places = IntArray(TRACKS) { it }
            feed.finish(ReorderedPathsAndAddresses(SideBySidePathsAndAddresses(paths, uris), places))
            val kept: Long = heapInUse() - before
            println("search after a streamed scan of $TRACKS: during $during bytes, kept $kept bytes")
            assertTrue("kept $kept bytes", kept <= KEPT_CEILING * TRACKS)
            assertTrue(uris.size == places.size)
        }
    }
}

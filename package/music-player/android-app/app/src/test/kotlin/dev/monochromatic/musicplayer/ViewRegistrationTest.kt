// The peak cache gets the views of a library a run of songs at a time.

// What:     `package ...` is this folder's namespace.
// Why:      The test reads internal declarations of the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.net.Uri
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.pageIdentityForDisplayPath
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the library whose views are sent for the count of heap. */
private const val MANY_SONGS: Int = 100_000

/** Songs of the library whose views are compared file by file. */
private const val COMPARED_SONGS: Int = 2_000

/** Songs from one that names no unit to the next. */
private const val UNITLESS_EVERY: Int = 97

/** The most songs one call may carry: the arrays of so many are some tens of kilobytes. */
private const val LARGEST_RUN: Int = 512

/** Bytes a song the sending may hold beside the list; one address as a string is over a hundred. */
private const val SEND_BYTES_PER_SONG: Long = 10L

/** Views go to the peak cache in runs, with the same files as the library holds. */
@RunWith(RobolectricTestRunner::class)
class ViewRegistrationTest {
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")
    private val units: List<String> = listOf("unit-one", "unit-two")

    private fun unitOf(song: Int): String = if (song % UNITLESS_EVERY == 0) "" else units[song % units.size]

    private fun pathOf(song: Int): String = "Artist %04d/%07d.flac".format(song / 100, song)

    private fun uriOf(song: Int): String =
        DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/${pathOf(song)}").toString()

    private fun listed(songs: Int): List<Track> {
        val builder = PackedTracksBuilder()
        for (song in 0 until songs) {
            builder.add(
                uri = uriOf(song),
                displayPath = pathOf(song),
                sizeBytes = 1_000L + song,
                modifiedMs = 1_700_000_000_000L,
                unit = unitOf(song),
            )
        }
        return LibraryRows(builder.snapshot())
    }

    @Test
    fun eachUnitGetsItsOwnFilesInOrderAndNoRunIsOverTheBatch() {
        val uris = LinkedHashMap<String, MutableList<String>>()
        val pages = LinkedHashMap<String, MutableList<String>>()
        var largest = 0
        sendViews(listed(COMPARED_SONGS)) {
            object : ViewRows {
                private val gatheredUris = ArrayList<String>()
                private val gatheredPages = ArrayList<String>()

                override fun add(run: ViewRun): Boolean {
                    largest = maxOf(largest, run.uris.size)
                    gatheredUris.addAll(run.uris)
                    gatheredPages.addAll(run.pages)
                    return true
                }

                override fun register(unit: String): Boolean {
                    uris[unit] = gatheredUris
                    pages[unit] = gatheredPages
                    return false
                }

                override fun close() {}
            }
        }

        assertTrue("a run of $largest songs", largest in 1..LARGEST_RUN)
        assertEquals(units.toSet(), uris.keys)
        for (unit in units) {
            val songs: List<Int> = (0 until COMPARED_SONGS).filter { unitOf(it) == unit }
            assertEquals(songs.map { uriOf(it) }, uris[unit])
            assertEquals(songs.map { pageIdentityForDisplayPath(pathOf(it)) }, pages[unit])
        }
    }

    @Test
    fun aViewWithARunThatWasNotTakenIsNotRegistered() {
        var registered = 0
        var closed = 0
        sendViews(listed(COMPARED_SONGS)) {
            object : ViewRows {
                override fun add(run: ViewRun): Boolean = false

                override fun register(unit: String): Boolean {
                    registered += 1
                    return true
                }

                override fun close() {
                    closed += 1
                }
            }
        }

        assertEquals(0, registered)
        assertEquals(units.size, closed)
    }

    @Test
    fun sendingHoldsNoStringForEverySong() {
        val library: List<Track> = listed(MANY_SONGS)
        val before: Long = liveHeapBytes()
        var held = 0L
        sendViews(library) {
            object : ViewRows {
                override fun add(run: ViewRun): Boolean = true

                override fun register(unit: String): Boolean {
                    held = maxOf(held, liveHeapBytes() - before)
                    return false
                }

                override fun close() {}
            }
        }

        println("views of $MANY_SONGS songs: $held bytes over the list")
        assertTrue("held $held bytes", held < MANY_SONGS * SEND_BYTES_PER_SONG)
    }
}

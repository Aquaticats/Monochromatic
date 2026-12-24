package dev.monochromatic.musicplayer

import android.app.Application
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.MeasurePeakReading
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Songs of the invented library: a few runs and some over. */
private const val RUN_SONGS: Int = EXACT_PEEK_BATCH * 3 + 7

/** What a sweep's planning hands across at once stays the size of one run, however long the list is. */
@RunWith(RobolectricTestRunner::class)
class SweepRunsTest {
    private val application: Application = ApplicationProvider.getApplicationContext()
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    @After
    fun forget() {
        MusicFolderMeasuring.resetForTests()
    }

    private fun listed(): List<Track> {
        val builder = PackedTracksBuilder()
        for (song in 0 until RUN_SONGS) {
            val path = "%07d.flac".format(song)
            builder.add(
                uri = DocumentsContract.buildDocumentUriUsingTree(tree, "primary:Music/$path").toString(),
                displayPath = path,
                sizeBytes = 1L + song,
                modifiedMs = 1_000L,
                unit = tree.toString(),
            )
        }
        return LibraryRows(builder.snapshot())
    }

    @Test
    fun exactPeaksAreAskedForARunAtATime() {
        val library: List<Track> = listed()
        val wanted: Set<String> = setOf(library[0].uri, library[RUN_SONGS - 1].uri)
        val asked: MutableList<Int> = mutableListOf()
        val exact: Set<String> = runBlocking {
            exactPeaksByPage(application, library, wanted) { _, run ->
                asked.add(run.size)
                run.associate { track -> track.uri to MeasurePeakReading(dbtp = -1.0, exact = true, seconds = null) }
            }
        }
        assertTrue("runs asked: $asked", asked.all { size -> size <= EXACT_PEEK_BATCH })
        assertEquals("only the runs that hold a wanted song", 2, asked.size)
        assertEquals(wanted, exact.toSet())
    }

    @Test
    fun aFirstMeasuringShowsItsFolderTheSongsInRuns() {
        MusicFolderMeasuring.stampOf = { _, uri -> FileStamp(uri.toString(), 1L, 1L) }
        val told: MutableList<Int> = mutableListOf()
        showInRuns(application, tree, listed(), { false }) { look -> told.add(look.files.size) }
        assertTrue("looks told: $told", told.all { size -> size <= SHOWN_BATCH })
        assertEquals(RUN_SONGS, told.sum())
    }
}

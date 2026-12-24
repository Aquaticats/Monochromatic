// Holds the heap the app keeps for one song after a streamed scan of a granted tree to a ceiling:
// the library the controller shows, what Search keeps to answer with, the walk's answer and the two
// process-wide maps. The counts are taken on the host's JVM, not on ART.

package dev.monochromatic.musicplayer

import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.DelicateCoroutinesApi
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Authority of the invented provider. */
private const val AUTHORITY: String = "invented.streamed.scan.provider"

/** Songs in the invented tree. */
private const val SONGS: Int = 100_000

/** Songs in each invented folder. */
private const val SONGS_PER_FOLDER: Int = 1_000

/**
 * The most heap one song may take after the scan, taken from a run of this test with room for the
 * collector's own noise. Before the scan's songs were kept in one packed list it took more.
 */
private const val BYTES_PER_SONG_CEILING: Long = 445L

/** The heap a streamed scan leaves held. */
@RunWith(RobolectricTestRunner::class)
class StreamedScanHeapTest {
    /** The granted tree. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, "primary:Music")

    /** Empties the process-wide maps, so no earlier test's entries are counted or shared. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
    }

    /** One row of the invented provider. */
    private fun row(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to 1_000L,
        Document.COLUMN_LAST_MODIFIED to 1_700_000_000_123L,
    )

    /** Sets up the provider with the invented tree. */
    private fun library() {
        /** The provider the walk queries. */
        val provider: WalkDocumentsProvider =
            Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, AUTHORITY)
        /** Numbers of the folders. */
        val folders: List<Int> = (0 until SONGS / SONGS_PER_FOLDER).toList()
        /** What each folder answers. */
        val answers = HashMap<String, FolderAnswer>()
        answers["primary:Music"] = FolderAnswer.Rows(
            folders.map { folder -> row("primary:Music/Album $folder", "Album $folder", Document.MIME_TYPE_DIR) },
        )
        for (folder in folders) {
            answers["primary:Music/Album $folder"] = FolderAnswer.Rows(
                (folder * SONGS_PER_FOLDER until (folder + 1) * SONGS_PER_FOLDER).map { song ->
                    val name = "%02d - A Track Title %07d.flac".format(song % SONGS_PER_FOLDER, song)
                    row("primary:Music/Album $folder/$name", name, "audio/flac")
                },
            )
        }
        provider.answers = answers
    }

    /** Returns the bytes of heap in use after full collections. */
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    /** Scans the tree as the service does and leaves the walk's answer in `walked`. */
    @OptIn(DelicateCoroutinesApi::class)
    private fun scan(controller: PlayerController, search: SearchHost, walked: Array<FolderWalkResult?>) {
        val scanner = LibraryScanner(controller, search)
        val scanning = GlobalScope.async(Dispatchers.Default) {
            scanner.scan(
                source = { onBatch ->
                    SafTreeSource.query(
                        ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
                        tree,
                        onBatch,
                    ).also { answer -> walked[0] = answer }
                },
                publish = { built -> controller.reconcileBuilt(built, feedSearch = false) },
            )
        }
        while (!scanning.isCompleted) {
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(5L)
        }
        runBlocking { scanning.await() }.use { outcome ->
            controller.openBuilt(outcome.final!!.built, feedSearch = false)
            outcome.complete()
        }
    }

    /** What holds the songs after the scan: the player, Search and the walk's answer. */
    private class Holders(val controller: PlayerController, val search: SearchHost, val walked: Array<FolderWalkResult?>)

    // Built in its own function, so no local of the test's frame goes on holding a part of it.
    /** Scans the tree and returns everything that holds its songs. */
    private fun held(): Array<Holders?> {
        val search = SearchHost()
        val controller = PlayerController(FakeAudioEngine())
        val walked = arrayOfNulls<FolderWalkResult>(1)
        scan(controller, search, walked)
        assertEquals(SONGS, walked[0]!!.tracks.size)
        assertEquals(SONGS, controller.urisSnapshot().size)
        return arrayOf(Holders(controller, search, walked))
    }

    // As in TrackHeapTest, the count is what letting the songs go frees, so that what earlier tests of the same JVM
    // left behind, or what is loaded for the first time here, is in both counts and cancels.
    /** The library, Search's list, the walk's answer and the maps stay under the ceiling per song. */
    @Test
    fun aStreamedScanOfAHundredThousandSongsHoldsThemOnce() {
        library()
        val songs: Array<Holders?> = held()
        val with: Long = heapInUse()
        songs[0]!!.search.close()
        songs[0] = null
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        shadowOf(Looper.getMainLooper()).idle()
        val perSong: Long = (with - heapInUse()) / SONGS
        println("heap a streamed scan holds per song: $perSong bytes")
        assertTrue("a streamed scan holds $perSong bytes a song", perSong <= BYTES_PER_SONG_CEILING)
    }
}

// What a walk of a chosen folder keeps of the songs it finds, counted at 100,000 of them on the host's JVM
// (not on ART), and what it hands on: rows made when asked, batches as early as before, and to the scan the very
// list its library was built from.

package dev.monochromatic.musicplayer

// What:     each `import` makes one name of another package usable here without its full path.
// Why:      the walk runs through Android's own provider calls under Robolectric (Android's classes on the host),
//           and JUnit asserts on what it answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SafTreeSource, LibraryScanner, TrackSignatures } from "./app";
// ```
import android.content.Intent
import android.net.Uri
import android.os.Looper
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.LIBRARY_BATCH_SIZE
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.buildLibrary
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.GlobalScope
import kotlinx.coroutines.async
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotSame
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** Authority of the invented provider. */
private const val AUTHORITY: String = "invented.packed.walk.provider"

/** Songs of the counted library. */
private const val SONGS: Int = 100_000

/** Songs of one invented folder, so that no one cursor holds the whole library. */
private const val SONGS_PER_FOLDER: Int = 1_000

/**
 * The most heap the walk's answer may hold for one song. The answer held 91 bytes a song when this was written,
 * and 157 when it was a list of Track objects beside a list of walked files.
 */
private const val ANSWER_BYTES_PER_SONG_CEILING: Long = 110L

/** What the walk keeps and hands on. */
@RunWith(RobolectricTestRunner::class)
class FolderWalkPackedListTest {
    /** The granted tree the walk starts from. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(AUTHORITY, "primary:Music")

    /** Empties the process-wide maps and takes the walk away from the folder's own file, which keeps names of its own. */
    @Before
    fun setUp() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
    }

    /** One row as a documents provider answers it. */
    private fun row(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to 1_000L,
        Document.COLUMN_LAST_MODIFIED to 1_700_000_000_123L,
    )

    /** Registers a provider holding [songs] songs below folders of [SONGS_PER_FOLDER]. */
    private fun library(songs: Int) {
        /** The provider the walk asks. */
        val provider: WalkDocumentsProvider =
            Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, AUTHORITY)
        /** Folder document ids. */
        val folders: List<Int> = (0 until (songs + SONGS_PER_FOLDER - 1) / SONGS_PER_FOLDER).toList()
        /** Each folder's listing, and the root's listing of the folders. */
        val answers = HashMap<String, FolderAnswer>()
        answers["primary:Music"] = FolderAnswer.Rows(
            folders.map { folder -> row("primary:Music/Album $folder", "Album $folder", Document.MIME_TYPE_DIR) },
        )
        for (folder in folders) {
            answers["primary:Music/Album $folder"] = FolderAnswer.Rows(
                (folder * SONGS_PER_FOLDER until minOf(songs, (folder + 1) * SONGS_PER_FOLDER)).map { song ->
                    /** File name of this song. */
                    val name = "%02d - A Track Title %07d.flac".format(song % SONGS_PER_FOLDER, song)
                    row("primary:Music/Album $folder/$name", name, "audio/flac")
                },
            )
        }
        provider.answers = answers
    }

    /** Walks the tree, streaming to [onBatch] when one is given. */
    private fun walk(onBatch: (suspend (List<Track>) -> Unit)? = null): FolderWalkResult = runBlocking {
        SafTreeSource.query(
            ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
            tree,
            onBatch,
        )
    }

    /** Returns the bytes of heap in use after full collections. */
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        /** The JVM's own account of its heap. */
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    /** Walks into [holder], in its own frame so that the test's frame keeps no second reference. */
    private fun walkInto(holder: Array<FolderWalkResult?>) {
        holder[0] = walk()
    }

    /**
     * Prints what making every row costs the callers that keep the list. In its own frame: a list left in a slot of
     * the measuring frame is still counted when the whole suite runs, and reads as twice the answer's heap.
     */
    private fun timeMakingEveryRow(walk: FolderWalkResult) {
        /** When making every row began. */
        val began: Long = System.nanoTime()
        assertEquals(SONGS, walk.tracks.toList().size)
        println("making every row of 100,000 took ${(System.nanoTime() - began) / 1_000_000L} ms")
    }

    /** A walk of 100,000 songs keeps them once, packed, with no list of rows or of walked files beside it. */
    @Test
    fun aWalkOfAHundredThousandSongsKeepsThemOnce() {
        library(SONGS)
        /** The one reference to the walk's answer. */
        val holder = arrayOfNulls<FolderWalkResult>(1)
        walkInto(holder)
        assertEquals(SONGS, holder[0]!!.tracks.size)
        assertEquals(SONGS, holder[0]!!.files.size)
        timeMakingEveryRow(holder[0]!!)
        /** Heap with the answer held. */
        val with: Long = heapInUse()
        holder[0] = null
        /** Bytes the answer alone held for one song; the address strings stay in the process-wide maps. */
        val perSong: Long = (with - heapInUse()) / SONGS
        println("heap the walk's answer holds per song: $perSong bytes")
        assertTrue("the walk's answer holds $perSong bytes a song", perSong <= ANSWER_BYTES_PER_SONG_CEILING)
    }

    /** A caller that takes no batches gets the packed list too, sorted before it has the answer. */
    @Test
    fun aLoadWithoutBatchesAnswersAViewOfThePackedList() {
        library(3)
        /** The app's context, which holds the grant of the tree. */
        val context = ApplicationProvider.getApplicationContext<android.content.Context>()
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        /** The answer of a load as the refresh and the analysis ask it. */
        val atOnce: FolderWalkResult = runBlocking { LibrarySource.load(context) }
        assertEquals(3, atOnce.tracks.size)
        assertNotSame(atOnce.tracks[0], atOnce.tracks[0])
        /** The library a rescan builds from the answer: the same rows, and no list of records beside them. */
        val built = buildLibrary(atOnce.tracks)
        assertSame(atOnce.tracks, built.tracks)
        assertEquals(atOnce.tracks.map { track -> track.uri }, built.uris)
        assertEquals(1, built.uris.indexOf(atOnce.tracks[1].uri))
    }

    /** When the batches did not carry every song, the walk's own packed list is what is handed on. */
    @Test
    fun aScanWhoseBatchesFellShortHandsOnTheWalksList() {
        library(3)
        // A streaming walk whose batches the scan never gets: its answer is not sorted yet when the walk returns.
        scan(source = { walk { } }) { outcome ->
            assertNull(outcome.final)
            // Read before any row: this list is installed on the main thread, which must not be the one to sort it.
            assertTrue("sorted before it is handed on", (outcome.returned as LibraryRows).isSorted)
            assertEquals(3, outcome.returned.size)
            assertNotSame(outcome.returned[0], outcome.returned[0])
        }
    }

    /** Runs one scan as the service does, off the main thread it installs on, and hands its outcome to [check]. */
    private fun scan(
        source: suspend (suspend (List<Track>) -> Unit) -> FolderWalkResult,
        check: (ScanOutcome) -> Unit,
    ) {
        /** The search side of the scan. */
        val search = SearchHost()
        try {
            /** The scanner under test. */
            val scanner = LibraryScanner(PlayerController(FakeAudioEngine()), search)
            /** The running scan. */
            val scanning = GlobalScope.async(Dispatchers.Default) { scanner.scan(source = source, publish = {}) }
            while (!scanning.isCompleted) {
                shadowOf(Looper.getMainLooper()).idle()
                Thread.sleep(5L)
            }
            runBlocking { scanning.await() }.use(check)
        } finally {
            search.close()
        }
    }

    /** A row is made when asked for, under the address string the process-wide maps hold. */
    @Test
    fun aRowIsMadeWhenAskedForUnderTheHeldAddress() {
        library(3)
        /** The walk's answer. */
        val result: FolderWalkResult = walk()
        assertNotSame(result.tracks[0], result.tracks[0])
        assertNotSame(result.files[0], result.files[0])
        assertSame(TrackSignatures.sharedUri(result.tracks[0].uri), result.tracks[0].uri)
    }

    /** The first songs are handed over after as many files as before, and the batches carry every song. */
    @Test
    fun batchesComeAsEarlyAsBeforeAndCarryEverySong() {
        /** Songs of this library: two whole batches and a part of one. */
        val songs: Int = LIBRARY_BATCH_SIZE * 2 + 1
        library(songs)
        /** Every batch in the order handed over. */
        val batches = ArrayList<List<Track>>()
        /** The walk's answer. */
        val result: FolderWalkResult = walk { batch -> batches.add(batch) }
        assertEquals(listOf(LIBRARY_BATCH_SIZE, LIBRARY_BATCH_SIZE, 1), batches.map { batch -> batch.size })
        assertEquals(result.tracks.toSet(), batches.flatten().toSet())
    }

    /** A streamed scan hands on the list its library was built from, not a second one made from the walk. */
    @Test
    fun aStreamedScanHandsOnTheListItsLibraryWasBuiltFrom() {
        library(3)
        scan(
            source = { onBatch ->
                SafTreeSource.query(
                    ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
                    tree,
                    onBatch,
                )
            },
        ) { outcome -> assertSame(outcome.final!!.built.tracks, outcome.returned) }
    }
}

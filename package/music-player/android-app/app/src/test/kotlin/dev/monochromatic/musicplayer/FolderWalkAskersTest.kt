// The folder walk's order, batches, incomplete result and cancellation with several folder queries asked at once.

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.database.sqlite.SQLiteException
import android.net.Uri
import android.os.OperationCanceledException
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.LIBRARY_BATCH_SIZE
import java.util.Collections
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Authority of the invented provider for the asker cases. */
private const val ASKERS_AUTHORITY: String = "invented.walk.askers.provider"

/** Root document id of the invented tree. */
private const val ASKERS_ROOT: String = "primary:Music"

/** Longest one case may wait for another folder query. */
private const val REACHED_SECONDS: Long = 10L

/** Provider that counts its folder queries and can hang or fail in named folders. */
internal class AskingWalkProvider : ContentProvider() {
    /** Answers by folder id. */
    var answers: Map<String, List<Map<String, Any?>>> = emptyMap()

    /** Folder id whose query hangs until [releaseHang] is called, or null. */
    var hangOn: String? = null

    /** Folder id whose query throws, or null. */
    var failOn: String? = null

    /** What that query throws. */
    var failure: RuntimeException = IllegalStateException("invented folder failure")

    /** For a named folder, the folder that has to answer before it does; no waiting when not listed. */
    var answersAfter: Map<String, String> = emptyMap()

    /** Opened for each folder id when that folder has answered. */
    private val answeredLatches: ConcurrentHashMap<String, CountDownLatch> = ConcurrentHashMap()

    /** Counts down when the hanging folder's query starts. */
    val reachedHang: CountDownLatch = CountDownLatch(1)

    /** Opens the hanging folder's query. */
    val hanging: CountDownLatch = CountDownLatch(1)

    /** Folder ids asked, in order, safe to read from the test and the asker threads. */
    val asked: MutableList<String> = Collections.synchronizedList(mutableListOf<String>())

    /** Folder ids whose queries finished, in answer order. */
    val answered: MutableList<String> = Collections.synchronizedList(mutableListOf<String>())

    /** The latch that opens when [folderId] has answered, made by whoever asks for it first. */
    private fun answeredLatch(folderId: String): CountDownLatch =
        answeredLatches.computeIfAbsent(folderId) { CountDownLatch(1) }

    /** Releases the hanging folder's query. */
    fun releaseHang() {
        hanging.countDown()
    }

    /** Forgets which folders have answered, before another walk of the same tree. */
    fun forgetAnswered() {
        answered.clear()
        answeredLatches.clear()
    }

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        /** Folder whose children are asked. */
        val folderId: String = DocumentsContract.getDocumentId(uri)
        asked.add(folderId)
        if (folderId == hangOn) {
            reachedHang.countDown()
            hanging.await(REACHED_SECONDS, TimeUnit.SECONDS)
        }
        if (folderId == failOn) {
            throw failure
        }
        /** Folder whose answer comes first, or null when this one waits for none. */
        val before: String? = answersAfter[folderId]
        if (before != null) {
            check(answeredLatch(before).await(REACHED_SECONDS, TimeUnit.SECONDS)) { "$before never answered" }
        }
        /** Columns of this query in the order the provider must place them. */
        val columns: List<String> = projection?.toList().orEmpty()
        /** Cursor over this folder's rows. */
        val cursor = MatrixCursor(columns.toTypedArray())
        for (row in answers[folderId].orEmpty()) {
            cursor.addRow(columns.map { column -> row[column] }.toTypedArray())
        }
        answered.add(folderId)
        answeredLatch(folderId).countDown()
        return cursor
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** One row of the invented provider. */
private fun askingRow(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
    Document.COLUMN_DOCUMENT_ID to id,
    Document.COLUMN_DISPLAY_NAME to name,
    Document.COLUMN_MIME_TYPE to mime,
    Document.COLUMN_SIZE to 100L,
    Document.COLUMN_LAST_MODIFIED to 2_000L,
)

/** Directory row for [id]. */
private fun askingFolder(id: String): Map<String, Any?> =
    askingRow(id = id, name = id.substringAfterLast('/'), mime = Document.MIME_TYPE_DIR)

/** Song row for [id]. */
private fun askingSong(id: String): Map<String, Any?> =
    askingRow(id = id, name = id.substringAfterLast('/'), mime = "audio/flac")

/** Pins the walk with several askers. */
@RunWith(RobolectricTestRunner::class)
class FolderWalkAskersTest {
    /** Provider answering the invented trees. */
    private lateinit var provider: AskingWalkProvider

    /** Tree URI of the invented folder. */
    private val treeUri: Uri = DocumentsContract.buildTreeDocumentUri(ASKERS_AUTHORITY, ASKERS_ROOT)

    /** Walks handed over, cleared before each case. */
    private val handed: MutableList<String> = mutableListOf()

    /** Receiver installed before the case. */
    private var earlierReceiver: ((String, FolderWalkResult) -> Unit)? = null

    /** Registers the provider and records handed walks. */
    @Before
    fun setUp() {
        provider = Robolectric.setupContentProvider(AskingWalkProvider::class.java, ASKERS_AUTHORITY)
        handed.clear()
        earlierReceiver = ChosenFolderWalks.receiver
        ChosenFolderWalks.receiver = { folder, _ -> handed.add(folder) }
    }

    /** Restores the receiver after the case. */
    @After
    fun tearDown() {
        ChosenFolderWalks.receiver = earlierReceiver
        provider.releaseHang()
    }

    /** Fills the provider with one song in each named folder under the root. */
    private fun foldersOf(names: List<String>) {
        /** Answers by folder id. */
        val answers = HashMap<String, List<Map<String, Any?>>>()
        answers[ASKERS_ROOT] = names.map { name -> askingFolder("$ASKERS_ROOT/$name") }
        for (name in names) {
            /** Folder id of this named folder. */
            val folderId = "$ASKERS_ROOT/$name"
            answers[folderId] = listOf(askingSong("$folderId/song.flac"))
        }
        provider.answers = answers
    }

    /** Walks with [askers] fixed and answers the result. */
    private suspend fun walk(
        askers: Int,
        listed: List<Track>? = null,
        onBatch: (suspend (List<Track>) -> Unit)? = null,
    ): FolderWalkResult = SafTreeSource.queryWithAskers(
        resolver = ApplicationProvider.getApplicationContext<Context>().contentResolver,
        treeUri = treeUri,
        onBatch = onBatch,
        listed = listed,
        askers = askers,
    )

    /** The device's own storage is asked for one folder at a time, any other provider for several. */
    @Test
    fun theDevicesOwnStorageIsAskedForOneFolderAtATime() {
        /** Tree of the storage provider. */
        val ownStorage: Uri =
            DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, "primary:Music")
        assertEquals(1, folderAskersOf(ownStorage))
        assertEquals(FOLDER_ASKERS, folderAskersOf(treeUri))
    }

    /** One hanging folder holds up no asker while the other folders are asked; the walk still lists them all. */
    @Test(timeout = 60_000L)
    fun aHangingFolderHoldsUpNoOtherFolderAndTheWalkStillListsAll() {
        foldersOf(listOf("Hang", "Other1", "Other2", "Other3", "Other4"))
        provider.hangOn = "$ASKERS_ROOT/Hang"
        /** Result after the hang was released. */
        var answer: FolderWalkResult? = null
        runBlocking {
            /** The walk running while the hanging folder waits. */
            val walkJob = launch(Dispatchers.Default, start = CoroutineStart.LAZY) {
                answer = walk(askers = 4)
            }
            walkJob.start()
            assertTrue("the hanging folder was asked", provider.reachedHang.await(REACHED_SECONDS, TimeUnit.SECONDS))
            /** Deadline for another folder query to start while the hang lasts. */
            val deadline: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(REACHED_SECONDS)
            while (provider.asked.size < 2 && System.nanoTime() < deadline) {
                Thread.sleep(5L)
            }
            assertTrue("another folder was asked while one hung: ${provider.asked}", provider.asked.size >= 2)
            provider.releaseHang()
            walkJob.join()
        }
        /** Result of the whole walk. */
        val result: FolderWalkResult = answer!!
        assertTrue("the walk is whole", result.complete)
        assertEquals(5, result.tracks.size)
    }

    /** A failing folder makes the walk incomplete while the other folders and their songs stay. */
    @Test(timeout = 60_000L)
    fun aFailingFolderMakesTheWalkIncompleteAndKeepsTheOtherSongs() {
        foldersOf(listOf("Bad", "Good1", "Good2"))
        provider.failOn = "$ASKERS_ROOT/Bad"
        /** Result of the walk with a failing folder. */
        val result: FolderWalkResult = runBlocking { walk(askers = 4) }
        assertFalse("the failed folder makes the walk incomplete", result.complete)
        assertEquals(
            listOf("Good1/song.flac", "Good2/song.flac"),
            result.tracks.map { track -> track.displayPath },
        )
    }

    /** Whatever a provider throws costs its folder only: a database error, a missing value, a cancelled query. */
    @Test(timeout = 60_000L)
    fun everyKindOfProviderFailureCostsItsFolderOnly() {
        foldersOf(listOf("Bad", "Good1", "Good2"))
        provider.failOn = "$ASKERS_ROOT/Bad"
        for (failure in listOf(SQLiteException("invented"), NullPointerException("invented"), OperationCanceledException())) {
            provider.failure = failure
            /** Result of the walk with this failure. */
            val result: FolderWalkResult = runBlocking { walk(askers = 4) }
            assertFalse("$failure makes the walk incomplete", result.complete)
            assertEquals(
                "$failure keeps the other songs",
                listOf("Good1/song.flac", "Good2/song.flac"),
                result.tracks.map { track -> track.displayPath },
            )
        }
    }

    /** A provider reporting a loop in its folders asks each folder once and ends whole. */
    @Test(timeout = 60_000L)
    fun aProviderWhoseFoldersLoopAsksEachFolderOnce() {
        /** Root of the looping tree. */
        val rootId = ASKERS_ROOT
        /** Folder A of the loop. */
        val aId = "$rootId/A"
        /** Folder B of the loop. */
        val bId = "$rootId/B"
        provider.answers = mapOf(
            rootId to listOf(askingFolder(aId), askingFolder(bId)),
            aId to listOf(askingFolder(rootId), askingFolder(bId), askingSong("$aId/song.flac")),
            bId to listOf(askingFolder(aId), askingSong("$bId/song.flac")),
        )
        /** Result of the walk of the looping tree. */
        val result: FolderWalkResult = runBlocking { walk(askers = 4) }
        assertTrue("the walk is whole", result.complete)
        assertEquals(
            "a loop kept the walk order and each folder once",
            listOf("B/A/song.flac", "B/song.flac"),
            result.tracks.map { track -> track.displayPath },
        )
        /** Folder ids asked, copied safely from the provider's list. */
        val snapshot: List<String> = synchronized(provider.asked) { provider.asked.toList() }
        assertEquals("each folder was asked once", setOf(rootId, aId, bId).sorted(), snapshot.sorted())
    }

    /** Several askers hand the same batches and rows in the same order as one asker. */
    @Test(timeout = 60_000L)
    fun severalAskersKeepBatchAndRowOrder() {
        /** Folders in the tree, more than two whole batches of songs. */
        val names: List<String> = (0 until LIBRARY_BATCH_SIZE * 2 + 5).map { number -> "F%04d".format(number) }
        foldersOf(names)
        /** Batches collected with one asker. */
        val oneBatches: MutableList<List<String>> = mutableListOf()
        runBlocking {
            walk(askers = 1) { batch -> oneBatches.add(batch.map { track -> track.displayPath }) }
        }
        /** Batches collected with four askers. */
        val fourBatches: MutableList<List<String>> = mutableListOf()
        /** Result with four askers. */
        val four: FolderWalkResult = runBlocking {
            walk(askers = 4) { batch ->
                fourBatches.add(batch.map { track -> track.displayPath })
            }
        }
        assertEquals(oneBatches, fourBatches)
        assertEquals(names.map { name -> "$name/song.flac" }.sorted(), four.tracks.map { track -> track.displayPath })
    }



    /** Answers that arrive backwards still leave rows and batches in walk order. */
    @Test(timeout = 60_000L)
    fun answersArrivingBackwardsKeepRowAndBatchOrder() {
        /** Four folders of forty songs each, more than one hundred and twenty-eight songs. */
        val names: List<String> = (1..4).map { number -> "F$number" }
        /** Answers by folder id. */
        val answers = HashMap<String, List<Map<String, Any?>>>()
        answers[ASKERS_ROOT] = names.map { name -> askingFolder("$ASKERS_ROOT/$name") }
        for (name in names) {
            /** Folder id of this folder. */
            val folderId = "$ASKERS_ROOT/$name"
            answers[folderId] = (1..40).map { song -> askingSong("$folderId/$name-$song.flac") }
        }
        provider.answers = answers
        /** Batches collected with one asker. */
        val oneBatches: MutableList<List<String>> = mutableListOf()
        runBlocking {
            walk(askers = 1) { batch -> oneBatches.add(batch.map { track -> track.displayPath }) }
        }
        provider.forgetAnswered()
        // Walk order is F4, F3, F2, F1. Each waits for the next one's answer, so the answers arrive in the opposite
        // order on a busy computer too. One asker alone would wait for ever, so this holds for the four only.
        provider.answersAfter = mapOf(
            "$ASKERS_ROOT/F4" to "$ASKERS_ROOT/F3",
            "$ASKERS_ROOT/F3" to "$ASKERS_ROOT/F2",
            "$ASKERS_ROOT/F2" to "$ASKERS_ROOT/F1",
        )
        /** Batches collected with four askers. */
        val fourBatches: MutableList<List<String>> = mutableListOf()
        runBlocking {
            walk(askers = 4) { batch -> fourBatches.add(batch.map { track -> track.displayPath }) }
        }
        val arrival: List<String> = synchronized(provider.answered) { provider.answered.toList() }
        assertEquals(
            listOf(ASKERS_ROOT, "$ASKERS_ROOT/F1", "$ASKERS_ROOT/F2", "$ASKERS_ROOT/F3", "$ASKERS_ROOT/F4"),
            arrival,
        )
        assertEquals(oneBatches, fourBatches)
        assertEquals(160, fourBatches.sumOf { batch -> batch.size })
    }

    /** Several askers still compare the walk with the list held before and keep that list when nothing changed. */
    @Test(timeout = 60_000L)
    fun severalAskersKeepTheListHeldBefore() {
        foldersOf(listOf("One", "Two", "Three"))
        /** First walk of the tree, whose list is held next. */
        val first: FolderWalkResult = runBlocking { walk(askers = 1) }
        /** Walk with several askers against the held list. */
        val again: FolderWalkResult = runBlocking { walk(askers = 4, listed = first.tracks) }
        assertSame((first.tracks as LibraryRows).packed, (again.tracks as LibraryRows).packed)
        assertEquals(first.files.toList(), again.files.toList())
    }

    /** A walk cancelled while askers run starts no folder query after it. */
    @Test(timeout = 60_000L)
    fun aWalkCancelledWhileAskersRunAsksNoMoreFolders() {
        foldersOf(listOf("One", "Two", "Three"))
        provider.hangOn = ASKERS_ROOT
        runBlocking {
            /** The walk job under test. */
            val job = launch(Dispatchers.Default, start = CoroutineStart.LAZY) { walk(askers = 4) }
            job.start()
            assertTrue("the root was asked", provider.reachedHang.await(REACHED_SECONDS, TimeUnit.SECONDS))
            job.cancel()
            provider.releaseHang()
            job.join()
            assertTrue("the walk was cancelled", job.isCancelled)
        }
        /** Folder ids asked, copied safely from the provider's list. */
        val snapshot: List<String> = synchronized(provider.asked) { provider.asked.toList() }
        assertEquals("no child folder was asked after cancellation", listOf(ASKERS_ROOT), snapshot)
        assertEquals("nothing was handed over", emptyList<String>(), handed)
    }
}

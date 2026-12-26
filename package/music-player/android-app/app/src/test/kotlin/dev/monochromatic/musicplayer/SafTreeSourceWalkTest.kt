// Cases of one Storage Access Framework folder walk: what its result carries, when it counts as whole, and how many
// provider queries it makes for a really empty folder, a deleted folder, a revoked grant, a card that is out, a
// provider that answers no cursor, one that throws, and one that stops half way through a cursor.

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.CursorWrapper
import android.database.MatrixCursor
import android.net.Uri
import android.os.Bundle
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FirstRunDecision
import dev.monochromatic.musicplayer.core.FirstRunInputs
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.firstRunDecisionFor
import dev.monochromatic.musicplayer.core.WalkedFile
import java.io.FileNotFoundException
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Authority of the invented document provider used by the walk cases. */
private const val WALK_AUTHORITY: String = "invented.walk.provider"

/** Answers one folder's child query. */
internal sealed interface FolderAnswer {
    /** Answers with these rows. */
    data class Rows(val rows: List<Map<String, Any?>>) : FolderAnswer

    /** Answers no cursor, as a vanished folder or a failed provider does. */
    data object NoCursor : FolderAnswer

    /** Rows the provider says are not all of them: more is loading, or listing failed. */
    data class InPart(val rows: List<Map<String, Any?>>, val failed: Boolean) : FolderAnswer

    /** Throws this failure, as a revoked grant or an unavailable card does. */
    data class Fails(val failure: Exception) : FolderAnswer

    /** Answers rows but throws after reading this many of them. */
    data class StopsAfter(val rows: List<Map<String, Any?>>, val rowCount: Int) : FolderAnswer
}

/** Cursor wrapper that throws when iteration passes the allowed number of rows. */
private class StoppingCursor(
    cursor: Cursor,
    private val rowsBeforeStop: Int,
) : CursorWrapper(cursor) {
    /** Number of rows handed out so far. */
    private var moves: Int = 0

    /** Hands out the allowed rows, then throws as a provider that stops half way does. */
    override fun moveToNext(): Boolean {
        if (moves >= rowsBeforeStop) {
            throw IllegalStateException("invented provider stopped half way through its cursor")
        }
        moves += 1
        return super.moveToNext()
    }
}

/** Invented documents provider with one answer per folder and a count of every query it receives. */
internal class WalkDocumentsProvider : ContentProvider() {
    /** Answer of each folder document id; an unknown folder answers no children. */
    var answers: Map<String, FolderAnswer> = emptyMap()

    /** Told the folder of each query before it is answered, for a test that looks at the walk while it runs. */
    var onQuery: (String) -> Unit = {}

    /** Document id of every query, in order. The walk asks from several threads at once, which a plain list loses. */
    val askedFolders: MutableList<String> = CopyOnWriteArrayList()

    /** Reports the provider ready; it holds no state to set up. */
    override fun onCreate(): Boolean = true

    /** Answers one folder query and counts it. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        /** Document id of the folder whose children were asked. */
        val folderId: String = DocumentsContract.getDocumentId(uri)
        askedFolders += folderId
        onQuery(folderId)
        /** Columns of this query, in the order the provider must place them. */
        val columns: List<String> = projection?.toList().orEmpty()
        return when (val answer = answers[folderId] ?: FolderAnswer.Rows(emptyList())) {
            is FolderAnswer.Rows -> rowsCursor(columns = columns, rows = answer.rows)
            FolderAnswer.NoCursor -> null
            is FolderAnswer.InPart -> rowsCursor(columns = columns, rows = answer.rows).also { cursor ->
                (cursor as MatrixCursor).extras = Bundle().apply {
                    if (answer.failed) {
                        putString(DocumentsContract.EXTRA_ERROR, "invented failure")
                    } else {
                        putBoolean(DocumentsContract.EXTRA_LOADING, true)
                    }
                }
            }
            is FolderAnswer.Fails -> throw answer.failure
            is FolderAnswer.StopsAfter -> StoppingCursor(
                cursor = rowsCursor(columns = columns, rows = answer.rows),
                rowsBeforeStop = answer.rowCount,
            )
        }
    }

    /** Builds a cursor over [rows] with the asked [columns]. */
    private fun rowsCursor(columns: List<String>, rows: List<Map<String, Any?>>): Cursor =
        MatrixCursor(columns.toTypedArray()).apply {
            for (row in rows) {
                addRow(columns.map { column -> row[column] }.toTypedArray())
            }
        }

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts, which the walk never makes. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes, which the walk never makes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates, which the walk never makes. */
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Verifies the folder walk result and its completeness on every provider answer shape. */
@RunWith(RobolectricTestRunner::class)
class SafTreeSourceWalkTest {
    /** Provider whose answers each case sets. */
    private lateinit var provider: WalkDocumentsProvider

    /** Tree URI of the invented folder `Music`. */
    private val treeUri: Uri = DocumentsContract.buildTreeDocumentUri(WALK_AUTHORITY, "primary:Music")

    /** Registers a fresh provider before each case. */
    @Before
    fun setUp() {
        provider = Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, WALK_AUTHORITY)
    }

    /** One child row of a folder. */
    private fun row(
        id: String,
        name: String,
        mime: String = "audio/flac",
        size: Long = 10L,
        modifiedMs: Long = 20L,
    ): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to size,
        Document.COLUMN_LAST_MODIFIED to modifiedMs,
    )

    /** A directory child row. */
    private fun directory(id: String, name: String): Map<String, Any?> = row(id, name, Document.MIME_TYPE_DIR)

    /** Walks the test tree and returns its result. */
    private fun walk(): FolderWalkResult = runBlocking {
        SafTreeSource.query(
            ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
            treeUri,
        )
    }

    /** Every finished walk, also one that is not whole, is handed to whoever keeps the folder's library. */
    @Test(timeout = 30_000L)
    fun aWalkThatIsNotWholeIsHandedToTheFoldersLibrary() {
        provider.answers = mapOf("primary:Music" to FolderAnswer.NoCursor)
        /** Walks handed over. */
        val handed: MutableList<Pair<String, FolderWalkResult>> = mutableListOf()
        /** Receiver the application had set. */
        val earlier = ChosenFolderWalks.receiver
        ChosenFolderWalks.receiver = { folder, walk -> handed.add(folder to walk) }
        try {
            /** Result of the walk. */
            val result = walk()
            assertEquals(listOf(treeUri.toString() to result), handed)
        } finally {
            ChosenFolderWalks.receiver = earlier
        }
    }

    /** Rows a provider hands out while saying they are not all of them never make a whole walk. */
    @Test(timeout = 30_000L)
    fun aListingTheProviderCallsPartialIsNotWhole() {
        for (failed in listOf(false, true)) {
            provider.answers = mapOf("primary:Music" to FolderAnswer.InPart(emptyList(), failed))
            /** Result of the walk. */
            val result = walk()
            assertFalse("failed=$failed", result.complete)
        }
    }

    /** A folder that is really empty is a whole walk and asks only the root folder. */
    @Test(timeout = 30_000L)
    fun aReallyEmptyFolderIsCompleteAndAsksOnce() {
        provider.answers = mapOf("primary:Music" to FolderAnswer.Rows(emptyList()))
        /** Result of the empty folder walk. */
        val result = walk()
        assertTrue("every folder was listed", result.complete)
        assertEquals(emptyList<Track>(), result.tracks)
        assertEquals(emptyList<WalkedFile>(), result.files)
        assertEquals(listOf("primary:Music"), provider.askedFolders)
    }

    /** Every audio file records its path below the opened folder, size and provider time, one query per folder. */
    @Test(timeout = 30_000L)
    fun aWholeWalkCarriesEachFilesPathSizeAndProviderTimeAndQueriesEachFolderOnce() {
        provider.answers = mapOf(
            "primary:Music" to FolderAnswer.Rows(
                listOf(
                    row(
                        id = "primary:Music/Root.flac",
                        name = "Root.flac",
                        size = 111L,
                        modifiedMs = 1_234_567L,
                    ),
                    directory("primary:Music/Album", "Album"),
                ),
            ),
            "primary:Music/Album" to FolderAnswer.Rows(
                listOf(
                    row(
                        id = "primary:Music/Album/Deep.opus",
                        name = "Deep.opus",
                        size = 222L,
                        modifiedMs = 7_654_321L,
                    ),
                ),
            ),
        )
        /** Result of the whole walk. */
        val result = walk()
        assertTrue("every folder was listed", result.complete)
        assertEquals(listOf("Album/Deep.opus", "Root.flac"), result.tracks.map { track -> track.displayPath })
        assertEquals(
            listOf(
                WalkedFile(pathBelowFolder = "Root.flac", sizeBytes = 111L, modifiedMs = 1_234_567L),
                WalkedFile(pathBelowFolder = "Album/Deep.opus", sizeBytes = 222L, modifiedMs = 7_654_321L),
            ).sortedBy { file -> file.pathBelowFolder },
            result.files.sortedBy { file -> file.pathBelowFolder },
        )
        assertEquals(
            "no folder is queried twice",
            listOf("primary:Music", "primary:Music/Album").sorted(),
            provider.askedFolders.sorted(),
        )
    }

    /** A deleted folder answers no cursor and is not a whole walk. */
    @Test(timeout = 30_000L)
    fun aDeletedFolderIsIncomplete() {
        provider.answers = mapOf("primary:Music" to FolderAnswer.NoCursor)
        /** Result of the deleted folder walk. */
        val result = walk()
        assertFalse("the folder was not listed", result.complete)
        assertEquals(emptyList<Track>(), result.tracks)
        assertEquals(listOf("primary:Music"), provider.askedFolders)
    }

    /** A grant that was taken away throws SecurityException and is not a whole walk. */
    @Test(timeout = 30_000L)
    fun aTakenAwayGrantIsIncomplete() {
        provider.answers = mapOf("primary:Music" to FolderAnswer.Fails(SecurityException("invented grant revoked")))
        /** Result of the revoked grant walk. */
        val result = walk()
        assertFalse("the folder was not listed", result.complete)
        assertEquals(emptyList<Track>(), result.tracks)
        assertEquals(listOf("primary:Music"), provider.askedFolders)
    }

    /** A card that is out fails the query and is not a whole walk. */
    @Test(timeout = 30_000L)
    fun aCardThatIsOutIsIncomplete() {
        provider.answers = mapOf(
            "primary:Music" to FolderAnswer.Fails(FileNotFoundException("invented card removed")),
        )
        /** Result of the card-out walk. */
        val result = walk()
        assertFalse("the folder was not listed", result.complete)
        assertEquals(emptyList<Track>(), result.tracks)
        assertEquals(listOf("primary:Music"), provider.askedFolders)
    }

    /** A subfolder that throws makes the walk incomplete while keeping the files of listed folders. */
    @Test(timeout = 30_000L)
    fun aThrowingSubfolderIsIncompleteAndKeepsListedFiles() {
        provider.answers = mapOf(
            "primary:Music" to FolderAnswer.Rows(
                listOf(
                    row(id = "primary:Music/Kept.flac", name = "Kept.flac"),
                    directory("primary:Music/Broken", "Broken"),
                ),
            ),
            "primary:Music/Broken" to FolderAnswer.Fails(IllegalStateException("invented provider failure")),
        )
        /** Result of the partially listed walk. */
        val result = walk()
        assertFalse("the broken folder makes the walk incomplete", result.complete)
        assertEquals(listOf("Kept.flac"), result.tracks.map { track -> track.displayPath })
        assertEquals(listOf("Kept.flac"), result.files.map { file -> file.pathBelowFolder })
        assertEquals(listOf("primary:Music", "primary:Music/Broken"), provider.askedFolders)
    }

    /** A folder that answers no cursor is incomplete while another listed folder's files stay. */
    @Test(timeout = 30_000L)
    fun aSubfolderAnsweringNoCursorIsIncompleteAndKeepsListedFiles() {
        provider.answers = mapOf(
            "primary:Music" to FolderAnswer.Rows(
                listOf(
                    row(id = "primary:Music/Kept.flac", name = "Kept.flac"),
                    directory("primary:Music/Vanished", "Vanished"),
                ),
            ),
            "primary:Music/Vanished" to FolderAnswer.NoCursor,
        )
        /** Result of the partial walk. */
        val result = walk()
        assertFalse("the missing cursor makes the walk incomplete", result.complete)
        assertEquals(listOf("Kept.flac"), result.tracks.map { track -> track.displayPath })
        assertEquals(listOf("primary:Music", "primary:Music/Vanished"), provider.askedFolders)
    }

    /** A provider that stops half way through a cursor makes the walk incomplete and keeps the rows it handed out. */
    @Test(timeout = 30_000L)
    fun aCursorStoppingHalfWayIsIncompleteAndKeepsRowsReadSoFar() {
        provider.answers = mapOf(
            "primary:Music" to FolderAnswer.StopsAfter(
                rows = listOf(
                    row(id = "primary:Music/First.flac", name = "First.flac"),
                    row(id = "primary:Music/Second.flac", name = "Second.flac"),
                ),
                rowCount = 1,
            ),
        )
        /** Result of the interrupted walk. */
        val result = walk()
        assertFalse("the interrupted cursor makes the walk incomplete", result.complete)
        assertEquals(listOf("First.flac"), result.tracks.map { track -> track.displayPath })
        assertEquals(listOf("primary:Music"), provider.askedFolders)
    }

    /** LibrarySource.scanRoot turns a walk that throws before listing into an incomplete empty result. */
    @Test(timeout = 30_000L)
    fun scanRootAnswersAThrownWalkWithAnIncompleteEmptyResult() {
        /** A tree URI that has no tree document id, so the walk throws before any provider query. */
        val malformed: Uri = Uri.parse("content://$WALK_AUTHORITY/not-a-tree")
        /** Result LibrarySource hands its callers. */
        val result: FolderWalkResult = runBlocking {
            LibrarySource.scanRoot(ApplicationProvider.getApplicationContext<android.content.Context>(), malformed)
        }
        assertFalse("a walk that threw is not whole", result.complete)
        assertEquals(emptyList<Track>(), result.tracks)
        assertEquals(emptyList<WalkedFile>(), result.files)
        assertEquals("no query was made before the throw", emptyList<String>(), provider.askedFolders)
    }

    // What:     `aHeldFolderThatCannotBeReadIsNotShownAsEmpty` takes a failed walk through the controller to the
    //           first-run decision, the steps the service and the screen make.
    // Why:      The screen said the folder was checked completely and holds no audio although nothing was read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("unreadable", async () => { const walk = await scanRoot(bad); if (failed(walk)) controller.loadFailed();
    //   expect(decide(facts(controller)).state).toBe("FOLDER_UNAVAILABLE"); });
    // ```
    /** A held folder whose walk failed with nothing listed gives the unreadable screen. */
    @Test(timeout = 30_000L)
    fun aHeldFolderThatCannotBeReadIsNotShownAsEmpty() {
        /** A tree URI whose walk throws, as a refused or vanished folder does. */
        val malformed: Uri = Uri.parse("content://$WALK_AUTHORITY/not-a-tree")
        /** Result LibrarySource hands its callers. */
        val result: FolderWalkResult = runBlocking {
            LibrarySource.scanRoot(ApplicationProvider.getApplicationContext<android.content.Context>(), malformed)
        }
        /** The controller as the service drives it for a folder pick. */
        val controller = PlayerController(FakeAudioEngine())
        controller.beginLoad()
        // The condition PlaybackService tests after a walk before it marks the load failed.
        if (!result.complete && result.tracks.isEmpty()) {
            controller.libraryLoadFailed()
        }
        /** The screen decided for a held folder, from what the controller reports. */
        val decision: FirstRunDecision = firstRunDecisionFor(
            FirstRunInputs(
                permissionGranted = false,
                heldFolderName = "Music",
                loading = controller.uiState.loading,
                trackCount = controller.uiState.queueSize,
                canPromptForPermission = true,
                askedBefore = false,
                libraryUnavailable = controller.uiState.libraryUnavailable,
            ),
        )
        assertEquals(FirstRunState.FOLDER_UNAVAILABLE, decision.state)
    }
}

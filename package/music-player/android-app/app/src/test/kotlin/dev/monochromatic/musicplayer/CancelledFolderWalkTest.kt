// A cancelled folder walk stops at the next folder, hands nothing over, and leaves the next walk whole.

// What:     `package` places this test beside the walk and its invented provider.
// Why:      both are internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `DocumentsContract` names the document tree and the directory mime type.
// Why:      the walk reads a tree whose root lists one song and a chain of six folders.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.net.Uri
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document

// What:     `ApplicationProvider` hands out the test application.
// Why:      its content resolver reaches the invented provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent: the test harness provides the app.
// ```
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `CoroutineStart` lets the test build the walk job before letting it run.
// Why:      the provider callback must hold the job before the third folder is asked.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineStart } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

// What:     `WALK_AUTHORITY` names the invented provider, matching the walk cases' provider.
// Why:      the tree URI and the registered provider must agree.
//
// In TS you'd write (pseudocode):
// ```ts
// const WALK_AUTHORITY = "invented.walk.provider";
// ```
private const val WALK_AUTHORITY: String = "invented.walk.provider"

// What:     `CANCEL_AFTER_FOLDERS` is the query count whose provider callback cancels the walk.
// Why:      the third folder is over and the walk is about to ask for the next one.
//
// In TS you'd write (pseudocode):
// ```ts
// const CANCEL_AFTER_FOLDERS = 3;
// ```
private const val CANCEL_AFTER_FOLDERS: Int = 3

// What:     `CASE_MS` bounds each case so a walk that never stops fails rather than hangs.
// Why:      the cancelled walk is the code under test.
//
// In TS you'd write (pseudocode):
// ```ts
// const CASE_MS = 30_000;
// ```
private const val CASE_MS: Long = 30_000L

// What:     `THE_FIFTH_FOLDER` is the fifth folder the sequential walk would ask for.
// Why:      a cancelled walk must stop before it asks this folder.
//
// In TS you'd write (pseudocode):
// ```ts
// const THE_FIFTH_FOLDER = "primary:Music/Folder4";
// ```
private const val THE_FIFTH_FOLDER: String = "primary:Music/Folder4"

/**
 * What:     a walk cancelled during its third folder.
 * Why:      the walk must stop at the next folder, hand nothing over, and leave the next walk whole.
 */
@RunWith(RobolectricTestRunner::class)
class CancelledFolderWalkTest {
    /** Provider whose answers and asked folders each case reads. */
    private lateinit var provider: WalkDocumentsProvider

    /** Tree URI of the invented folder `Music`. */
    private val treeUri: Uri = DocumentsContract.buildTreeDocumentUri(WALK_AUTHORITY, "primary:Music")

    /** Walks handed to the chosen folder's library, cleared before each case. */
    private val handed: MutableList<String> = mutableListOf()

    /** Receiver set before the case, restored afterwards. */
    private var earlierReceiver: ((String, FolderWalkResult) -> Unit)? = null

    /** Registers the provider and records every handed walk. */
    @Before
    fun setUp() {
        provider = Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, WALK_AUTHORITY)
        handed.clear()
        earlierReceiver = ChosenFolderWalks.receiver
        ChosenFolderWalks.receiver = { folder, _ -> handed.add(folder) }
    }

    /** Restores the receiver after each case. */
    @After
    fun tearDown() {
        ChosenFolderWalks.receiver = earlierReceiver
    }

    /** One child row of a folder. */
    private fun row(id: String, name: String, mime: String): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to 10L,
        Document.COLUMN_LAST_MODIFIED to 20L,
    )

    /** A directory child row. */
    private fun directory(id: String, name: String): Map<String, Any?> =
        row(id, name, Document.MIME_TYPE_DIR)

    /** The root has one song and a chain of six empty folders, so the walk asks seven folders. */
    private fun fillTree() {
        /** Answers by folder id. */
        val answers = HashMap<String, FolderAnswer>()
        answers["primary:Music"] = FolderAnswer.Rows(
            listOf(
                row("primary:Music/Root.flac", "Root.flac", "audio/flac"),
                directory("primary:Music/Folder1", "Folder1"),
            ),
        )
        for (number in 1..6) {
            /** Folder id of this chain step. */
            val id = "primary:Music/Folder$number"
            val rows = if (number == 6) {
                emptyList()
            } else {
                listOf(directory("primary:Music/Folder${number + 1}", "Folder${number + 1}"))
            }
            answers[id] = FolderAnswer.Rows(rows)
        }
        provider.answers = answers
    }

    /** Runs one whole walk and answers its result. */
    private fun walk(): FolderWalkResult = runBlocking {
        SafTreeSource.query(
            ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
            treeUri,
        )
    }

    /** A cancelled walk asks no fifth folder, hands nothing over, and the next walk is whole. */
    @Test(timeout = CASE_MS)
    fun aWalkCancelledAfterTheThirdFolderAsksNoFifthAndHandsNothingOver() {
        fillTree()
        runBlocking {
            /** The walk job, created before it starts so the provider callback can cancel it. */
            val job = launch(Dispatchers.Default, start = CoroutineStart.LAZY) {
                SafTreeSource.query(
                    ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
                    treeUri,
                )
            }
            provider.onQuery = {
                if (provider.askedFolders.size == CANCEL_AFTER_FOLDERS) {
                    job.cancel()
                }
            }
            job.start()
            job.join()
            assertTrue("the walk job was cancelled", job.isCancelled)
        }
        assertFalse("no fifth folder was asked", provider.askedFolders.contains(THE_FIFTH_FOLDER))
        assertEquals("nothing was handed over", emptyList<String>(), handed)
        provider.onQuery = {}
        provider.askedFolders.clear()
        /** Result of the next walk of the same tree. */
        val next: FolderWalkResult = walk()
        assertTrue("the next walk is whole", next.complete)
        assertEquals(listOf("Root.flac"), next.tracks.map { track -> track.displayPath })
        assertEquals("the next walk asked every folder", 7, provider.askedFolders.size)
    }
}

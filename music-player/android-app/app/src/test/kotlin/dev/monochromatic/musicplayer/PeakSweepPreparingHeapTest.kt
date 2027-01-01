// The heap the measuring service's preparing holds at a million held rows, and that it opens no folder while the
// app already holds the list.

// What:     `package dev.monochromatic.musicplayer` places this case beside the service it prepares for.
// Why:      `prepareSweep` and the held lists are internal to the app's package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` and `Intent` provide the app context and the read grant.
// Why:      the chosen folder's grant makes a walk possible when the app holds no list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Application } from "android/app";
// ```
import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Intent
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
// What:     `ApplicationProvider` hands out the test application.
// Why:      the source and the preparation need one.
//
// In TS you'd write (pseudocode):
// ```ts
// const application = testApplication();
// ```
import androidx.test.core.app.ApplicationProvider
// What:     `EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY` names the storage provider a chosen folder walk asks.
// Why:      the counting provider stands at that authority and sees any walk.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
// What:     `SweepLedger` is the ledger `prepareSweep` plans over.
// Why:      the test hands it an empty ledger, so every held song is planned.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SweepLedger } from "./core/SweepLedger";
// ```
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

// Songs of the listed library; the number the player promises.
private const val SONGS: Int = 1_000_000

// Bytes a song the service's preparing may add beside the held list; measured 4 bytes a song at a million held rows
// (a walk's list held beside the held rows measured 87 bytes a song), so 16 leaves room for another runtime.
private const val PREPARING_ADDED_CEILING: Long = 16L

// Longest one case may take in milliseconds.
private const val CASE_LIMIT_MS: Long = 900_000L

// Counts every query the storage provider receives, so a walk is noticed.
private class CountingStorageProvider : ContentProvider() {
    // Number of queries answered.
    var queries: Int = 0

    // Reports the provider ready.
    override fun onCreate(): Boolean = true

    // Counts the query and answers no children.
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        queries += 1
        val columns: List<String> = projection?.toList().orEmpty()
        return MatrixCursor(columns.toTypedArray())
    }

    // Has no type for any URI.
    override fun getType(uri: Uri): String? = null

    // Refuses inserts.
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    // Refuses deletes.
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    // Refuses updates.
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

@RunWith(RobolectricTestRunner::class)
class PeakSweepPreparingHeapTest {
    // The test's application.
    private val application: Application = ApplicationProvider.getApplicationContext()

    // The chosen folder the listed songs lie under.
    private val tree: Uri = listedTree()

    // Forgets process-wide track stores before each case.
    @Before
    fun clear() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        HeldTrackFacts.clear()
        ChosenFolderWalks.receiver = null
        MeasureInvalidation.take()
    }

    // Preparing a million held rows walks no folder and adds no second list.
    @Test(timeout = CASE_LIMIT_MS)
    fun preparingAMillionHeldRowsOpensNoFolder() {
        installListing(0 until SONGS)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        val documents: CountingStorageProvider =
            Robolectric.setupContentProvider(CountingStorageProvider::class.java, EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY)
        val empty: Long = liveHeapBytes()
        var listed: List<Track>? = runBlocking { FolderIndexSource.query(application, tree)!! }
        val held: PackedTracks = listed!!.packedRows()!!
        listed = null
        val holder: Any = Any()
        val before: Long = liveHeapBytes()
        val prepared: PreparedSweep? = runBlocking {
            prepareSweep(
                context = application,
                holder = holder,
                retryFailed = false,
                chosenRoot = tree,
                heldList = { _ -> held },
                markOf = { _, _ -> null },
                readLook = { _ -> null },
                placeOfFolder = { _, _ -> MusicFolderPlace.PRIVATE },
                settleFolder = { _, _ -> },
                readLedger = { SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY) },
                registerViews = { _, _ -> },
                measuredInFolder = { _, _ -> false },
            )
        }
        val after: Long = liveHeapBytes()
        val added: Long = (after - before) / SONGS
        val total: Long = (after - empty) / SONGS
        println(
            "service preparing of a million held rows: added $added bytes a song, " +
                "total $total bytes a song, folder queries ${documents.queries}",
        )
        assertNotNull("the preparing answered a pass", prepared)
        assertEquals(SONGS, prepared!!.library.size)
        assertEquals(SONGS, prepared.tracks.size)
        assertEquals("the service walked no folder", 0, documents.queries)
        assertTrue("preparing added $added bytes a song", added <= PREPARING_ADDED_CEILING)
        // The control holds the walk's list beside the held rows, as the old second walk did, and must exceed
        // the ceiling so the case is shown able to fail.
        val controlBefore: Long = liveHeapBytes()
        var beside: List<Track>? = runBlocking { FolderIndexSource.query(application, tree)!! }
        val controlAfter: Long = liveHeapBytes()
        val controlAdded: Long = (controlAfter - controlBefore) / SONGS
        assertEquals("the control listing stayed alive", SONGS, beside!!.size)
        beside = null
        println("control: a walk's list held beside the held rows adds $controlAdded bytes a song")
        println("PREP-ADDED=$added CONTROL-ADDED=$controlAdded")
        assertTrue(
            "the control must exceed the ceiling $PREPARING_ADDED_CEILING: it added $controlAdded bytes a song",
            controlAdded > PREPARING_ADDED_CEILING,
        )
        HeldTrackFacts.release(holder)
    }
}

// What a volume that came back is asked, by the source the app really reads its library from.

package dev.monochromatic.musicplayer

// The base class of a data source one app offers others, a fake HTTP server in TS terms.
import android.content.ContentProvider
// The column values of one row, a record in TS terms.
import android.content.ContentValues
// The type of a query result.
import android.database.Cursor
// A query result built in memory, an array of rows in TS terms.
import android.database.MatrixCursor
// Android's address type, TS's URL.
import android.net.Uri
// The descriptor of an open file.
import android.os.ParcelFileDescriptor
// The user the app runs as, which a volume is listed for.
import android.os.Process
// The system's list of volumes.
import android.os.storage.StorageManager
// The names of a document provider's addresses.
import android.provider.DocumentsContract
// The application the cases run in.
import androidx.test.core.app.ApplicationProvider
// A path, to say where the invented card is mounted.
import java.io.File
// A gate threads wait at, `Promise.withResolvers` in TS terms.
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
// A number several threads may add to at once.
import java.util.concurrent.atomic.AtomicInteger
// JUnit's marks and assertions, `node:test` and `node:assert` in TS terms.
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
// Robolectric is a fake Android that runs on this computer, as jsdom is for a browser.
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.shadows.StorageVolumeBuilder

/** Name of the invented provider. */
private const val CARD_DOCUMENTS: String = "invented.card.documents"

/** A mount folder this computer cannot list, as an app may not list every mounted volume. */
private const val UNLISTABLE_MOUNT: String = "/storage/ABCD-1234"

/** Longest a case takes. */
private const val CASE_MILLIS: Long = 10_000L

/** Limit on one provider call in the hanging cases. */
private const val SHORT_LIMIT_MS: Long = 100L

/** How often a hanging provider is asked again. */
private const val QUESTIONS: Int = 4

/** A provider that answers one row, no result set, or nothing at all until the case ends. */
internal class CardProvider : ContentProvider() {
    /** Whether a query answers no result set. */
    var silent: Boolean = false

    /** Gate every call waits at, when set. */
    var gate: CountDownLatch? = null

    /** How many queries reached the provider. */
    val queries: AtomicInteger = AtomicInteger()

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        queries.incrementAndGet()
        gate?.await()
        if (silent) {
            return null
        }
        /** One row of the asked columns, all empty. */
        val rows = MatrixCursor(projection ?: arrayOf("_id"))
        rows.addRow(arrayOfNulls<Any>(rows.columnCount))
        return rows
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        gate?.await()
        return null
    }


    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Which source says that a volume answers. */
@RunWith(RobolectricTestRunner::class)
class VolumeAnswersTest {
    private val context = ApplicationProvider.getApplicationContext<android.app.Application>()

    /** The chosen folder's provider. */
    private val provider: CardProvider = Robolectric.setupContentProvider(CardProvider::class.java, CARD_DOCUMENTS)

    /** Opened when the case ends, so no thread stays. */
    private val release: CountDownLatch = CountDownLatch(1)

    /** Makes the invented folder the chosen one. */
    private fun choose() {
        LibraryRoot.save(context, DocumentsContract.buildTreeDocumentUri(CARD_DOCUMENTS, "music"))
    }

    @After
    fun tearDown() {
        release.countDown()
        LimitedProviderCalls.resetForTests()
        LibraryRoot.clear(context)
    }

    @Test(timeout = CASE_MILLIS)
    fun aFolderWhoseProviderAnswersIsBackAlsoWhenTheMountCannotBeListed() {
        choose()
        assertTrue(volumeAnswers(context, UNLISTABLE_MOUNT, track = null))
    }

    @Test(timeout = CASE_MILLIS)
    fun aMountThatListsBeforeTheFoldersProviderAnswersIsNotYetBack() {
        choose()
        provider.silent = true
        assertFalse(volumeAnswers(context, context.filesDir.path, track = null))
    }

    @Test(timeout = CASE_MILLIS)
    fun aHangingProviderIsGivenUp() {
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        provider.gate = release
        choose()
        val started: Long = System.nanoTime()
        assertFalse(volumeAnswers(context, UNLISTABLE_MOUNT, track = null))
        LimitedProviderCalls.resetForTests()
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        assertFalse(volumeAnswers(context, UNLISTABLE_MOUNT, "content://$CARD_DOCUMENTS/document/a"))
        // The test's own limit interrupts a wait, which would read as "no answer" too, so the time is checked.
        assertTrue("given up early", System.nanoTime() - started < TimeUnit.MILLISECONDS.toNanos(CASE_MILLIS / 2))
    }

    @Test(timeout = CASE_MILLIS)
    fun aProviderThatStillHangsIsNotAskedOnceMore() {
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        provider.gate = release
        choose()
        repeat(QUESTIONS) {
            assertFalse(volumeAnswers(context, UNLISTABLE_MOUNT, track = null))
            // The app asks again after a while; every limit of this question has passed by then.
            Thread.sleep(SHORT_LIMIT_MS)
        }
        assertEquals("queries that hang in the provider", 1, provider.queries.get())
    }

    @Test(timeout = CASE_MILLIS)
    fun withoutAChosenFolderTheMediaLibraryIsAskedAboutTheCardsVolume() {
        Robolectric.setupContentProvider(CardProvider::class.java, "media")
        assertFalse("a volume the media library does not list yet", volumeAnswers(context, UNLISTABLE_MOUNT, null))
        // The card as the system lists it once it is mounted.
        shadowOf(context.getSystemService(StorageManager::class.java)).addStorageVolume(
            StorageVolumeBuilder("card", File(UNLISTABLE_MOUNT), "card", Process.myUserHandle(), "mounted")
                .setFsUuid("ABCD-1234")
                .setIsRemovable(true)
                .setIsPrimary(false)
                .build(),
        )
        assertTrue(volumeAnswers(context, UNLISTABLE_MOUNT, track = null))
    }
}

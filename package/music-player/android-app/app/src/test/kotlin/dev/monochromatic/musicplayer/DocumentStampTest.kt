// Cases for how a document's name, size and time are read from a provider's answer.
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Authority of the stand-in that answers each case's own row. */
private const val STAMP_AUTHORITY: String = "test.stamp.documents"

/** Invented size of the invented file. */
private const val STAMP_SIZE: Long = 123_456L

/** Invented modification time of the invented file. */
private const val STAMP_TIME: Long = 1_700_000_000_000L

/** Longest one case may take. */
private const val STAMP_CASE_MS: Long = 10_000L

/** Answers every query with the row of the case, whatever columns were asked for. */
private class OwnColumnsProvider : ContentProvider() {
    /** The columns and values of the one row. */
    var row: List<Pair<String, Any?>> = emptyList()

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor = MatrixCursor(row.map { (column, _) -> column }.toTypedArray()).apply {
        addRow(row.map { (_, value) -> value })
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Pins that the columns are read by their names, and that a size or time left out counts as zero. */
@RunWith(RobolectricTestRunner::class)
class DocumentStampTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    private val document: Uri = Uri.parse("content://$STAMP_AUTHORITY/document/a")

    private lateinit var provider: OwnColumnsProvider

    @Before
    fun prepare() {
        provider = Robolectric.setupContentProvider(OwnColumnsProvider::class.java, STAMP_AUTHORITY)
        MusicFolderMeasuring.resetForTests()
    }

    @After
    fun putBack() {
        LimitedProviderCalls.resetForTests()
    }

    /** What the app reads of the document. */
    private fun stamp(): FileStamp? = MusicFolderMeasuring.stampNow(app, document)

    @Test(timeout = STAMP_CASE_MS)
    fun columnsInTheProvidersOwnOrderAreReadByName() {
        provider.row = listOf(
            Document.COLUMN_LAST_MODIFIED to STAMP_TIME,
            Document.COLUMN_SIZE to STAMP_SIZE,
            Document.COLUMN_DISPLAY_NAME to "One.flac",
        )
        assertEquals(FileStamp("One.flac", STAMP_SIZE, STAMP_TIME), stamp())
    }

    @Test(timeout = STAMP_CASE_MS)
    fun aSizeAndTimeLeftOutCountAsZero() {
        provider.row = listOf(Document.COLUMN_DISPLAY_NAME to "One.flac")
        assertEquals(FileStamp("One.flac", 0L, 0L), stamp())
    }

    @Test(timeout = STAMP_CASE_MS)
    fun aNullSizeAndTimeCountAsZero() {
        provider.row = listOf(
            Document.COLUMN_DISPLAY_NAME to "One.flac",
            Document.COLUMN_SIZE to null,
            Document.COLUMN_LAST_MODIFIED to null,
        )
        assertEquals(FileStamp("One.flac", 0L, 0L), stamp())
    }

    @Test(timeout = STAMP_CASE_MS)
    fun aRowWithoutANameGivesNoStamp() {
        provider.row = listOf(Document.COLUMN_SIZE to STAMP_SIZE)
        assertNull(stamp())
    }
}

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Bundle
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackActionFailure
import java.io.FileNotFoundException
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Provider whose query fails as if another app removed the document after the library listing. */
internal class VanishedDocumentProvider : ContentProvider() {
    /** Reports the provider as ready. */
    override fun onCreate(): Boolean = true

    /** Throws the checked exception a missing SAF document raises. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? = throw FileNotFoundException("invented document vanished")

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts, which the trash flow never makes. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes, which the trash flow never makes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates, which the trash flow never makes. */
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Provider that reports document facts but cannot return a document path for the parent lookup. */
internal class UnreachablePathProvider : ContentProvider() {
    /** Reports the provider as ready. */
    override fun onCreate(): Boolean = true

    /** Answers the facts query with one valid row so the trash flow reaches the parent lookup. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val columns = arrayOf(Document.COLUMN_DISPLAY_NAME, Document.COLUMN_MIME_TYPE, Document.COLUMN_SIZE)
        val cursor = MatrixCursor(columns)
        cursor.addRow(arrayOf<Any>("vanished.flac", "audio/flac", INVENTED_SIZE_BYTES))
        return cursor
    }

    /** Throws the binder-wrapped FileNotFoundException a provider raises when the document path is gone. */
    override fun call(method: String, arg: String?, extras: Bundle?): Bundle? {
        val parcelable = Class.forName("android.os.ParcelableException")
        val wrapped = parcelable.getConstructor(Throwable::class.java)
            .newInstance(FileNotFoundException("invented document path vanished"))
        throw wrapped as RuntimeException
    }

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts, which the trash flow never makes. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes, which the trash flow never makes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates, which the trash flow never makes. */
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0

    private companion object {
        /** Byte count reported by the invented document facts. */
        const val INVENTED_SIZE_BYTES: Long = 12L
    }
}

/** The SAF trash contract reports only TrackActionException, even when a provider throws. */
@RunWith(RobolectricTestRunner::class)
class TrashFlowTest {
    /** Application context whose content resolver reaches the invented providers. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Authority shared by the invented tree and document URIs. */
    private val authority: String = "invented.trash"

    /** Tree URI of the picked folder. */
    private val treeUri: Uri = Uri.parse("content://$authority/tree/primary%3AMusic")

    /** Document URI of the file the library listed before the provider lost it. */
    private val documentUri: Uri = Uri.parse("content://$authority/document/primary%3AMusic%2Fvanished.flac")

    /** Track whose URI names the document under test. */
    private val track: Track = Track(uri = documentUri.toString(), displayPath = "Music/vanished.flac")

    /** A provider query failure becomes COPY_FAILED instead of escaping as FileNotFoundException. */
    @Test
    fun aProviderFailureWhileReadingDocumentFactsBecomesCopyFailed() {
        Robolectric.setupContentProvider(VanishedDocumentProvider::class.java, authority)
        val error = assertThrows(TrackActionException::class.java) {
            runBlocking { trashSaf(context, track, treeUri, "invented-trash-id") }
        }
        assertEquals(TrackActionFailure.COPY_FAILED, error.failure)
    }

    /** A missing document path becomes NO_PARENT instead of escaping as FileNotFoundException. */
    @Test
    fun aProviderFailureWhileFindingTheParentBecomesNoParent() {
        Robolectric.setupContentProvider(UnreachablePathProvider::class.java, authority)
        val error = assertThrows(TrackActionException::class.java) {
            runBlocking { trashSaf(context, track, treeUri, "invented-trash-id") }
        }
        assertEquals(TrackActionFailure.NO_PARENT, error.failure)
    }
}

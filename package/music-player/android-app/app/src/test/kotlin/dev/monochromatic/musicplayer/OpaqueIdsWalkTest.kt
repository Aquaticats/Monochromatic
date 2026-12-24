// The case of a provider whose ids spell no path: the walk's rows and pages are made of names, not of ids.
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.pm.ProviderInfo
import android.database.Cursor
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.probe.files.ProbeProvider
import java.io.File
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Authority the walk's queries go to. */
private const val OPAQUE_AUTHORITY: String = "test.opaque.documents"

/** Longest one case may take. */
private const val OPAQUE_CASE_MS: Long = 30_000L

/**
 * Hands the walk's queries to the test documents provider.
 * The simulated resolver calls the old five-argument query, which a document provider refuses; on a device
 * Android translates it, which is what this does.
 */
private class TranslatingProvider : ContentProvider() {
    /** The provider that answers. */
    lateinit var probe: ProbeProvider

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? = probe.query(uri, projection, null, null)

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int = 0
}

/** Pins what a person reads in the rows and pages of a folder whose provider hides paths in its ids. */
@RunWith(RobolectricTestRunner::class)
class OpaqueIdsWalkTest {
    private val app: Application = ApplicationProvider.getApplicationContext()

    @Test(timeout = OPAQUE_CASE_MS)
    fun rowsAndPagesAreMadeOfNamesNotOfIds() {
        app.getSharedPreferences("probe", Context.MODE_PRIVATE).edit().putString("mode_writable", "opaque").commit()
        /** The provider's folder of the root. */
        val folder = File(app.getExternalFilesDir(null), "writable")
        File(folder, "Night Songs").mkdirs()
        File(folder, "Night Songs/Late.flac").writeText("sound")
        File(folder, "Early.flac").writeText("sound")
        val info = ProviderInfo().apply {
            authority = OPAQUE_AUTHORITY
            exported = true
            grantUriPermissions = true
            readPermission = "android.permission.MANAGE_DOCUMENTS"
            writePermission = "android.permission.MANAGE_DOCUMENTS"
        }
        /** The test documents provider, under the authority the translating one answers for. */
        val probe: ProbeProvider = Robolectric.buildContentProvider(ProbeProvider::class.java).create(info).get()
        Robolectric.setupContentProvider(TranslatingProvider::class.java, OPAQUE_AUTHORITY).probe = probe
        /** The walk of the whole folder. */
        val walk = runBlocking {
            SafTreeSource.query(
                app.contentResolver,
                DocumentsContract.buildTreeDocumentUri(OPAQUE_AUTHORITY, "writable"),
            )
        }
        assertEquals(listOf("Early.flac", "Night Songs/Late.flac"), walk.tracks.map { track -> track.displayPath })
        // The ids under the root are hexadecimal, so the rows above were not read from them.
        assertTrue(walk.tracks.all { track -> Uri.decode(track.uri).contains("writable/~") })
        /** The pages and rows as the library shows them. */
        val library = buildLibrary(walk.tracks)
        assertEquals(walk.tracks.map { track -> track.displayPath }.sorted(), library.displayPaths.sorted())
    }
}

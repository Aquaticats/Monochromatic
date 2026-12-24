package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.util.ReflectionHelpers

/** Provider under the MediaStore authority whose answer each case sets. */
internal class MediaStoreAudioProvider : ContentProvider() {
    /** Cursor the next query answers with, or null when the provider fails. */
    var answer: (List<String>) -> Cursor? = { _ -> null }

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? = answer(projection?.toList().orEmpty())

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

/** Checks what MediaStoreSource does with a provider's answer and with the legacy absolute DATA path. */
@RunWith(RobolectricTestRunner::class)
class MediaStoreSourceQueryTest {
    /** Release level of the loaded framework jar, restored after each case. */
    private val deviceSdkInt: Int = Build.VERSION.SDK_INT

    @Before
    fun clearSignatures() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
    }

    @After
    fun putTheDeviceLevelBack() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", deviceSdkInt)
    }

    @Test(timeout = 60_000)
    fun aNullCursorIsAFailedQueryNotAnEmptyLibrary() {
        runBlocking {
            Robolectric.setupContentProvider(MediaStoreAudioProvider::class.java, MediaStore.AUTHORITY)
            var caught: Exception? = null
            try {
                MediaStoreSource.query(ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver)
            } catch (expected: Exception) {
                caught = expected
            }
            assertNotNull("a provider that returns no cursor must fail the query", caught)
            assertTrue("the failure is the named domain error: $caught", caught is MediaStoreQueryException)
            assertTrue(
                "the error names the MediaStore provider: ${caught?.message}",
                caught?.message?.contains(MediaStore.AUTHORITY) == true,
            )
        }
    }

    @Test(timeout = 60_000)
    fun aLegacyAbsoluteDataPathLosesTheStorageRoot() {
        runBlocking {
            ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q - 1)
            val provider = Robolectric.setupContentProvider(MediaStoreAudioProvider::class.java, MediaStore.AUTHORITY)
            val storageRoot = Environment.getExternalStorageDirectory().absolutePath
            val dataPath = "$storageRoot/Music/Artist/Song.flac"
            provider.answer = { columns ->
                MatrixCursor(columns.toTypedArray()).apply {
                    addRow(arrayOf<Any?>(7L, "Song.flac", 123L, 456L, dataPath))
                }
            }
            val tracks = MediaStoreSource.query(ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver)
            assertEquals("Music/Artist/Song.flac", tracks.single().displayPath)
            HeldTrackFacts.hold(this@MediaStoreSourceQueryTest, tracks.packedRows())
            val meta = TrackCacheMetadata.of(tracks.single().uri) ?: error("metadata recorded")
            assertEquals("Artist", meta.folder)
            assertEquals("Song.flac", meta.name)
            assertEquals(123L, meta.size)
            assertEquals(456L * 1_000_000_000L, meta.mtimeNs)
            assertEquals("external", meta.unit)
        }
    }

    @Test(timeout = 60_000)
    fun aModernRowRecordsItsVolumeFolderAndWholeSecondTime() {
        runBlocking {
            ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q)
            val provider = Robolectric.setupContentProvider(MediaStoreAudioProvider::class.java, MediaStore.AUTHORITY)
            provider.answer = { columns ->
                MatrixCursor(columns.toTypedArray()).apply {
                    addRow(arrayOf<Any?>(9L, "Album Song.flac", 456L, 1234L, "Music/Album/", "1234-5678"))
                }
            }
            val tracks = MediaStoreSource.query(ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver)
            assertEquals("Music/Album/Album Song.flac", tracks.single().displayPath)
            HeldTrackFacts.hold(this@MediaStoreSourceQueryTest, tracks.packedRows())
            val meta = TrackCacheMetadata.of(tracks.single().uri) ?: error("metadata recorded")
            assertEquals("Album", meta.folder)
            assertEquals("Album Song.flac", meta.name)
            assertEquals(456L, meta.size)
            assertEquals(1234L * 1_000_000_000L, meta.mtimeNs)
            assertEquals("1234-5678", meta.unit)
        }
    }
}

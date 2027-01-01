// The launch lists a chosen folder from the media index and then walks it. The walk compares its songs with the list
// the app holds, as it goes, only when that list is packed and holds the folder's own addresses; this checks that the
// index listing's list is one the walk takes.

package dev.monochromatic.musicplayer

import android.app.Application
import android.provider.DocumentsContract.Document
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.ListedDifference
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Songs in the invented folder. */
private const val SONGS: Int = 300

/** A walk beside an index listing. */
@RunWith(RobolectricTestRunner::class)
class IndexListingIsWalkedInPlaceTest {
    /** Empties the process-wide maps. */
    @Before
    fun forget() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        ChosenFolderWalks.receiver = null
    }

    /** One row of the invented storage provider. */
    private fun row(id: String, name: String, mime: String, size: Long): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to size,
        Document.COLUMN_LAST_MODIFIED to LISTED_FIRST_SECOND * 1_000L,
    )

    /** A walk of the folder the index listed finds nothing added and nothing gone. */
    @Test
    fun aWalkAfterAnIndexListingComparesWithTheListItself() {
        installListing(0 until SONGS)
        val provider: WalkDocumentsProvider = Robolectric.setupContentProvider(
            WalkDocumentsProvider::class.java,
            EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY,
        )
        provider.answers = mapOf(
            "primary:Music" to FolderAnswer.Rows(
                listOf(row("primary:Music/Album 0", "Album 0", Document.MIME_TYPE_DIR, 0L)),
            ),
            "primary:Music/Album 0" to FolderAnswer.Rows(
                (0 until SONGS).map { song ->
                    val name: String = listedNameOf(song)
                    row("primary:Music/Album 0/$name", name, "audio/flac", listedSizeOf(song))
                },
            ),
        )
        val scanned: ListedScan = scanTheIndexedFolder()
        val walk: FolderWalkResult = runBlocking {
            SafTreeSource.query(
                ApplicationProvider.getApplicationContext<Application>().contentResolver,
                listedTree(),
                listed = scanned.controller.listedRows(),
            )
        }
        val difference: ListedDifference? = walk.difference
        assertNotNull("the walk compared its songs with the list", difference)
        assertEquals(0, difference!!.added.size)
        assertEquals(emptySet<String>(), difference.gone)
        assertEquals(SONGS, walk.tracks.size)
        scanned.search.close()
    }
}

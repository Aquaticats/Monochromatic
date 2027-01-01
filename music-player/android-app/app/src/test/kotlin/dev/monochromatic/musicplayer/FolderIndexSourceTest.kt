// Cases of listing a chosen folder from Android's media index: which rows count, which are dropped, the address and
// metadata each row gets, and that the folder walk and the media index describe the same file identically.
// Every provider, authority, volume, name and time here is invented.

// What:     `package dev.monochromatic.musicplayer` places the cases beside `FolderIndexSource`.
// Why:      The source and its helpers are module-internal, so the cases call them by short name.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Build
import android.provider.DocumentsContract
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.util.ReflectionHelpers

/** Authority of the storage provider the media index covers. */
private const val STORAGE_AUTHORITY: String = "com.android.externalstorage.documents"

/** Authority of a provider the media index does not cover. */
private const val OTHER_AUTHORITY: String = "com.invented.otherprovider.documents"

/** Whole-second modification time of the invented rows. */
private const val MODIFIED_SECONDS: Long = 1_234L

/** Modification time in milliseconds the document provider reports, carrying a fraction of a second. */
private const val MODIFIED_MS_WITH_FRACTION: Long = 1_234_456L

/**
 * Media store provider that answers every query with rows laid out by the projection it was asked for.
 *
 * @property rows rows in column-name order, each a map from column name to value
 */
internal class FolderIndexMediaProvider : ContentProvider() {
    /** Rows answered in order, keyed by column name. */
    var rows: List<Map<String, Any?>> = emptyList()

    /** Whether the provider answers with no cursor, as a failed query does. */
    var failing: Boolean = false

    /** Collection URIs this provider was asked for. */
    val askedUris: MutableList<Uri> = mutableListOf()

    /** Selection strings this provider was asked for. */
    val askedSelections: MutableList<String?> = mutableListOf()

    /** Reports the provider ready; it holds no state to set up. */
    override fun onCreate(): Boolean = true

    /** Records the query and returns the invented rows in the asked projection's column order. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        askedUris += uri
        askedSelections += selection
        if (failing) {
            return null
        }
        /** Columns of this query, in the order the provider must place them. */
        val columns: List<String> = projection?.toList().orEmpty()
        return MatrixCursor(columns.toTypedArray()).apply {
            for (row in rows) {
                addRow(columns.map { column -> row[column] }.toTypedArray())
            }
        }
    }

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts, which the listing never makes. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes, which the listing never makes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates, which the listing never makes. */
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Documents provider that answers the folder walk's child queries from invented per-folder child lists. */
internal class FolderTreeDocumentsProvider : ContentProvider() {
    /** Children of each document id, each a map from document column name to value. */
    var children: Map<String, List<Map<String, Any?>>> = emptyMap()

    /** Reports the provider ready; it holds no state to set up. */
    override fun onCreate(): Boolean = true

    /** Answers the child documents of the document the child query names. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        /** Path segments of the child query URI, decoded. */
        val segments: List<String> = uri.pathSegments
        /** Document id of the folder whose children this query asks for. */
        val folderId: String = segments.getOrNull(segments.indexOf("document") + 1).orEmpty()
        /** Columns of this query, in the order the provider must place them. */
        val columns: List<String> = projection?.toList().orEmpty()
        return MatrixCursor(columns.toTypedArray()).apply {
            for (row in children[folderId].orEmpty()) {
                addRow(columns.map { column -> row[column] }.toTypedArray())
            }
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

/** Cases of the folder media index source and its agreement with the folder walk. */
@RunWith(RobolectricTestRunner::class)
class FolderIndexSourceTest {
    /** Release level of the loaded framework jar, restored after each case. */
    private val deviceSdkInt: Int = Build.VERSION.SDK_INT

    /** Application whose permissions each case sets. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Clears the process-wide track stores before each case. */
    @Before
    fun clearTrackState() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        shadowOf(application).grantPermissions(
            Manifest.permission.READ_MEDIA_AUDIO,
            Manifest.permission.READ_EXTERNAL_STORAGE,
        )
    }

    /** Restores the framework release level after each case. */
    @After
    fun putTheDeviceLevelBack() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", deviceSdkInt)
    }

    /** Builds the tree URI of [documentId] on the storage provider. */
    private fun storageTree(documentId: String): Uri = DocumentsContract.buildTreeDocumentUri(STORAGE_AUTHORITY, documentId)

    /** One media store row of [volume]'s audio collection. */
    private fun audioRow(
        name: String,
        relativePath: String,
        size: Long = 100L,
        modifiedSeconds: Long = MODIFIED_SECONDS,
        pending: Int = 0,
        trashed: Int = 0,
    ): Map<String, Any?> = mapOf(
        MediaStore.Audio.Media.DISPLAY_NAME to name,
        MediaStore.Audio.Media.SIZE to size,
        MediaStore.Audio.Media.DATE_MODIFIED to modifiedSeconds,
        MediaStore.Audio.Media.RELATIVE_PATH to relativePath,
        MediaStore.Audio.Media.IS_PENDING to pending,
        MediaStore.MediaColumns.IS_TRASHED to trashed,
    )

    /** Registers the media store provider and returns it. */
    private fun registerMediaProvider(): FolderIndexMediaProvider =
        Robolectric.setupContentProvider(FolderIndexMediaProvider::class.java, MediaStore.AUTHORITY)

    /** Asks the folder source for the library of [treeUri]. */
    private fun listing(treeUri: Uri): List<Track>? = runBlocking {
        FolderIndexSource.query(ApplicationProvider.getApplicationContext<android.content.Context>(), treeUri)
    }

    /** Only rows whose folder lies below the chosen folder on its own volume are listed. */
    @Test(timeout = 60_000)
    fun onlyRowsBelowTheChosenFolderOnItsVolumeCount() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(
            audioRow("Inside.flac", "Music/Albums/"),
            audioRow("Deeper.opus", "Music/Albums/Disc 2/"),
            audioRow("Sibling.flac", "Music/Albums2/"),
            audioRow("Outside.flac", "Music/Other/"),
            audioRow("Above.flac", "Music/"),
        )
        /** The chosen folder's tree URI. */
        val treeUri: Uri = storageTree("primary:Music/Albums")
        /** Tracks the media index lists for the chosen folder. */
        val tracks: List<Track> = listing(treeUri)!!
        assertNotNull("the index lists the chosen folder", tracks)
        assertEquals(listOf("Disc 2/Deeper.opus", "Inside.flac"), tracks.map { track -> track.displayPath })
        assertEquals(
            listOf(
                DocumentsContract.buildDocumentUriUsingTree(treeUri, "primary:Music/Albums/Disc 2/Deeper.opus").toString(),
                DocumentsContract.buildDocumentUriUsingTree(treeUri, "primary:Music/Albums/Inside.flac").toString(),
            ),
            tracks.map { track -> track.uri },
        )
        assertNotNull("the primary tree asks the external primary audio collection", provider.askedUris.single())
        assertEquals(
            MediaStore.Audio.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY),
            provider.askedUris.single(),
        )
        assertEquals("pending rows are excluded", true, provider.askedSelections.single()?.contains(MediaStore.Audio.Media.IS_PENDING) == true)
        assertEquals("trashed rows are excluded", true, provider.askedSelections.single()?.contains(MediaStore.MediaColumns.IS_TRASHED) == true)
    }

    /** A chosen folder at the root of a volume lists its files and subfolders under tree-relative paths. */
    @Test(timeout = 60_000)
    fun aFolderAtTheVolumeRootListsTreeRelativePaths() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(audioRow("Song.flac", "Music/"), audioRow("Loose.flac", ""))
        /** The volume root's tree URI. */
        val treeUri: Uri = storageTree("primary:")
        assertEquals(
            listOf("Loose.flac", "Music/Song.flac"),
            listing(treeUri)!!.map { track -> track.displayPath },
        )
    }

    /** A tree on an SD card asks the card's own media store volume, never the primary one. */
    @Test(timeout = 60_000)
    fun anSdCardTreeAsksTheCardsOwnVolume() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(audioRow("Card Song.flac", "Music/"))
        /** The SD card folder's tree URI. */
        val treeUri: Uri = storageTree("1A2B-3C4D:Music")
        assertEquals(listOf("Card Song.flac"), listing(treeUri)!!.map { track -> track.displayPath })
        assertEquals(MediaStore.Audio.Media.getContentUri("1A2B-3C4D"), provider.askedUris.single())
        assertEquals(
            DocumentsContract.buildDocumentUriUsingTree(treeUri, "1A2B-3C4D:Music/Card Song.flac").toString(),
            listing(treeUri)!!.single().uri,
        )
    }

    /** Pending and trashed rows, non-audio names and AppleDouble sidecars are dropped. */
    @Test(timeout = 60_000)
    fun pendingTrashedAndNonAudioRowsAreDropped() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(
            audioRow("Kept.flac", "Music/"),
            audioRow("Pending.flac", "Music/", pending = 1),
            audioRow("Trashed.flac", "Music/", trashed = 1),
            audioRow("Notes.txt", "Music/"),
            audioRow("._Kept.flac", "Music/"),
        )
        /** The chosen folder's tree URI. */
        val treeUri: Uri = storageTree("primary:Music")
        assertEquals(listOf("Kept.flac"), listing(treeUri)!!.map { track -> track.displayPath })
    }

    /** Names with percent signs, quotes, line breaks, other scripts and hidden folders keep their exact text. */
    @Test(timeout = 60_000)
    fun oddNamesAndHiddenFoldersKeepTheirText() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(
            audioRow("100% 'q' \"d\".flac", "Music/Odd/"),
            audioRow("line\nbreak.flac", "Music/Odd/"),
            audioRow("曲.flac", "Music/日本語/"),
            audioRow("Secret.flac", "Music/.hidden/"),
        )
        /** The chosen folder's tree URI. */
        val treeUri: Uri = storageTree("primary:Music")
        /** Tracks the media index lists for the chosen folder. */
        val tracks: List<Track> = listing(treeUri)!!
        assertEquals(
            listOf("Odd/100% 'q' \"d\".flac", "Odd/line\nbreak.flac", ".hidden/Secret.flac", "日本語/曲.flac").sorted(),
            tracks.map { track -> track.displayPath }.sorted(),
        )
        HeldTrackFacts.hold(this@FolderIndexSourceTest, tracks.packedRows())
        /** The odd-named track. */
        val odd: Track = tracks.first { track -> track.displayPath.startsWith("Odd/100%") }
        assertEquals(
            DocumentsContract.buildDocumentUriUsingTree(treeUri, "primary:Music/Odd/100% 'q' \"d\".flac").toString(),
            odd.uri,
        )
        /** Cache metadata the listing recorded for the odd-named track. */
        val meta: TrackFingerprint.CacheMeta = TrackCacheMetadata.of(odd.uri)!!
        assertEquals("Odd", meta.folder)
        assertEquals("100% 'q' \"d\".flac", meta.name)
        assertEquals(treeUri.toString(), meta.unit)
    }

    /** Without the audio permission the source answers nothing, so the walk lists the library as today. */
    @Test(timeout = 60_000)
    fun withoutThePermissionNothingIsListedFromTheIndex() {
        shadowOf(application).denyPermissions(Manifest.permission.READ_MEDIA_AUDIO)
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(audioRow("Inside.flac", "Music/"))
        assertNull(listing(storageTree("primary:Music")))
        assertEquals("the index is not asked without the permission", emptyList<Uri>(), provider.askedUris)
    }

    /** An empty index answer falls back to the walk, so the source answers nothing. */
    @Test(timeout = 60_000)
    fun anEmptyIndexAnswerFallsBackToTheWalk() {
        registerMediaProvider().rows = emptyList()
        assertNull(listing(storageTree("primary:Music")))
    }

    /** A failed query falls back to the walk, so the source answers nothing and never throws. */
    @Test(timeout = 60_000)
    fun aFailedQueryFallsBackToTheWalk() {
        registerMediaProvider().failing = true
        assertNull(listing(storageTree("primary:Music")))
    }

    /** A folder grant from another provider keeps the walk, so the source answers nothing. */
    @Test(timeout = 60_000)
    fun aGrantFromAnotherProviderKeepsTheWalk() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(audioRow("Inside.flac", "Music/"))
        assertNull(listing(DocumentsContract.buildTreeDocumentUri(OTHER_AUTHORITY, "primary:Music")))
        assertEquals("the index is not asked for another provider", emptyList<Uri>(), provider.askedUris)
    }

    /** Before Android 10 the relative path column does not exist, so the walk lists the library as today. */
    @Test(timeout = 60_000)
    fun beforeAndroidTenNothingIsListedFromTheIndex() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q - 1)
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(audioRow("Inside.flac", "Music/"))
        assertNull(listing(storageTree("primary:Music")))
        assertEquals(emptyList<Uri>(), provider.askedUris)
    }

    /** The media index and the folder walk give every shared track the same address, path, signature and metadata. */
    @Test(timeout = 60_000)
    fun theIndexAndTheWalkDescribeTheSameTracksIdentically() {
        /** Media store provider whose answers each case sets. */
        val provider = registerMediaProvider()
        provider.rows = listOf(
            audioRow("Album Song.flac", "Music/Albums/", size = 456L),
            audioRow("Deep.opus", "Music/Albums/Disc 2/", size = 789L),
        )
        /** Documents provider the walk reads. */
        val documents = Robolectric.setupContentProvider(FolderTreeDocumentsProvider::class.java, STORAGE_AUTHORITY)
        /** One document row of the walk. */
        fun documentRow(id: String, name: String, mime: String, size: Long, modifiedMs: Long): Map<String, Any?> = mapOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID to id,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME to name,
            DocumentsContract.Document.COLUMN_MIME_TYPE to mime,
            DocumentsContract.Document.COLUMN_SIZE to size,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED to modifiedMs,
        )
        documents.children = mapOf(
            "primary:Music/Albums" to listOf(
                documentRow(
                    "primary:Music/Albums/Album Song.flac",
                    "Album Song.flac",
                    "audio/flac",
                    456L,
                    MODIFIED_MS_WITH_FRACTION,
                ),
                documentRow(
                    "primary:Music/Albums/Disc 2",
                    "Disc 2",
                    DocumentsContract.Document.MIME_TYPE_DIR,
                    0L,
                    0L,
                ),
            ),
            "primary:Music/Albums/Disc 2" to listOf(
                documentRow(
                    "primary:Music/Albums/Disc 2/Deep.opus",
                    "Deep.opus",
                    "audio/ogg",
                    789L,
                    MODIFIED_MS_WITH_FRACTION,
                ),
            ),
        )
        /** The chosen folder's tree URI. */
        val treeUri: Uri = storageTree("primary:Music/Albums")
        /** Tracks the folder walk lists, keyed by address, with their signatures and metadata. */
        val walked: List<Track> = runBlocking {
            SafTreeSource.query(
                ApplicationProvider.getApplicationContext<android.content.Context>().contentResolver,
                treeUri,
            ).tracks
        }
        HeldTrackFacts.hold("walk", walked.packedRows())
        /** Metadata the walk recorded, by track address. */
        val walkMeta: Map<String, TrackFingerprint.CacheMeta?> = walked.associate { track ->
            track.uri to TrackCacheMetadata.of(track.uri)
        }
        /** Signatures the walk recorded, by track address. */
        val walkSignatures: Map<String, Long> = walked.associate { track -> track.uri to TrackSignatures.of(track.uri) }
        /** Tracks the media index lists for the same folder. */
        val indexed: List<Track>? = runBlocking { LibrarySource.loadFromIndex(ApplicationProvider.getApplicationContext<android.content.Context>(), treeUri) }
        assertEquals("the index lists the same tracks in the same order", walked, indexed)
        // The index listing is the one asked from here on.
        HeldTrackFacts.release("walk")
        HeldTrackFacts.hold("index", indexed!!.packedRows())
        for (track in walked) {
            assertEquals("metadata agrees for ${track.displayPath}", walkMeta[track.uri], TrackCacheMetadata.of(track.uri))
            assertEquals("signature agrees for ${track.displayPath}", walkSignatures[track.uri], TrackSignatures.of(track.uri))
        }
        /** The walked track's metadata, which carries the whole-second time. */
        val meta: TrackFingerprint.CacheMeta = walkMeta.getValue(walked.first().uri)!!
        assertEquals(MODIFIED_SECONDS * 1_000_000_000L, meta.mtimeNs)
        assertEquals("Albums", meta.folder)
        assertEquals("Album Song.flac", meta.name)
        assertEquals(456L, meta.size)
        assertEquals(treeUri.toString(), meta.unit)
    }
}

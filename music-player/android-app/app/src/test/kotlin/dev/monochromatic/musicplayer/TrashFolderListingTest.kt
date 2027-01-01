// Cases of listing songs where a drive holds a trash: the folder walk, the media index of a chosen folder and the
// device library take nothing out of a trash folder and no file Android's own trash renamed.
// Every provider, volume, folder and file name here is invented.

package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.database.MatrixCursor
import android.net.Uri
import android.os.Build
import android.os.Environment
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.isAudioFile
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
import org.robolectric.Shadows.shadowOf
import org.robolectric.util.ReflectionHelpers

/** Authority of the storage provider, which the media index covers. */
private const val CARD_AUTHORITY: String = "com.android.externalstorage.documents"

/** Document id of an invented memory card opened whole. */
private const val CARD_ROOT: String = "1A2B-3C4D:"

/** Verifies that no listing takes a track out of a trash. */
@RunWith(RobolectricTestRunner::class)
class TrashFolderListingTest {
    /** Release level of the loaded framework jar, restored after each case. */
    private val deviceSdkInt: Int = Build.VERSION.SDK_INT

    /** Application whose permissions the media index needs. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Clears the process-wide track stores and grants the audio permission. */
    @Before
    fun setUp() {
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

    /** One audio child row. */
    private fun song(folderId: String, name: String): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to "$folderId/$name",
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to "audio/flac",
        Document.COLUMN_SIZE to 10L,
        Document.COLUMN_LAST_MODIFIED to 20L,
    )

    /** One directory child row. */
    private fun folder(folderId: String, name: String): Map<String, Any?> =
        song(folderId, name) + (Document.COLUMN_MIME_TYPE to Document.MIME_TYPE_DIR)

    /** Registers the invented documents provider. */
    private fun documents(): WalkDocumentsProvider =
        Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, CARD_AUTHORITY)

    /** Tree URI of [documentId] on the storage provider. */
    private fun tree(documentId: String): Uri = DocumentsContract.buildTreeDocumentUri(CARD_AUTHORITY, documentId)

    /** Walks the tree of [documentId]. */
    private fun walk(documentId: String): FolderWalkResult = runBlocking {
        SafTreeSource.query(application.contentResolver, tree(documentId))
    }

    /** No trash folder at any depth is asked for its children, and its look-alikes stay ordinary folders. */
    @Test(timeout = 30_000L)
    fun theWalkAsksNothingBelowATrashFolder() {
        /** Provider of this case. */
        val provider = documents()
        /** Names every system reserves for a trash. */
        val trashNames = listOf(".Trash", ".Trash-1000", ".Trashes", "\$RECYCLE.BIN", "\$Recycle.bin")
        /** Names that only look like one. */
        val ordinaryNames = listOf(".Trash-old", ".Trash-", ".trashes", "Trash", "RECYCLE.BIN")
        /** Answers of every folder; each trash holds a song and a folder of its own. */
        val answers: MutableMap<String, FolderAnswer> = mutableMapOf(
            CARD_ROOT to FolderAnswer.Rows(
                (trashNames + ordinaryNames + "Music").map { name -> folder(CARD_ROOT, name) },
            ),
            "${CARD_ROOT}/Music" to FolderAnswer.Rows(listOf(folder("${CARD_ROOT}/Music", "Album"))),
            "${CARD_ROOT}/Music/Album" to FolderAnswer.Rows(
                listOf(
                    song("${CARD_ROOT}/Music/Album", "Kept.flac"),
                    folder("${CARD_ROOT}/Music/Album", ".Trash-1000"),
                ),
            ),
        )
        for (name in trashNames + ordinaryNames) {
            answers["${CARD_ROOT}/$name"] = FolderAnswer.Rows(listOf(song("${CARD_ROOT}/$name", "In.flac")))
        }
        answers["${CARD_ROOT}/Music/Album/.Trash-1000"] =
            FolderAnswer.Rows(listOf(song("${CARD_ROOT}/Music/Album/.Trash-1000", "Deep.flac")))
        provider.answers = answers
        /** Result of the walk. */
        val result = walk(CARD_ROOT)
        /** Paths the walk must list. */
        val expected = (ordinaryNames.map { name -> "$name/In.flac" } + "Music/Album/Kept.flac").sorted()
        assertEquals(expected, result.tracks.map { track -> track.displayPath }.sorted())
        assertEquals(expected, result.files.map { file -> file.pathBelowFolder }.sorted())
        assertTrue("a skipped trash leaves the walk whole", result.complete)
        assertEquals(
            "one question for the root, each ordinary folder, Music and Album, none for a trash",
            (
                listOf(CARD_ROOT, "${CARD_ROOT}/Music", "${CARD_ROOT}/Music/Album") +
                    ordinaryNames.map { name -> "${CARD_ROOT}/$name" }
                ).sorted(),
            provider.askedFolders.sorted(),
        )
    }

    /** A file Android's trash renamed, beside its original place, is no track. */
    @Test(timeout = 30_000L)
    fun theWalkLeavesOutFilesAndroidsTrashRenamed() {
        documents().answers = mapOf(
            CARD_ROOT to FolderAnswer.Rows(
                listOf(
                    song(CARD_ROOT, "Kept.flac"),
                    song(CARD_ROOT, ".trashed-1700000000-Gone.flac"),
                    song(CARD_ROOT, ".trashed-notes.flac"),
                ),
            ),
        )
        assertEquals(listOf(".trashed-notes.flac", "Kept.flac"), walk(CARD_ROOT).tracks.map { it.displayPath })
        assertFalse(isAudioFile("Music/.TRASHED-1-Gone.flac"))
    }

    /** Names above the opened folder never count, so a trash opened on purpose lists its songs. */
    // Android's own documents provider answers a file in its trash with the name it had before, and only the
    // document's id keeps the real name (read with `content query` on Android 17, 2026-12-24).
    @Test(timeout = 30_000L)
    fun theWalkAsksTheRealNameInTheIdOfAndroidsOwnProvider() {
        documents().answers = mapOf(
            CARD_ROOT to FolderAnswer.Rows(
                listOf(
                    song(CARD_ROOT, "Kept.flac"),
                    song(CARD_ROOT, ".trashed-1900000000-Gone.flac") + (Document.COLUMN_DISPLAY_NAME to "Gone.flac"),
                    song(CARD_ROOT, "Named.flac") +
                        (Document.COLUMN_DISPLAY_NAME to ".trashed-1700000000-Named.flac"),
                ),
            ),
        )
        val result = walk(CARD_ROOT)
        assertEquals(listOf(".trashed-1700000000-Named.flac", "Kept.flac"), result.tracks.map { it.displayPath })
        assertEquals(result.tracks.map { it.displayPath }, result.files.map { it.pathBelowFolder }.sorted())
        assertTrue("a left-out trashed file leaves the walk whole", result.complete)
    }

    @Test(timeout = 30_000L)
    fun theWalkTakesNoNameFromTheIdOfAnotherProvider() {
        val authority = "dev.invented.docprovider.docs"
        Robolectric.setupContentProvider(WalkDocumentsProvider::class.java, authority).answers = mapOf(
            "root" to FolderAnswer.Rows(
                listOf(
                    song("root", ".trashed-1900000000-Opaque.flac") + (Document.COLUMN_DISPLAY_NAME to "Kept.flac"),
                    song("root", "opaque-7") + (Document.COLUMN_DISPLAY_NAME to "Also.flac"),
                    song("root", "opaque-8") + (Document.COLUMN_DISPLAY_NAME to ".trashed-1900000000-Gone.flac"),
                ),
            ),
        )
        val result = runBlocking {
            SafTreeSource.query(application.contentResolver, DocumentsContract.buildTreeDocumentUri(authority, "root"))
        }
        assertEquals(listOf("Also.flac", "Kept.flac"), result.tracks.map { it.displayPath })
    }

    @Test(timeout = 30_000L)
    fun aFolderOpenedInsideATrashListsItsSongs() {
        /** The opened folder. */
        val opened = "${CARD_ROOT}.Trash-1000/files"
        documents().answers = mapOf(opened to FolderAnswer.Rows(listOf(song(opened, "Binned.flac"))))
        assertEquals(listOf("Binned.flac"), walk(opened).tracks.map { it.displayPath })
    }

    /** A song a computer moved to the trash since the last walk is gone from the next one. */
    @Test(timeout = 30_000L)
    fun aSongMovedToTheTrashLeavesAtTheNextLook() {
        /** Provider of this case. */
        val provider = documents()
        provider.answers = mapOf(CARD_ROOT to FolderAnswer.Rows(listOf(song(CARD_ROOT, "Song.flac"))))
        assertEquals(listOf("Song.flac"), walk(CARD_ROOT).tracks.map { it.displayPath })
        provider.answers = mapOf(
            CARD_ROOT to FolderAnswer.Rows(listOf(folder(CARD_ROOT, ".Trash-1000"))),
            "${CARD_ROOT}/.Trash-1000" to FolderAnswer.Rows(
                listOf(song("${CARD_ROOT}/.Trash-1000", "Song.flac")),
            ),
        )
        assertEquals(emptyList<String>(), walk(CARD_ROOT).tracks.map { it.displayPath })
    }

    /** One media index row of a chosen folder's listing. */
    private fun indexRow(name: String, relativePath: String): Map<String, Any?> = mapOf(
        MediaStore.Audio.Media.DISPLAY_NAME to name,
        MediaStore.Audio.Media.SIZE to 100L,
        MediaStore.Audio.Media.DATE_MODIFIED to 1_234L,
        MediaStore.Audio.Media.RELATIVE_PATH to relativePath,
        MediaStore.Audio.Media.IS_PENDING to 0,
        MediaStore.MediaColumns.IS_TRASHED to 0,
    )

    /** Lists the chosen folder [documentId] from a media index holding [rows]. */
    private fun indexPaths(documentId: String, rows: List<Map<String, Any?>>): List<String>? {
        Robolectric.setupContentProvider(FolderIndexMediaProvider::class.java, MediaStore.AUTHORITY).rows = rows
        return runBlocking { FolderIndexSource.query(application, tree(documentId)) }?.map { it.displayPath }
    }

    /** The media index of a chosen folder gives no row from a trash folder and no renamed file. */
    @Test(timeout = 30_000L)
    fun theFolderIndexTakesNothingFromATrash() {
        /** Rows as a card a computer used may hold them. */
        val rows = listOf(
            indexRow("Kept.flac", "Music/"),
            indexRow("\$R0001.flac", "\$RECYCLE.BIN/S-1-5-21/"),
            indexRow("Binned.flac", "Music/.Trashes/501/"),
            indexRow(".trashed-1700000000-Gone.flac", "Music/"),
        )
        assertEquals(listOf("Music/Kept.flac"), indexPaths(CARD_ROOT, rows))
    }

    /** The media index also lists a trash folder opened on purpose. */
    @Test(timeout = 30_000L)
    fun theFolderIndexListsAnOpenedTrash() {
        assertEquals(
            listOf("Binned.flac"),
            indexPaths(
                "${CARD_ROOT}\$RECYCLE.BIN/S-1-5-21",
                listOf(indexRow("Binned.flac", "\$RECYCLE.BIN/S-1-5-21/")),
            ),
        )
    }

    /** Device library paths of a media store holding rows of [values], in the asked columns' order. */
    private fun deviceLibraryPaths(values: List<Array<Any?>>): List<String> {
        Robolectric.setupContentProvider(MediaStoreAudioProvider::class.java, MediaStore.AUTHORITY).answer =
            { columns ->
                MatrixCursor(columns.toTypedArray()).apply {
                    for (row in values) {
                        addRow(row)
                    }
                }
            }
        return runBlocking { MediaStoreSource.query(application.contentResolver) }.map { it.displayPath }
    }

    /** The device library, listed from Android 10 on by relative path, takes nothing from a trash. */
    @Test(timeout = 30_000L)
    fun theDeviceLibraryTakesNothingFromATrash() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q)
        assertEquals(
            listOf("Music/Kept.flac"),
            deviceLibraryPaths(
                listOf(
                    arrayOf(1L, "Kept.flac", 1L, 1L, "Music/", "1a2b-3c4d"),
                    arrayOf(2L, "\$R0001.flac", 1L, 1L, "\$RECYCLE.BIN/S-1-5-21/", "1a2b-3c4d"),
                    arrayOf(3L, "Binned.flac", 1L, 1L, "Music/.Trash-1000/files/", "1a2b-3c4d"),
                    arrayOf(4L, ".trashed-1700000000-Gone.flac", 1L, 1L, "Music/", "1a2b-3c4d"),
                ),
            ),
        )
    }

    /** Before Android 10 the device library has absolute paths, and takes nothing from a trash either. */
    @Test(timeout = 30_000L)
    fun theLegacyDeviceLibraryTakesNothingFromATrash() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q - 1)
        /** Root of the shared storage. */
        val root = Environment.getExternalStorageDirectory().absolutePath
        assertEquals(
            listOf("Music/Kept.flac"),
            deviceLibraryPaths(
                listOf(
                    arrayOf(1L, "Kept.flac", 1L, 1L, "$root/Music/Kept.flac"),
                    arrayOf(2L, "Binned.flac", 1L, 1L, "$root/.Trashes/Binned.flac"),
                ),
            ),
        )
    }
}

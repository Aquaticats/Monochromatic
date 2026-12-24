// Host tests of the folder time-lock reports Android sends while it lists the library.

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Build
import android.provider.DocumentsContract
import android.provider.DocumentsContract.Document
import android.provider.MediaStore
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackSignatures
import kotlinx.coroutines.CoroutineStart
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.util.ReflectionHelpers

/** One folder lock report captured by a test sink. */
private class CapturedFolderReport(val folder: String, val files: List<FolderLockFile>)

/** Recording sink that optionally cancels the scan on its first report. */
private class RecordingFolderLockSink(
    private val openOnFirst: Boolean = false,
    private val onFirstReport: () -> Unit = {},
) : FolderLockSink {
    /** Reports received in order. */
    val reports: MutableList<CapturedFolderReport> = mutableListOf()

    override fun reportFolder(folder: String, files: List<FolderLockFile>): Boolean {
        if (reports.isEmpty()) {
            onFirstReport()
        }
        reports.add(CapturedFolderReport(folder, files.toList()))
        return openOnFirst
    }
}

/** Provider serving an invented SAF folder tree, keyed by parent document id. */
internal class FolderTreeProvider : ContentProvider() {
    /** Child rows per parent document id, each a map from column name to value. */
    var children: Map<String, List<Map<String, Any?>>> = emptyMap()

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        val parentId = DocumentsContract.getDocumentId(uri) ?: return null
        val columns = projection?.toList().orEmpty()
        val cursor = MatrixCursor(columns.toTypedArray())
        for (child in children[parentId].orEmpty()) {
            cursor.addRow(columns.map { column -> child[column] }.toTypedArray())
        }
        return cursor
    }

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

/** Provider answering the MediaStore audio query with invented rows in the order given. */
internal class FolderMediaAudioProvider : ContentProvider() {
    /** Row values by column name, in query order. */
    var rows: List<Map<String, Any?>> = emptyList()

    /** The sort order each query received. */
    val sortOrders: MutableList<String?> = mutableListOf()

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? {
        sortOrders.add(sortOrder)
        val columns = projection?.toList().orEmpty()
        val cursor = MatrixCursor(columns.toTypedArray())
        for (row in rows) {
            cursor.addRow(columns.map { column -> row[column] }.toTypedArray())
        }
        return cursor
    }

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

/** Pins the per-folder lock reports of both library sources and their stop conditions. */
@RunWith(RobolectricTestRunner::class)
class FolderLockReportingTest {
    /** Application context whose content resolver reaches the invented providers. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Release level of the loaded framework jar, restored after each case. */
    private val deviceSdkInt: Int = Build.VERSION.SDK_INT

    @Before
    fun clearState() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        FolderLockReporter.resetForTests()
    }

    @After
    fun restoreState() {
        FolderLockReporter.resetForTests()
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", deviceSdkInt)
    }

    /** Build one SAF child row for a folder or an audio file. */
    private fun safRow(
        id: String,
        name: String,
        mime: String,
        size: Long = 0L,
        modifiedMs: Long = 0L,
    ): Map<String, Any?> = mapOf(
        Document.COLUMN_DOCUMENT_ID to id,
        Document.COLUMN_DISPLAY_NAME to name,
        Document.COLUMN_MIME_TYPE to mime,
        Document.COLUMN_SIZE to size,
        Document.COLUMN_LAST_MODIFIED to modifiedMs,
    )

    /** Build one MediaStore audio row in an invented folder. */
    private fun mediaRow(
        id: Long,
        name: String,
        size: Long,
        modifiedSeconds: Long,
        relativePath: String,
    ): Map<String, Any?> = mapOf(
        MediaStore.Audio.Media._ID to id,
        MediaStore.Audio.Media.DISPLAY_NAME to name,
        MediaStore.Audio.Media.SIZE to size,
        MediaStore.Audio.Media.DATE_MODIFIED to modifiedSeconds,
        MediaStore.Audio.Media.RELATIVE_PATH to relativePath,
        MediaStore.MediaColumns.VOLUME_NAME to "external_primary",
    )

    /** The SAF walk reports each finished folder's own files and stops asking once a lock opens. */
    @Test(timeout = 60_000)
    fun theSafWalkReportsEachFinishedFolderWithItsFiles() {
        val authority = "invented.folder-tree"
        val provider = Robolectric.setupContentProvider(FolderTreeProvider::class.java, authority)
        val rootId = "primary:Music"
        val albumA = "$rootId/Album A"
        val albumB = "$rootId/Album B"
        provider.children = mapOf(
            rootId to listOf(
                safRow(albumA, "Album A", Document.MIME_TYPE_DIR),
                safRow(albumB, "Album B", Document.MIME_TYPE_DIR),
            ),
            albumA to listOf(
                safRow("$albumA/one.flac", "one.flac", "audio/flac", 111L, 1_000L),
                safRow("$albumA/two.flac", "two.flac", "audio/flac", 222L, 2_000L),
            ),
            albumB to listOf(
                safRow("$albumB/three.flac", "three.flac", "audio/flac", 333L, 3_000L),
            ),
        )
        val sink = RecordingFolderLockSink()
        FolderLockReporter.setSinkForTests(sink)
        val treeUri = Uri.parse("content://$authority/tree/${Uri.encode(rootId)}")
        runBlocking { SafTreeSource.query(context.contentResolver, treeUri) }
        val folders: Map<String, CapturedFolderReport> = sink.reports.associateBy { report -> report.folder }
        assertEquals(setOf("Album A", "Album B"), folders.keys)
        assertEquals(
            listOf("one.flac", "two.flac").sorted(),
            folders.getValue("Album A").files.map { file -> file.name }.sorted(),
        )
        assertEquals(listOf(111L, 222L).sorted(), folders.getValue("Album A").files.map { file -> file.size }.sorted())
        assertEquals(
            listOf(1_000_000_000L, 2_000_000_000L).sorted(),
            folders.getValue("Album A").files.map { file -> file.mtimeNs }.sorted(),
        )
        assertEquals(listOf("three.flac"), folders.getValue("Album B").files.map { file -> file.name })
    }

    /** A SAF folder with a fraction of a second tries its exact times first and then its whole seconds. */
    @Test(timeout = 60_000)
    fun theSafWalkTriesExactTimesThenWholeSecondsForAFolderWithMilliseconds() {
        val authority = "invented.folder-whole-second"
        val provider = Robolectric.setupContentProvider(FolderTreeProvider::class.java, authority)
        val rootId = "primary:Music"
        val album = "$rootId/Album A"
        provider.children = mapOf(
            rootId to listOf(safRow(album, "Album A", Document.MIME_TYPE_DIR)),
            album to listOf(safRow("$album/one.flac", "one.flac", "audio/flac", 111L, 1_500L)),
        )
        val sink = RecordingFolderLockSink()
        FolderLockReporter.setSinkForTests(sink)
        val treeUri = Uri.parse("content://$authority/tree/${Uri.encode(rootId)}")
        /** What the walk answered. */
        val walkedOnce = runBlocking { SafTreeSource.query(context.contentResolver, treeUri) }
        HeldTrackFacts.hold(this, walkedOnce.tracks.packedRows())
        assertEquals(listOf("Album A", "Album A"), sink.reports.map { report -> report.folder })
        assertEquals(
            listOf(1_500_000_000L, 1_000_000_000L),
            sink.reports.map { report -> report.files.single().mtimeNs },
        )
        /** Address the walk gives the one file. */
        val file: String = DocumentsContract.buildDocumentUriUsingTree(treeUri, "$album/one.flac").toString()
        assertEquals(
            "the usual signature has the whole second",
            TrackSignatures.signatureOf(sizeBytes = 111L, modifiedMs = 1_000L),
            TrackSignatures.of(file),
        )
        assertEquals(
            "the exact one finds what an earlier version analyzed",
            TrackSignatures.signatureOf(sizeBytes = 111L, modifiedMs = 1_500L),
            TrackSignatures.exactOf(file),
        )
    }

    /** A superseded SAF walk stops asking for folder locks. */
    @Test(timeout = 60_000)
    fun aSupersededSafWalkStopsAsking() {
        val authority = "invented.folder-cancel"
        val provider = Robolectric.setupContentProvider(FolderTreeProvider::class.java, authority)
        val rootId = "primary:Music"
        val albums = listOf("Album A", "Album B", "Album C").map { name -> "$rootId/$name" }
        provider.children = mapOf(
            rootId to albums.map { id -> safRow(id, id.substringAfterLast('/'), Document.MIME_TYPE_DIR) },
        ) + albums.associateWith { id ->
            listOf(safRow("$id/a.flac", "a.flac", "audio/flac", 100L, 1_000L))
        }
        val treeUri = Uri.parse("content://$authority/tree/${Uri.encode(rootId)}")
        runBlocking {
            var job: kotlinx.coroutines.Job? = null
            val sink = RecordingFolderLockSink(onFirstReport = { job?.cancel() })
            FolderLockReporter.setSinkForTests(sink)
            job = launch(Dispatchers.Default, start = CoroutineStart.LAZY) {
                SafTreeSource.query(context.contentResolver, treeUri)
            }
            job.start()
            job.join()
            assertEquals("a superseded walk reports no later folder", 1, sink.reports.size)
        }
    }

    /** The MediaStore query reports each finished folder's own files and groups rows by folder. */
    @Test(timeout = 60_000)
    fun theMediaStoreQueryReportsEachFinishedFolderWithItsFiles() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q)
        val provider = Robolectric.setupContentProvider(FolderMediaAudioProvider::class.java, MediaStore.AUTHORITY)
        provider.rows = listOf(
            mediaRow(1L, "a1.flac", 101L, 11L, "Music/Album A/"),
            mediaRow(2L, "a2.flac", 102L, 12L, "Music/Album A/"),
            mediaRow(3L, "b1.flac", 103L, 13L, "Music/Album B/"),
        )
        val sink = RecordingFolderLockSink()
        FolderLockReporter.setSinkForTests(sink)
        runBlocking { MediaStoreSource.query(context.contentResolver) }
        val folders: Map<String, CapturedFolderReport> = sink.reports.associateBy { report -> report.folder }
        assertEquals(setOf("Album A", "Album B"), folders.keys)
        assertEquals(
            listOf("a1.flac", "a2.flac").sorted(),
            folders.getValue("Album A").files.map { file -> file.name }.sorted(),
        )
        assertEquals(
            listOf(11_000_000_000L, 12_000_000_000L).sorted(),
            folders.getValue("Album A").files.map { file -> file.mtimeNs }.sorted(),
        )
        assertEquals(listOf("b1.flac"), folders.getValue("Album B").files.map { file -> file.name })
        assertEquals(
            "the query asks the provider for folder-grouped rows",
            listOf<String?>(MediaStore.Audio.Media.RELATIVE_PATH),
            provider.sortOrders,
        )
    }

    /** A superseded MediaStore query stops asking for folder locks. */
    @Test(timeout = 60_000)
    fun aSupersededMediaStoreQueryStopsAsking() {
        ReflectionHelpers.setStaticField(Build.VERSION::class.java, "SDK_INT", Build.VERSION_CODES.Q)
        val provider = Robolectric.setupContentProvider(FolderMediaAudioProvider::class.java, MediaStore.AUTHORITY)
        provider.rows = listOf(
            mediaRow(1L, "a1.flac", 101L, 11L, "Music/Album A/"),
            mediaRow(2L, "b1.flac", 103L, 13L, "Music/Album B/"),
        )
        runBlocking {
            var job: kotlinx.coroutines.Job? = null
            val sink = RecordingFolderLockSink(onFirstReport = { job?.cancel() })
            FolderLockReporter.setSinkForTests(sink)
            job = launch(Dispatchers.Default, start = CoroutineStart.LAZY) {
                MediaStoreSource.query(context.contentResolver)
            }
            job.start()
            job.join()
            assertEquals("a superseded query reports no later folder", 1, sink.reports.size)
        }
    }

    /** A cache that is open is not asked again by later folder reports. */
    @Test
    fun anOpenCacheIsNotAskedAgain() {
        val sink = RecordingFolderLockSink(openOnFirst = true)
        FolderLockReporter.setSinkForTests(sink)
        runBlocking {
            val session = FolderLockReporter.startSession()
            session.recordFolder("Album A", listOf(FolderLockFile("a.flac", 1L, 1L)))
            session.recordFolder("Album B", listOf(FolderLockFile("b.flac", 2L, 2L)))
            val later = FolderLockReporter.startSession()
            later.recordFolder("Album C", listOf(FolderLockFile("c.flac", 3L, 3L)))
        }
        assertEquals("the open cache is asked once", 1, sink.reports.size)
        assertTrue(FolderLockReporter.isCacheOpen())
        assertEquals(listOf("Album A"), sink.reports.map { report -> report.folder })
    }

    /** A newer scan session supersedes an older one, which then stops asking for folder locks. */
    @Test
    fun aSupersededSessionStopsAsking() {
        val sink = RecordingFolderLockSink()
        FolderLockReporter.setSinkForTests(sink)
        runBlocking {
            val older = FolderLockReporter.startSession()
            val newer = FolderLockReporter.startSession()
            older.recordFolder("Album Old", listOf(FolderLockFile("old.flac", 1L, 1L)))
            newer.recordFolder("Album New", listOf(FolderLockFile("new.flac", 2L, 2L)))
        }
        assertEquals(listOf("Album New"), sink.reports.map { report -> report.folder })
    }
}

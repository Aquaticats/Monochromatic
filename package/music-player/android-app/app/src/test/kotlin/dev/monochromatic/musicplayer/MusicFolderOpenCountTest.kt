// How often each music file of the chosen folder is opened through its provider, counted.

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.database.Cursor
import android.database.MatrixCursor
import android.media.MediaMetadataRetriever
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.io.File
import java.util.concurrent.LinkedBlockingQueue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.Implementation
import org.robolectric.annotation.Implements

/** Limit of one case. */
private const val COUNT_CASE_MS: Long = 20_000L

/** Size every invented track has. */
private const val TRACK_BYTES: Long = 10L

/** Modification time every invented track has, in milliseconds. */
private const val TRACK_MODIFIED_MS: Long = 1_000L

/** Length of every invented track in seconds. */
private const val TRACK_SECONDS: Double = 180.0

/** Provider of the chosen folder that notes every file it is asked to open. */
class OpenCountingProvider : ContentProvider() {
    /** Address of every opening, in order. */
    val opened: MutableList<String> = mutableListOf()

    /** File every opening is answered with. */
    lateinit var backing: File

    override fun onCreate(): Boolean = true

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        synchronized(opened) { opened.add(uri.lastPathSegment.orEmpty()) }
        return ParcelFileDescriptor.open(backing, ParcelFileDescriptor.MODE_READ_ONLY)
    }

    override fun query(
        uri: Uri,
        projection: Array<String>?,
        selection: String?,
        selectionArgs: Array<String>?,
        sortOrder: String?,
    ): Cursor {
        /** Columns asked for. */
        val columns: Array<String> = projection ?: arrayOf(OpenableColumns.SIZE)
        /** One row for the one document. */
        val cursor = MatrixCursor(columns)
        cursor.addRow(
            columns.map { column ->
                when (column) {
                    OpenableColumns.SIZE -> TRACK_BYTES
                    DocumentsContract.Document.COLUMN_LAST_MODIFIED -> TRACK_MODIFIED_MS
                    else -> uri.lastPathSegment.orEmpty().substringAfterLast('/')
                }
            },
        )
        return cursor
    }

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<String>?): Int = 0
}

/**
 * Stand-in for the platform's metadata reader, which Robolectric replaces with one that opens nothing.
 *
 * The platform's `setDataSource(Context, Uri)` opens the address through the content resolver
 * (`frameworks/base`, `media/java/android/media/MediaMetadataRetriever.java`); this does the same, so a length or a
 * tag read for a row would show in the count.
 */
@Implements(MediaMetadataRetriever::class)
class OpeningRetriever {
    @Implementation
    fun setDataSource(context: Context, uri: Uri) {
        context.contentResolver.openFileDescriptor(uri, "r")?.close()
    }
}

/** Stand-in library: hands out the answers the case queues. */
private class CountLibrary : MusicFolderFacade {
    val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    override fun look(walk: FolderWalkResult) = Unit

    override fun trackUriOf(path: String): String = path

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun close() = Unit
}

/**
 * Counts the openings of the chosen folder's files: a first measuring in a folder that takes the levels, one in a
 * folder that refuses them, and an unchanged restart of each. The native calls are stood in for; every opening is the
 * app's own Kotlin code reaching the provider.
 */
@RunWith(RobolectricTestRunner::class)
@Config(shadows = [OpeningRetriever::class])
class MusicFolderOpenCountTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    private val tree: Uri =
        DocumentsContract.buildTreeDocumentUri("com.android.externalstorage.documents", "primary:Music")

    private val folder: String = tree.toString()

    private val names: List<String> = listOf("One.flac", "Two.mp3", "Three.opus")

    private val uris: List<String> = names.map { name -> "$folder/document/$name" }

    private val tracks: List<Track> =
        uris.zip(names).map { (uri, name) -> Track(uri = uri, displayPath = name) }

    private val library = CountLibrary()

    private lateinit var provider: OpenCountingProvider

    /** What the private cache holds, by file name. */
    private val privately: MutableMap<String, FloatArray> = mutableMapOf()

    /** Content identities levels were stored under. */
    private val storedUnder: MutableList<ContentIdentity> = mutableListOf()

    private val notWritten: LinkedBlockingQueue<List<String>> = LinkedBlockingQueue()

    private val listener = object : MusicFolderGains, MusicFolderWrites {
        override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

        override fun forget(uris: List<String>) = Unit

        override fun switched(folder: String?) = Unit

        override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

        override fun worked(folder: String) = Unit
    }

    private val owner = MusicFolderOwner(
        facadeFor = { _ -> library },
        gains = listener,
        writes = listener,
        control = { task -> task.run() },
        notWritten = { kept -> notWritten.put(kept) },
    )

    @Before
    fun chooseTheFolder() {
        provider = Robolectric.setupContentProvider(
            OpenCountingProvider::class.java,
            "com.android.externalstorage.documents",
        )
        provider.backing = File(context.filesDir, "a-track").also { file -> file.writeText("0123456789") }
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        MusicFolderProcessOwner.replaceForTests(owner)
        MusicFolderMeasuring.measureDescriptor = { _, _, _, _ ->
            doubleArrayOf(0.5, 2.0, 0.25, TRACK_SECONDS, 0.0, 1.0, 2.0, 3.0)
        }
        PrivateCacheCalls.peekOne = { _, meta -> privately[meta.name] }
        PrivateCacheCalls.peekPage = { _, request ->
            /** Three slots for each row, then the page-fit flag. */
            val reply = FloatArray(request.names.size * 3 + 1) { Float.NaN }
            request.names.forEachIndexed { row, name -> privately[name]?.copyInto(reply, row * 3) }
            reply
        }
        PrivateCacheCalls.warm = { _, _, meta ->
            privately[meta.name] = floatArrayOf(-1f, 1f, TRACK_SECONDS.toFloat())
            0.5f
        }
        PrivateCacheCalls.store = { _, content, meta, level ->
            storedUnder.add(content)
            privately[meta.name] = floatArrayOf(-1f, 1f, level.durationSeconds.toFloat())
        }
    }

    @After
    fun putBack() {
        library.answers.put(Unit)
        MusicFolderProcessOwner.replaceForTests(null)
        MusicFolderMeasuring.resetForTests()
        PrivateCacheCalls.resetForTests()
    }

    /** Answers the folder's first look: the levels its file holds, or a write it refused. */
    private fun answerFirstLook(measured: Boolean = false, refused: Boolean = false) {
        owner.follow { folder }
        library.answers.put(
            MusicFolderAnswer.Written(
                levels = if (measured) {
                    uris.map { uri -> MusicFolderLevel(path = uri, gain = 0.5f, kind = 2, peak = 0.25f) }
                } else {
                    emptyList()
                },
                noLongerCounting = emptyList(),
                recordsWritten = 0,
                failure = if (refused) MusicFolderWriteFailureReport(4, null, false, null) else null,
                looked = true,
                seconds = if (measured) uris.associateWith { TRACK_SECONDS } else emptyMap(),
            ),
        )
        runBlocking { owner.known.await(folder) }
    }

    /** What the screen asks for its rows. */
    private fun readRows(): List<Double?> =
        runBlocking { TrackMeasures.readMeasures(context, tracks) }.values.map { measure -> measure.durationSec }

    /** What the measuring service does for every track it planned. */
    private fun sweep(): List<SweepOutcome> =
        uris.map { uri -> runBlocking { measureAndCache(context, Uri.parse(uri), Dispatchers.IO) } }

    /** How often each file was opened. */
    private fun openings(): Map<String, Int> =
        names.associateWith { name -> provider.opened.count { opened -> opened.endsWith(name) } }

    /** Each file opened [times] times. */
    private fun each(times: Int): Map<String, Int> = names.associateWith { times }

    @Test(timeout = COUNT_CASE_MS)
    fun aFirstMeasuringInAWritableFolderOpensEachFileOnce() {
        answerFirstLook()
        readRows()
        assertEquals(each(0), openings())
        sweep()
        assertEquals(names.map { TRACK_SECONDS }, readRows())
        assertEquals(each(1), openings())
    }

    @Test(timeout = COUNT_CASE_MS)
    fun aFirstMeasuringWhoseWriteIsRefusedOpensEachFileOnce() {
        answerFirstLook()
        readRows()
        sweep()
        readRows()
        library.answers.put(
            MusicFolderAnswer.Written(
                levels = emptyList(),
                noLongerCounting = emptyList(),
                recordsWritten = 0,
                failure = MusicFolderWriteFailureReport(4, null, false, null),
                kept = uris,
            ),
        )
        MusicFolderMeasuring.keepNotWritten(context, notWritten.take())
        assertEquals(names.map { TRACK_SECONDS }, readRows())
        assertEquals(names.map { ContentIdentity(1L, (2L shl 32) or 3L) }, storedUnder)
        assertEquals(each(1), openings())
    }

    @Test(timeout = COUNT_CASE_MS)
    fun aFirstMeasuringInAFolderAlreadyRefusingOpensEachFileOnce() {
        answerFirstLook(refused = true)
        readRows()
        sweep()
        assertEquals(names.map { TRACK_SECONDS }, readRows())
        assertEquals("a second sweep finds every peak", names.map { SweepOutcome.CACHED }, sweep())
        assertEquals(each(1), openings())
    }

    @Test(timeout = COUNT_CASE_MS)
    fun anUnchangedRestartOfAWritableFolderOpensNothing() {
        answerFirstLook(measured = true)
        assertEquals(names.map { TRACK_SECONDS }, readRows())
        assertEquals(emptyList<String>(), uris.filterNot(owner.known::measuredWhole))
        assertEquals(each(0), openings())
    }

    @Test(timeout = COUNT_CASE_MS)
    fun anUnchangedRestartOfARefusingFolderOpensNothing() {
        names.forEach { name -> privately[name] = floatArrayOf(-1f, 1f, TRACK_SECONDS.toFloat()) }
        answerFirstLook(refused = true)
        assertEquals(names.map { TRACK_SECONDS }, readRows())
        sweep()
        assertEquals(each(0), openings())
    }
}

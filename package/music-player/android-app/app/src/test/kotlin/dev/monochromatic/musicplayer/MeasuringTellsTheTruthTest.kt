package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.database.Cursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.io.InputStream
import java.util.concurrent.CountDownLatch
import java.util.concurrent.ExecutionException
import java.util.concurrent.LinkedBlockingQueue
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertThrows
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf

/** Limit of one case. */
private const val CASE_LIMIT_MS: Long = 30_000L

/** The shortened wait for one answer. */
private const val SHORT_LIMIT_MS: Long = 300L

/** Authority of the invented documents provider. */
private const val PROVIDER: String = "com.android.externalstorage.documents"

/** What the invented provider does when a file is opened; every name is invented. */
private enum class Opening { READABLE, REFUSED, GONE, NEVER }

/** A documents provider whose opening of each file does what the case says. */
private class OpeningProvider : ContentProvider() {
    val openings: MutableMap<String, Opening> = HashMap()

    /** Names of the files whose opening was asked for. */
    val asked: MutableList<String> = mutableListOf()

    /** Released at the end of a case, so no thread stays. */
    val never = CountDownLatch(1)

    override fun onCreate(): Boolean = true

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        val name: String = uri.lastPathSegment.orEmpty().substringAfterLast('/')
        synchronized(asked) { asked.add(name) }
        val file: File = File.createTempFile("invented", ".flac").apply { writeBytes(ByteArray(2048)) }
        return when (openings[name] ?: Opening.READABLE) {
            Opening.REFUSED -> throw SecurityException("invented revoked grant")
            Opening.GONE -> throw FileNotFoundException("invented absent file")
            Opening.NEVER -> {
                never.await()
                throw FileNotFoundException("invented late answer")
            }
            Opening.READABLE -> ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
        }
    }

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor? = null

    override fun getType(uri: Uri): String? = null

    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    override fun update(uri: Uri, values: ContentValues?, selection: String?, selectionArgs: Array<out String>?): Int =
        0
}

/** A folder's library that answers what the case queues. */
private class QueuedLibrary : MusicFolderFacade {
    val answers: LinkedBlockingQueue<Any> = LinkedBlockingQueue()
    val recorded: MutableList<String> = mutableListOf()

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? = answers.take() as? MusicFolderAnswer

    override fun look(walk: FolderWalkResult) = Unit

    override fun trackUriOf(path: String): String = path

    override fun recordMeasured(level: MusicFolderMeasuredLevel) {
        recorded.add(level.trackUri)
    }

    override fun flush() = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun close() = Unit
}

/** Only a file that was read is called undecodable, no file is waited for without end, none is measured twice. */
@RunWith(RobolectricTestRunner::class)
class MeasuringTellsTheTruthTest {
    private val context: Context = RuntimeEnvironment.getApplication()

    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(PROVIDER, "primary:Music")

    private val folder: String = tree.toString()

    private val libraries: MutableList<QueuedLibrary> = mutableListOf()

    private val silent = object : MusicFolderGains, MusicFolderWrites {
        override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

        override fun forget(uris: List<String>) = Unit

        override fun switched(folder: String?) = Unit

        override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

        override fun worked(folder: String) = Unit
    }

    private val owner = MusicFolderOwner(
        facadeFor = { _ -> QueuedLibrary().also(libraries::add) },
        gains = silent,
        writes = silent,
        control = { task -> task.run() },
        stillToWrite = { asked, held -> MusicFolderMeasuring.stillToWrite(context, asked, held) },
    )

    private lateinit var provider: OpeningProvider

    /** Whether the invented decoder can decode what it is given. */
    private var decodes: Boolean = true

    @Before
    fun openTheFolder() {
        provider = Robolectric.setupContentProvider(OpeningProvider::class.java, PROVIDER)
        LibraryRoot.save(context, tree)
        context.contentResolver.takePersistableUriPermission(
            tree,
            android.content.Intent.FLAG_GRANT_READ_URI_PERMISSION,
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        MusicFolderMeasuring.stampOf = { _, _ -> FileStamp("One.flac", 10L, 1_000L) }
        MusicFolderMeasuring.measureDescriptor = { _, _, _, _ ->
            if (decodes) doubleArrayOf(0.5, 2.0, 0.25, 180.0) else null
        }
        openWithNothingHeld()
    }

    @After
    fun putBack() {
        provider.never.countDown()
        libraries.forEach { library -> library.answers.put(Unit) }
        MusicFolderProcessOwner.replaceForTests(null)
        MusicFolderMeasuring.resetForTests()
        LimitedProviderCalls.resetForTests()
        LibraryRoot.clear(context)
    }

    /** Opens the folder and answers its first look with a file that holds no level. */
    private fun openWithNothingHeld() {
        owner.follow { folder }
        libraries.last().answers.put(
            MusicFolderAnswer.Written(emptyList(), emptyList(), recordsWritten = 0, failure = null, looked = true),
        )
        runBlocking { owner.known.await(folder) }
    }

    private fun track(name: String): String = "$folder/document/$name"

    private fun measured(name: String): SweepOutcome =
        runBlocking { measureAndCache(context, Uri.parse(track(name)), Dispatchers.IO) }

    /** Access taken away while the measuring runs says nothing against the files. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRefusedFileIsNotCalledUndecodable() {
        provider.openings["One.flac"] = Opening.REFUSED
        assertEquals(SweepOutcome.SKIPPED, measured("One.flac"))
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aFileThatIsNotThereIsNotCalledUndecodable() {
        provider.openings["One.flac"] = Opening.GONE
        assertEquals(SweepOutcome.SKIPPED, measured("One.flac"))
    }

    /** A read error reaches the check, which takes it for a file that was not read (Robolectric cannot make one). */
    @Test(timeout = CASE_LIMIT_MS)
    fun aReadErrorIsNotTakenForTheEndOfTheFile() {
        val failing = object : InputStream() {
            override fun read(): Int = error("read whole buffers")

            override fun read(buffer: ByteArray): Int = throw IOException("invented EIO")
        }
        assertThrows(ExecutionException::class.java) { bytesUntilTheEnd(failing) }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aFileThatIsReadAndNotDecodedIsCalledSo() {
        decodes = false
        assertEquals(SweepOutcome.FAILED, measured("One.flac"))
    }

    /** One file that never opens is gone past, the next is measured, and the next pass does not wait again. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFileThatNeverOpensIsGonePast() {
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        provider.openings["One.flac"] = Opening.NEVER
        assertEquals(SweepOutcome.SKIPPED, measured("One.flac"))
        // From here on a wait would outlast the case, so a file that answers has all the time it needs on a busy
        // computer, and a second wait for the first file would fail the case.
        LimitedProviderCalls.limitMs = CASE_LIMIT_MS
        assertEquals(SweepOutcome.MEASURED, measured("Two.flac"))
        assertEquals(SweepOutcome.SKIPPED, measured("One.flac"))
        assertEquals(listOf("One.flac", "Two.flac"), provider.asked)
    }

    /** A provider with many calls unanswered is not asked again, so its threads are not all taken. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aProviderThatStopsAnsweringIsNotAskedForEveryFile() {
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        val names: List<String> = (0..MAX_UNANSWERED_CALLS).map { number -> "$number.flac" }
        names.forEach { name -> provider.openings[name] = Opening.NEVER }
        names.forEach { name -> assertEquals(SweepOutcome.SKIPPED, measured(name)) }
        assertEquals(MAX_UNANSWERED_CALLS, provider.asked.size)
    }

    /** A slow file that still delivers is read to its end; one that stops delivering is given up. */
    @Test(timeout = CASE_LIMIT_MS)
    fun onlyAReadThatStopsDeliveringIsGivenUp() {
        LimitedProviderCalls.limitMs = SHORT_LIMIT_MS
        val slow = object : InputStream() {
            var left = 8

            override fun read(): Int = error("read whole buffers")

            override fun read(buffer: ByteArray): Int {
                if (left == 0) {
                    return -1
                }
                left -= 1
                Thread.sleep(SHORT_LIMIT_MS / 3)
                return 1
            }
        }
        assertEquals(8L, bytesUntilTheEnd(slow))
        val stalled = object : InputStream() {
            override fun read(): Int = error("read whole buffers")

            override fun read(buffer: ByteArray): Int {
                provider.never.await()
                return -1
            }
        }
        assertNull(bytesUntilTheEnd(stalled))
    }

    /** A level measured as its card left is written when the folder is there again, and the file is not opened. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLevelTheFolderMissedIsWrittenNotMeasuredAgain() {
        assertEquals(SweepOutcome.MEASURED, measured("One.flac"))
        // The write failed with the card out: the file cannot be asked about.
        MusicFolderMeasuring.stampOf = { _, _ -> null }
        MusicFolderMeasuring.keepNotWritten(context, listOf(track("One.flac")))
        owner.follow { null }
        MusicFolderMeasuring.stampOf = { _, _ -> FileStamp("One.flac", 10L, 1_000L) }
        provider.asked.clear()
        owner.follow { folder }
        val again: QueuedLibrary = libraries.last()
        again.answers.put(MusicFolderAnswer.Opened(emptyList(), emptyList(), failed = false))
        while (again.recorded.isEmpty()) {
            Thread.sleep(10)
        }
        assertEquals(listOf(track("One.flac")), again.recorded)
        assertEquals(true, owner.known.measuredWhole(track("One.flac")))
        assertEquals(emptyList<String>(), provider.asked)
    }

    /**
     * The folder may stay open over the card's absence with its failed write. What waited is then written by the
     * pass that follows, and kept privately too, since the failure sent the folder's levels there.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aLevelThatWaitsIsWrittenByTheNextPassInTheSameFolder() {
        val stored: MutableList<String> = mutableListOf()
        MusicFolderMeasuring.keepPrivately = { _, _, level -> stored.add(level.trackUri) }
        assertEquals(SweepOutcome.MEASURED, measured("One.flac"))
        MusicFolderMeasuring.stampOf = { _, _ -> null }
        MusicFolderMeasuring.keepNotWritten(context, listOf(track("One.flac")))
        libraries.last().answers.put(
            MusicFolderAnswer.Written(
                levels = emptyList(),
                noLongerCounting = emptyList(),
                recordsWritten = 0,
                failure = MusicFolderWriteFailureReport(4, null, false, null),
                kept = listOf(track("One.flac")),
            ),
        )
        while (owner.known.placeOf(folder) != MusicFolderPlace.PRIVATE) {
            Thread.sleep(10)
        }
        MusicFolderMeasuring.stampOf = { _, _ -> FileStamp("One.flac", 10L, 1_000L) }
        MusicFolderMeasuring.settle(context, folder)
        assertEquals(listOf(track("One.flac"), track("One.flac")), libraries.last().recorded)
        assertEquals(listOf(track("One.flac")), stored)
    }

    /** Only a file that can be read through has its failed measuring stand. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFailureStandsOnlyForAFileReadThrough() {
        val address: String = track("One.flac")
        val failing: suspend () -> SweepOutcome = { SweepOutcome.FAILED }
        assertEquals(SweepOutcome.SKIPPED, runBlocking { onlyAReadFileFails(address, { false }, failing) })
        assertEquals(SweepOutcome.FAILED, runBlocking { onlyAReadFileFails(address, { true }, failing) })
    }
}

package dev.monochromatic.musicplayer

import android.content.ContentProvider
import android.content.ContentValues
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.provider.OpenableColumns
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.TrackFileInfo
import dev.monochromatic.musicplayer.core.fileDetailRows
import java.io.File
import java.nio.file.Files
import java.nio.file.Path
import java.nio.file.Paths
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Assume.assumeTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Authority of the invented late provider. */
private const val LATE_FACTS_AUTHORITY: String = "invented.late.facts"

/** Limit on one bounded provider call in the late-answer cases. */
private const val LATE_LIMIT_MS: Long = 100L

/** Longest a late answer may take to arrive after its gate opens. */
private const val LATE_ANSWER_MILLIS: Long = 2_000L

/** A provider whose file open waits until the test releases its gate. */
internal class LateOpenProvider : ContentProvider() {
    /** Gate the open waits at, when set. */
    var openGate: CountDownLatch? = null

    /** File the late open returns a descriptor of, when set. */
    var targetFile: File? = null

    /** Counts calls to open a file, so a case can see the provider was reached once. */
    val openCalls: AtomicInteger = AtomicInteger()

    /** Counts down once the provider has returned its descriptor. */
    var opened: CountDownLatch = CountDownLatch(1)

    override fun onCreate(): Boolean = true

    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        val cursor = MatrixCursor(arrayOf(OpenableColumns.SIZE, DocumentsContract.Document.COLUMN_LAST_MODIFIED))
        cursor.addRow(arrayOf(1536L, 1_710_690_000_000L))
        return cursor
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor? {
        openCalls.incrementAndGet()
        openGate?.await()
        val file = targetFile ?: return null
        val descriptor = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
        opened.countDown()
        return descriptor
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

/** The descriptor race: open, read and close run in one bounded call, and a late answer only releases its handle. */
@RunWith(RobolectricTestRunner::class)
class FileDetailsReadTest {
    private val context = ApplicationProvider.getApplicationContext<android.app.Application>()

    /** Provider registered for the late-answer cases. */
    private val provider: LateOpenProvider = Robolectric.setupContentProvider(
        LateOpenProvider::class.java,
        LATE_FACTS_AUTHORITY,
    )

    /** Gate opened when a case ends so no thread stays blocked. */
    private val release: CountDownLatch = CountDownLatch(1)

    @After
    fun tearDown() {
        release.countDown()
        LimitedProviderCalls.resetForTests()
    }

    /** Counts open file descriptors that point at [path], zero when this platform exposes no `/proc/self/fd`. */
    private fun descriptorsOf(path: Path): Int {
        val fdDirectory: Path = Paths.get("/proc/self/fd")
        assumeTrue("this platform exposes /proc/self/fd", Files.isDirectory(fdDirectory))
        var count = 0
        Files.list(fdDirectory).use { entries ->
            entries.forEach { entry ->
                try {
                    if (Files.readSymbolicLink(entry).toString() == path.toString()) {
                        count += 1
                    }
                } catch (expected: Exception) {
                    // A descriptor may close between listing and reading its link; it is not counted then.
                }
            }
        }
        return count
    }

    @Test(timeout = 10_000L)
    fun lateWorkerOnlyReleasesWhatArrives() {
        LimitedProviderCalls.limitMs = LATE_LIMIT_MS
        val gate = CountDownLatch(1)
        val discarded = AtomicInteger()
        val answered = CountDownLatch(1)
        val uri = "content://$LATE_FACTS_AUTHORITY/document/late"
        assertThrows(FileNotReached::class.java) {
            LimitedProviderCalls.call<String>(
                uri = uri,
                discard = { late: String ->
                    discarded.incrementAndGet()
                    answered.countDown()
                },
            ) {
                gate.await()
                "arrived"
            }
        }
        assertEquals("nothing is released before the worker answers", 0, discarded.get())
        gate.countDown()
        assertTrue("the late worker reaches the discard callback", answered.await(5, TimeUnit.SECONDS))
        assertEquals("the late answer is released once", 1, discarded.get())
    }

    @Test(timeout = 10_000L)
    fun lateProviderDescriptorIsClosedInsideTheBoundedCall() {
        loadPlayerLibrary()
        val file = File(context.cacheDir, "late-facts.bin")
        file.writeText("not an audio file")
        try {
            LimitedProviderCalls.limitMs = LATE_LIMIT_MS
            provider.openGate = release
            provider.targetFile = file
            val track = Track(
                uri = "content://$LATE_FACTS_AUTHORITY/document/song.flac",
                displayPath = "Music/song.flac",
            )
            val started = System.nanoTime()
            val info: TrackFileInfo = readTrackFileInfo(context, track)
            val elapsedMs = TimeUnit.NANOSECONDS.toMillis(System.nanoTime() - started)
            info.close()
            assertTrue("the timed-out read gives no rows", fileDetailRows(info, measure = null).isEmpty())
            assertEquals("the provider was opened once", 1, provider.openCalls.get())
            assertTrue("the caller gave up instead of waiting for the gate", elapsedMs < LATE_LIMIT_MS * 10)
            release.countDown()
            assertTrue("the late provider answered", provider.opened.await(5, TimeUnit.SECONDS))
            val deadline = System.currentTimeMillis() + LATE_ANSWER_MILLIS
            while (System.currentTimeMillis() < deadline) {
                val accepted: Boolean = try {
                    LimitedProviderCalls.call(track.uri) { 1 } == 1
                } catch (expected: FileNotReached) {
                    false
                }
                if (accepted && descriptorsOf(file.toPath()) == 0) {
                    break
                }
                Thread.sleep(20L)
            }
            assertEquals("no descriptor of the file stays open", 0, descriptorsOf(file.toPath()))
            assertEquals("the finished late answer is forgotten", 1, LimitedProviderCalls.call(track.uri) { 1 })
        } finally {
            provider.openGate = null
            provider.targetFile = null
            file.delete()
        }
    }
}

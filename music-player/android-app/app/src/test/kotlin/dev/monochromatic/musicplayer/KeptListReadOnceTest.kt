// The kept list is read once for a start: two askers share one read, and the measuring service that starts after the
// list is shown reads no file and walks no folder.

// What:     `package dev.monochromatic.musicplayer` places these cases beside the kept list reader.
// Why:      the reader and the measuring service are internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `ContentProvider` answers a content resolver's queries.
// Why:      the counting provider sees any folder walk the service starts.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
// What:     `Cursor` and `MatrixCursor` are the rows a provider answers with.
// Why:      a walking service asks the provider for children and gets none.
//
// In TS you'd write (pseudocode):
// ```ts
// type Cursor = Record<string, unknown>[];
// ```
import android.database.Cursor
import android.database.MatrixCursor
// What:     `Uri` and `DocumentsContract` name the chosen tree and its documents.
// Why:      the invented opaque provider names its songs by a tree document id.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri
import android.app.KeyguardManager
import android.os.Looper
import android.os.PowerManager
import android.provider.DocumentsContract
// What:     `ApplicationProvider` hands out the test application.
// Why:      the folder owner and the service need one.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the test harness provides the app
// ```
import androidx.test.core.app.ApplicationProvider
// What:     `FolderWalkGate` and `MediaStoreMark` are the stored look and mark of a sweep.
// Why:      the service prepares a pass over the held list with a mark it reads through a seam.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkGate } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkGate
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.TrackSignatures
// What:     `File` names a path on disk.
// Why:      each case writes its kept list into a temporary folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File
import java.io.InputStream
import java.util.Collections
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.runBlocking
// What:     `assertEquals` and `assertSame` state the result.
// Why:      each case checks the count of reads and the identity of the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
// What:     `Robolectric` builds the service and shadows the main looper.
// Why:      the service is an Android class.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ServiceController

/** Authority of the opaque provider whose ids are no paths. */
private const val OPAQUE_AUTHORITY: String = "dev.probe.files.docs"

/** Longest a case may run, in milliseconds. */
private const val CASE_LIMIT_MS: Long = 120_000L

/** How long a case waits for something expected, in seconds. */
private const val PATIENCE_SECONDS: Long = 30L

/** Rows of the kept list used in the cases. */
private const val KEPT_SONGS: Int = 3

/** One stand-in documents provider that counts the queries a folder walk sends. */
private class CountingDocuments : ContentProvider() {
    /** Queries answered so far. */
    @Volatile
    var queries: Int = 0

    /** Reports the provider ready. */
    override fun onCreate(): Boolean = true

    /** Counts one query and answers no children. */
    override fun query(
        uri: Uri,
        projection: Array<out String>?,
        selection: String?,
        selectionArgs: Array<out String>?,
        sortOrder: String?,
    ): Cursor {
        queries += 1
        /** Column names the caller asked for. */
        val columns: List<String> = projection?.toList().orEmpty()
        return MatrixCursor(columns.toTypedArray())
    }

    /** Has no type for any URI. */
    override fun getType(uri: Uri): String? = null

    /** Refuses inserts. */
    override fun insert(uri: Uri, values: ContentValues?): Uri? = null

    /** Refuses deletes. */
    override fun delete(uri: Uri, selection: String?, selectionArgs: Array<out String>?): Int = 0

    /** Refuses updates. */
    override fun update(
        uri: Uri,
        values: ContentValues?,
        selection: String?,
        selectionArgs: Array<out String>?,
    ): Int = 0
}

/** Native side that hands out no answer and ends when closed. */
private class NoNativeFolder : MusicFolderNativeCalls {
    /** Released when the owner closes the facade. */
    private val release = CountDownLatch(1)

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) {
        release.countDown()
    }

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        release.await(PATIENCE_SECONDS * 4, TimeUnit.SECONDS)
        return null
    }

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(
        files: Long,
        paths: Array<String>,
        sizes: LongArray,
        timesNanos: LongArray,
    ): Boolean = true

    override fun look(handle: Long, files: Long, ended: Boolean) = Unit

    override fun dropLookFiles(files: Long) = Unit

    override fun flush(handle: Long) = Unit

    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) = Unit

    override fun writeListeningState(
        handle: Long,
        trackUri: String,
        positionSeconds: Double,
        writtenAtNanos: Long,
    ) = Unit
}

/** Cases of one shared read of the kept list file. */
@RunWith(RobolectricTestRunner::class)
class KeptListReadOnceTest {
    /** The test application. */
    private val application = ApplicationProvider.getApplicationContext<android.app.Application>()

    /** Chosen folder whose provider names no address by path. */
    private val tree: Uri = DocumentsContract.buildTreeDocumentUri(OPAQUE_AUTHORITY, "root")

    /** Text of [tree], the folder's key. */
    private val folder: String = tree.toString()

    /** Owner set in the process's place, closed after each case. */
    private var owner: MusicFolderOwner? = null

    /** Service built by a case, destroyed after it. */
    private var service: ServiceController<PeakSweepService>? = null

    /** Songs the service measured. */
    private val measured: MutableList<String> = Collections.synchronizedList(mutableListOf())

    /** Opens of the kept list file in the current case. */
    private val opens = AtomicInteger(0)

    /** Documents provider that counts queries in the current case. */
    private var documents: CountingDocuments? = null

    /** Files of one case's kept list. */
    private lateinit var files: MusicFolderHeldListFiles

    /** Puts the folder, provider and seams in place before each case. */
    @Before
    fun setUp() {
        opens.set(0)
        measured.clear()
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        HeldTrackFacts.clear()
        MeasureInvalidation.take()
        MusicFolderMeasuring.resetForTests()
        MusicFolderMeasuring.stampOf = { _, uri -> FileStamp(uri.toString(), 10L, 1_000L) }
        MusicFolderMeasuring.measureFile = { _, uri, _, _ ->
            measured.add(uri.toString())
            doubleArrayOf(0.5, 2.0, 0.25, 180.0)
        }
        MusicFolderMeasuring.keepPrivately = { _, _, _ -> }
        PrivateCacheCalls.giveWayOnThisThread = {}
        PlayerInFront.resetForTests()
        PeakSweepService.resetStartStateForTests()
        ProcessStartCacheGate.resetForTests()
        FolderWalkGate.clear()
        shadowOf(application.getSystemService(PowerManager::class.java)).turnScreenOn(true)
        shadowOf(application.getSystemService(PowerManager::class.java)).setIsInteractive(true)
        shadowOf(application.getSystemService(PowerManager::class.java))
            .setCurrentThermalStatus(PowerManager.THERMAL_STATUS_NONE)
        shadowOf(application.getSystemService(KeyguardManager::class.java)).setKeyguardLocked(false)
        LibraryRoot.save(application, tree)
        application.contentResolver.takePersistableUriPermission(tree, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        documents = Robolectric.setupContentProvider(CountingDocuments::class.java, OPAQUE_AUTHORITY)
        /** Directory that holds the kept list file. */
        val directory = File(application.noBackupFilesDir, "kept-read-once-${System.nanoTime()}")
        directory.mkdirs()
        files = MusicFolderHeldListFiles(
            directory = directory,
            seal = { clear -> clear },
            unseal = { sealed -> sealed },
            openInput = { file ->
                opens.incrementAndGet()
                file.inputStream()
            },
        )
    }

    /** Puts the process's owner and seams back after each case. */
    @After
    fun tearDown() {
        service?.destroy()
        owner?.follow { null }
        MusicFolderProcessOwner.replaceForTests(null)
        MusicFolderMeasuring.resetForTests()
        PrivateCacheCalls.resetForTests()
        PlayerInFront.resetForTests()
        PeakSweepService.resetStartStateForTests()
        ProcessStartCacheGate.resetForTests()
        FolderWalkGate.clear()
        HeldTrackFacts.clear()
        LibraryRoot.clear(application)
    }

    /** Builds the owner over [files], with [known] and [heldWork], and sets it as the process's owner. */
    private fun installOwner(known: MusicFolderKnownLevels, heldWork: Executor) {
        /** Owner of the chosen folder with a stand-in facade rooted at [tree]. */
        val made = MusicFolderOwner(
            facadeFor = { address -> MusicFolderCacheFacade(application, Uri.parse(address), NoNativeFolder()) },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) = Unit
            },
            control = { task -> task.run() },
            known = known,
            heldLists = files,
            heldWork = heldWork,
        )
        owner = made
        MusicFolderProcessOwner.replaceForTests(made)
    }

    /** Writes [KEPT_SONGS] rows into [files] and answers their addresses in path order. */
    private fun writeKeptList(): List<Pair<String, String>> {
        /** Rows in path order. */
        val rows: List<Pair<String, String>> = (0 until KEPT_SONGS).map { song ->
            DocumentsContract.buildDocumentUriUsingTree(tree, "a/t3/l2/s$song").toString() to "song $song.flac"
        }
        assertTrue("the kept list was written", files.write(folder, rows, sealed = false))
        return rows
    }

    /**
     * A start from the kept list, then the measuring service: the kept list file is opened once and the service walks
     * no folder, measuring the list in memory.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aStartFromTheKeptListWithTheMeasuringServiceReadsTheFileOnce() {
        writeKeptList()
        /** Actions queued for the background taking up of lists. */
        val pending: MutableList<() -> Unit> = mutableListOf()
        /** Known levels whose taking up waits, as the app's address index build does. */
        val known = MusicFolderKnownLevels(later = { action -> pending.add(action) })
        installOwner(known, heldWork = Executor { task -> task.run() })
        /** The installed owner. */
        val installed: MusicFolderOwner = owner!!
        installed.follow { folder }
        /** The list of the folder as the start reads it. */
        val pairs = runBlocking { installed.listOf(folder).await() }
        assertEquals("the kept list's rows", KEPT_SONGS, pairs.size)
        /** The list as rows the app installs. */
        val listed: PackedTracks = rowsOfFileList(pairs, emptyMap(), folder).packedRows()!!
        // What:     `known.adopt(listed)` offers the list to the columns' table, whose taking up is still pending.
        // Why:      the app holds the list in memory while its address index is not built yet.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // known.adopt(listed);
        // ```
        known.adopt(listed)
        // The folder counts as answered and its levels as belonging to its file.
        known.answered(folder, emptyMap(), emptyList(), looked = true, failed = false, worked = false)
        /** Service built and started through Android's start command. */
        val build: ServiceController<PeakSweepService> = Robolectric.buildService(PeakSweepService::class.java)
            .create()
        build.get().markOf = { _, _ -> MediaStoreMark(version = "v", generation = 1L) }
        build.get().registerViews = { _, _ -> }
        service = build.startCommand(0, 1)
        // Wait until the service's pass has ended.
        /** When the wait ends, in nanoseconds. */
        val end: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(PATIENCE_SECONDS)
        while (!shadowOf(build.get()).isStoppedBySelf) {
            check(System.nanoTime() < end) { "the service pass did not end" }
            shadowOf(Looper.getMainLooper()).idle()
            Thread.sleep(5L)
        }
        assertEquals("the kept list file was read once", 1, opens.get())
        assertEquals("the service walked no folder", 0, documents!!.queries)
        assertEquals("the service measured the three songs", KEPT_SONGS, measured.toSet().size)
        // Taking up the list after the pass keeps the three songs' levels in its columns.
        pending.toList().forEach { action -> action() }
        pending.clear()
    }

    /** Two askers at the same moment share one read of the kept list file and get the same list. */
    @Test(timeout = CASE_LIMIT_MS)
    fun twoAskersAtTheSameMomentGetOneReadAndTheSameList() {
        /** Rows the file holds. */
        val rows: List<Pair<String, String>> = (0 until KEPT_SONGS).map { song ->
            DocumentsContract.buildDocumentUriUsingTree(tree, "a/$song").toString() to "song $song.flac"
        }
        /** Signals that the first read has started. */
        val started = CountDownLatch(1)
        /** Released when the second asker has arrived. */
        val release = CountDownLatch(1)
        /** Whether the first open has already happened. */
        val firstOpen = AtomicBoolean(true)
        /** Directory of this case's file. */
        val directory = File(application.noBackupFilesDir, "kept-two-askers-${System.nanoTime()}")
        directory.mkdirs()
        /** Files whose first open waits at [release], keeping the read in flight. */
        val gated = MusicFolderHeldListFiles(
            directory = directory,
            seal = { clear -> clear },
            unseal = { sealed -> sealed },
            openInput = { file ->
                opens.incrementAndGet()
                /** Stream over the real file. */
                val stream: InputStream = file.inputStream()
                if (firstOpen.compareAndSet(true, false)) {
                    started.countDown()
                    release.await(PATIENCE_SECONDS, TimeUnit.SECONDS)
                }
                stream
            },
        )
        assertTrue("the kept list was written", gated.write(folder, rows, sealed = false))
        /** First asker's answer. */
        var first: HeldList? = null
        /** Second asker's answer. */
        var second: HeldList? = null
        /** Thread of the first asker. */
        val one = Thread { first = gated.read(folder) }
        one.start()
        assertTrue("the first read started", started.await(PATIENCE_SECONDS, TimeUnit.SECONDS))
        /** Thread of the second asker. */
        val two = Thread { second = gated.read(folder) }
        two.start()
        // Let the second asker reach the read while the first is still inside it.
        Thread.sleep(150L)
        assertEquals("one read for both askers", 1, opens.get())
        release.countDown()
        one.join(TimeUnit.SECONDS.toMillis(PATIENCE_SECONDS))
        two.join(TimeUnit.SECONDS.toMillis(PATIENCE_SECONDS))
        assertSame("both askers got the same list", first, second)
        assertEquals("one read for both askers", 1, opens.get())
        assertEquals("the list's rows", rows, first!!.tracks)
    }
}

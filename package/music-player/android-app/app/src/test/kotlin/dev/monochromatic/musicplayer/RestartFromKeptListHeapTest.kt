// The heap of a restart from the kept list at a million invented songs: the opening waits for the one read instead of
// holding a level and length by path, and a rescan that finds one new song holds no second list.

// What:     `package dev.monochromatic.musicplayer` places these cases beside the kept list reader.
// Why:      the reader, the folder owner and the heap helpers are internal to the app package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Application` is the test's application.
// Why:      the folder owner's facade reads its cache through it.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the test harness provides the app
// ```
import android.app.Application
// What:     `Uri` and `DocumentsContract` name the chosen tree and its songs.
// Why:      the invented family of providers names every song by a document id.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri
import android.provider.DocumentsContract
// What:     `ApplicationProvider` hands out the test application.
// Why:      the owner and the scan need one.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: the test harness provides the app
// ```
import androidx.compose.runtime.snapshots.Snapshot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.PageEntry
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.SideBySidePathsAndAddresses
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.buildLibrary
// What:     `File` names a path on disk.
// Why:      each case writes its kept list into a folder of its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File
import java.io.InputStream
import java.lang.ref.WeakReference
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executor
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import kotlinx.coroutines.runBlocking
// What:     `assertEquals` and `assertTrue` state the result.
// Why:      each case checks the read count and the heap ceilings.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
// What:     `RobolectricTestRunner` runs Android classes on the JVM.
// Why:      `Uri` and `DocumentsContract` are Android classes.
//
// In TS you'd write (pseudocode):
// ```ts
// // jsdom, for Android
// ```
import org.robolectric.RobolectricTestRunner

/** Songs of the library: the number the player promises. */
private const val SONGS: Int = 1_000_000

/** Bytes of Java heap the phone gives the app, without `largeHeap`. */
private const val PHONE_HEAP_BYTES: Long = 256L * 1024L * 1024L

/** Bytes a song a provider whose addresses no path gives may rest in; the ceiling of `FolderStartHeapTest`. */
private const val PROVIDER_RESTING_CEILING: Long = 165L

/** Bytes a song a start with that provider may hold at once; the ceiling of `FolderStartHeapTest`. */
private const val PROVIDER_PEAK_CEILING: Long = 170L

/** Bytes a song more that comparing a walk with the kept file may add; one piece stands at a time. */
private const val COMPARE_CEILING: Long = 8L

/** Songs a walk has shown before the folder's file is read: a part in another set from its first song. */
private const val PART_SONGS: Int = 100_000

/** First song of the part the walk has shown, so the file's first song is not in it. */
private const val PART_FROM: Int = 500_000

/** Folder of the invented opaque provider. */
private const val OPAQUE_AUTHORITY: String = "invented.documents"

/** Longest one case may take in milliseconds. */
private const val CASE_LIMIT_MS: Long = 900_000L

/** Wait for a thread's answer, in seconds. */
private const val WAIT_SECONDS: Long = 300L

/** Runs the folder0027s opening of a million songs arrives in, as Rust hands it out. */
private val OPENING_RUNS: Int = keptListRunCount(SONGS)

/** The tree URI of the invented folder. */
private val TREE: Uri = DocumentsContract.buildTreeDocumentUri(OPAQUE_AUTHORITY, "root")

/** Text of [TREE], the folder's key. */
private val FOLDER: String = TREE.toString()

/** Document id of song [song]. */
private fun idOf(song: Int): String = "document-%08d".format(song)

/** Address of song [song]. */
private fun uriOf(song: Int): String = DocumentsContract.buildDocumentUriUsingTree(TREE, idOf(song)).toString()

/** Display path of song [song]. */
private fun pathOf(song: Int): String =
    "Artist %04d/Album %02d/Song %08d.flac".format(song / 120, song / 12 % 10, song)

/** Size the kept list and the walk give song [song]. */
private fun sizeOf(song: Int): Long = 1_000L + song

/** Time the kept list and the walk give song [song], in milliseconds. */
private fun millisOf(song: Int): Long = 1_700_000_000_000L + song

/** Rows of a million songs that makes each pair only when it is written, so the test holds no strings of its own. */
private class KeptRows(private val count: Int) : AbstractList<Pair<String, String>>() {
    override val size: Int get() = count

    override fun get(index: Int): Pair<String, String> = uriOf(index) to pathOf(index)
}

/** Kept lists that count each read, write and stamp the owner asks of them. */
private class CountingLists(
    /** The real file-backed lists. */
    private val inner: MusicFolderHeldListFiles,
) : MusicFolderHeldLists {
    /** Calls to [read]. */
    var reads: Int = 0

    /** Calls to [write]. */
    var writes: Int = 0

    /** Calls to [stamp]. */
    var stamps: Int = 0

    override fun keeps(folder: String): Boolean = inner.keeps(folder)

    override fun read(folder: String): HeldList {
        reads += 1
        return inner.read(folder)
    }

    override fun write(folder: String, tracks: List<Pair<String, String>>, sealed: Boolean): Boolean {
        writes += 1
        return inner.write(folder, tracks, sealed)
    }

    override fun deleteClear(folder: String): Boolean = inner.deleteClear(folder)

    override fun keepOnly(folder: String?) = inner.keepOnly(folder)

    override fun stamp(folder: String): HeldListStamp? {
        stamps += 1
        return inner.stamp(folder)
    }
}

/**
 * What:     a native folder that hands the opening's runs out on demand, paced by a limit.
 * Why:      a test checks whether the opening reads runs while the kept list is still being read, and holds only the
 *           runs that were really asked for.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PacedNative { nextEvent() { wait while asked >= allowed; return run(asked++); } }
 * ```
 */
private class PacedNative : MusicFolderNativeCalls {
    /** Guard of the fields below. */
    private val lock: Any = Any()

    /** Runs handed to the owner so far. */
    @Volatile
    var asked: Int = 0

    /** Runs the owner may take before it waits. */
    @Volatile
    private var allowed: Int = 0

    /** The count at which the owner last waited, or -1 while it was not waiting. */
    @Volatile
    var blockedAt: Int = -1

    /** Calls that found every run already taken, or 0. */
    @Volatile
    var donePolls: Int = 0

    /** Whether the facade was closed. */
    @Volatile
    var closed: Boolean = false

    /** Lets [count] runs out to the owner. */
    fun allow(count: Int) {
        synchronized(lock) {
            allowed = count
        }
    }

    /** Waits until the owner waits at [count] runs or has taken every run. */
    fun awaitBlockedAt(count: Int) {
        /** When the wait ends, in nanoseconds. */
        val end: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(WAIT_SECONDS)
        while (blockedAt != count && donePolls == 0 && !closed) {
            check(System.nanoTime() < end) { "the opening did not wait at $count runs (asked=$asked)" }
            Thread.sleep(5L)
        }
    }

    /** Waits until the owner took every run and asked for more. */
    fun awaitDone() {
        /** When the wait ends, in nanoseconds. */
        val end: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(WAIT_SECONDS)
        while (donePolls == 0 && !closed) {
            check(System.nanoTime() < end) { "the opening took only $asked runs" }
            Thread.sleep(5L)
        }
    }

    /** Stops the reader. */
    fun close() {
        closed = true
    }

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) = close()

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        while (true) {
            synchronized(lock) {
                if (closed) {
                    return null
                }
                if (asked >= OPENING_RUNS) {
                    donePolls += 1
                    blockedAt = -1
                } else if (asked < allowed) {
                    /** The run handed out now. */
                    val run: Int = asked
                    asked += 1
                    blockedAt = -1
                    return keptListRun(
                        run = run,
                        songs = SONGS,
                        pathOf = ::pathOf,
                        sizeOf = ::sizeOf,
                        millisOf = ::millisOf,
                    )
                } else {
                    blockedAt = asked
                }
            }
            Thread.sleep(5L)
        }
    }

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean = true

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

/** Native folder that answers no opening and waits until closed, so the owner's place stays as the test set it. */
private class SilentNative : MusicFolderNativeCalls {
    /** Released when closed. */
    private val release = CountDownLatch(1)

    /** Closes the facade. */
    fun close() = release.countDown()

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) = close()

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        release.await(WAIT_SECONDS, TimeUnit.SECONDS)
        return null
    }

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean = true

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

/** References to what a walk showed before the whole list stood, weak so that keeping one is noticed. */
private class PastParts(
    /** Rows of the walk's part. */
    val rows: WeakReference<PackedRows>,
    /** Its address index, which stood as the columns of known levels. */
    val columns: WeakReference<LevelsOfPackedList>,
    /** The list built from it for the player. */
    val built: WeakReference<BuiltLibrary>,
    /** The page entries the screen showed of it. */
    val pageItems: WeakReference<List<PageEntry>>,
)

/** Cases of the heap of a restart from the kept list and of a rescan that finds one new song. */
@RunWith(RobolectricTestRunner::class)
class RestartFromKeptListHeapTest {
    /** The test application. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Owners opened by a case, closed after it. */
    private val owners: MutableList<MusicFolderOwner> = mutableListOf()

    /** Executors started by a case, stopped after it. */
    private val executors: MutableList<java.util.concurrent.ExecutorService> = mutableListOf()

    /** A single daemon thread, as the folder's held work runs on. */
    private fun heldWork(): Executor {
        /** The one thread for held lists. */
        val pool = Executors.newSingleThreadExecutor { task -> Thread(task, "test-music-folder-held").also { it.isDaemon = true } }
        executors.add(pool)
        return pool
    }

    /** Forgets process-wide track stores before each case. */
    @Before
    fun clear() {
        TrackSignatures.clear()
        TrackCacheMetadata.clear()
        HeldTrackFacts.clear()
        MeasureInvalidation.take()
    }

    /** Closes what a case opened. */
    @After
    fun tearDown() {
        for (owner in owners) {
            owner.follow { null }
        }
        owners.clear()
        for (executor in executors) {
            executor.shutdownNow()
        }
        executors.clear()
    }

    /** Builds an owner over [heldLists] whose facade answers through [native] and whose lists are taken up at once. */
    private fun makeOwner(native: MusicFolderNativeCalls, known: MusicFolderKnownLevels, heldLists: MusicFolderHeldLists): MusicFolderOwner {
        /** The owner made. */
        val made = MusicFolderOwner(
            facadeFor = { address -> MusicFolderCacheFacade(application, Uri.parse(address), native) },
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
            heldLists = heldLists,
            heldWork = heldWork(),
        )
        owners.add(made)
        return made
    }

    /**
     * A start from the kept list at a million songs, with the folder's own kept list waiting for the app's held read:
     * the opening reads no run until the kept list is in, the list stands in one packed list, and the heap fits.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aStartFromTheKeptListAtAMillionHoldsOneList() {
        probeTime("restart start")
        /** Directory of this case's kept list file. */
        val directory = File(application.noBackupFilesDir, "restart-heap-${System.nanoTime()}")
        directory.mkdirs()
        /** First open of the kept file waits at [gate] so the kept read stays in flight. */
        val gate = CountDownLatch(1)
        /** Signalled once the kept read has started and waits at [gate]. */
        val readStarted = CountDownLatch(1)
        /** Whether the first open already waited. */
        val firstOpen = AtomicBoolean(true)
        /** The kept list files with the waiting first open. */
        val inner = MusicFolderHeldListFiles(
            directory = directory,
            seal = { clear -> clear },
            unseal = { sealed -> sealed },
            openInput = { file ->
                /** Stream over the real file. */
                val stream: InputStream = file.inputStream()
                if (firstOpen.compareAndSet(true, false)) {
                    readStarted.countDown()
                    gate.await(WAIT_SECONDS, TimeUnit.SECONDS)
                }
                stream
            },
        )
        assertTrue("the kept list was written", inner.write(FOLDER, KeptRows(SONGS), sealed = false))
        probeTime("restart list written")
        /** The list and the opening's answers are counted from here. */
        val states = States("restart from kept list", SONGS)
        /** Native folder that hands out the opening's runs on demand. */
        val native = PacedNative()
        /** Known levels whose lists are taken up at once. */
        val known = MusicFolderKnownLevels(later = { action -> action() })
        /** The one owner of the folder. */
        val owner = makeOwner(native, known, inner)
        owner.follow { FOLDER }
        assertTrue("the kept read started", readStarted.await(WAIT_SECONDS, TimeUnit.SECONDS))
        // What:     `native.allow(200)` lets the opening take its first runs while the kept read still waits.
        // Why:      before the mend the opening read them into a level and length by path for every song.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // native.allow(200);
        // await sleep(300);
        // ```
        native.allow(200)
        Thread.sleep(300L)
        /** Runs the opening asked for while the kept list was not yet read. */
        val askedEarly: Int = native.asked
        if (askedEarly > 0) {
            // Before the mend: let the opening take every run and measure what it holds while the kept read waits.
            native.allow(SONGS)
            native.awaitDone()
            states.between("all opening runs held before the kept list is read")
            assertEquals("no opening run is read while the kept list read is in flight", 0, askedEarly)
        }
        assertEquals("no opening run is read while the kept list read is in flight", 0, askedEarly)
        /** The list of the folder, asked before the kept read ends. */
        val listDeferred = owner.listOf(FOLDER)
        gate.countDown()
        /** The kept list as pairs, once the one read ended. */
        var pairs: List<Pair<String, String>>? = runBlocking { listDeferred.await() }
        assertEquals("the kept list's rows", SONGS, pairs!!.size)
        states.between("the kept list is read")
        probeTime("restart list read")
        /** Rows of the kept list as the app installs them. */
        var rows: List<Track>? = rowsOfFileList(pairs!!, emptyMap(), FOLDER)
        probeTime("restart rows of file list")
        /** The scan that installs the first list. */
        var scanned: ListedScan = scanListing { onBatch -> rows!!.also { onBatch(it) } }
        probeTime("restart first scan")
        pairs = null
        rows = null
        scanned.answer = null
        scanned.library = null
        /** The installed packed list. */
        val listed: PackedTracks = scanned.controller.listedRows()!!.packedRows()!!
        // What:     `known.adopt(listed)` takes the list the app shows as its list in memory.
        // Why:      the opening's runs then match it and put their levels into its columns.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // known.adopt(listed);
        // ```
        known.adopt(listed)
        val shown: Long = states.settled("first list shown")
        // Through the opening's runs in four stretches, sampling the heap at each.
        native.awaitBlockedAt(200)
        probeTime("restart opening 200")
        states.between("the opening took 200 runs")
        for (runs in listOf(700, 1_200, 1_700)) {
            native.allow(runs)
            native.awaitBlockedAt(runs)
            states.between("the opening took $runs runs")
        }
        native.allow(SONGS)
        native.awaitDone()
        probeTime("restart opening all runs")
        // The folder counts as answered by a look, so its levels have a place.
        known.answered(FOLDER, emptyMap(), emptyList(), looked = true, failed = false, worked = false)
        val settled: Long = states.settled("levels known")
        val peak: Long = states.peak
        val peakBytes: Long = peak * SONGS
        val leftMb: Long = (PHONE_HEAP_BYTES - peakBytes) / (1024L * 1024L)
        println("restart from kept list: peak $peak bytes a song, settled $settled, first list $shown, $leftMb MB left")
        assertEquals("the list has every song", SONGS, listed.size)
        assertEquals("every other song's level came from the folder's file", 0.5f, known.trackOf(listed.uriAt(0))?.gain)
        assertTrue("a start held $peak bytes a song at once", peak <= PROVIDER_PEAK_CEILING)
        assertTrue("a start rested in $settled bytes a song", settled <= PROVIDER_RESTING_CEILING)
        assertTrue("a million at once is $peakBytes bytes, over the phone's heap", peakBytes < PHONE_HEAP_BYTES)
        scanned.search.close()
        native.close()
        directory.listFiles()?.forEach { file -> file.delete() }
    }

    /**
     * A rescan that finds one new song at a million: the walk keeps only its new row, the walk is compared with the
     * kept file piece by piece, and the installed list shares its blocks; then an unchanged walk after a restart
     * compares by streaming the file and writes nothing.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRescanThatFindsOneNewSongAtAMillionHoldsOneList() {
        probeTime("rescan start")
        /** Directory of this case's kept list file. */
        val directory = File(application.noBackupFilesDir, "rescan-heap-${System.nanoTime()}")
        directory.mkdirs()
        /** The real kept list files. */
        val inner = MusicFolderHeldListFiles(directory = directory, seal = { clear -> clear }, unseal = { sealed -> sealed })
        assertTrue("the kept list was written", inner.write(FOLDER, KeptRows(SONGS), sealed = false))
        probeTime("rescan list written")
        /** The lists, counting reads, writes and stamps. */
        val lists = CountingLists(inner)
        /** The list and the rescan's walk are counted from here. */
        val states = States("rescan from kept list", SONGS)
        /** Native folder that answers no opening. */
        val native = SilentNative()
        /** Known levels whose lists are taken up at once. */
        val known = MusicFolderKnownLevels(later = { action -> action() })
        /** The one owner of the folder. */
        val owner = makeOwner(native, known, lists)
        owner.follow { FOLDER }
        /** Kept list rows read by the start. */
        var pairs: List<Pair<String, String>>? = runBlocking { owner.listOf(FOLDER).await() }
        assertEquals("the kept list was read once", 1, lists.reads)
        assertEquals("the kept list's rows", SONGS, pairs!!.size)
        /** Rows of the kept list as the app installs them. */
        var rows: List<Track>? = rowsOfFileList(pairs!!, emptyMap(), FOLDER)
        probeTime("rescan rows of file list")
        /** The scan that installs the first list. */
        var scanned: ListedScan = scanListing { onBatch -> rows!!.also { onBatch(it) } }
        probeTime("rescan first scan")
        pairs = null
        rows = null
        scanned.answer = null
        scanned.library = null
        /** The installed packed list. */
        var listed: PackedTracks? = scanned.controller.listedRows()!!.packedRows()!!
        known.adopt(listed!!)
        known.answered(FOLDER, emptyMap(), emptyList(), looked = true, failed = false, worked = false)
        states.settled("first list shown")
        // The rescan walks the folder against the list in memory and adds one song.
        val found = FolderWalkList(unit = FOLDER, onBatch = null, listed = listed)
        runBlocking {
            for (at in 0 until listed!!.size) {
                /** Path of the row walked. */
                val path: String = listed!!.pathAt(at)
                /** Whether nothing was read of its facts yet. */
                val unread: Boolean = listed!!.isNotKnownYet(at)
                found.add(
                    uri = listed!!.uriAt(at),
                    displayPath = path,
                    sizeBytes = if (unread) sizeOf(at) else listed!!.sizeBytesAt(at),
                    modifiedMs = if (unread) millisOf(at) else listed!!.modifiedMsAt(at),
                    name = listed!!.nameAt(at),
                )
            }
            /** The one song the rescan found. */
            val newSong: Int = SONGS
            found.add(
                uriOf(newSong),
                pathOf(newSong),
                sizeOf(newSong),
                millisOf(newSong),
                pathOf(newSong).substringAfterLast('/'),
            )
        }
        /** The rescan's answer. */
        var walk: FolderWalkResult? = found.result(true)
        states.between("the rescan's walk is held")
        probeTime("rescan walk held")
        owner.offerWalk(FOLDER, walk!!) { FOLDER }
        probeTime("rescan walk offered")
        // Wait for the held work's comparison and write of the kept list.
        val barrier = (executors.last() as java.util.concurrent.ExecutorService).submit(Runnable { })
        barrier.get(WAIT_SECONDS, TimeUnit.SECONDS)
        assertEquals("the walk was compared with the list in memory, not the file", 0, lists.stamps)
        assertEquals("the walk differed and wrote the kept list once", 1, lists.writes)
        states.between("the walk is compared and held")
        /** Tracks of the rescan, kept until its scan is made. */
        var rescannedTracks: List<Track>? = walk!!.tracks
        walk = null
        scanned = scanListing(into = scanned) { onBatch -> rescannedTracks!!.also { onBatch(it) } }
        probeTime("rescan second scan")
        rescannedTracks = null
        scanned.answer = null
        scanned.library = null
        states.between("the rescan's list is built beside the old")
        /** The list the rescan installed. */
        val anew: PackedTracks = scanned.controller.listedRows()!!.packedRows()!!
        listed = null
        known.adopt(anew)
        val settled: Long = states.settled("rescanned")
        val peak: Long = states.peak
        val peakBytes: Long = peak * SONGS
        val leftMb: Long = (PHONE_HEAP_BYTES - peakBytes) / (1024L * 1024L)
        println("rescan from kept list: peak $peak bytes a song, settled $settled, $leftMb MB left")
        assertEquals("the rescan's list has one song more", SONGS + 1, anew.size)
        assertTrue("a rescan held $peak bytes a song at once", peak <= PROVIDER_PEAK_CEILING)
        assertTrue("a rescan rested in $settled bytes a song", settled <= PROVIDER_RESTING_CEILING)
        assertTrue("a million at once is $peakBytes bytes, over the phone's heap", peakBytes < PHONE_HEAP_BYTES)
        // A new start with the list already in memory: an unchanged walk compares by streaming the kept file.
        /** Known levels that already hold the rescanned list in memory. */
        val restartedKnown = MusicFolderKnownLevels(later = { action -> action() })
        restartedKnown.adopt(anew)
        /** Native folder that answers no opening. */
        val restartedNative = SilentNative()
        /** A fresh owner over the same kept file, with the list already in memory. */
        val restarted = makeOwner(restartedNative, restartedKnown, lists)
        restarted.follow { FOLDER }
        restartedKnown.answered(FOLDER, emptyMap(), emptyList(), looked = true, failed = false, worked = false)
        assertEquals("the list in memory answered, so the file was not read again", 1, lists.reads)
        // The same walk again, finding every song where it stood.
        /** The unchanged walk against the rescanned list. */
        val sameWalk = FolderWalkList(unit = FOLDER, onBatch = null, listed = anew)
        runBlocking {
            for (at in 0 until anew.size) {
                /** Path of the row walked. */
                val path: String = anew.pathAt(at)
                /** Whether nothing was read of its facts yet. */
                val unread: Boolean = anew.isNotKnownYet(at)
                sameWalk.add(
                    uri = anew.uriAt(at),
                    displayPath = path,
                    sizeBytes = if (unread) sizeOf(at) else anew.sizeBytesAt(at),
                    modifiedMs = if (unread) millisOf(at) else anew.modifiedMsAt(at),
                    name = anew.nameAt(at),
                )
            }
        }
        /** The unchanged walk's answer. */
        val unchanged: FolderWalkResult = sameWalk.result(true)
        /** Live heap before comparing the walk with the kept file. */
        val beforeCompare: Long = liveHeapBytes()
        restarted.offerWalk(FOLDER, unchanged) { FOLDER }
        /** Waits for the comparison on the held work. */
        val restartedBarrier = (executors.last() as java.util.concurrent.ExecutorService).submit(Runnable { })
        restartedBarrier.get(WAIT_SECONDS, TimeUnit.SECONDS)
        /** Bytes a song the comparison added, holding no second list. */
        val added: Long = (liveHeapBytes() - beforeCompare) / SONGS
        println("unchanged walk compared with the kept file: $added bytes a song added, stamps ${lists.stamps}")
        assertEquals("the unchanged walk was compared with the file's stamp", 1, lists.stamps)
        assertEquals("the unchanged walk wrote no kept list", 1, lists.writes)
        assertTrue("comparing with the file added $added bytes a song", added <= COMPARE_CEILING)
        restartedNative.close()
        scanned.search.close()
        native.close()
        directory.listFiles()?.forEach { file -> file.delete() }
    }

    /**
     * Builds and shows the part of a walk, with a controller and Search, before the whole list stands, and answers
     * weak references to what it made.
     */
    private fun showWalkParts(
        controller: PlayerController,
        search: SearchHost,
        known: MusicFolderKnownLevels,
    ): PastParts {
        /** The walk that found a part of the folder, in another set from the kept list's first song. */
        val walk = FolderWalkList(unit = FOLDER, onBatch = null)
        runBlocking {
            for (song in PART_FROM until PART_FROM + PART_SONGS) {
                /** Path of the walked song. */
                val path: String = pathOf(song)
                walk.add(uriOf(song), path, sizeOf(song), millisOf(song), path.substringAfterLast('/'))
            }
            walk.handOverRest()
        }
        /** Packed rows the walk found. */
        val part: PackedTracks = walk.result(true).tracks.packedRows()!!
        /** The part as the player readies a list to install. */
        val partBuilt: BuiltLibrary = buildLibrary(LibraryRows(part))
        controller.reconcileBuilt(partBuilt, feedSearch = false)
        /** Search's generation for the part. */
        val generation: Long = search.service.replaceLibrary(FoundPaths(part.rows, 0, part.size))
        assertTrue("the part was given to Search", generation > 0L)
        /** References that must be gone once the whole list stands. */
        return PastParts(
            rows = WeakReference(part.rows),
            columns = WeakReference(part.byAddress),
            built = WeakReference(partBuilt),
            pageItems = WeakReference(controller.uiState.pageItems),
        )
    }

    /**
     * A start where a walk's parts arrive first: the kept list, the folder's file and the walk stand at once, the
     * opening compares with the whole kept list, and nothing of the parts stays once the whole list stands.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aStartWithWalkPartsFirstHoldsOneListAndLetsThePartsGo() {
        probeTime("parts start")
        /** Directory of this case's kept list file. */
        val directory = File(application.noBackupFilesDir, "parts-first-${System.nanoTime()}")
        directory.mkdirs()
        /** First open of the kept file waits at [gate] while the walk's parts are shown. */
        val gate = CountDownLatch(1)
        /** Signalled once the kept read has started and waits at [gate]. */
        val readStarted = CountDownLatch(1)
        /** Whether the first open already waited. */
        val firstOpen = AtomicBoolean(true)
        /** The kept list files with the waiting first open. */
        val inner = MusicFolderHeldListFiles(
            directory = directory,
            seal = { clear -> clear },
            unseal = { sealed -> sealed },
            openInput = { file ->
                /** Stream over the real file. */
                val stream: InputStream = file.inputStream()
                if (firstOpen.compareAndSet(true, false)) {
                    readStarted.countDown()
                    gate.await(WAIT_SECONDS, TimeUnit.SECONDS)
                }
                stream
            },
        )
        assertTrue("the kept list was written", inner.write(FOLDER, KeptRows(SONGS), sealed = false))
        probeTime("parts list written")
        /** The kept list, the walk's part and the opening's runs are counted from here. */
        val states = States("parts first", SONGS)
        /** Native folder that hands out the opening's runs on demand. */
        val native = AnsweringNative()
        /** Known levels whose lists are taken up at once. */
        val known = MusicFolderKnownLevels(later = { action -> action() })
        /** The one owner of the folder. */
        val owner = makeOwner(native, known, inner)
        /** The player that shows the walk's parts and then the whole list. */
        val controller = PlayerController(FakeAudioEngine())
        /** Search, which receives the parts and then the whole list. */
        val search = SearchHost()
        controller.onListInstalled = { list -> known.adopt(list, whole = !controller.loadingList) }
        owner.follow { FOLDER }
        assertTrue("the kept read started", readStarted.await(WAIT_SECONDS, TimeUnit.SECONDS))
        /** What the walk showed before the whole list stood, held weakly. */
        val past: PastParts = showWalkParts(controller, search, known)
        /** Bytes a song with the walk's parts shown and the kept list still not read. */
        val shownPart: Long = states.between("the walk's parts are shown and the kept list waits")
        gate.countDown()
        /** The kept list's pairs, once the one read ended. */
        var pairs: List<Pair<String, String>>? = runBlocking { owner.listOf(FOLDER).await() }
        assertEquals("the kept list's rows", SONGS, pairs!!.size)
        /** Rows of the kept list, which the folder's file is compared with. */
        val wholeRows: PackedTracks = rowsOfFileList(pairs!!, emptyMap(), FOLDER).packedRows()!!
        probeTime("parts rows of file list")
        pairs = null
        /** Runs the opening takes between two samples of the heap. */
        val halfway: Int = keptListRunCount(SONGS) / 2
        native.opens(SONGS, ::pathOf, ::sizeOf, ::millisOf) { run ->
            if (run == halfway) {
                states.between("the folder's file is half read beside the walk's parts")
            }
        }
        states.between("the folder's file is read beside the walk's parts")
        probeTime("parts opening runs done")
        /** The whole list, ready to install. */
        val wholeBuilt: BuiltLibrary = buildLibrary(LibraryRows(wholeRows))
        probeTime("parts whole built")
        controller.openBuilt(wholeBuilt, feedSearch = false)
        search.service.replaceLibrary(SideBySidePathsAndAddresses(wholeBuilt.displayPaths, wholeBuilt.uris))
        // The screen writes state after the swap, which lets the snapshot of the parts go.
        for (mode in listOf(PlaybackMode.SHUFFLE_ALL, PlaybackMode.IN_ORDER, PlaybackMode.SHUFFLE_ALL)) {
            controller.setPlaybackMode(mode)
            Snapshot.sendApplyNotifications()
        }
        val settled: Long = states.settled("the whole list stands")
        /** Most bytes a song seen at any state or in between. */
        val peak: Long = states.peak
        /** Bytes a million at that peak is. */
        val peakBytes: Long = peak * SONGS
        /** Bytes left of the phone's heap at that peak. */
        val leftMb: Long = (PHONE_HEAP_BYTES - peakBytes) / (1024L * 1024L)
        println("parts first: part shown $shownPart, peak $peak bytes a song, settled $settled, $leftMb MB left")
        assertEquals("the list has every song", SONGS, controller.urisSnapshot().size)
        assertEquals("the folder's file level stands in the whole list", 0.5f, known.trackOf(wholeRows.uriAt(0))?.gain)
        assertSame("the whole list is the one the app holds", wholeRows, known.listHeldWhole())
        assertEquals("Search holds the whole list", SONGS, search.service.trackCount)
        assertTrue("a start with parts first held $peak bytes a song at once", peak <= PROVIDER_PEAK_CEILING)
        assertTrue("a start with parts first rested in $settled bytes a song", settled <= PROVIDER_RESTING_CEILING)
        assertTrue("a million at once is $peakBytes bytes, over the phone's heap", peakBytes < PHONE_HEAP_BYTES)
        // Force a collection, then check that nothing of the walk's part is still held anywhere.
        liveHeapBytes()
        assertNull("the rows of the walk's part stay in memory", past.rows.get())
        assertNull("the columns of the walk's part stay in memory", past.columns.get())
        assertNull("the list built from the walk's part stays in memory", past.built.get())
        assertNull("the pages of the walk's part stay in memory", past.pageItems.get())
        search.close()
        native.release(1L)
        directory.listFiles()?.forEach { file -> file.delete() }
    }
}

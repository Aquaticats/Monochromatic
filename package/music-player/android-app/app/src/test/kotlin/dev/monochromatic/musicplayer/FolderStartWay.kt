// What stands in for Rust and for the folder's walk in the tests of the heap a start holds, and the counting of it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.net.Uri
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.SweepLedger
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicInteger
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertTrue

/** Classes printed for each state. */
private const val CLASSES_PRINTED: Int = 8

/** Probe time the test process started, in nanoseconds. */
private val PROBE_START: Long = System.nanoTime()

/** Prints a probe timestamp for a phase of a heap test. */
internal fun probeTime(what: String) {
    println("PROBE $what at ms=${(System.nanoTime() - PROBE_START) / 1_000_000L}")
}

/** How long the owner may take over one answer before the test gives up. */
private const val ASKED_WAIT_NANOS: Long = 120_000_000_000L

/** Rows Rust puts into one answer of the kept list: `OPENED_ROWS_AT_ONCE` of its events file. */
internal const val RUST_ROWS_AT_ONCE: Int = 512

/** Answers the kept list of [songs] songs arrives in. */
internal fun keptListRunCount(songs: Int): Int = (songs + RUST_ROWS_AT_ONCE - 1) / RUST_ROWS_AT_ONCE

/** Size the kept list and the walk give [song]. */
internal fun keptSizeOf(song: Int): Long = 1_000L + song

/** Time the kept list and the walk give [song], in milliseconds. */
internal fun keptMillisOf(song: Int): Long = 1_700_000_000_000L + song

/** Run number [run] of the kept list as the folder's file of [songs] songs opens it: every other song measured. */
internal fun keptListRun(
    run: Int,
    songs: Int,
    pathOf: (Int) -> String,
    sizeOf: (Int) -> Long = ::keptSizeOf,
    millisOf: (Int) -> Long = ::keptMillisOf,
): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        val from: Int = run * RUST_ROWS_AT_ONCE
        val rows: Int = minOf(RUST_ROWS_AT_ONCE, songs - from)
        event.kind = 1
        event.paths = Array(rows) { row -> pathOf(from + row) }
        event.sizes = LongArray(rows) { row -> sizeOf(from + row) }
        event.timesNanos = LongArray(rows) { row -> millisOf(from + row) * 1_000_000L }
        event.gains = FloatArray(rows) { row -> if ((from + row) % 2 == 0) 0.5f else Float.NaN }
        event.durations = DoubleArray(rows) { row -> if ((from + row) % 2 == 0) 60.0 else Double.NaN }
        event.kinds = ByteArray(rows) { 2 }
        event.peaks = FloatArray(rows) { Float.NaN }
        event.moreFollows = from + rows < songs
    }

/** The answer that ends a look. */
internal fun lookedAnswer(): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        event.kind = 2
        event.looked = true
    }

/** An owner whose library is [native]'s, running its control work at once. */
internal fun heapTestOwner(
    application: Application,
    native: AnsweringNative,
    known: MusicFolderKnownLevels,
    states: States,
    heldLists: MusicFolderHeldLists,
): MusicFolderOwner = MusicFolderOwner(
    facadeFor = { folder -> MusicFolderCacheFacade(application, Uri.parse(folder), native) },
    gains = object : MusicFolderGains {
        private var told = false

        override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
            if (!told) {
                told = true
                states.between("the kept list's levels are handed on")
            }
        }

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
)

/**
 * The walk of the folder as the app makes it over the list it holds: the folder is as the kept list says, so a row
 * nothing was read of yet gets the size and time the file holds.
 */
internal fun walkOver(listed: PackedTracks, tree: Uri): FolderWalkResult {
    val found = FolderWalkList(unit = tree.toString(), onBatch = null, listed = listed)
    runBlocking {
        for (at in 0 until listed.size) {
            val path: String = listed.pathAt(at)
            val unread: Boolean = listed.isNotKnownYet(at)
            found.add(
                listed.uriAt(at),
                path,
                if (unread) keptSizeOf(at) else listed.sizeBytesAt(at),
                if (unread) keptMillisOf(at) else listed.modifiedMsAt(at),
                path.substringAfterLast('/'),
            )
        }
    }
    return found.result(true)
}

/**
 * Runs a measuring up to its first song, calling [atListed] while the run's own listing of the index is in hand and
 * [atFirst] at the first song.
 */
internal fun measureTheFirst(
    application: Application,
    known: MusicFolderKnownLevels,
    atListed: () -> Unit = {},
    atFirst: () -> Unit,
) {
    var stop = false
    var reached = false
    val run = BackgroundSweepRun(
        context = application,
        stopped = { stop },
        markOf = { _, _ -> MediaStoreMark(version = "v", generation = 1L) },
        listIndex = { context, root, held -> FolderIndexSource.query(context, root, held).also { atListed() } },
        readLedger = { SweepLedgerRead.Loaded(ledger = SweepLedger.EMPTY) },
        writeLedger = { _, _ -> },
        placeOfFolder = { _, _ -> MusicFolderPlace.FILE },
        measuredInFolder = { _, uri -> known.measuredWhole(uri) },
        heldList = { _ -> known.listHeld() },
        showFiles = { _, _, _, _ -> },
        flushFolder = { _ -> },
        registerViews = { _, _ -> },
        exactPeaks = { _, _, _ -> emptySet() },
        measure = { _, _, _ ->
            if (!reached) {
                reached = true
                atFirst()
                stop = true
            }
            SweepOutcome.SKIPPED
        },
        viewLookupsDone = { _, _ -> },
        reportFailures = { _, _ -> },
        needCache = {},
        accessTaken = { _ -> false },
        withdrawNotice = { _ -> },
    )
    runBlocking { run.run() }
    assertTrue("the measuring reached its first song", reached)
}

/** The library's live bytes at each state of a start, over what was live before it. */
internal class States(private val way: String, private val songs: Int) {
    private val emptySnapshot: Pair<Long, Map<String, Long>> = liveHeapSnapshot()
    private val empty: Long = emptySnapshot.first
    private val emptyClasses: Map<String, Long> = emptySnapshot.second

    /** Most bytes a song seen at any state or in between. */
    var peak: Long = 0L
        private set

    /** Bytes a song of the last [settled] or [between]. */
    private fun now(name: String): Long {
        val snapshot: Pair<Long, Map<String, Long>> = liveHeapSnapshot()
        val held: Long = (snapshot.first - empty) / songs
        val classes: String = snapshot.second
            .map { (type, bytes) -> type to (bytes - (emptyClasses[type] ?: 0L)) / songs }
            .filter { (_, bytes) -> bytes > 0L }
            .sortedByDescending { (_, bytes) -> bytes }
            .take(CLASSES_PRINTED)
            .joinToString { (type, bytes) -> "$type $bytes" }
        println("$way, $name: $held bytes a song ($classes)")
        peak = maxOf(peak, held)
        return held
    }

    /** A state the app rests in. */
    fun settled(name: String): Long = now(name)

    /** A moment between two states. */
    fun between(name: String): Long = now("between, $name")
}

/** Rust's side of the folder's cache: hands out the answers a test pushes. */
internal class AnsweringNative(private val beforeAdding: () -> Unit = {}) : MusicFolderNativeCalls {
    private val answers = LinkedBlockingQueue<() -> MusicFolderEventResult?>()
    private val asked = AtomicInteger()
    private var pushed = 0

    /** Hands [answer] to the owner and waits until the owner is done with it. */
    fun answer(answer: () -> MusicFolderEventResult?) {
        answers.put(answer)
        pushed += 1
        awaitAsked(pushed + 1)
    }

    private fun awaitAsked(times: Int) {
        val deadline: Long = System.nanoTime() + ASKED_WAIT_NANOS
        while (asked.get() < times) {
            check(System.nanoTime() < deadline) { "the owner stopped asking for answers" }
            Thread.sleep(1L)
        }
    }

    /**
     * Hands the kept list of [songs] songs to the owner as Rust does, one run of rows to an answer, and calls
     * [afterRun] with the number of each run once the owner is done with it.
     */
    fun opens(
        songs: Int,
        pathOf: (Int) -> String,
        sizeOf: (Int) -> Long = ::keptSizeOf,
        millisOf: (Int) -> Long = ::keptMillisOf,
        afterRun: (Int) -> Unit = {},
    ) {
        for (run in 0 until keptListRunCount(songs)) {
            answer { keptListRun(run, songs, pathOf, sizeOf, millisOf) }
            afterRun(run)
        }
    }

    override fun create(store: MusicFolderCache): Long = 1L

    override fun release(handle: Long) {
        answers.put { null }
    }

    override fun nextEvent(handle: Long): MusicFolderEventResult? {
        asked.incrementAndGet()
        return answers.take()()
    }

    override fun newLookFiles(): Long = 1L

    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean {
        beforeAdding()
        return true
    }

    override fun look(handle: Long, files: Long, ended: Boolean) = Unit

    override fun dropLookFiles(files: Long) = Unit

    override fun flush(handle: Long) = Unit

    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) = Unit

    override fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long) = Unit
}

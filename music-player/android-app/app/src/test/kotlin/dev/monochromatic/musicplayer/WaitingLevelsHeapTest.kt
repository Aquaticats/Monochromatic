// How many levels wait in Java memory while many songs are measured, when the folder's file is slow to accept a write.
// The shared core asks for a write once more levels wait than its limit; this case keeps the old time rule out of the
// way with a million-song file size and a clock that never advances, so only the count makes a write due.

// What:     `package` places this case beside the app's own classes.
// Why:      it reads their internal maps, file and owner types.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `DocumentsContract` builds the tree and document addresses of a phone's own storage.
// Why:      the waiting levels carry the same kind of address the Android app holds.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
// What:     `ApplicationProvider` hands out the Robolectric application.
// Why:      the folder measuring needs a context and a remembered folder.
//
// In TS you'd write (pseudocode):
// ```ts
// // the test harness provides the app
// ```
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.util.ArrayList
import java.util.concurrent.LinkedBlockingQueue
import java.util.concurrent.atomic.AtomicInteger
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/**
 * Levels this stand-in file lets wait before it writes.
 * The app's shared core in `truepeak-core` decides this with `WRITE_AFTER_WAITING_LEVELS` (32,768);
 * this file counts its own levels so the heap case can test the owner's release of what was written.
 */
private const val WRITE_AFTER_LEVELS: Int = 32_768

/** Writes the measured library makes at the count limit. */
private const val WRITES: Int = 3

/** Songs in the measured library: [WRITES] count-triggered writes at the shared limit. */
private const val SONGS: Int = WRITES * (WRITE_AFTER_LEVELS + 1)

/** Levels measured first, below the shared limit, to count what one waiting level holds. */
private const val SAMPLE_LEVELS: Int = 16_000

/** Songs measured between looks at the heap: a small overshoot past one write. */
private const val CHUNK: Int = 2_048

/** Rows one write answer may carry, as the native side cuts long answers. */
private const val ANSWER_ROWS: Int = 512

/** Bytes one waiting level held in the two maps on 2026-12-25 (378, then 368), with room for another JVM. */
private const val MOST_BYTES_A_WAITING_LEVEL: Long = 400L

/** Milliseconds the stand-in file takes to answer the first run of a write, so its answer comes late. */
private const val ANSWER_LATE_MS: Long = 20L

/** Gains and lengths the invented measuring hands out. */
private const val MEASURED_GAIN: Float = 0.5f
private const val MEASURED_PEAK: Float = 0.9f
private const val MEASURED_SECONDS: Double = 180.0
private const val MEASURED_KIND: Byte = 2

/** Storage unit of the packed list. */
private const val UNIT: String = "unit:invented"

/** How long a wait for the folder or a write may take, in milliseconds. */
private const val WAIT_MS: Long = 120_000L

/** The chosen folder of the case. */
private val TREE: Uri =
    DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, "primary:Music")

/** The chosen folder as the owner names it. */
private val FOLDER: String = TREE.toString()

/** Path below the folder of song [song], shaped as an artist, an album and a title. */
private fun pathOf(song: Int): String {
    /** Path being built without a format string's temporary objects. */
    val path = StringBuilder("Artist ")
    appendPadded(path, song / 120, 4)
    path.append("/Album ")
    appendPadded(path, song / 12 % 10, 2)
    path.append('/')
    appendPadded(path, song % 12 + 1, 2)
    path.append(" - A Track Title ")
    appendPadded(path, song, 7)
    path.append(".flac")
    return path.toString()
}

/** Address of song [song], built as the phone's storage provider builds track addresses. */
private fun uriOf(path: String): String =
    DocumentsContract.buildDocumentUriUsingTree(TREE, "primary:Music/$path").toString()

/** Size the walk and the measuring give song [song]. */
private fun sizeOf(song: Int): Long = 1_000L + song

/** Time the walk gives song [song], in milliseconds. */
private fun modifiedOf(song: Int): Long = 1_700_000_000_000L + song

/** One answer, how long the stand-in file takes before handing it over, and its tracks' addresses. */
private class LateAnswer(
    val answer: MusicFolderAnswer?,
    val delayMs: Long,
    val uris: List<String>? = null,
)

/**
 * A folder's file that keeps counters only, never the levels themselves, and writes after [WRITE_AFTER_LEVELS]
 * levels wait. It hands the answer back in runs of [ANSWER_ROWS] rows like the native side does, late by
 * [ANSWER_LATE_MS] on a write.
 */
private class FilingFolder(private val folder: String) : MusicFolderFacade {
    /** Answers waiting for the owner's answer thread; a null answer ends it. */
    private val answers: LinkedBlockingQueue<LateAnswer> = LinkedBlockingQueue()

    /** Levels waiting for the next write. */
    private var waitingLevels: Int = 0

    /** Levels already put into the file by writes. */
    private var writtenLevels: Int = 0

    /** Writes the fake file has accepted and queued an answer for. */
    val writesQueued: AtomicInteger = AtomicInteger(0)

    /** Addresses of the levels measured since the last write, in song order. */
    private val pendingUris: MutableList<String> = ArrayList()

    /** Addresses of the answer run the owner is processing now, by path. */
    private var runUris: Map<String, String> = emptyMap()

    override fun start() {
        answers.put(LateAnswer(MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList()), 0L))
    }

    override fun nextEvent(): MusicFolderAnswer? {
        /** The answer the file hands over now, after its delay. */
        val next: LateAnswer = answers.take()
        if (next.delayMs > 0L) {
            Thread.sleep(next.delayMs)
        }
        /** Answer being handed over. */
        val answer: MusicFolderAnswer? = next.answer
        /** Addresses the answer carries, when they are known. */
        val uris: List<String>? = next.uris
        if (answer is MusicFolderAnswer.Written && uris != null) {
            /** Addresses of this run's paths. */
            val byPath = HashMap<String, String>(answer.paths.size * 2)
            for (at in answer.paths.indices) {
                byPath[answer.paths[at]] = uris[at]
            }
            runUris = byPath
        } else {
            runUris = emptyMap()
        }
        return answer
    }

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String = runUris[path] ?: uriOf(path)

    override fun recordMeasured(level: MusicFolderMeasuredLevel) {
        pendingUris.add(level.trackUri)
        /** Levels waiting if this one joins them. */
        val next: Int = waitingLevels + 1
        if (next <= WRITE_AFTER_LEVELS) {
            waitingLevels = next
            return
        }
        /** First song of this write. */
        val from: Int = writtenLevels
        /** Songs this write puts into the file. */
        val total: Int = next
        writtenLevels += total
        waitingLevels = 0
        /** First row of the next answer run. */
        var offset = 0
        while (offset < total) {
            /** Rows of this run. */
            val rows: Int = minOf(ANSWER_ROWS, total - offset)
            /** Paths of this run. */
            val paths: List<String> = List(rows) { at -> pathOf(from + offset + at) }
            /** Levels of this run. */
            val levels: List<MusicFolderLevel> = List(rows) { at ->
                MusicFolderLevel(path = paths[at], gain = MEASURED_GAIN, kind = MEASURED_KIND, peak = MEASURED_PEAK)
            }
            /** Addresses of this run's rows. */
            val uris: List<String> = ArrayList(pendingUris.subList(offset, offset + rows))
            /** How long this run waits before the answer arrives; a write's first run is late. */
            val delayMs: Long = if (offset == 0) ANSWER_LATE_MS else 0L
            answers.put(
                LateAnswer(
                    MusicFolderAnswer.Written(
                        levels = levels,
                        noLongerCounting = emptyList(),
                        recordsWritten = total,
                        failure = null,
                        looked = false,
                        kept = emptyList(),
                        seconds = emptyMap(),
                        paths = paths,
                        last = offset + rows >= total,
                    ),
                    delayMs,
                    uris,
                ),
            )
            offset += rows
        }
        pendingUris.clear()
        writesQueued.incrementAndGet()
    }

    override fun close() {
        answers.put(LateAnswer(null, 0L))
    }
}

/** The heap waiting levels take while many songs are measured against a file that answers slowly. */
@RunWith(RobolectricTestRunner::class)
class WaitingLevelsHeapTest {
    private val application = ApplicationProvider.getApplicationContext<android.app.Application>()

    /** The folder's file stand-in. */
    private val file = FilingFolder(FOLDER)

    /** The writes that reached the owner. */
    private val writesWorked: AtomicInteger = AtomicInteger(0)

    /** What the process knows about the folder's file. */
    private val known = MusicFolderKnownLevels { action -> action() }

    /** The process's owner of the folder, with the real release of written levels wired in. */
    private val owner: MusicFolderOwner = MusicFolderOwner(
        facadeFor = { _ -> file },
        gains = object : MusicFolderGains {
            override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

            override fun forget(uris: List<String>) = Unit
        },
        writes = object : MusicFolderWrites {
            override fun switched(folder: String?) = Unit

            override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

            override fun worked(folder: String) {
                writesWorked.incrementAndGet()
            }
        },
        control = { task -> task.run() },
        known = known,
        wrote = MusicFolderMeasuring::written,
    )

    /** Sets the remembered folder and the measuring stubs. */
    @Before
    fun chooseTheFolder() {
        LibraryRoot.save(application, TREE)
        application.contentResolver.takePersistableUriPermission(TREE, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        MusicFolderProcessOwner.replaceForTests(owner)
        MusicFolderMeasuring.resetForTests()
        MusicFolderMeasuring.stampOf = { _, uri ->
            /** Song number in this case's addresses. */
            val song: Int = songOf(uri.toString())
            FileStamp(name = "Track.flac", sizeBytes = sizeOf(song), modifiedMs = modifiedOf(song))
        }
        MusicFolderMeasuring.measureFile = { _, _, _, _ ->
            doubleArrayOf(MEASURED_GAIN.toDouble(), MEASURED_KIND.toDouble(), MEASURED_PEAK.toDouble(), MEASURED_SECONDS)
        }
        MusicFolderMeasuring.keepPrivately = { _, _, _ -> }
        known.changed = { _ -> }
        known.switched(FOLDER)
    }

    /** Lets go of the folder, the owner and the measuring stubs. */
    @After
    fun putBack() {
        owner.follow { null }
        MusicFolderProcessOwner.replaceForTests(null)
        MusicFolderMeasuring.resetForTests()
        LibraryRoot.clear(application)
    }

    /** Song number of a track address made by [uriOf]. */
    private fun songOf(uri: String): Int {
        /** Text after the last separator of its display path. */
        val name: String = Uri.decode(uri).substringAfterLast('/')
        /** The number in the title. */
        val number: String = name.substringBefore(".flac").substringAfterLast(' ')
        return number.toInt()
    }

    /** Builds the app's packed list of [SONGS] invented songs. */
    private fun packedList(): PackedTracks {
        /** The list being packed. */
        val builder = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            /** Song path. */
            val path: String = pathOf(song)
            builder.add(
                uri = uriOf(path),
                displayPath = path,
                sizeBytes = sizeOf(song),
                modifiedMs = modifiedOf(song),
                name = path.substringAfterLast('/'),
                unit = UNIT,
            )
        }
        return builder.snapshot()
    }

    /** Waits until [what] holds, or fails after [WAIT_MS]. */
    private fun await(what: String, holds: () -> Boolean) {
        /** Deadline on this computer's monotonic clock. */
        val deadline: Long = System.nanoTime() + WAIT_MS * 1_000_000L
        while (!holds()) {
            assertTrue("timed out waiting for $what", System.nanoTime() < deadline)
            Thread.sleep(1L)
        }
    }

    /** Writes one song's level through the app's measuring, adding it to both waiting maps. */
    private fun measure(song: Int) {
        MusicFolderMeasuring.measure(application, FOLDER, Uri.parse(uriOf(pathOf(song))), full = true)
    }

    /** More than one write's worth of waiting levels stays bounded, and the levels are let go once written. */
    @Test(timeout = 600_000L)
    fun manyMeasuredSongsWithASlowFileKeepOnlyTheLimitsLevelsWaiting() {
        /** The list the app holds, whose columns hold levels once the file answers. */
        val list: PackedTracks = packedList()
        owner.follow { FOLDER }
        await("the folder's opening") { known.wasRead(FOLDER) }
        known.adopt(list)
        /** Heap with the list held and nothing waiting. */
        val empty: Long = liveHeapBytes()

        // Below the shared limit no write is due: the old time rule is the only other one and cannot fire here.
        for (song in 0 until SAMPLE_LEVELS) {
            measure(song)
        }
        /** Heap with [SAMPLE_LEVELS] waiting levels. */
        val waiting: Long = liveHeapBytes()
        /** Bytes one waiting level held in those two maps and its address text. */
        val bytesALevel: Long = (waiting - empty) / SAMPLE_LEVELS
        assertEquals("no write was due below the limit", 0, file.writesQueued.get())
        assertTrue(
            "one waiting level took $bytesALevel bytes (378 then 368 measured, ceiling $MOST_BYTES_A_WAITING_LEVEL)",
            bytesALevel <= MOST_BYTES_A_WAITING_LEVEL,
        )

        /** Most bytes over [empty] seen while measuring. */
        var peak: Long = waiting - empty
        /** Writes queued at the last look at the heap. */
        var writesSeen: Int = 0
        /** First song of the next chunk. */
        var from: Int = SAMPLE_LEVELS
        while (from < SONGS) {
            /** Position after this chunk. */
            val to: Int = minOf(from + CHUNK, SONGS)
            for (song in from until to) {
                measure(song)
            }
            /** Writes queued so far. */
            val queued: Int = file.writesQueued.get()
            // What:     a look at the heap after a write is queued and after the last song.
            // Why:      the most levels waiting stand just after a write's count limit is passed, while its answer is
            //           still late, and without the count rule all of them stand after the last song.
            if (queued > writesSeen || to == SONGS) {
                writesSeen = queued
                peak = maxOf(peak, liveHeapBytes() - empty)
            }
            await("the writes queued so far") { writesWorked.get() >= file.writesQueued.get() }
            from = to
        }
        /** Heap once every waiting level was written and its answer applied. */
        val after: Long = liveHeapBytes()
        println(
            "waiting levels: $bytesALevel bytes each, sample=${waiting - empty}, peak=$peak, after=${after - empty}, writes=${file.writesQueued.get()}",
        )
        // Four times one sample allows the limit plus a chunk, the late answer and the maps' spare tables; without
        // the count mend every one of the [SONGS] levels would wait, over eight times the sample, and none is written.
        assertTrue("${SONGS} songs waited $peak bytes beside the ${waiting - empty} sample", peak <= 4L * (waiting - empty))
        assertTrue(
            "the written levels stayed in memory: after $after, empty $empty, sample ${waiting - empty}",
            after - empty <= 4L * (waiting - empty),
        )
        assertEquals("$WRITES writes of the count limit", WRITES, file.writesQueued.get())
    }
}

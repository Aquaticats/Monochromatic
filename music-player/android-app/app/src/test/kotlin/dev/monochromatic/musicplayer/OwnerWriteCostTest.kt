// What the owner's side of one facts write does in Kotlin:
// applies runs of 512 written rows through MusicFolderOwner.applyWritten, MusicFolderKnownLevels.answered and
// MusicFolderMeasuring.written, and counts the work at two sizes of waiting levels.

// What:     `package` places this case beside the app's own classes.
// Why:      it reads their internal lists, known levels and owner.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.content.Intent
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.FolderWalkResult
import java.util.ArrayDeque
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Waiting levels whose owner write is counted: the second four times the first. */
private val COST_LEVELS: List<Int> = listOf(16_384, 65_536)

/** Rows one MusicFolderAnswer.Written run carries, as the native side cuts long answers. */
private const val COST_ANSWER_ROWS: Int = 512

/** How long one write's answers may take before the case fails, in seconds. */
private const val COST_WAIT_SECONDS: Long = 120L

/** Runs kept for the quickest time; counts are the same in each run. */
private const val COST_RUNS: Int = 3

/** Gains and lengths the invented measuring hands out. */
private const val COST_GAIN: Float = 0.5f
private const val COST_PEAK: Float = 0.9f
private const val COST_SECONDS: Double = 180.0
private const val COST_KIND: Byte = 2

/** The chosen folder of the case. */
private val COST_TREE: Uri =
    DocumentsContract.buildTreeDocumentUri(EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY, "primary:Music")

/** The chosen folder as the owner names it. */
private val COST_FOLDER: String = COST_TREE.toString()

/** Path of song [song] below the folder, in path order and of the shape a phone lists. */
private fun costPathOf(song: Int): String =
    "Artist %04d/Album %02d/%02d - A Track Title %07d.flac".format(song / 120, song / 12 % 10, song % 12 + 1, song)

/** Address of song [song], built as the phone's storage provider builds track addresses. */
private fun costUriOf(path: String): String =
    DocumentsContract.buildDocumentUriUsingTree(COST_TREE, "primary:Music/$path").toString()

/** Answers queued before the write; the gate releases them to the owner's thread. */
private class CostFacade(
    private val folder: String,
    private val answers: ArrayDeque<MusicFolderAnswer>,
    /** How many times the owner asked this facade for a track's address. */
    val trackUriCalls: AtomicInteger = AtomicInteger(0),
) : MusicFolderFacade {
    /** Returned once the owner has read the folder and the case has filled its waiting levels. */
    val gate: CountDownLatch = CountDownLatch(1)

    /** Whether the opening answer was handed out. */
    private var opened: Boolean = false

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? {
        if (!opened) {
            opened = true
            return MusicFolderAnswer.Opened(paths = emptyList(), levels = emptyList())
        }
        gate.await()
        return synchronized(answers) { answers.pollFirst() }
    }

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String {
        trackUriCalls.incrementAndGet()
        return costUriOf(path)
    }

    override fun recordMeasured(level: MusicFolderMeasuredLevel) = Unit

    override fun close() = gate.countDown()
}

/** What one owner write cost: time, address lookups and changed rows it reported. */
private data class OwnerCost(val millis: Long, val trackUriCalls: Int, val changedRows: Int)

/** Counts the owner's side of a write of many waiting levels in runs of 512 rows. */
@RunWith(RobolectricTestRunner::class)
class OwnerWriteCostTest {
    /** The application of the Robolectric test. */
    private val application: Application = ApplicationProvider.getApplicationContext()

    /** Builds the list whose columns hold the written levels once the answer applies. */
    private fun packedList(levels: Int): PackedTracks {
        /** The list being packed. */
        val builder = PackedTracksBuilder()
        for (song in 0 until levels) {
            /** Song path. */
            val path: String = costPathOf(song)
            builder.add(
                uri = costUriOf(path),
                displayPath = path,
                sizeBytes = 1_000L + song,
                modifiedMs = 1_700_000_000_000L + song,
                name = path.substringAfterLast('/'),
                unit = "unit:invented",
            )
        }
        return builder.snapshot()
    }

    /** Builds the answer runs of one write of [levels] rows. */
    private fun answersFor(levels: Int): ArrayDeque<MusicFolderAnswer> {
        /** The runs of rows from the first to the last. */
        val answers = ArrayDeque<MusicFolderAnswer>()
        var offset = 0
        while (offset < levels) {
            /** Rows of this run. */
            val rows: Int = minOf(COST_ANSWER_ROWS, levels - offset)
            /** Paths of this run. */
            val paths: List<String> = List(rows) { at -> costPathOf(offset + at) }
            /** Levels of this run. */
            val levelsInRun: List<MusicFolderLevel> = List(rows) { at ->
                MusicFolderLevel(path = paths[at], gain = COST_GAIN, kind = COST_KIND, peak = COST_PEAK)
            }
            answers.addLast(
                MusicFolderAnswer.Written(
                    levels = levelsInRun,
                    noLongerCounting = emptyList(),
                    recordsWritten = levels,
                    failure = null,
                    looked = false,
                    kept = emptyList(),
                    seconds = emptyMap(),
                    paths = paths,
                    last = offset + rows >= levels,
                ),
            )
            offset += rows
        }
        return answers
    }

    /** Runs one write of [levels] waiting levels and returns its time, address lookups and changed rows. */
    private fun writeCost(levels: Int): OwnerCost {
        LibraryRoot.save(application, COST_TREE)
        application.contentResolver.takePersistableUriPermission(COST_TREE, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        /** Levels known in the app's list and maps. */
        val known = MusicFolderKnownLevels { action -> action() }
        /** Rows the answers reported as changed. */
        var changedRows = 0
        known.changed = { uris -> changedRows += uris.size }
        /** The stand-in folder's answers. */
        val facade = CostFacade(COST_FOLDER, answersFor(levels))
        /** Signalled by the owner when the last answer run applied. */
        val worked = CountDownLatch(1)
        /** The owner with the real release wired in. */
        val owner = MusicFolderOwner(
            facadeFor = { _ -> facade },
            gains = object : MusicFolderGains {
                override fun set(levels: List<Pair<String, MusicFolderLevel>>) = Unit

                override fun forget(uris: List<String>) = Unit
            },
            writes = object : MusicFolderWrites {
                override fun switched(folder: String?) = Unit

                override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

                override fun worked(folder: String) {
                    worked.countDown()
                }
            },
            control = { task -> task.run() },
            known = known,
            wrote = MusicFolderMeasuring::written,
        )
        MusicFolderProcessOwner.replaceForTests(owner)
        MusicFolderMeasuring.resetForTests()
        MusicFolderMeasuring.stampOf = { _, uri ->
            /** Song number in the address. */
            val name: String = Uri.decode(uri.toString()).substringAfterLast('/')
            /** Song number parsed from the title. */
            val song: Int = name.substringBefore(".flac").substringAfterLast(' ').toInt()
            FileStamp(name = "Track.flac", sizeBytes = 1_000L + song, modifiedMs = 1_700_000_000_000L + song)
        }
        MusicFolderMeasuring.measureFile = { _, _, _, _ ->
            doubleArrayOf(COST_GAIN.toDouble(), COST_KIND.toDouble(), COST_PEAK.toDouble(), COST_SECONDS)
        }
        MusicFolderMeasuring.keepPrivately = { _, _, _ -> }
        try {
            owner.follow { COST_FOLDER }
            /** Deadline for the opening answer. */
            val deadline: Long = System.nanoTime() + TimeUnit.SECONDS.toNanos(30L)
            while (!known.wasRead(COST_FOLDER)) {
                assertTrue("timed out opening the folder", System.nanoTime() < deadline)
                Thread.sleep(1L)
            }
            /** The list whose columns hold the levels. */
            val list: PackedTracks = packedList(levels)
            known.adopt(list)
            for (song in 0 until levels) {
                MusicFolderMeasuring.measure(
                    application,
                    COST_FOLDER,
                    Uri.parse(costUriOf(costPathOf(song))),
                    full = true,
                )
            }
            /** When the first answer run was handed to the owner's thread. */
            val began: Long = System.nanoTime()
            facade.gate.countDown()
            assertTrue("the write answer did not end", worked.await(COST_WAIT_SECONDS, TimeUnit.SECONDS))
            /** Milliseconds from the first answer run to the last applied run. */
            val millis: Long = (System.nanoTime() - began) / 1_000_000L
            assertEquals("every written level was let go", 0, MusicFolderMeasuring.stillToWrite(application, COST_FOLDER, emptySet()).size)
            return OwnerCost(millis, facade.trackUriCalls.get(), changedRows)
        } finally {
            owner.follow { null }
            MusicFolderProcessOwner.replaceForTests(null)
            MusicFolderMeasuring.resetForTests()
            LibraryRoot.clear(application)
        }
    }

    /** Keeps the quickest of [COST_RUNS] runs; the counts of each run agree. */
    private fun bestCost(levels: Int): OwnerCost {
        /** The costs seen. */
        val seen: MutableList<OwnerCost> = mutableListOf()
        repeat(COST_RUNS) {
            seen.add(writeCost(levels))
        }
        for (cost in seen) {
            println("owner write of $levels: $cost")
        }
        return seen.minBy { cost -> cost.millis }
    }

    /** One write of 512-row answer runs keeps work proportional to its rows, not to the square. */
    @Test(timeout = 300_000L)
    fun theOwnerLetsGoOfAWrittenBatchInWorkProportionalToItsRows() {
        /** Smaller waiting set. */
        val smaller: OwnerCost = bestCost(COST_LEVELS[0])
        /** Four times as many waiting levels. */
        val larger: OwnerCost = bestCost(COST_LEVELS[1])
        assertEquals("address lookups grow with the rows", smaller.trackUriCalls * 4, larger.trackUriCalls)
        assertEquals("every row is reported changed once", COST_LEVELS[0], smaller.changedRows)
        assertEquals("every row is reported changed once", COST_LEVELS[1], larger.changedRows)
        assertTrue(
            "time grew faster than the rows: $smaller, $larger",
            larger.millis <= smaller.millis * 10L + 50L,
        )
    }
}

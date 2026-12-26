// Measures the folder walk's first batch, whole list, song read wait and peak heap with fixed asker counts.

package dev.monochromatic.musicplayer

import android.content.Context
import android.net.Uri
import android.provider.DocumentsContract
import androidx.test.core.app.ApplicationProvider
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicLong
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner

/** Nanoseconds in a millisecond. */
private const val NANOS_PER_MS: Long = 1_000_000L

/** Byte divisors of a mebibyte. */
private const val BYTES_PER_MIB: Double = 1024.0 * 1024.0

/** Rounds each old and new arm takes in turns. */
private const val ROUNDS: Int = 3

/** Millisecond sampling interval of the heap watcher. */
private const val HEAP_SAMPLE_MS: Long = 5L

/** One measured walk. */
private data class WalkFigures(
    /** Milliseconds until the first batch was handed over. */
    val firstMs: Double,
    /** Milliseconds until the whole walk answered. */
    val wholeMs: Double,
    /** Longest song read wait begun during the walk, in milliseconds. */
    val songWaitMs: Long,
    /** Highest sampled heap use during the walk, in mebibytes. */
    val peakMiB: Double,
)

/** One measured condition. */
private data class MeasureCell(
    /** Number of folders in the tree. */
    val folders: Int,
    /** Whether the tree is deep rather than flat. */
    val deep: Boolean,
    /** Whether the provider serves calls concurrently or one at a time. */
    val service: ProviderService,
    /** Answer time of one folder query and one song open. */
    val delayMs: Long,
)

/** Parses `folders:flat|deep:concurrent|serialized:delay,delay` cells separated by `;`. */
private fun cellsFrom(value: String): List<MeasureCell> = value.split(';').filter { it.isNotBlank() }.flatMap { cell ->
    val parts: List<String> = cell.split(':')
    require(parts.size == 4) { "bad cell: $cell" }
    /** Number of folders in this cell. */
    val folders: Int = parts[0].toInt()
    /** Whether the cell's tree is deep. */
    val deep: Boolean = when (parts[1]) {
        "deep" -> true
        "flat" -> false
        else -> throw IllegalArgumentException("bad shape: ${parts[1]}")
    }
    /** How the cell's provider serves its calls. */
    val service: ProviderService = when (parts[2]) {
        "concurrent" -> ProviderService.CONCURRENT
        "serialized" -> ProviderService.ONE_AT_A_TIME
        else -> throw IllegalArgumentException("bad service: ${parts[2]}")
    }
    parts[3].split(',').map { delay -> MeasureCell(folders, deep, service, delay.toLong()) }
}

/** Median of a non-empty list of numbers. */
private fun median(values: List<Double>): Double = values.sorted()[values.size / 2]

/** Runs the measurement matrix named by `WALK_MEASURE_CELLS`. */
@RunWith(RobolectricTestRunner::class)
class FolderWalkAskMeasurementTest {
    /** Application of the Robolectric test. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** Provider that answers the invented trees. */
    private lateinit var provider: MeasurementWalkProvider

    /** Tree URI of the invented music folder. */
    private val treeUri: Uri = DocumentsContract.buildTreeDocumentUri(MEASURE_AUTHORITY, ROOT_ID)

    /** Registers one provider for every cell. */
    @Before
    fun setUp() {
        provider = Robolectric.setupContentProvider(MeasurementWalkProvider::class.java, MEASURE_AUTHORITY)
        /** Tiny file every song open returns. */
        val songFile = File(context.cacheDir, "invented-measure-song.bin")
        songFile.writeBytes(byteArrayOf(1, 2, 3, 4))
        provider.songFile = songFile
    }

    /** Times one walk with [askers] fixed and checks it found every song. */
    private fun walkOnce(cell: MeasureCell, askers: Int): WalkFigures {
        /** Query counts that begin a song read during this walk. */
        val songReadsAt: Set<Int> = setOf(2, maxOf(2, cell.folders / 2), maxOf(2, cell.folders - 1))
        provider.resetForWalk(songReadsAt = songReadsAt)
        /** First batch time, or -1 until one arrives. */
        val firstAt = AtomicLong(-1L)
        /** When the walk started. */
        val startedAt: Long = System.nanoTime()
        /** Highest heap use sampled during the walk. */
        val peakUsed = AtomicLong(Runtime.getRuntime().totalMemory() - Runtime.getRuntime().freeMemory())
        /** Whether the heap watcher should stop. */
        val done = AtomicBoolean(false)
        /** Watcher sampling heap use while the walk runs. */
        val watcher = Thread({
            while (!done.get()) {
                /** Heap bytes in use at this sample. */
                val used: Long = Runtime.getRuntime().totalMemory() - Runtime.getRuntime().freeMemory()
                peakUsed.accumulateAndGet(used) { previous, current -> maxOf(previous, current) }
                try {
                    Thread.sleep(HEAP_SAMPLE_MS)
                } catch (interrupted: InterruptedException) {
                    return@Thread
                }
            }
        }, "measure-heap-watcher")
        watcher.isDaemon = true
        watcher.start()
        /** Walk result of this run. */
        val result = runBlocking {
            SafTreeSource.queryWithAskers(
                resolver = context.contentResolver,
                treeUri = treeUri,
                onBatch = { batch ->
                    if (batch.isNotEmpty()) {
                        firstAt.compareAndSet(-1L, System.nanoTime())
                    }
                },
                askers = askers,
            )
        }
        /** When the walk finished. */
        val endedAt: Long = System.nanoTime()
        done.set(true)
        watcher.join(1_000L)
        provider.joinSongReads()
        assertEquals(cell.folders, result.tracks.size)
        /** First batch time, or the end when no batch arrived. */
        val firstNanos: Long = firstAt.get().takeIf { it > 0L } ?: endedAt
        /** Longest song read wait recorded, or zero when none ran. */
        val longestRead: Long = synchronized(provider.songWaitsMs) {
            provider.songWaitsMs.maxOrNull() ?: 0L
        }
        return WalkFigures(
            firstMs = (firstNanos - startedAt).toDouble() / NANOS_PER_MS,
            wholeMs = (endedAt - startedAt).toDouble() / NANOS_PER_MS,
            songWaitMs = longestRead,
            peakMiB = peakUsed.get().toDouble() / BYTES_PER_MIB,
        )
    }

    /** Prints raw figures and paired ratios for every selected cell. */
    @Test
    fun measureFixedAskerCounts() {
        /** Matrix named by the caller; a small default keeps a plain test run short. */
        val spec: String = System.getenv("WALK_MEASURE_CELLS") ?: "400:flat:concurrent:1"
        /** Fixed asker counts besides the old baseline of one. */
        val askersList: List<Int> = (System.getenv("WALK_MEASURE_ASKERS") ?: "2,4,8")
            .split(',').filter { it.isNotBlank() }.map { it.toInt() }
        for (cell in cellsFrom(spec)) {
            provider.delayMs = cell.delayMs
            provider.service = cell.service
            provider.answers = answersOf(InventedTree(folders = cell.folders, deep = cell.deep))
            /** Old baseline figures, one per round. */
            val oldRuns: MutableList<WalkFigures> = mutableListOf()
            /** New figures for each asker count, one per round. */
            val newRuns: MutableMap<Int, MutableList<WalkFigures>> =
                askersList.associateWith { mutableListOf<WalkFigures>() }.toMutableMap()
            for (round in 1..ROUNDS) {
                if (round % 2 == 1) {
                    oldRuns.add(walkOnce(cell, askers = 1))
                    for (askers in askersList) {
                        newRuns.getValue(askers).add(walkOnce(cell, askers = askers))
                    }
                } else {
                    for (askers in askersList.reversed()) {
                        newRuns.getValue(askers).add(walkOnce(cell, askers = askers))
                    }
                    oldRuns.add(walkOnce(cell, askers = 1))
                }
                println(
                    "RAW folders=${cell.folders} deep=${cell.deep} service=${cell.service} delayMs=${cell.delayMs} " +
                        "round=$round askers=1 firstMs=${oldRuns.last().firstMs} wholeMs=${oldRuns.last().wholeMs} " +
                        "songWaitMs=${oldRuns.last().songWaitMs} peakMiB=${oldRuns.last().peakMiB}",
                )
                for (askers in askersList) {
                    /** New walk figures of this round. */
                    val run: WalkFigures = newRuns.getValue(askers).last()
                    println(
                        "RAW folders=${cell.folders} deep=${cell.deep} service=${cell.service} " +
                            "delayMs=${cell.delayMs} round=$round askers=$askers firstMs=${run.firstMs} " +
                            "wholeMs=${run.wholeMs} " +
                            "songWaitMs=${run.songWaitMs} peakMiB=${run.peakMiB}",
                    )
                }
            }
            for (askers in askersList) {
                /** New runs of this asker count. */
                val runs: List<WalkFigures> = newRuns.getValue(askers)
                for (metric in listOf("first,whole")) {
                    /** Metric names of this summary line. */
                    val names: List<String> = metric.split(',')
                    for (name in names) {
                        /** Ratio of new to old for this metric in each round. */
                        val ratios: List<Double> = runs.indices.map { index ->
                            /** New value for the metric. */
                            val newValue: Double = when (name) {
                                "first" -> runs[index].firstMs
                                else -> runs[index].wholeMs
                            }
                            /** Old value for the metric in the same round. */
                            val oldValue: Double = when (name) {
                                "first" -> oldRuns[index].firstMs
                                else -> oldRuns[index].wholeMs
                            }
                            newValue / oldValue
                        }
                        println(
                            "SUMMARY folders=${cell.folders} deep=${cell.deep} service=${cell.service} " +
                                "delayMs=${cell.delayMs} askers=$askers metric=$name " +
                                "ratioMedian=${median(ratios)} ratioMin=${ratios.minOrNull()} " +
                                "ratioMax=${ratios.maxOrNull()} " +
                                "oldMedian=" +
                                "${median(oldRuns.map { if (name == "first") it.firstMs else it.wholeMs })} " +
                                "newMedian=" +
                                "${median(runs.map { if (name == "first") it.firstMs else it.wholeMs })}",
                        )
                    }
                }
                println(
                    "SUMMARY folders=${cell.folders} deep=${cell.deep} service=${cell.service} " +
                        "delayMs=${cell.delayMs} askers=$askers metric=songWaitMs " +
                        "oldMedian=${median(oldRuns.map { it.songWaitMs.toDouble() })} " +
                        "newMedian=${median(runs.map { it.songWaitMs.toDouble() })} " +
                        "oldMax=${oldRuns.maxOf { it.songWaitMs }} newMax=${runs.maxOf { it.songWaitMs }}",
                )
                println(
                    "SUMMARY folders=${cell.folders} deep=${cell.deep} service=${cell.service} " +
                        "delayMs=${cell.delayMs} askers=$askers metric=peakMiB " +
                        "oldMedian=${median(oldRuns.map { it.peakMiB })} " +
                        "newMedian=${median(runs.map { it.peakMiB })}",
                )
            }
        }
    }
}

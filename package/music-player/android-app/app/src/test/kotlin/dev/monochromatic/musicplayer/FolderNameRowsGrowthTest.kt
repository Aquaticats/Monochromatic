// The work the folder pane does over every folder name must grow as the names do, not as their square: breaking
// names into lines, making the rows, and finding a place again in them. Measuring a name's text is not part of it,
// as that needs Android; a width taken from the name stands for it.
//
// The measurement has the form of package/time-growth-with-input-size, which is Rust: the processor time of the
// measuring thread at two sizes of input, four times apart, as a ratio.
package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.FolderNameRows
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.lineStarts
import org.junit.Assert.assertTrue
import org.junit.Test

/** Names of the first smaller input, doubled until the work takes long enough to time. */
private const val FIRST_NAMES: Int = 2_000

/** Most doublings of the smaller input before the work counts as never reaching the time wanted. */
private const val MOST_DOUBLINGS: Int = 8

/** Least processor time the smaller input must take, in nanoseconds. */
private const val LEAST_NANOS: Long = 250_000

/** Runs whose quickest decides whether an input is large enough. */
private const val SIZING_RUNS: Int = 3

/** How many times the larger input holds the smaller. */
private const val SCALE: Int = 4

/** Runs at the larger size thrown away before the pairs. */
private const val WARM_UPS: Int = 2

/** Pairs timed; the one that grew least and the one that grew most are dropped. */
private const val PAIRS: Int = 9

/** Most times as long the larger input may take: one pass lands near four, work for every pair near sixteen. */
private const val MOST_RATIO: Double = 8.0

/** Processor time the current thread has taken, in nanoseconds; reached by name, as [liveHeapBytes] is. */
private fun threadNanos(): Long {
    val threads: Any = Class.forName("java.lang.management.ManagementFactory")
        .getMethod("getThreadMXBean")
        .invoke(null)!!
    return Class.forName("java.lang.management.ThreadMXBean")
        .getMethod("getCurrentThreadCpuTime")
        .invoke(threads) as Long
}

class FolderNameRowsGrowthTest {
    /** One letter holding [count] names, which is the shape with the longest single cell. */
    private fun cellsOf(count: Int): List<RailCell> =
        listOf(RailCell(key = "latinA", label = "A", names = List(count) { at -> "A folder %07d".format(at) }))

    /** The pane's work over every name: lines, rows, and the row of the last name found again by its name. */
    private fun paneWork(cells: List<RailCell>): Int {
        val starts: List<IntArray> = cells.map { cell ->
            lineStarts(count = cell.names.size, widthAt = { at -> 60 + at % 90 }, availablePx = 600, spacingPx = 16)
        }
        val rows = FolderNameRows(cells = cells, lineStartsOfCell = starts)
        return rows.rowOf(rows.placeAt(row = rows.size - 1, offsetPx = 0)!!)!! + rows.rowOfName(cell = 0, nameAt = 0)
    }

    private fun timed(cells: List<RailCell>): Long {
        val began: Long = threadNanos()
        check(paneWork(cells) > 0)
        return threadNanos() - began
    }

    @Test
    fun theWorkOverEveryNameGrowsAsTheNamesDo() {
        var count: Int = FIRST_NAMES
        var doublings = 0
        while ((1..SIZING_RUNS).minOf { timed(cellsOf(count)) } < LEAST_NANOS) {
            count += count
            doublings += 1
            check(doublings <= MOST_DOUBLINGS) { "the work never took $LEAST_NANOS ns: $count names" }
        }
        val small: List<RailCell> = cellsOf(count)
        val large: List<RailCell> = cellsOf(count * SCALE)
        repeat(WARM_UPS) { timed(large) }
        val ratios: List<Double> = List(PAIRS) { pair ->
            // Which size runs first changes from pair to pair.
            val first: Long = timed(if (pair % 2 == 0) small else large)
            val second: Long = timed(if (pair % 2 == 0) large else small)
            if (pair % 2 == 0) second.toDouble() / first else first.toDouble() / second
        }
        val ratio: Double = ratios.sorted().subList(1, PAIRS - 1).average()
        println("folder pane work: $count names to ${count * SCALE} took $ratio times as long")
        assertTrue("$ratio times as long for $SCALE times the names", ratio <= MOST_RATIO)
    }
}

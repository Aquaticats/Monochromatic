//! Measures the folder rail build at 10,000 invented folders and the follow rule's call cost, writing the figures
//! to the file `RAIL_PROBE_OUT` names. Skipped when that variable is unset.
package dev.monochromatic.musicplayer.core

import java.io.File
import java.lang.management.ManagementFactory
import java.lang.management.ThreadMXBean
import org.junit.Assume.assumeTrue
import org.junit.Test

/** Fictional folder count the rail is built from in each timed call. */
private const val FOLDERS: Int = 10_000

/** Leading stems spreading the invented folders over the scripts and accents. */
private val STEMS: List<String> = listOf("É", "e", "あ", "漢", "한", "Ж", "1", "Ø", "Ế", "O")

/** The rail's drawn cell places for one follow call: 30 cells of a 48 px rail. */
private val PLACES: List<dev.monochromatic.musicplayer.rail.RailLetterPlace> = List(30) { at ->
    dev.monochromatic.musicplayer.rail.RailLetterPlace(topPx = at * 48, bottomPx = (at + 1) * 48)
}

/** Keeps the built rail and follow answers from being optimized away. */
@Volatile
private var sink: Long = 0

/** Measures the rail build and the generated follow rule's cost per call. */
class FolderRailTurnsProbeTest {
    /** Processor time this thread has taken, in nanoseconds. */
    private fun threadNanos(): Long {
        val bean: ThreadMXBean = ManagementFactory.getThreadMXBean()
        return bean.currentThreadCpuTime
    }

    /** Writes one line to the file the probe environment names. */
    private fun record(line: String) {
        val path: String = System.getenv("RAIL_PROBE_OUT") ?: return
        val arm: String = System.getenv("RAIL_PROBE_ARM").orEmpty()
        File(path).appendText("arm=$arm $line\n")
    }

    /** One rail build over [names], with its cell count added to [sink]. */
    private fun timedRail(names: List<String>): Long {
        val began: Long = threadNanos()
        sink += railFor(names).sumOf { section -> section.cells.size }
        return threadNanos() - began
    }

    /** Builds the packed leading-character string the Android rail sends across the boundary. */
    private fun initialsOf(names: List<String>): String {
        val initials = StringBuilder(names.size)
        for (name in names) {
            if (name.isEmpty()) {
                initials.append('\u0000')
            } else {
                val first: Int = name.codePointAt(0)
                initials.append(name, 0, Character.charCount(first))
            }
        }
        return initials.toString()
    }

    /** Times the three pieces of the Android rail build separately over [names]. */
    private fun timedParts(names: List<String>): String {
        val t0: Long = threadNanos()
        val initials: String = initialsOf(names)
        val t1: Long = threadNanos()
        val sections = dev.monochromatic.musicplayer.rail.railIndicesForInitials(initials)
        val t2: Long = threadNanos()
        var count = 0
        for (section in sections) {
            for (cell in section.cells) {
                count += cell.nameIndices.size
            }
            val cells = section.cells.map { cell ->
                RailCell(
                    key = cell.key,
                    label = cell.label,
                    names = cell.nameIndices.map { position -> names[position.toInt()] },
                )
            }
            sink += cells.size
        }
        sink += count
        val t3: Long = threadNanos()
        return "initialsNs=${t1 - t0} callNs=${t2 - t1} mapNs=${t3 - t2}"
    }

    /** Drives [repeats] calls of the follow rule through the generated binding and returns nanoseconds per call. */
    private fun timedFollow(repeats: Int): Long {
        val began: Long = threadNanos()
        var total: Int = 0
        repeat(repeats) { at ->
            total += dev.monochromatic.musicplayer.rail.railOffsetShowingLetters(
                firstInView = at % 10,
                lastInView = (at % 10) + 2,
                places = PLACES,
                railOffsetPx = 240,
                railHeightPx = 480,
            )
        }
        sink += total
        return (threadNanos() - began) / repeats
    }

    /** Times nine rail builds and nine calls of the follow rule after warm-up. */
    @Test
    fun measureFoldersRailAndFollow() {
        assumeTrue("RAIL_PROBE_OUT is set", System.getenv("RAIL_PROBE_OUT") != null)
        val names: List<String> = List(FOLDERS) { at -> "${STEMS[at % STEMS.size]} folder %05d".format(at) }
        repeat(2) { timedRail(names) }
        for (round in 1..9) {
            val elapsed: Long = timedRail(names)
            record("round=$round railNs=$elapsed cells=${sink}")
        }
        repeat(2) { timedParts(names) }
        for (round in 1..3) {
            record("parts=$round ${timedParts(names)}")
        }
        repeat(100) { timedFollow(1000) }
        for (round in 1..9) {
            val perCall: Long = timedFollow(2000)
            record("round=$round followNsPerCall=$perCall")
        }
    }
}

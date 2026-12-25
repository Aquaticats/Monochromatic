// How much of an answer of the music folder Kotlin goes through, counted for libraries of three sizes.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the owner and the answers it takes are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `FolderWalkResult` is what one walk of the chosen folder found.
// Why:      the stand-in facade has to take the call that hands one over.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `Test` marks a method as a case.
// Why:      Gradle runs only marked methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

// What:     `assertEquals` compares what was expected with what came.
// Why:      the counts are the result of the case.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

/** The invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/Music"

/** The sizes of library the counts are taken for. */
private val LIBRARY_SIZES: List<Int> = listOf(1_000, 10_000, 100_000)

/** How many levels one batch of measuring holds. */
private const val BATCH: Int = 32

/** Code the native answer gives the event of an opened folder, and of a look or a write. */
private const val OPENED: Int = 1
private const val REPORTED: Int = 2

/** What one answer made Kotlin go through. */
private data class Visited(
    /** Rows that came over JNI, with the paths named beside them. */
    val crossed: Int,
    /** Paths given an address. */
    val named: Int,
    /** Levels put into the table of gains. */
    val set: Int,
    /** Rows told to be read again. */
    val told: Int,
)

/** A native answer of `kind` with a row for each of the first `rows` tracks, each with a level of `gain`. */
private fun answerWith(kind: Int, rows: Int, gain: Float): MusicFolderEventResult =
    MusicFolderEventResult().also { event ->
        event.kind = kind
        event.paths = Array(rows) { number -> "A/$number.flac" }
        event.durations = DoubleArray(rows) { 60.0 }
        event.gains = FloatArray(rows) { gain }
        event.kinds = ByteArray(rows) { 2 }
        event.peaks = FloatArray(rows) { 0.9f }
    }

/**
 * Takes the answers of a library of `size` tracks through the owner, everything on this thread, and counts.
 * The answers are shaped as the native side shapes them: the opening with every row, a flush with the batch's,
 * a written place and a look without changes with none.
 */
private fun visitedFor(size: Int): List<Visited> {
    /** Counts of the answer being applied. */
    var crossed = 0
    var named = 0
    var set = 0
    var told = 0
    /** The answers still to come. */
    val events = ArrayDeque(
        listOf(
            answerWith(OPENED, size, 0.4f),
            answerWith(REPORTED, BATCH, 0.5f),
            answerWith(REPORTED, 0, 0f),
            answerWith(REPORTED, 0, 0f).also { event -> event.looked = true },
        ),
    )
    /** One entry for each answer applied. */
    val visited: MutableList<Visited> = mutableListOf()
    /** Whether an answer was handed out and its counts are still to be noted. */
    var handed = false
    // `object : MusicFolderFacade` is a one-off implementation of the interface.
    val facade = object : MusicFolderFacade {
        override fun start() = Unit

        // The owner asks for the next answer once it applied the one before.
        override fun nextEvent(): MusicFolderAnswer? {
            if (handed) {
                visited.add(Visited(crossed, named, set, told))
            }
            /** The next answer, or none. */
            val event: MusicFolderEventResult = events.removeFirstOrNull() ?: return null
            handed = true
            crossed = event.paths.size + event.changedPaths.size + event.keptPaths.size
            named = 0
            set = 0
            told = 0
            return answerOf(event)
        }

        override fun look(walk: FolderWalkResult) = Unit

        override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

        override fun trackUriOf(path: String): String {
            named += 1
            return "uri:$path"
        }

        override fun close() = Unit
    }
    val known = MusicFolderKnownLevels { action -> action() }
    known.changed = { uris -> told += uris.size }
    val gains = object : MusicFolderGains {
        override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
            set += levels.size
        }

        override fun forget(uris: List<String>) = Unit
    }
    val writes = object : MusicFolderWrites {
        override fun switched(folder: String?) = Unit

        override fun failed(folder: String, report: MusicFolderWriteFailureReport) = Unit

        override fun worked(folder: String) = Unit
    }
    MusicFolderOwner(
        facadeFor = { facade },
        gains = gains,
        writes = writes,
        control = { task -> task.run() },
        known = known,
        startAnswerThread = { task -> task.run() },
    ).follow { FOLDER }
    // The batch's levels replaced the opening's, and every other track kept its own.
    assertEquals(0.5f, known.trackOf("uri:A/0.flac")?.gain)
    assertEquals(0.4f, known.trackOf("uri:A/${size - 1}.flac")?.gain)
    return visited
}

/** Counts what Kotlin goes through for each kind of answer. */
class MusicFolderAnswerCostTest {
    /** Only the opening grows with the library. */
    @Test
    fun onlyTheOpeningGrowsWithTheLibrary() {
        for (size in LIBRARY_SIZES) {
            /** Opening, flush, written place and look without changes. */
            val visited: List<Visited> = visitedFor(size)
            println("$size tracks: $visited")
            // The opening names each path once, for the list; the table of gains and what is known look it up.
            assertEquals(Visited(size, size, size, size), visited[0])
            assertEquals(Visited(BATCH, BATCH * 2, BATCH, BATCH), visited[1])
            assertEquals(Visited(0, 0, 0, 0), visited[2])
            assertEquals(Visited(0, 0, 0, 0), visited[3])
        }
    }
}

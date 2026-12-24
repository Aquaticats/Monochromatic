// Counts what the queue's numbers hold, and times what the queue does with them, at invented libraries.
// Skipped unless MUSIC_PLAYER_MILLION_PROBE names the file the results are appended to.

// What:     puts this probe beside the plan's other probe.
// Why:      one variable runs both.
//
// In TS you'd write (pseudocode):
// ```ts
// // the folder is the module
// ```
package dev.monochromatic.musicplayer.millionlist

// What:     the app's record of one track.
// Why:      `buildLibrary` takes a list of these.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Track } from '../Track';
// ```
import dev.monochromatic.musicplayer.Track
// What:     the lists the player derives from a library.
// Why:      the queue is handed them, so no count sees their making.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BuiltLibrary } from '../core/BuiltLibrary';
// ```
import dev.monochromatic.musicplayer.core.BuiltLibrary
// What:     the queue's playback behaviors.
// Why:      shuffle and order are measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from '../core/PlaybackMode';
// ```
import dev.monochromatic.musicplayer.core.PlaybackMode
// What:     the player's queue.
// Why:      it is what is measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Queue } from '../core/Queue';
// ```
import dev.monochromatic.musicplayer.core.Queue
// What:     the function that derives those lists.
// Why:      it is what the app runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildLibrary } from '../core/BuiltLibrary';
// ```
import dev.monochromatic.musicplayer.core.buildLibrary
// What:     the function that gives every position of an order its own id.
// Why:      the snapshot reads the whole order through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playbackEntryIds } from '../core/PlaybackEntryIds';
// ```
import dev.monochromatic.musicplayer.core.playbackEntryIds
// What:     Java's file path type.
// Why:      results are appended to a file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { appendFileSync } from 'node:fs';
// ```
import java.io.File
// What:     the test library's skip.
// Why:      the probe runs only when asked.
//
// In TS you'd write (pseudocode):
// ```ts
// test.skipIf(...)
// ```
import org.junit.Assume.assumeTrue
// What:     marks a function as a test.
// Why:      so that the runner runs it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'vitest';
// ```
import org.junit.Test

/** One probe of the queue at two library sizes. */
class MillionQueueProbeTest {
    // `?: ""` supplies the value when the left side is null.
    private val report: String = System.getenv("MUSIC_PLAYER_MILLION_PROBE") ?: ""

    private fun say(line: String) {
        File(report).appendText(line + "\n")
    }

    // `System.gc` asks for a collection; asked four times with pauses, what is left is what is held.
    private fun heapInUse(): Long {
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    // `block: () -> Unit` is a function argument, `() => void`. The result is milliseconds.
    private fun timed(block: () -> Unit): Double {
        val start: Long = System.nanoTime()
        block()
        return (System.nanoTime() - start) / 1_000_000.0
    }

    // Returns the bytes freed by dropping a queue that played one track of a shuffle over all, and then
    // left the shuffle when `leaveShuffle`.
    private fun numbersHeld(built: BuiltLibrary, leaveShuffle: Boolean): Long {
        // `Queue?` may be set to null, which lets the collector free it.
        var queue: Queue? = Queue.withRngSeed(7L)
        // `!!` asserts the value is not null.
        queue!!.setTracks(built.uris, built)
        queue!!.clearSelection()
        queue!!.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
        queue!!.playIndex(0)
        if (leaveShuffle) queue!!.setPlaybackMode(PlaybackMode.IN_ORDER)
        val held: Long = heapInUse()
        check(queue!!.len() == built.uris.size)
        queue = null
        return held - heapInUse()
    }

    private fun measure(count: Int) {
        val tracks: List<Track> = List(count) { Track(uri = "u$it", displayPath = "Folder/%07d.flac".format(it)) }
        val built: BuiltLibrary = buildLibrary(tracks)
        // What each state holds is what goes away when the queue is dropped; the library stays held.
        say("$count\tshuffle over all, bytes held by the queue's numbers\t${numbersHeld(built, leaveShuffle = false)}")
        say("$count\tback in order, bytes held by the queue's numbers\t${numbersHeld(built, leaveShuffle = true)}")
        val queue: Queue = Queue.withRngSeed(7L)
        queue.setTracks(built.uris, built)
        queue.playIndex(0)
        val page: List<Int> = built.pages[0].entries.map { it.index }
        repeat(ROUNDS) { round ->
            queue.setPlaybackMode(PlaybackMode.IN_ORDER)
            say("$count\tround $round set the same page scope 100 times ms\t${timed { repeat(100) { queue.setPageScope(page) } }}")
            say("$count\tround $round play 100 places in order ms\t${timed {
                repeat(100) { queue.playIndex((it * 7919) % count) }
            }}")
            say("$count\tround $round order to shuffle and back 100 times ms\t${timed {
                repeat(100) {
                    queue.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
                    queue.setPlaybackMode(PlaybackMode.IN_ORDER)
                }
            }}")
            say("$count\tround $round entry ids of the whole order ms\t${timed { check(playbackEntryIds(queue.playbackOrder()).size == count) }}")
            queue.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
            say("$count\tround $round 100 shuffle steps ms\t${timed { repeat(100) { queue.advance(natural = false) } }}")
        }
    }

    @Test
    fun countsAndTimesTheQueuesNumbers() {
        assumeTrue(report.isNotEmpty())
        measure(10_000)
        measure(1_000_000)
    }

    // `companion object` with `const val` holds the class's constants, like `static readonly`.
    private companion object {
        const val ROUNDS: Int = 5
    }
}

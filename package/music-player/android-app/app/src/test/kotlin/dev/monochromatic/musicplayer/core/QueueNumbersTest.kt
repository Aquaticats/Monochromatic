// The numbers a queue holds (its playback order and its page scope): how much heap they take, and what the
// list handed to a caller does while the queue goes on. The counts are the host's JVM, not ART.

// What:     puts this file in the queue's own package.
// Why:      it tests `Queue`, which lives there.
//
// In TS you'd write (pseudocode):
// ```ts
// // the folder is the module
// ```
package dev.monochromatic.musicplayer.core

// What:     the app's record of one track: its address and the path shown.
// Why:      `buildLibrary` takes a list of these.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Track } from '../Track';
// ```
import dev.monochromatic.musicplayer.Track
// What:     the assertion that two values are equal.
// Why:      a list handed out earlier must still say what it said.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from 'node:assert';
// ```
import org.junit.Assert.assertEquals
// What:     the assertion that two references are one object.
// Why:      `SnapshotItemCache` rebuilds its rows whenever the order is another object.
//
// In TS you'd write (pseudocode):
// ```ts
// expect(a).toBe(b);
// ```
import org.junit.Assert.assertSame
// What:     the assertion that a condition holds.
// Why:      the ceilings are comparisons.
//
// In TS you'd write (pseudocode):
// ```ts
// import assert from 'node:assert';
// ```
import org.junit.Assert.assertTrue
// What:     marks a function as a test.
// Why:      so that the runner runs it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'vitest';
// ```
import org.junit.Test

// What:     `private const val` is a file-private constant; `Int` is a 32-bit whole number (`Long` is 64-bit).
// Why:      enough tracks that the collector's noise vanishes in a per-track figure; `Int` indexes a list.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACKS = 200_000;
// ```
private const val TRACKS: Int = 200_000

// What:     `Long` constant; `L` marks the literal.
// Why:      the most heap per track that one held list of numbers may take: an `IntArray` takes four bytes a
//           number, a list of boxed numbers about twenty. `Long` because heap sizes are `Long`.
//
// In TS you'd write (pseudocode):
// ```ts
// const CEILING_FOR_ONE_LIST = 8;
// ```
private const val CEILING_FOR_ONE_LIST: Long = 8L

// Just under the four bytes of an `Int`, so a count that sees nothing fails.
private const val LEAST_FOR_ONE_LIST: Long = 3L
private const val LEAST_FOR_TWO_LISTS: Long = 6L

// The same for an order and a page scope held side by side: today's boxed lists take about twenty-four.
private const val CEILING_FOR_TWO_LISTS: Long = 12L

/** What the queue's numbers cost, and what the list a caller holds does. */
class QueueNumbersTest {
    /** Returns the bytes of heap in use after full collections. */
    private fun heapInUse(): Long {
        // `repeat(4) { ... }` runs the block four times: one request to collect is only a request.
        repeat(4) {
            System.gc()
            Thread.sleep(50L)
        }
        /** The JVM's own account of its heap. */
        val runtime: Runtime = Runtime.getRuntime()
        return runtime.totalMemory() - runtime.freeMemory()
    }

    /** Returns the library of one folder of [count] tracks: one top folder, so one page holds every track. */
    private fun libraryOfOneFolder(count: Int): BuiltLibrary {
        // `List(count) { index -> ... }` builds a list, as `Array.from({ length: count }, ...)` does.
        /** The library's tracks. */
        val tracks: List<Track> = List(count) { index -> Track(uri = "u$index", displayPath = "Folder/%07d.flac".format(index)) }
        return buildLibrary(tracks)
    }

    /** Returns a queue over [built] with nothing selected, seeded so every run shuffles alike. */
    private fun queueOver(built: BuiltLibrary): Queue {
        /** The queue. */
        val queue: Queue = Queue.withRngSeed(1L)
        queue.setTracks(built.uris, built)
        // Handing over tracks selects the first one, which builds an order; the counts start without it.
        queue.clearSelection()
        return queue
    }

    /**
     * Fails when what [fill] makes the queue hold takes more than [ceiling] bytes a track, or less than [least]:
     * the lower bound shows that the count sees the numbers at all.
     */
    private fun assertHolds(least: Long, ceiling: Long, fill: (Queue) -> Unit) {
        /** The library, held by the test so that dropping the queue frees only what is the queue's own. */
        val built: BuiltLibrary = libraryOfOneFolder(TRACKS)
        // `Queue?` may be set to null, which lets the collector free the queue.
        /** The queue under count. */
        var queue: Queue? = queueOver(built)
        // `!!` asserts the value is not null.
        fill(queue!!)
        /** Heap with the queue and its numbers. */
        val held: Long = heapInUse()
        assertEquals(TRACKS, queue!!.len())
        queue = null
        /** Bytes a track that went away with the queue. */
        val perTrack: Long = (held - heapInUse()) / TRACKS
        println("queue numbers: $perTrack bytes a track")
        assertTrue("the queue's numbers take $perTrack bytes a track", perTrack in least..ceiling)
        assertEquals(TRACKS, built.uris.size)
    }

    /** A shuffle over all holds the page it started from. */
    @Test
    fun aShuffleOverAllHoldsItsPageScopeInFourBytesANumber() {
        assertHolds(LEAST_FOR_ONE_LIST, CEILING_FOR_ONE_LIST) { queue ->
            queue.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
            queue.playIndex(0)
        }
    }

    /** A queue that plays the page holds one list, which is its order and its page scope. */
    @Test
    fun aPagePlayedInOrderIsHeldOnce() {
        assertHolds(LEAST_FOR_ONE_LIST, CEILING_FOR_ONE_LIST) { queue -> queue.playIndex(0) }
    }

    /** A page that lacks the playing track is queued behind it: the order and the page scope are two lists. */
    @Test
    fun aViewedPageWithoutThePlayingTrackHoldsTwoListsOfFourBytesANumber() {
        assertHolds(LEAST_FOR_TWO_LISTS, CEILING_FOR_TWO_LISTS) { queue ->
            queue.playIndex(0)
            queue.setPageScope(List(TRACKS - 1) { it + 1 })
        }
    }

    /** The rows of the playback snapshot are kept only while the order is the same object. */
    @Test
    fun anOrderThatDidNotChangeIsTheSameObject() {
        /** A small queue playing its page. */
        val queue: Queue = queueOver(libraryOfOneFolder(8))
        queue.playIndex(0)
        /** The order as first handed out. */
        val first: List<Int> = queue.playbackOrder()
        queue.advance(natural = false)
        queue.setPageScope(List(8) { it })
        queue.setPlaybackMode(PlaybackMode.REPEAT)
        queue.setPlaybackMode(PlaybackMode.IN_ORDER)
        assertSame(first, queue.playbackOrder())
    }

    /** A list handed out keeps its numbers while a shuffle history grows. */
    @Test
    fun anOrderHandedOutDoesNotGrowWithTheHistory() {
        /** A small queue shuffling. */
        val queue: Queue = queueOver(libraryOfOneFolder(8))
        queue.setPlaybackMode(PlaybackMode.SHUFFLE_ALL)
        queue.playIndex(3)
        /** The history of one. */
        val before: List<Int> = queue.playbackOrder()
        queue.advance(natural = false)
        assertEquals(listOf(3), before)
        assertEquals(2, queue.playbackOrder().size)
    }
}

// Applying an answer that names a million songs, in runs of 512 and in one piece, and how the known levels keep case
// and accents apart.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the folder's owner and its known levels are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `FolderWalkResult` is the walk the owner's facade had to take a look of.
// Why:      the stand-in facade implements the interface's `look` call.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     JUnit's test marker and assertions fail a case and show its expected values.
// Why:      the heap case and the level cases each assert their result.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// import { strictEqual as assertEquals, ok as assertTrue } from "node:assert";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Songs in the answer of the heap case. */
private const val SONGS: Int = 1_000_000

/**
 * Bytes a song of heap a run of 512 rows may add over the list.
 * Measured on 2026-12-25 on a rented machine: 0 bytes a song in runs of 512, 196 bytes in one piece.
 */
private const val RUNS_EXTRA_BYTES_CEILING: Long = 16L

/** The chosen folder of the cases. */
private const val FOLDER: String = "content://invented/tree/Music"

/** The display path of invented song [song]. */
private fun pathOf(song: Int): String = "song-$song"

/** The address of the track at display path [path]. */
private fun uriOf(path: String): String = "content://invented/track/$path"

/** Stand-in facade that hands the owner [perAnswer] rows at a time until all [total] songs were named. */
private class AnsweringRuns(
    private val perAnswer: Int,
    private val total: Int,
    private val gain: Float,
) : MusicFolderFacade {
    /** First song the next answer names. */
    private var next: Int = 0

    override fun start() = Unit

    override fun nextEvent(): MusicFolderAnswer? {
        if (next >= total) {
            return null
        }
        /** First song of this answer. */
        val from: Int = next
        /** Position after this answer's last song. */
        val to: Int = minOf(from + perAnswer, total)
        /** Paths this answer names. */
        val paths: List<String> = List(to - from) { step -> pathOf(from + step) }
        /** Levels this answer carries for them. */
        val levels: List<MusicFolderLevel> = List(to - from) { step ->
            MusicFolderLevel(path = paths[step], gain = gain, kind = 2, peak = 0.9f)
        }
        next = to
        return MusicFolderAnswer.Written(
            levels = levels,
            noLongerCounting = emptyList(),
            recordsWritten = 1,
            failure = null,
            looked = true,
            seconds = emptyMap(),
            paths = paths,
            last = to >= total,
        )
    }

    override fun look(walk: FolderWalkResult) = Unit

    override fun keepPlace(trackUri: String, positionSecs: Double, writtenAtNanos: Long) = Unit

    override fun trackUriOf(path: String): String = uriOf(path)

    override fun close() = Unit
}

/** The heap of one answer of a million songs applied in runs, and of the same answer in one piece. */
class KnownLevelsAnswerRunsHeapTest {
    /** Applies an answer of [SONGS] songs in pieces of [perAnswer] rows and answers the bytes a song of its highest. */
    private fun peakBytesASong(list: PackedTracks, perAnswer: Int, gain: Float): Long {
        /** The folder's known levels. */
        val known = MusicFolderKnownLevels { action -> action() }
        /** Work the owner would start on its answers' thread. */
        val pending: ArrayDeque<Runnable> = ArrayDeque()
        /** The stand-in answers. */
        val facade = AnsweringRuns(perAnswer = perAnswer, total = SONGS, gain = gain)
        /** The owner that applies them. */
        val owner = MusicFolderOwner(
            facadeFor = { _ -> facade },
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
            startAnswerThread = { task -> pending.add(task) },
        )
        owner.follow { FOLDER }
        known.adopt(list)
        /** Live heap with the list adopted and before the answer. */
        val before: Long = liveHeapBytes()
        /** Live heap at the highest sampled answer piece. */
        var peak: Long = before
        /** How many changed callbacks ran, to sample a few without a collection on every run. */
        var calls = 0
        known.changed = { _ ->
            calls += 1
            if (calls == 1 || calls == 100 || calls == 500 || calls == 1_000 || calls == 1_900) {
                peak = maxOf(peak, liveHeapBytes())
            }
        }
        pending.removeFirst().run()
        peak = maxOf(peak, liveHeapBytes())
        return (peak - before) / SONGS
    }

    /** One answer of a million songs fits in runs of 512 rows and does not fit in one piece. */
    @Test(timeout = 240_000L)
    fun anAnswerOfAMillionSongsFitsInRunsAndNotInOnePiece() {
        /** The million-song list the answer applies to. */
        val builder = PackedTracksBuilder()
        for (song in 0 until SONGS) {
            /** Path of the song. */
            val path: String = pathOf(song)
            builder.add(uri = uriOf(path), displayPath = path, sizeBytes = 1L, modifiedMs = 1L)
        }
        /** The packed list. */
        val list: PackedTracks = builder.snapshot()
        /** Bytes a song a run of 512 rows added at its highest. */
        val inRuns: Long = peakBytesASong(list, perAnswer = RUST_ROWS_AT_ONCE, gain = 0.5f)
        /** Bytes a song one answer of all rows added at its highest. */
        val inOnePiece: Long = peakBytesASong(list, perAnswer = SONGS, gain = 0.6f)
        println("answer of $SONGS songs: in runs of $RUST_ROWS_AT_ONCE $inRuns bytes a song, one piece $inOnePiece")
        assertTrue("runs added $inRuns bytes a song", inRuns <= RUNS_EXTRA_BYTES_CEILING)
        assertTrue("one piece added only $inOnePiece bytes a song", inOnePiece > RUNS_EXTRA_BYTES_CEILING)
    }

    /** The folder's known levels keep case and accent apart, and forget or change a song on its answer. */
    @Test(timeout = 30_000L)
    fun knownLevelsKeepCaseAndAccentsApartAndFollowAnswers() {
        /** The folder's known levels. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched(FOLDER)
        /** Two addresses differing only in letter case. */
        val upper: String = "$FOLDER/document/Song.flac"
        val lower: String = "$FOLDER/document/song.flac"
        /** Two addresses differing only in bytes above ASCII: `é` as one unit and as `e` plus an accent. */
        val precomposed: String = "$FOLDER/document/Café.flac"
        val decomposed: String = "$FOLDER/document/Cafe\u0301.flac"
        /** The ground truth map the known levels match. */
        val reference = HashMap<String, KnownTrack>()
        /** The four levels. */
        val first = KnownTrack(gain = 0.5f, kind = 2, peak = 0.25f, seconds = 10.0)
        val second = KnownTrack(gain = 0.75f, kind = 2, peak = 0.5f, seconds = 20.0)
        val third = KnownTrack(gain = 0.25f, kind = 2, peak = 0.1f, seconds = 30.0)
        val fourth = KnownTrack(gain = 0.125f, kind = 2, peak = 0.05f, seconds = 40.0)
        val all: Map<String, KnownTrack> = mapOf(upper to first, lower to second, precomposed to third, decomposed to fourth)
        reference.putAll(all)
        known.opened(FOLDER, all, failed = false)
        for ((uri, track) in reference) {
            assertEquals(uri, track, known.trackOf(uri))
        }
        /** A changed level for the lower-case song. */
        val changed = KnownTrack(gain = 0.6f, kind = 2, peak = 0.3f, seconds = 15.0)
        reference[lower] = changed
        reference.remove(precomposed)
        known.answered(
            FOLDER,
            mapOf(lower to changed, precomposed to KnownTrack()),
            emptyList(),
            looked = true,
            failed = false,
            worked = true,
        )
        for (uri in listOf(upper, lower, precomposed, decomposed)) {
            assertEquals(uri, reference[uri], known.trackOf(uri))
        }
        assertNull(known.trackOf(precomposed))
        known.switched(FOLDER)
        assertNull(known.trackOf(lower))
        known.opened(FOLDER, all, failed = false)
        assertEquals(second, known.trackOf(lower))
    }
}

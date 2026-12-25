// The packed map of known levels by track address: its memory, its answers and its speed.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the map and the folder's known levels are internal to the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `HashMap` is the map of strings the packed map replaces.
// Why:      the test compares its answers with the map it replaced.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Map.
// ```
import java.util.HashMap

// What:     these JUnit names mark a case and check its answers.
// Why:      the test runner runs each marked method and reports a failed check.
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

/** Invented songs in the million-song cases. */
private const val SONGS: Int = 1_000_000

/** Levels in one answer about written levels. */
private const val ANSWERED: Int = 10_000

/** Beginning of every invented track address. */
private const val KEY_PREFIX: String = "content://invented/track/"

// What:     the bars in bytes a song come from a run of this test on a rented machine, named beside them.
// Why:      a packed map should stay near its arrays and key bytes, not near one map entry with a string.
private const val END_BYTES_CEILING: Long = 110L
private const val PEAK_BYTES_CEILING: Long = 130L

// What:     the speed bars come from a run of this test on a rented machine, named beside them.
// Why:      one lookup and a pass over all must stay near their measured times.
private const val ONE_LOOK_NANOS_CEILING: Long = 20_000L
private const val ALL_LOOKS_NANOS_CEILING: Long = 3_000_000_000L

/** The address of invented song [song]. */
private fun keyOf(song: Int): String = "$KEY_PREFIX$song"

/** The level of invented song [song]. */
private fun levelOf(song: Int): KnownTrack =
    KnownTrack(gain = 0.25f + (song % 50) / 100f, kind = 2, peak = 0.5f, seconds = 60.0 + song % 240)

/** The packed map of known levels and the checks of what it holds. */
class PackedKnownLevelsTest {
    /**
     * A million invented songs with known levels stay under the memory bar, and an answer about ten thousand written
     * levels neither adds an entry per song nor crosses the peak bar.
     */
    @Test(timeout = 120_000L)
    fun aMillionLevelsAndATenThousandSongAnswerStayUnderTheBars() {
        /** Live heap before the map exists. */
        val before: Long = liveHeapBytes()
        /** The map under test. */
        val levels = PackedKnownLevels()
        for (song in 0 until SONGS) {
            levels.set(keyOf(song), levelOf(song))
        }
        /** Live heap with the million levels held. */
        val held: Long = liveHeapBytes()
        /** Bytes a song the map holds. */
        val perSong: Long = (held - before) / SONGS
        /** The answer about written levels, by address. */
        val answer: HashMap<String, KnownTrack> = HashMap()
        for (step in 0 until ANSWERED) {
            /** The song whose level the answer changes. */
            val song: Int = step * (SONGS / ANSWERED)
            answer[keyOf(song)] = KnownTrack(gain = 0.5f, kind = 2, peak = 0.9f, seconds = 200.5 + step)
        }
        /** Live heap at the highest seen around the answer. */
        var peak: Long = liveHeapBytes()
        for ((key, track) in answer) {
            levels.set(key, track)
            if (levels.get(key) != track) {
                throw AssertionError("the answer's level for $key did not stay")
            }
        }
        peak = maxOf(peak, liveHeapBytes())
        /** Bytes a song with the answer applied. */
        val peakPerSong: Long = (peak - before) / SONGS
        println("packed known levels: $perSong bytes a song held, $peakPerSong at the highest")
        assertTrue("the map holds $perSong bytes a song", perSong <= END_BYTES_CEILING)
        assertTrue("the map holds $peakPerSong bytes a song at its highest", peakPerSong <= PEAK_BYTES_CEILING)
        // Content equal to what the map gave: every answered track has its new level, and others keep theirs.
        for ((key, track) in answer) {
            assertEquals(track, levels.get(key))
        }
        for (song in 0 until SONGS step 997) {
            /** The changed level for this song, when the answer named it. */
            val changed: KnownTrack? = answer[keyOf(song)]
            assertEquals(changed ?: levelOf(song), levels.get(keyOf(song)))
        }
        // Songs that leave are forgotten; songs that change take the new level; absent keys answer null.
        for (step in 0 until ANSWERED) {
            /** A song the answer changed that now leaves. */
            val song: Int = step * (SONGS / ANSWERED)
            assertTrue(keyOf(song), levels.remove(keyOf(song)))
            assertNull(keyOf(song), levels.get(keyOf(song)))
        }
        assertEquals(SONGS - ANSWERED, levels.size)
    }

    /** The packed map answers as the address map did through leaves, changes and awkward paths. */
    @Test(timeout = 30_000L)
    fun thePackedMapMatchesAnAddressMapForEveryKey() {
        /** Paths that differ only in letter case or in bytes above ASCII, and ordinary ones beside them. */
        val keys: List<String> = listOf(
            "content://invented/track/Song.flac",
            "content://invented/track/song.flac",
            "content://invented/track/Café.flac",
            "content://invented/track/Cafe\u0301.flac",
            "content://invented/track/É.flac",
            "content://invented/track/é.flac",
            "content://invented/track/😀.flac",
        ) + List(32) { number -> keyOf(number) }
        /** The map whose answers the packed map must give. */
        val reference: HashMap<String, KnownTrack> = HashMap()
        /** The packed map under test. */
        val packed = PackedKnownLevels()
        for (round in 0 until 240) {
            /** The key this step touches. */
            val key: String = keys[round % keys.size]
            when (round % 4) {
                0 -> {
                    /** A new level for the key. */
                    val track: KnownTrack = levelOf(round)
                    reference[key] = track
                    packed.set(key, track)
                }
                1 -> {
                    /** Another level for the same key. */
                    val track: KnownTrack = levelOf(round + 7)
                    reference[key] = track
                    packed.set(key, track)
                }
                2 -> {
                    reference.remove(key)
                    packed.remove(key)
                }
                else -> {
                    reference.remove(key)
                    packed.set(key, null)
                }
            }
            for (candidate in keys) {
                assertEquals(candidate, reference[candidate], packed.get(candidate))
            }
            assertEquals(reference.size, packed.size)
            assertEquals(reference.isEmpty(), packed.isEmpty)
            assertNull(packed.get("content://invented/track/absent"))
        }
    }

    /** The folder's known levels keep both case-different paths and their own values through answers and a return. */
    @Test(timeout = 30_000L)
    fun theFoldersLevelsKeepCaseAndAccentApart() {
        /** The chosen folder. */
        val folder = "content://invented/tree/Music"
        /** The folder's known levels. */
        val known = MusicFolderKnownLevels { action -> action() }
        known.switched(folder)
        /** Two addresses whose paths differ only in letter case, and two in bytes above ASCII. */
        val upper: String = "$folder/document/Song.flac"
        val lower: String = "$folder/document/song.flac"
        val precomposed: String = "$folder/document/Café.flac"
        val decomposed: String = "$folder/document/Cafe\u0301.flac"
        /** One level for each. */
        val first = KnownTrack(gain = 0.5f, kind = 2, peak = 0.25f, seconds = 10.0)
        val second = KnownTrack(gain = 0.75f, kind = 2, peak = 0.5f, seconds = 20.0)
        val third = KnownTrack(gain = 0.25f, kind = 2, peak = 0.1f, seconds = 30.0)
        val fourth = KnownTrack(gain = 0.125f, kind = 2, peak = 0.05f, seconds = 40.0)
        val all: Map<String, KnownTrack> = mapOf(upper to first, lower to second, precomposed to third, decomposed to fourth)
        known.opened(folder, all, failed = false)
        assertEquals(first, known.trackOf(upper))
        assertEquals(second, known.trackOf(lower))
        assertEquals(third, known.trackOf(precomposed))
        assertEquals(fourth, known.trackOf(decomposed))
        // A song changes, another is forgotten, and the two awkward paths stay distinct.
        /** The changed level of the lower-case song. */
        val changed = KnownTrack(gain = 0.6f, kind = 2, peak = 0.3f, seconds = 15.0)
        known.answered(folder, mapOf(lower to changed, precomposed to KnownTrack()), emptyList(), looked = true, failed = false, worked = true)
        assertEquals(first, known.trackOf(upper))
        assertEquals(changed, known.trackOf(lower))
        assertNull(known.trackOf(precomposed))
        assertEquals(fourth, known.trackOf(decomposed))
        known.switched(folder)
        assertNull(known.trackOf(lower))
        known.opened(folder, all, failed = false)
        assertEquals(second, known.trackOf(lower))
    }

    /** One song's question and the pass over all songs stay under their measured time bars. */
    @Test(timeout = 120_000L)
    fun oneQuestionAndTheWholePassStayUnderTheirBars() {
        /** The map under test. */
        val levels = PackedKnownLevels()
        for (song in 0 until SONGS) {
            levels.set(keyOf(song), levelOf(song))
        }
        /** The address of one song in the middle. */
        val one: String = keyOf(SONGS / 2)
        // Warm the code and the buffers once.
        repeat(100) { levels.get(one) }
        /** Shortest round of a thousand questions about one song. */
        var shortest: Long = Long.MAX_VALUE
        repeat(5) {
            /** When the round started. */
            val started: Long = System.nanoTime()
            var found = 0
            repeat(1_000) { if (levels.get(one) != null) found += 1 }
            shortest = minOf(shortest, (System.nanoTime() - started) / 1_000)
            assertTrue(found > 0)
        }
        /** When the pass over all started. */
        val passStarted: Long = System.nanoTime()
        var seen = 0
        for (song in 0 until SONGS) {
            if (levels.get(keyOf(song)) != null) seen += 1
        }
        /** Time of one pass over all songs. */
        val pass: Long = System.nanoTime() - passStarted
        println("packed known levels: one question $shortest ns, all $SONGS in ${pass / 1_000_000} ms")
        assertEquals(SONGS, seen)
        assertTrue("one question took $shortest ns", shortest <= ONE_LOOK_NANOS_CEILING)
        assertTrue("the whole pass took $pass ns", pass <= ALL_LOOKS_NANOS_CEILING)
    }
}

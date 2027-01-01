// What:     `package ...musicplayer` places these tests beside the code they check.
// Why:      The tests use the app's internal classes, which only this package sees.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `LastPlaceKeeper` decides when the last track and position are written, and stamps each save.
// Why:      It is the class under test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LastPlaceKeeper } from "./core/LastPlaceKeeper";
// ```
import dev.monochromatic.musicplayer.core.LastPlaceKeeper

// What:     `Session` is the immutable record of one save.
// Why:      The keeper takes one and returns it stamped.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `libraryMark` is the one-way digest under which a save names its library.
// Why:      The expected stamp is derived from it, not typed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { libraryMark } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.libraryMark

// What:     JUnit's equality assertion.
// Why:      Writes and stamps are compared as values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { strictEqual } from "node:assert";
// ```
import org.junit.Assert.assertEquals

// What:     JUnit's marker of one test case.
// Why:      The runner finds the cases by it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "node:test";
// ```
import org.junit.Test

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/music"

/** First invented track of that folder. */
private const val FIRST: String = "$FOLDER/document/first"

/** Second invented track of that folder. */
private const val SECOND: String = "$FOLDER/document/second"

/** When the keeper's writes and stamps are checked. */
class LastPlaceKeeperTest {
    /** Every write asked of the folder, as track, position and time. */
    private val written: MutableList<Triple<String, Double, Long>> = mutableListOf()

    /** Tasks the keeper asked to run later. */
    private val later: MutableList<() -> Unit> = mutableListOf()

    /** The invented clock, moved by each test. */
    private var now: Long = 100L

    /** How often the keeper asked for another save. */
    private var saves: Int = 0

    /** The keeper over the stand-ins. */
    private val keeper: LastPlaceKeeper = LastPlaceKeeper(
        keepInFolder = { _, track, position, time -> written.add(Triple(track, position, time)) },
        nowNanos = { now },
        later = { _, task -> later.add(task) },
        saveAgain = { saves += 1 },
    )

    /** Offers one save and returns the time it was stamped with. */
    private fun save(track: String, position: Double, playing: Boolean, leaving: Boolean = false): Long? =
        keeper.stamp(playSession(selected = track, positionSecs = position), playing, leaving).placeWrittenAtNanos

    @Test
    fun pauseTrackChangeAndLeavingTheFrontWriteAndTheSecondsBetweenDoNot() {
        save(FIRST, position = 0.0, playing = true)
        now = 200L
        save(FIRST, position = 7.4, playing = true)
        assertEquals("a second of playing writes nothing", 1, written.size)
        now = 300L
        save(FIRST, position = 9.8, playing = false)
        now = 400L
        save(SECOND, position = 0.0, playing = true)
        now = 500L
        save(SECOND, position = 3.0, playing = true, leaving = true)
        assertEquals(
            listOf(Triple(FIRST, 0.0, 100L), Triple(FIRST, 9.0, 300L), Triple(SECOND, 0.0, 400L), Triple(SECOND, 3.0, 500L)),
            written,
        )
    }

    @Test
    fun anUnchangedPlaceIsNotWrittenAgainAndKeepsItsTime() {
        save(FIRST, position = 9.0, playing = false)
        now = 200L
        assertEquals("the app's place carries the folder's time", 100L, save(FIRST, 9.5, playing = false, leaving = true))
        assertEquals(1, written.size)
    }

    @Test
    fun aRestoredPlaceIsNotWrittenBackAndKeepsTheFoldersTime() {
        keeper.restored(FIRST, positionSecs = 12.0, writtenAtNanos = 50L)
        assertEquals(50L, save(FIRST, position = 12.0, playing = false))
        save(FIRST, position = 13.0, playing = false)
        assertEquals("loading it was no change of track", emptyList<Triple<String, Double, Long>>(), written)
    }

    @Test
    fun aClockSetBackStillStampsTheLaterPlaceAsNewer() {
        keeper.seen(500L)
        now = 10L
        assertEquals(501L, save(FIRST, position = 1.0, playing = false))
        assertEquals(502L, save(SECOND, position = 1.0, playing = false))
    }

    @Test
    fun aRestoredTrackIsNoChangeOfTrackEvenWhenItsFirstSaveReadsAnotherSecond() {
        keeper.restored(FIRST, positionSecs = 12.0, writtenAtNanos = 50L)
        save(FIRST, position = 11.0, playing = false)
        assertEquals(emptyList<Triple<String, Double, Long>>(), written)
    }

    @Test
    fun theMediaLibraryIsStampedAndWritesNoFolder() {
        val saved: Session = keeper.stamp(playSession(selected = "content://media/external/audio/media/7"), false, true)
        assertEquals(libraryMark("content://media/external/audio/media/7"), saved.placeLibrary)
        assertEquals(now, saved.placeWrittenAtNanos)
        assertEquals(emptyList<Triple<String, Double, Long>>(), written)
    }

    @Test
    fun whilePlayingOneLaterSaveIsAskedAtATimeAndNonePaused() {
        save(FIRST, position = 1.0, playing = true)
        save(FIRST, position = 1.5, playing = true)
        assertEquals("one pending save serves both", 1, later.size)
        later.removeAt(0).invoke()
        assertEquals(1, saves)
        save(FIRST, position = 2.0, playing = false)
        assertEquals("nothing is scheduled while paused", emptyList<() -> Unit>(), later)
    }
}

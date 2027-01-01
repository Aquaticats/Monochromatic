// Cases of the saved track the media index lacks at launch: the library stands without a selection until the unseen
// folder walk finds that track, restores it paused at its saved second and gain unless somebody chose another track,
// and drops the wait when the walk finished without it.

// What:     `package dev.monochromatic.musicplayer` places these cases beside the controller they drive.
// Why:      the controller holds the waiting saved selection and restores it into the reconciled library.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure saved-session value.
// Why:      each case builds the saved session whose track the index listing lacks.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import kotlinx.coroutines.runBlocking` runs the suspending reconcile inside a test.
// Why:      `reconcileFromScan` builds the library off the main thread through a suspend call.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; the test waits for the async reconcile to finish
// ```
import kotlinx.coroutines.runBlocking

// What:     `import org.junit.Assert.assertEquals` compares two values in a case.
// Why:      the cases check the exact loaded track, seek, gain and index.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` checks a boolean that must be false.
// Why:      the stored selection must not be dropped before the walk can find the track.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertNull` checks that nothing is selected yet.
// Why:      the library stands without a selection while the walk runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertNull

// What:     `import org.junit.Assert.assertTrue` checks a boolean that must be true.
// Why:      the waiting selection and the restore decisions are checked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks each method as a JUnit case.
// Why:      Gradle runs only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `private const val SAVED_URI` names the saved track the index lacks.
// Why:      the cases reuse one invented address instead of a magic string.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_URI = "u-saved";
// ```
private const val SAVED_URI: String = "content://invented/album/saved"

// What:     `private const val OTHER_URI` names another library track.
// Why:      a newer choice of that row must win over the waiting saved track.
//
// In TS you'd write (pseudocode):
// ```ts
// const OTHER_URI = "u-other";
// ```
private const val OTHER_URI: String = "content://invented/album/other"

// What:     `private const val SAVED_SECOND` is the saved resume second of the waiting track.
// Why:      the restore must seek to this exact second, as a normal launch restore does.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_SECOND = 42.5;
// ```
private const val SAVED_SECOND: Double = 42.5

// What:     `private const val SAVED_GAIN` is the gain the saved session sealed with the track.
// Why:      the restored load must carry that gain before the cache answers.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_GAIN = 0.625;
// ```
private const val SAVED_GAIN: Float = 0.625f

/** Verifies the saved track that waits for the unseen folder walk to find it. */
class PlayerControllerPendingSelectionTest {
    /** The saved track once the walk has found it. */
    private val savedTrack: Track = Track(uri = SAVED_URI, displayPath = "Album/Saved.flac")

    /** Another track the index listing holds. */
    private val otherTrack: Track = Track(uri = OTHER_URI, displayPath = "Album/Other.flac")

    /** The index listing that lacks the saved track. */
    private val indexed: List<Track> = listOf(otherTrack)

    /** The saved session naming the track the index listing lacks. */
    private val saved: Session = playSession(
        selected = SAVED_URI,
        selectedDisplay = "Album/Saved.flac",
        positionSecs = SAVED_SECOND,
        selectedGain = SAVED_GAIN,
    )

    /** The saved track stays waiting while the library lacks it and restores when the walk lists it. */
    @Test(timeout = 10_000L)
    fun aSavedTrackTheIndexLacksRestoresWhenTheWalkFindsIt() = runBlocking {
        /** Engine that records the deferred load and seek. */
        val engine: ReportingAudioEngine = ReportingAudioEngine()
        /** Controller over the recording engine. */
        val controller: PlayerController = PlayerController(engine)
        controller.applySettings(saved)
        controller.beginLoad()
        controller.finishLoad(indexed, saved)
        assertNull(
            "no track is selected from an index listing that lacks the saved track",
            controller.uiState.currentIndex,
        )
        assertNull("nothing loads before the walk finds the saved track", controller.loadedUriSnapshot())
        assertTrue(
            "the controller keeps the saved selection waiting for the walk",
            controller.hasPendingSavedSelection(),
        )
        assertTrue("a save before the walk keeps the stored selection", controller.keepStoredSelectionWhenSaving(false))
        controller.reconcileFromScan(indexed + savedTrack, followCurrent = false)
        assertEquals(listOf(SAVED_URI to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
        assertEquals(listOf<Float?>(SAVED_GAIN), engine.loadSavedGains)
        assertEquals("the restored track is current", SAVED_URI, controller.loadedUriSnapshot())
        assertFalse("the wait ended once the track was restored", controller.hasPendingSavedSelection())
    }

    /** A newer choice of another track wins over the waiting saved track. */
    @Test(timeout = 10_000L)
    fun aNewerChoiceWinsOverTheWaitingSavedTrack() = runBlocking {
        /** Engine that records the newer choice and any wrong restore. */
        val engine: ReportingAudioEngine = ReportingAudioEngine()
        /** Controller over the recording engine. */
        val controller: PlayerController = PlayerController(engine)
        controller.beginLoad()
        controller.finishLoad(indexed, saved)
        controller.selectIndex(index = 0)
        assertEquals("the chosen row loads alone", listOf(OTHER_URI to false), engine.loads)
        controller.reconcileFromScan(indexed + savedTrack, followCurrent = false)
        assertEquals("the saved track is not restored over the newer choice", listOf(OTHER_URI to false), engine.loads)
        assertEquals(OTHER_URI, controller.loadedUriSnapshot())
        assertFalse(controller.hasPendingSavedSelection())
    }

    /** A walk that finished without the saved track drops the wait, so a later listing does not restore it. */
    @Test(timeout = 10_000L)
    fun aWalkThatDidNotFindTheTrackDropsTheWait() = runBlocking {
        /** Engine that records any later restore. */
        val engine: ReportingAudioEngine = ReportingAudioEngine()
        /** Controller over the recording engine. */
        val controller: PlayerController = PlayerController(engine)
        controller.beginLoad()
        controller.finishLoad(indexed, saved)
        controller.reconcileFromScan(indexed, followCurrent = false)
        assertTrue(
            "the wait survives a reconcile that did not reach the walk end",
            controller.hasPendingSavedSelection(),
        )
        controller.finishPendingSavedSelectionAfterWalk()
        assertFalse("the walk end drops the still-unfound selection", controller.hasPendingSavedSelection())
        controller.reconcileFromScan(indexed + savedTrack, followCurrent = false)
        assertTrue("the dropped selection never comes back", engine.loads.isEmpty())
    }
}

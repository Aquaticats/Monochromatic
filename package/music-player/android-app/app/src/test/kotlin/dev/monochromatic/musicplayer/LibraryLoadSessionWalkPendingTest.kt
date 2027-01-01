// Cases of a locked saved selection whose track the media index lacks: unlocking before or after the unseen folder
// walk finds that track restores it paused at its saved second and gain, and a newer choice still wins.

// What:     `package dev.monochromatic.musicplayer` places these cases beside `LibraryLoadSession`.
// Why:      the cases drive the load session, the controller and the folder walk reconcile together.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure saved-session value.
// Why:      the load session is built from plain saved values and sealed selection bytes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `import kotlinx.coroutines.runBlocking` runs the suspending unlock wait inside a test.
// Why:      `restoreWhenUnlocked` and `reconcileFromScan` are suspend calls.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent; the test waits for the async calls to finish
// ```
import kotlinx.coroutines.runBlocking

// What:     `import org.junit.Assert.assertEquals` compares two values in a case.
// Why:      the cases check the loaded track, seek and gain exactly.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` checks a boolean that must be false.
// Why:      no load may happen before the walk finds the saved track.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertTrue` checks a boolean that must be true.
// Why:      the deferred restore reports whether it restored the track.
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
// const SAVED_URI = "content://invented/beta/3";
// ```
private const val SAVED_URI: String = "content://invented/beta/3"

// What:     `private const val SAVED_DISPLAY` is the display path stored with the saved track.
// Why:      the sealed selection payload carries the name on its second line.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_DISPLAY = "Beta/Three.mp3";
// ```
private const val SAVED_DISPLAY: String = "Beta/Three.mp3"

// What:     `private const val OTHER_URI` names another track the index lists.
// Why:      a newer choice of it must win over the waiting saved track.
//
// In TS you'd write (pseudocode):
// ```ts
// const OTHER_URI = "content://invented/beta/4";
// ```
private const val OTHER_URI: String = "content://invented/beta/4"

// What:     `private const val SAVED_SECOND` is the saved resume second.
// Why:      the restore must seek to this exact second.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_SECOND = 7.25;
// ```
private const val SAVED_SECOND: Double = 7.25

// What:     `private const val SAVED_GAIN` is the gain sealed with the saved address.
// Why:      the restored load must carry that gain.
//
// In TS you'd write (pseudocode):
// ```ts
// const SAVED_GAIN = 0.625;
// ```
private const val SAVED_GAIN: Float = 0.625f

/** Verifies a locked saved selection waiting for the unseen folder walk. */
class LibraryLoadSessionWalkPendingTest {
    /** Engine that records loads, seeks and saved gains. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** Controller under test over [engine]. */
    private val controller: PlayerController = PlayerController(engine)

    /** The saved track once the walk finds it. */
    private val savedTrack: Track = Track(uri = SAVED_URI, displayPath = SAVED_DISPLAY)

    /** Another track the index listing holds. */
    private val otherTrack: Track = Track(uri = OTHER_URI, displayPath = "Beta/Four.mp3")

    /** The index listing that lacks the saved track. */
    private val indexed: List<Track> = listOf(otherTrack)

    /** Plain saved values of the load. */
    private val plainSession: Session = playSession(positionSecs = SAVED_SECOND)

    /** Read carrying the sealed selection bytes. */
    private val read: StoredSessionRead = StoredSessionRead(
        session = plainSession,
        sealedSelection = byteArrayOf(1),
    )

    /** Plaintext bytes the sealed selection opens to, with the saved gain on the third line. */
    private val openedBytes: ByteArray =
        "$SAVED_URI\n$SAVED_DISPLAY\ngain=${SAVED_GAIN.toRawBits()}".toByteArray(Charsets.UTF_8)

    /** A locked selection that opens before the walk end restores paused once the walk finds the track. */
    @Test(timeout = 10_000L)
    fun aLockedSelectionOpeningBeforeTheWalkEndRestoresWhenTheWalkFindsTheTrack() = runBlocking {
        /** Load session whose immediate open is locked and whose wait opens the saved bytes. */
        val loader: LibraryLoadSession = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Opened(plaintext = openedBytes) },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(indexed, resolved.session)
        /** Result of the deferred restore before any walk found the track. */
        val restored: DeferredSelectionRestore = loader.restoreWhenUnlocked()
        assertFalse("the saved track cannot restore before the walk lists it", restored.restored)
        assertTrue(
            "the controller keeps the opened selection waiting for the walk",
            controller.hasPendingSavedSelection(),
        )
        assertTrue("nothing loads before the walk finds the track", engine.loads.isEmpty())
        controller.reconcileFromScan(indexed + savedTrack, followCurrent = false)
        assertEquals(listOf(SAVED_URI to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
        assertEquals(listOf<Float?>(SAVED_GAIN), engine.loadSavedGains)
        assertEquals(SAVED_URI, controller.loadedUriSnapshot())
    }

    /** A locked selection that opens after the walk found the track restores from the walked library. */
    @Test(timeout = 10_000L)
    fun aLockedSelectionOpeningAfterTheWalkEndRestoresFromTheWalkedLibrary() = runBlocking {
        /** Load session whose immediate open is locked and whose wait opens the saved bytes. */
        val loader: LibraryLoadSession = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Opened(plaintext = openedBytes) },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(indexed, resolved.session)
        controller.reconcileFromScan(indexed + savedTrack, followCurrent = false)
        assertEquals("the walked library listed the saved track", 1, controller.indexOfUri(SAVED_URI))
        assertTrue("nothing restored yet while the selection was locked", engine.loads.isEmpty())
        /** Result of the deferred restore after the walk ended. */
        val restored: DeferredSelectionRestore = loader.restoreWhenUnlocked()
        assertTrue("the opened selection restores from the walked library", restored.restored)
        assertEquals(listOf(SAVED_URI to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
        assertEquals(listOf<Float?>(SAVED_GAIN), engine.loadSavedGains)
    }
}

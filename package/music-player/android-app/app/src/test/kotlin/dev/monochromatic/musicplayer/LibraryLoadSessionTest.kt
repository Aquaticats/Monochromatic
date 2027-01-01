// Cases of the library load finishing without waiting for the keystore and restoring a locked saved selection paused
// after unlock, unless a newer choice or playback exists.

// What:     `package dev.monochromatic.musicplayer` places this test beside `LibraryLoadSession`, which it drives.
// Why:      `SessionStore` and `PlayerController` use Android logging and resources under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.Session
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Gain the invented saved track is known to have. */
private const val SAVED_TRACK_GAIN: Float = 0.625f

/** Verifies the non-waiting load finish and the deferred paused restore of a locked saved selection. */
@RunWith(RobolectricTestRunner::class)
class LibraryLoadSessionTest {
    /** Engine double that records loads and seeks. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller: PlayerController = PlayerController(engine)

    /** URI of the saved track. */
    private val savedUri: String = "content://invented/beta/3"

    /** Display path stored beside [savedUri]. */
    private val savedDisplay: String = "Beta/Three.mp3"

    /** Track the library lists under [savedUri]. */
    private val savedTrack: Track = Track(uri = savedUri, displayPath = savedDisplay)

    /** A second library track for a newer choice. */
    private val otherTrack: Track = Track(uri = "content://invented/beta/4", displayPath = "Beta/Four.mp3")

    /** Saved session plain values: the saved second. */
    private val plainSession: Session = playSession(positionSecs = 7.25)

    /** Plaintext bytes the sealed selection opens to. */
    private val openedBytes: ByteArray = "$savedUri\n$savedDisplay".toByteArray(Charsets.UTF_8)

    /** Stored read with a sealed selection for every case. */
    private val read: StoredSessionRead = StoredSessionRead(
        session = plainSession,
        sealedSelection = byteArrayOf(1),
    )

    /** The load resolves to locked at once without touching the waiting open. */
    @Test(timeout = 10_000L)
    fun theLibraryLoadFinishesLockedWithoutWaitingForTheKeystore() {
        /** Number of times the waiting open was called. */
        var awaitCalls: Int = 0
        /** Load session whose immediate open reports locked and whose wait must not run during the load. */
        val loader = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = {
                awaitCalls += 1
                SelectionOpen.Locked
            },
        )
        /** Session the load finishes with. */
        val resolved: SessionForLoad = loader.resolveNow()
        assertTrue("the load reports the stored selection locked", resolved.selectionLocked)
        assertFalse(resolved.selectionUnusable)
        assertEquals("the plain saved second survives", 7.25, resolved.session.positionSecs, 0.0)
        assertEquals("the locked load waits for no keystore answer", 0, awaitCalls)
    }

    /** A locked selection that opens later restores the saved track paused at its saved second. */
    @Test(timeout = 10_000L)
    fun aLockedSavedSelectionRestoresPausedAfterUnlock() {
        /** Load session whose immediate open is locked and whose wait opens the saved bytes. */
        val loader = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Opened(plaintext = openedBytes) },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(listOf(savedTrack, otherTrack), resolved.session)
        assertFalse("the library load finished while the selection stayed locked", controller.uiState.loading)
        assertTrue("no track loads before the saved selection opens", engine.loads.isEmpty())
        /** Result of the deferred restore after unlock. */
        val restored: DeferredSelectionRestore = runBlocking { loader.restoreWhenUnlocked() }
        assertTrue("the deferred restore reports a restored track", restored.restored)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf(7.25), engine.seeks)
        assertEquals("the saved track is current", savedUri, controller.loadedUriSnapshot())
        assertFalse("the restored track stays paused", engine.playing)
    }

    /** A locked selection that opens later restores the saved track with the gain sealed with its address. */
    @Test(timeout = 10_000L)
    fun aLockedSavedSelectionRestoresWithItsSavedGainAfterUnlock() {
        /** Plaintext bytes the sealed selection opens to, carrying the saved gain on its third line. */
        val withGainBytes: ByteArray =
            "$savedUri\n$savedDisplay\ngain=${SAVED_TRACK_GAIN.toRawBits()}".toByteArray(Charsets.UTF_8)
        /** Load session whose immediate open is locked and whose wait opens the bytes with the gain. */
        val loader = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Opened(plaintext = withGainBytes) },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(listOf(savedTrack, otherTrack), resolved.session)
        /** Result of the deferred restore after unlock. */
        val restored: DeferredSelectionRestore = runBlocking { loader.restoreWhenUnlocked() }
        assertTrue("the deferred restore reports a restored track", restored.restored)
        assertEquals(listOf<Float?>(SAVED_TRACK_GAIN), engine.loadSavedGains)
    }

    /** A paused row chosen while the cache was locked wins over the saved track when it opens. */
    @Test(timeout = 10_000L)
    fun aNewerPausedChoiceIsNotReplacedWhenTheSavedSelectionOpens() {
        /** Load session whose immediate open is locked and whose wait opens the saved bytes. */
        val loader = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Opened(plaintext = openedBytes) },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(listOf(savedTrack, otherTrack), resolved.session)
        controller.selectIndex(index = 1)
        assertEquals(listOf(otherTrack.uri to false), engine.loads)
        /** Result of the deferred restore after unlock. */
        val restored: DeferredSelectionRestore = runBlocking { loader.restoreWhenUnlocked() }
        assertFalse("the newer choice is kept instead of restoring the saved track", restored.restored)
        assertEquals(listOf(otherTrack.uri to false), engine.loads)
        assertEquals(otherTrack.uri, controller.loadedUriSnapshot())
    }

    /** A playback chosen while the cache was locked wins over the saved track when it opens. */
    @Test(timeout = 10_000L)
    fun aNewerPlayIsNotReplacedWhenTheSavedSelectionOpens() {
        /** Load session whose immediate open is locked and whose wait opens the saved bytes. */
        val loader = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Opened(plaintext = openedBytes) },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(listOf(savedTrack, otherTrack), resolved.session)
        controller.playIndex(index = 1)
        assertEquals(listOf(otherTrack.uri to true), engine.loads)
        /** Result of the deferred restore after unlock. */
        val restored: DeferredSelectionRestore = runBlocking { loader.restoreWhenUnlocked() }
        assertFalse("the newer playback is kept instead of restoring the saved track", restored.restored)
        assertEquals(listOf(otherTrack.uri to true), engine.loads)
        assertEquals(otherTrack.uri, controller.loadedUriSnapshot())
    }

    /** A wait that ends still locked restores nothing and loads no track. */
    @Test(timeout = 10_000L)
    fun aWaitThatEndsLockedRestoresNothing() {
        /** Load session whose wait ends locked. */
        val loader = LibraryLoadSession(
            controller = controller,
            read = read,
            openNow = { SelectionOpen.Locked },
            awaitOpen = { SelectionOpen.Locked },
        )
        /** Session the load finishes with while the selection is locked. */
        val resolved: SessionForLoad = loader.resolveNow()
        controller.beginLoad()
        controller.finishLoad(listOf(savedTrack), resolved.session)
        /** Result of the deferred wait that ended locked. */
        val restored: DeferredSelectionRestore = runBlocking { loader.restoreWhenUnlocked() }
        assertEquals(SelectionOpen.Locked, restored.open)
        assertFalse(restored.restored)
        assertTrue("no track loads when the wait ends locked", engine.loads.isEmpty())
    }
}

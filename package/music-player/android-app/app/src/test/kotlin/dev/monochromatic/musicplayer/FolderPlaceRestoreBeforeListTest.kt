// A folder's place that arrives before the list stands loads its song at once, and the list adopts it.
package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.FolderPlace
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.buildLibrary
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/music"

/** Address of the folder's saved song. */
private const val SAVED_URI: String = "$FOLDER/document/saved"

/** Display path of the folder's saved song. */
private const val SAVED_DISPLAY: String = "Saved.flac"

/** Second the folder's place asks to resume at. */
private const val SAVED_SECOND: Double = 30.0

/** Cases of the place arriving before the kept list stands. */
class FolderPlaceRestoreBeforeListTest {
    /** Applies a folder place to [controller] while no list stands yet. */
    private suspend fun restoreBeforeList(controller: PlayerController): RestoreOutcome =
        FolderPlaceRestore(
            controller = controller,
            keeper = LastPlaceKeeper({ _, _, _, _ -> }, { 0L }, { _, _ -> }, {}),
            walkEnded = { false },
        ).apply(
            FolderPlaceQuestion(
                folder = FOLDER,
                read = StoredSessionRead(session = Session(), sealedSelection = null),
                answer = CompletableDeferred(FolderPlace(SAVED_URI, SAVED_DISPLAY, SAVED_SECOND, 10L)),
                openNow = { SelectionOpen.Unusable },
                awaitOpen = { SelectionOpen.Unusable },
                requestNumber = controller.requestNumber,
            ),
        )

    @Test(timeout = 10_000L)
    fun thePlaceArrivingBeforeTheListLoadsItsSongAtOnce() = runBlocking {
        /** Engine that records loads and seeks. */
        val engine = ReportingAudioEngine()
        /** Controller with no list yet. */
        val controller = PlayerController(engine)
        /** The folder's saved song. */
        val saved = Track(uri = SAVED_URI, displayPath = SAVED_DISPLAY)
        controller.beginLoad()
        restoreBeforeList(controller)
        assertEquals("the song loads before the list stands", listOf(saved.uri to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
        assertEquals(saved.uri, controller.loadedUriSnapshot())
        assertFalse(controller.hasPendingSavedSelection())
        controller.finishLoad(listOf(saved), Session())
        assertEquals("the list adopts the song without loading it again", listOf(saved.uri to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
        assertEquals(saved.uri, controller.loadedUriSnapshot())
        assertFalse(controller.hasPendingSavedSelection())
    }

    @Test(timeout = 10_000L)
    fun thePlaceArrivingBeforeAnOpenedListLoadsItsSongAtOnce() = runBlocking {
        /** Engine that records loads and seeks. */
        val engine = ReportingAudioEngine()
        /** Controller with no list yet. */
        val controller = PlayerController(engine)
        /** The folder's saved song. */
        val saved = Track(uri = SAVED_URI, displayPath = SAVED_DISPLAY)
        controller.beginLoad()
        restoreBeforeList(controller)
        controller.openBuilt(buildLibrary(listOf(saved)), feedSearch = false)
        assertEquals(listOf(saved.uri to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
        assertEquals(saved.uri, controller.loadedUriSnapshot())
        assertFalse(controller.hasPendingSavedSelection())
    }
}

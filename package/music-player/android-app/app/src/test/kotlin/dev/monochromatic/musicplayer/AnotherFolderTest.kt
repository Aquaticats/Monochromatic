// Whatever sounds keeps its name and its controls across a change of list: another folder stops it, and the same
// folder read again, or a list that lacks it for now, leaves it playing and named.
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.buildLibrary
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Invented chosen folder that plays first. */
private const val OLD_FOLDER: String = "content://invented/tree/old"

/** Invented folder opened while the first one plays. */
private const val NEW_FOLDER: String = "content://invented/tree/new"

@RunWith(RobolectricTestRunner::class)
class AnotherFolderTest {
    private val engine = HeldOpenEngine()

    private val controller = PlayerController(engine)

    private val old: Track = Track(uri = "$OLD_FOLDER/document/a", displayPath = "Alpha/Heard.mp3")

    private val other: Track = Track(uri = "$NEW_FOLDER/document/b", displayPath = "Beta/Other.mp3")

    private fun playOld() {
        controller.listsFolder(OLD_FOLDER)
        controller.openLibrary(listOf(old))
        controller.playIndex(0)
    }

    /** Name the media session gives the track it shows, or null when it shows none. */
    private fun sessionTitle(): String? {
        val snapshot: PlaybackSnapshot = controller.snapshot()
        return snapshot.currentIndex?.let { index -> snapshot.items[index].title }
    }

    @Test
    fun anotherFolderStopsTheTrackAndShowsNothingPlaying() {
        playOld()
        assertTrue(controller.openFolder(NEW_FOLDER))
        assertNull("the engine still holds the old track", engine.loadedUri)
        assertFalse("something sounds", engine.playing)
        assertFalse(controller.uiState.playing)
        assertNull(controller.uiState.currentIndex)
        assertNull(sessionTitle())
        assertEquals("the old list stays tappable", 0, controller.uiState.queueSize)
    }

    @Test
    fun theSameFolderOpenedAgainKeepsWhatPlays() {
        playOld()
        assertFalse(controller.openFolder(OLD_FOLDER))
        controller.openBuilt(buildLibrary(listOf(old)), feedSearch = false)
        assertEquals(old.uri, engine.loadedUri)
        assertTrue(engine.playing)
        assertEquals(0, controller.uiState.currentIndex)
        assertEquals("Heard", sessionTitle())
    }

    @Test
    fun theFolderSavedPlaceDoesNotTakeOverFromWhatPlaysAfterAReread() {
        playOld()
        val saved: Track = Track(uri = "$OLD_FOLDER/document/s", displayPath = "Alpha/Saved.mp3")
        controller.openFolder(OLD_FOLDER)
        controller.openBuilt(buildLibrary(listOf(old, saved)), feedSearch = false)
        assertFalse(controller.restoreSavedSelectionAfterUnlock(playSession(selected = saved.uri)))
        assertEquals(old.uri, engine.loadedUri)
        assertTrue(engine.playing)
    }

    @Test
    fun aTrackOpeningThatTheNewListLacksIsGivenUp() {
        playOld()
        controller.openLibrary(listOf(old, other))
        controller.activateRow(1, autoPlayOnSelect = true)
        assertEquals(other.uri, engine.openingUri)
        controller.openBuilt(buildLibrary(listOf(old)), feedSearch = false)
        assertNull("it would take over unnamed", engine.openingUri)
        assertEquals("Heard", sessionTitle())
    }

    @Test
    fun aTrackTappedWhileTheNewListStillGrowsKeepsItsRow() {
        playOld()
        controller.openFolder(NEW_FOLDER)
        controller.openBuilt(buildLibrary(listOf(other)), feedSearch = false)
        controller.playIndex(0)
        controller.openBuilt(
            buildLibrary(listOf(other, Track(uri = "$NEW_FOLDER/document/c", displayPath = "Beta/Late.mp3"))),
            feedSearch = false,
        )
        assertEquals(other.uri, engine.loadedUri)
        assertEquals(other.uri, controller.currentSession().selected)
        assertEquals("Other", sessionTitle())
    }

    @Test
    fun aListWithoutTheHeardTrackLeavesItNamed() {
        playOld()
        controller.openBuilt(buildLibrary(listOf(other)), feedSearch = false)
        assertEquals(old.uri, engine.loadedUri)
        assertEquals("Heard", sessionTitle())
    }

    @Test
    fun aTrackResumedBeforeTheLibraryIsThereKeepsItsName() {
        controller.resumeTrack(uri = old.uri, positionSecs = 0.0, displayPath = old.displayPath)
        controller.openBuilt(buildLibrary(listOf(other)), feedSearch = false)
        assertEquals(old.uri, engine.loadedUri)
        assertEquals("Heard", sessionTitle())
    }
}

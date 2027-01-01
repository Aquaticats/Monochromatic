// A folder whose name starts with half an emoji opens, keeps its page across a rescan, and plays through the shared queue.
package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Test

/** Invented folder name starting with the high half of an emoji. */
private const val HALF_CHARACTER_FOLDER: String = "\uD83D mix"

/** The folder shown beside it. */
private const val OTHER_FOLDER: String = "Other"

class HalfCharacterFolderTest {
    /** The app opens the half-character folder through the shared queue and keeps showing it after a rescan. */
    @Test
    fun theFolderOpensKeepsItsPageAndPlaysThroughTheSharedQueue() {
        val engine = ReportingAudioEngine()
        val controller = PlayerController(engine)
        val first = Track(uri = "content://invented/half/one", displayPath = "$HALF_CHARACTER_FOLDER/one.flac")
        val other = Track(uri = "content://invented/other/one", displayPath = "$OTHER_FOLDER/one.flac")
        controller.openLibrary(listOf(first, other))
        val halfPage = controller.uiState.pageLabels.indexOf(HALF_CHARACTER_FOLDER)
        controller.selectPage(halfPage)
        assertEquals(HALF_CHARACTER_FOLDER, controller.uiState.pageLabels[controller.uiState.selectedPage])
        controller.reconcileLibrary(
            listOf(first, other, Track(uri = "content://invented/half/two", displayPath = "$HALF_CHARACTER_FOLDER/two.flac")),
        )
        assertEquals(HALF_CHARACTER_FOLDER, controller.uiState.pageLabels[controller.uiState.selectedPage])
        controller.playIndex(0)
        assertNotNull("the folder's song started", engine.loadedUri)
        assertEquals(first.uri, engine.loadedUri)
    }
}

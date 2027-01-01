package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.FolderPlace
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.buildLibrary
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/music"

/** Path of the song whose place the folder holds. */
private const val PLACE_PATH: String = "B/Saved.flac"

/** Paths of the songs beside it, one sorted before and one after. */
private val OTHER_PATHS: List<String> = listOf("A/First.flac", "C/Last.flac")

/** Second the folder's place asks to resume at. */
private const val SAVED_SECOND: Double = 30.0

/** Cases of a place whose folder named only the path, with the library held as one packed list. */
@RunWith(RobolectricTestRunner::class)
class FolderPlaceInAPackedListTest {
    /** Address of the song at [path], which follows no path: its provider numbers its songs. */
    private fun addressOf(path: String): String = "content://invented/document/${path.hashCode()}"

    /** Controller over a packed list of the songs at [paths], loading into [engine]. */
    private fun controllerOver(engine: ReportingAudioEngine, paths: List<String>): PlayerController {
        /** Rows of the list. */
        val builder = PackedTracksBuilder()
        for (path in paths) {
            builder.add(uri = addressOf(path), displayPath = path, sizeBytes = 1L, modifiedMs = 1L)
        }
        /** Controller under test. */
        val controller = PlayerController(engine)
        controller.openBuilt(buildLibrary(LibraryRows(builder.snapshot())), feedSearch = false)
        assertTrue("the library is one packed list", controller.listedRows() is PackedBacked)
        return controller
    }

    /** Applies the folder's place, which carries a path and no address, to [controller]. */
    private suspend fun restore(controller: PlayerController): RestoreOutcome =
        FolderPlaceRestore(
            controller = controller,
            keeper = LastPlaceKeeper({ _, _, _, _ -> }, { 0L }, { _, _ -> }, {}),
            walkEnded = { false },
        ).apply(
            FolderPlaceQuestion(
                folder = FOLDER,
                read = StoredSessionRead(session = playSession(), sealedSelection = null),
                answer = CompletableDeferred(FolderPlace(null, PLACE_PATH, SAVED_SECOND, 10L)),
                openNow = { SelectionOpen.Unusable },
                awaitOpen = { SelectionOpen.Unusable },
                requestNumber = controller.requestNumber,
            ),
        )

    @Test(timeout = 10_000L)
    fun aPathWithoutAnAddressIsFoundInThePackedList() = runBlocking {
        /** Engine that records loads and seeks. */
        val engine = ReportingAudioEngine()
        /** Controller whose list holds the song. */
        val controller = controllerOver(engine, OTHER_PATHS + PLACE_PATH)
        restore(controller)
        assertEquals(listOf(addressOf(PLACE_PATH) to false), engine.loads)
        assertEquals(listOf(SAVED_SECOND), engine.seeks)
    }

    @Test(timeout = 10_000L)
    fun aPathThePackedListDoesNotHoldSelectsNothing() = runBlocking {
        /** Engine that records loads and seeks. */
        val engine = ReportingAudioEngine()
        /** Controller whose list lacks the song. */
        val controller = controllerOver(engine, OTHER_PATHS)
        /** What the restore chose. */
        val outcome: RestoreOutcome = restore(controller)
        assertEquals(null, outcome.session)
        assertTrue("nothing is loaded", engine.loads.isEmpty())
    }
}

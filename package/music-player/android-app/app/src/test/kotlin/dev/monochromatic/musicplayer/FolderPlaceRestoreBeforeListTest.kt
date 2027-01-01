// A folder's place that arrives before the list stands loads its song at once, and the list adopts it.
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.FolderPlace
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.Session
import dev.monochromatic.musicplayer.core.UnplayableReport
import dev.monochromatic.musicplayer.core.buildLibrary
import kotlinx.coroutines.CompletableDeferred
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Invented chosen folder. */
private const val FOLDER: String = "content://invented/tree/music"

/** Address of the folder's saved song. */
private const val SAVED_URI: String = "$FOLDER/document/saved"

/** Display path of the folder's saved song. */
private const val SAVED_DISPLAY: String = "Saved.flac"

/** Second the folder's place asks to resume at. */
private const val SAVED_SECOND: Double = 30.0

/** Level gain the saved session sealed with its song. */
private const val SAVED_GAIN: Float = 0.625f

/** Another song of the folder. */
private const val OTHER_URI: String = "$FOLDER/document/other"

/** Cases of the place arriving before the list stands, under Robolectric because a failed load logs through Log. */
@RunWith(RobolectricTestRunner::class)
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
                read = StoredSessionRead(session = playSession(), sealedSelection = null),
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
        controller.finishLoad(listOf(saved), playSession())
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

    @Test(timeout = 10_000L)
    fun aSavedSongGoneBeforeTheListIsNotReportedAndLoadsNoOtherSong() = runBlocking {
        /** Engine that records loads and fails the saved song. */
        val engine = ReportingAudioEngine()
        engine.unreadable += SAVED_URI
        /** Controller whose saved song fails before any list stands. */
        val controller = PlayerController(engine)
        /** Reports of unplayable files, which must stay empty. */
        val reports: MutableList<UnplayableReport> = mutableListOf()
        controller.onUnplayableFiles = { report -> reports.add(report) }
        controller.beginLoad()
        restoreBeforeList(controller)
        assertTrue("the saved selection waits for the list again", controller.hasPendingSavedSelection())
        controller.finishLoad(listOf(Track(uri = OTHER_URI, displayPath = "Other.flac")), playSession())
        assertEquals("no file was reported", emptyList<UnplayableReport>(), reports)
        assertEquals("no other song loaded", listOf(SAVED_URI to false), engine.loads)
        assertNull("nothing is selected when the list lacks the song", controller.uiState.currentIndex)
        assertNull(controller.loadedUriSnapshot())
        controller.finishPendingSavedSelectionAfterWalk()
        assertFalse(controller.hasPendingSavedSelection())
    }

    @Test(timeout = 10_000L)
    fun anEarlyLoadThatTimesOutWaitsAndLoadsOnceMoreWhenTheListHoldsTheSong() = runBlocking {
        /** Engine that records loads and seeks. */
        val engine = ReportingAudioEngine()
        /** Controller whose early saved load times out. */
        val controller = PlayerController(engine)
        /** Reports of unplayable files, which must stay empty. */
        val reports: MutableList<UnplayableReport> = mutableListOf()
        controller.onUnplayableFiles = { report -> reports.add(report) }
        /** The saved song. */
        val saved = Track(uri = SAVED_URI, displayPath = SAVED_DISPLAY)
        /** Saved session with its second and level. */
        val session = playSession(
            selected = SAVED_URI,
            selectedDisplay = SAVED_DISPLAY,
            positionSecs = SAVED_SECOND,
            selectedGain = SAVED_GAIN,
        )
        controller.beginLoad()
        assertTrue(controller.restoreSavedSelectionAfterUnlock(session))
        engine.reportFailure(LoadFailure.TIMED_OUT)
        assertTrue("the saved selection waits for the list again", controller.hasPendingSavedSelection())
        controller.finishLoad(listOf(saved), playSession())
        assertEquals("the song loads once more", listOf(SAVED_URI to false, SAVED_URI to false), engine.loads)
        assertEquals("both loads kept the saved level", listOf<Float?>(SAVED_GAIN, SAVED_GAIN), engine.loadSavedGains)
        assertEquals("the saved second is sought again", listOf(SAVED_SECOND, SAVED_SECOND), engine.seeks)
        assertEquals(saved.uri, controller.loadedUriSnapshot())
        assertEquals(0, controller.uiState.currentIndex)
        assertEquals(emptyList<UnplayableReport>(), reports)
    }

    @Test(timeout = 10_000L)
    fun aTapAfterTheEarlyLoadFailedStaysWhenTheListStands() = runBlocking {
        /** Engine that records loads and fails the saved song. */
        val engine = ReportingAudioEngine()
        engine.unreadable += SAVED_URI
        /** Controller where a person taps another song after the failure. */
        val controller = PlayerController(engine)
        /** Reports of unplayable files, which must stay empty. */
        val reports: MutableList<UnplayableReport> = mutableListOf()
        controller.onUnplayableFiles = { report -> reports.add(report) }
        /** The song the person taps. */
        val other = Track(uri = OTHER_URI, displayPath = "Other.flac")
        controller.beginLoad()
        restoreBeforeList(controller)
        assertEquals("the early failure says nothing", emptyList<UnplayableReport>(), reports)
        controller.reconcileLibrary(listOf(other), feedSearch = false)
        controller.selectIndex(0)
        controller.finishLoad(listOf(other), playSession())
        assertEquals(listOf(SAVED_URI to false, OTHER_URI to false), engine.loads)
        assertEquals(other.uri, controller.loadedUriSnapshot())
        assertEquals(0, controller.uiState.currentIndex)
        assertFalse(controller.hasPendingSavedSelection())
        assertEquals(emptyList<UnplayableReport>(), reports)
    }

    @Test(timeout = 10_000L)
    fun anEarlyLoadFailingAfterTheListStandsLoadsItsRowOnceAndASecondFailureIsReported() = runBlocking {
        /** Engine that records loads and seeks. */
        val engine = ReportingAudioEngine()
        /** Controller whose early saved load fails after the list stands. */
        val controller = PlayerController(engine)
        /** Reports of unplayable files. */
        val reports: MutableList<UnplayableReport> = mutableListOf()
        controller.onUnplayableFiles = { report -> reports.add(report) }
        /** The saved song. */
        val saved = Track(uri = SAVED_URI, displayPath = SAVED_DISPLAY)
        controller.beginLoad()
        restoreBeforeList(controller)
        controller.openBuilt(buildLibrary(listOf(saved)), feedSearch = false)
        engine.reportFailure(LoadFailure.TIMED_OUT)
        assertEquals(
            "the song loads once more by its row",
            listOf(SAVED_URI to false, SAVED_URI to false),
            engine.loads,
        )
        assertEquals("the saved second is sought again", listOf(SAVED_SECOND, SAVED_SECOND), engine.seeks)
        assertEquals("the saved row is selected", 0, controller.uiState.currentIndex)
        assertEquals(saved.uri, controller.loadedUriSnapshot())
        assertEquals("the early failure says nothing", emptyList<UnplayableReport>(), reports)
        engine.reportFailure(LoadFailure.TIMED_OUT)
        assertEquals(
            "the second failure is reported once",
            listOf(UnplayableReport(listOf(SAVED_DISPLAY), timedOut = true)),
            reports,
        )
    }

    @Test(timeout = 10_000L)
    fun anEarlyLoadFailingAfterAListWithoutTheSongStaysSilent() = runBlocking {
        /** Engine that records loads. */
        val engine = ReportingAudioEngine()
        /** Controller whose early saved load fails after a list without the song stands. */
        val controller = PlayerController(engine)
        /** Reports of unplayable files, which must stay empty. */
        val reports: MutableList<UnplayableReport> = mutableListOf()
        controller.onUnplayableFiles = { report -> reports.add(report) }
        controller.beginLoad()
        restoreBeforeList(controller)
        controller.openBuilt(buildLibrary(listOf(Track(uri = OTHER_URI, displayPath = "Other.flac"))), false)
        engine.reportFailure(LoadFailure.TIMED_OUT)
        assertEquals("no other song loaded", listOf(SAVED_URI to false), engine.loads)
        assertEquals("nothing was reported", emptyList<UnplayableReport>(), reports)
        assertNull("nothing is selected", controller.uiState.currentIndex)
        assertNull(controller.loadedUriSnapshot())
    }
}

// Cases of `PlayerController.resumeTrack`: a Play request that reached a session holding nothing loads the saved
// track paused at its saved second, makes it current when the library holds it, and keeps it playing when the scan
// lands afterwards (D86 restores the folder, the track and the position, paused).

// What:     `package dev.monochromatic.musicplayer` places this test beside `PlayerController`, which it drives.
// Why:      The controller's state, the queue and the engine calls are all reachable here with a test double.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.Session
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Gain the invented saved track is known to have. */
private const val SAVED_TRACK_GAIN: Float = 0.625f

// What:     `class PlayerControllerResumeTest` groups the cases of the resume load.
// Why:      This is the one place the media Play key's answer touches the engine, so the paused load, the seek and the
//           following Play are pinned together.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("resumeTrack", () => { /* cases */ });
// ```
/** Verifies the resume load: paused at the saved second, current when the library holds it, gone when the file is. */
class PlayerControllerResumeTest {
    /** Engine double that records loads and seeks and reports load failures. */
    private val engine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller = PlayerController(engine)

    /** URI of the saved track, which lives in the second folder of the library below. */
    private val savedUri: String = "content://invented/beta/3"

    /** The invented library: two folders, the saved track third inside the second one. */
    private val twoFolders: List<Track> = listOf(
        Track(uri = "content://invented/alpha/1", displayPath = "Alpha/One.mp3"),
        Track(uri = "content://invented/alpha/2", displayPath = "Alpha/Two.mp3"),
        Track(uri = "content://invented/beta/3", displayPath = "Beta/Three.mp3"),
        Track(uri = "content://invented/beta/4", displayPath = "Beta/Four.mp3"),
    )

    /** Opens the two-folder library, so the controller is past its load and shows the first folder. */
    private fun openTwoFolders() {
        controller.openLibrary(twoFolders)
    }

    /** The resume loads the saved track paused at the saved second and makes it current. */
    @Test
    fun aResumedTrackLoadsPausedAtItsSavedSecond() {
        openTwoFolders()
        controller.resumeTrack(uri = savedUri, positionSecs = 42.5)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf(42.5), engine.seeks)
        assertEquals(2, controller.uiState.currentIndex)
        assertFalse(controller.uiState.playing)
        assertFalse(engine.playing)
    }

    /** D86 restores the folder too: the resumed track's folder is the page on screen. */
    @Test
    fun aResumedTrackBringsItsFolderOnScreen() {
        openTwoFolders()
        assertEquals("Alpha", controller.uiState.pageLabels[controller.uiState.selectedPage])
        controller.resumeTrack(uri = savedUri, positionSecs = 7.0)
        assertEquals("Beta", controller.uiState.pageLabels[controller.uiState.selectedPage])
    }

    /** The Play that follows the resume starts the loaded track instead of loading one again. */
    @Test
    fun thePlayAfterAResumeStartsTheResumedTrack() {
        openTwoFolders()
        controller.resumeTrack(uri = savedUri, positionSecs = 42.5)
        controller.setPlayWhenReady(play = true)
        assertTrue(engine.playing)
        assertTrue(controller.uiState.playing)
        assertEquals("no second load", 1, engine.loads.size)
        assertEquals(listOf(42.5), engine.seeks)
    }

    /**
     * The device sequence of 2026-12-03: the media Play key resumes the saved track while a scan runs, and the next
     * scan batch does not hold that track. The batch must neither drop it nor hide it from the media session, and the
     * batch that lists it must adopt it.
     */
    @Test
    fun aScanBatchThatDoesNotHoldTheResumedTrackKeepsItPlaying() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = 5.461)
        controller.setPlayWhenReady(play = true)
        assertTrue("the play request starts the saved track", engine.playing)
        controller.reconcileLibrary(listOf(Track(uri = "content://invented/alpha/1", displayPath = "Alpha/One.mp3")))
        assertEquals("the batch keeps the resumed track loaded", savedUri, controller.loadedUriSnapshot())
        assertTrue("the resumed track keeps playing", engine.playing)
        assertEquals(
            "the session still holds the resumed track",
            listOf(savedUri),
            controller.snapshot().items.map { item -> item.uri },
        )
        assertNull("the library names no current track yet", controller.uiState.currentIndex)
        controller.reconcileLibrary(twoFolders)
        assertEquals("the batch that lists it makes it current", 2, controller.uiState.currentIndex)
        assertEquals("the scan loads nothing again", 1, engine.loads.size)
        assertTrue("it plays on", engine.playing)
    }

    /** A resumed track the library does not list yet is shown under the display path the session saved for it. */
    @Test
    fun aResumedTrackOutsideTheLibraryIsShownUnderItsSavedName() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = 5.461, displayPath = "Beta/Three.mp3")
        val row = controller.snapshot().items.single()
        assertEquals("the row is the saved track", savedUri, row.uri)
        assertEquals("the row is named as the library names that file", "Three", row.title)
        assertEquals("the row is the current one", 0, controller.snapshot().currentIndex)
    }

    /** A saved session from before the name was stored shows the file's URI segment until the scan names the track. */
    @Test
    fun aResumedTrackWithNoSavedNameShowsItsUriSegment() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = 5.461)
        assertEquals("the row falls back to the last segment of the URI", "3", controller.snapshot().items.single().title)
    }

    /** A media-key resume loads the saved track with the saved session's gain. */
    @Test
    fun aResumedTrackLoadsWithTheSavedSessionGain() {
        openTwoFolders()
        controller.resumeTrack(uri = savedUri, positionSecs = 42.5, savedGain = SAVED_TRACK_GAIN)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf<Float?>(SAVED_TRACK_GAIN), engine.loadSavedGains)
    }

    /** The launch restore loads the saved track paused with the saved session's gain. */
    @Test
    fun theLaunchRestoreLoadsWithTheSavedSessionGain() {
        controller.finishLoad(
            tracks = twoFolders,
            session = playSession(selected = savedUri, positionSecs = 5.0, selectedGain = SAVED_TRACK_GAIN),
        )
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf<Float?>(SAVED_TRACK_GAIN), engine.loadSavedGains)
    }

    /** A saved session carries the engine's known gain and none for an unmeasured track. */
    @Test
    fun theSavedSessionCarriesTheEnginesKnownGainOrNone() {
        openTwoFolders()
        controller.resumeTrack(uri = savedUri, positionSecs = 42.5)
        engine.knownGainValue = null
        assertNull("an unmeasured track saves no gain", controller.currentSession().selectedGain)
        engine.knownGainValue = SAVED_TRACK_GAIN
        assertEquals(SAVED_TRACK_GAIN, controller.currentSession().selectedGain ?: 0.0f, 0.0f)
    }

    /** A track resumed before the scan delivers anything still plays, and the scan that lands later adopts it. */
    @Test
    fun aResumeBeforeTheScanPlaysAndTheScanAdoptsTheTrack() {
        controller.resumeTrack(uri = savedUri, positionSecs = 5.0)
        assertNull("no track is current before the scan", controller.uiState.currentIndex)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf(5.0), engine.seeks)
        controller.setPlayWhenReady(play = true)
        assertTrue(engine.playing)
        controller.finishLoad(twoFolders, playSession(selected = savedUri, positionSecs = 5.0))
        assertEquals("the scan makes the resumed track current", 2, controller.uiState.currentIndex)
        assertTrue("the resumed track keeps playing", engine.playing)
        assertEquals("the scan loads nothing again", 1, engine.loads.size)
    }
}

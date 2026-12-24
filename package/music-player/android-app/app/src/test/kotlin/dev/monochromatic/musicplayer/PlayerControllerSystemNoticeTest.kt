package dev.monochromatic.musicplayer

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** D148: which of the controller's events are the person's and answered in the app, and which the system tells. */
@RunWith(RobolectricTestRunner::class)
class PlayerControllerSystemNoticeTest {
    /** Engine double that reports output failures on demand. */
    private val engine = ReportingAudioEngine()

    /** Controller under test. */
    private val controller = PlayerController(engine)

    /** How many times the controller told the host the output was lost. */
    private var lost: Int = 0

    /** How many times the controller told the host the output returned. */
    private var returned: Int = 0

    /** Removals told to the host, as path and whether the track was sounding. */
    private val removed: MutableList<Pair<String, Boolean>> = mutableListOf()

    /** Three invented tracks. */
    private val tracks: List<Track> = (0 until 3).map { number ->
        Track(uri = "u$number", displayPath = "Alpha/Track $number.mp3")
    }

    /** Opens the tracks, records what the host is told and plays the second. */
    @Before
    fun playTheSecondTrack() {
        controller.onOutputLost = { lost += 1 }
        controller.onOutputReturned = { returned += 1 }
        controller.onSelectedTrackRemoved = { path, wasPlaying -> removed += path to wasPlaying }
        controller.openLibrary(tracks)
        controller.playIndex(1)
    }

    /** An output lost with nobody asking goes to the system, with no message in the app, until it returns. */
    @Test
    fun aLostOutputIsToldToTheSystem() {
        engine.reportFailure(LoadFailure.OUTPUT_LOST)
        assertEquals(1, lost)
        assertNull(controller.loadFailure)
        assertTrue(controller.outputMissing)
        assertFalse(controller.uiState.playing)
        engine.returnOutput()
        assertFalse(controller.outputMissing)
        assertEquals(1, returned)
    }

    /** An output missing for what the person asked is answered in the app and not told to the system. */
    @Test
    fun aMissingOutputThePersonAskedForIsAnsweredInTheApp() {
        engine.reportFailure(LoadFailure.NO_OUTPUT)
        assertEquals(0, lost)
        assertNotNull(controller.loadFailure)
        assertTrue(controller.outputMissing)
    }

    /** The selected track's file leaving the folder is told once, with whether it was sounding. */
    @Test
    fun theSelectedTracksFileLeavingIsTold() {
        controller.reconcileLibrary(tracks - tracks[1])
        controller.reconcileLibrary(tracks - tracks[1])
        assertEquals(listOf("Track 1.mp3" to true), removed)
    }

    /** Another file leaving is not news. */
    @Test
    fun anotherTracksFileLeavingIsNotTold() {
        controller.reconcileLibrary(tracks - tracks[2])
        assertTrue(removed.isEmpty())
    }

    /** A file the person moved to the trash is not reported back to them. */
    @Test
    fun aTrackThePersonTrashedIsNotTold() {
        controller.expectRemoval("u1")
        controller.reconcileLibrary(tracks - tracks[1])
        assertTrue(removed.isEmpty())
    }

    /** A trash that did not happen leaves a later removal news again. */
    @Test
    fun aTrashThatDidNotHappenIsForgotten() {
        controller.expectRemoval("u1")
        controller.forgetExpectedRemoval("u1")
        controller.reconcileLibrary(tracks - tracks[1])
        assertEquals(1, removed.size)
    }

    /** While another folder loads, the old selection's going is the person's doing. */
    @Test
    fun aFolderChangeIsNotARemoval() {
        controller.beginLoad()
        controller.reconcileLibrary(listOf(Track(uri = "v0", displayPath = "Beta/Other.mp3")))
        assertTrue(removed.isEmpty())
    }
}

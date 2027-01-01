// Cases of `SavedSessionResume`: the app's answer to a Play request that reached the media session holding no current
// track. The saved track comes back paused at its saved second, and each "nothing to resume" case says so in the log
// (D86 keeps resume always on, with no setting).

// What:     `package dev.monochromatic.musicplayer` places this test beside `SavedSessionResume`, which it drives.
// Why:      The answer reads `android.util.Log`, which a plain JVM cannot call, so every case runs under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

import dev.monochromatic.musicplayer.core.Resumption
import dev.monochromatic.musicplayer.core.Session
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.shadows.ShadowLog

// What:     `class SavedSessionResumeTest` groups the cases of the resumption answer.
// Why:      The device log and the paused load are two different effects of one decision, and a reader of the pixel run
//           needs both pinned.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("SavedSessionResume", () => { /* cases */ });
// ```
/** Verifies what a Play request resumes, that the restore is paused, and what each empty answer logs. */
@RunWith(RobolectricTestRunner::class)
class SavedSessionResumeTest {
    /** Engine double that records loads and seeks. */
    private val engine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller = PlayerController(engine)

    /** URI of the saved track. */
    private val savedUri: String = "content://invented/beta/3"

    /** The invented track whose URI the saved session holds, in its own folder. */
    private val savedTrack: Track = Track(uri = savedUri, displayPath = "Beta/Three.mp3")

    /** A saved session holding [savedUri] at [positionSecs] seconds. */
    private fun saved(positionSecs: Double = 7.25): Session = playSession(selected = savedUri, positionSecs = positionSecs)

    /** Forgets the log lines of the case before. */
    @Before
    fun forgetEarlierLogLines() {
        ShadowLog.clear()
    }

    /** Every message this file logged so far, joined, so one case can look for its own line. */
    private fun logged(): String = ShadowLog.getLogs().joinToString(separator = "\n") { line -> line.msg }

    /** The answer restores the saved track paused and names it. */
    @Test
    fun theSavedTrackIsRestoredPausedAndTheLogNamesIt() {
        controller.openLibrary(listOf(savedTrack))
        val answer: Resumption = SavedSessionResume(controller = controller, savedSession = { saved() })
            .answer(startPlayback = true)
        assertEquals(Resumption.Resume(savedUri, 7.25), answer)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf(7.25), engine.seeks)
        assertEquals("nothing plays until media3's play", false, engine.playing)
        assertTrue(logged(), logged().contains("play request resumes uri=$savedUri position=7.25 playback=true"))
    }

    /** A media-key resume passes the saved session's gain to the restored track's load. */
    @Test
    fun aMediaKeyResumeLoadsWithTheSavedGain() {
        controller.openLibrary(listOf(savedTrack))
        /** Gain the saved session sealed with the saved track's address. */
        val gain: Float = 0.625f
        SavedSessionResume(
            controller = controller,
            savedSession = { playSession(selected = savedUri, positionSecs = 7.25, selectedGain = gain) },
        ).answer(startPlayback = true)
        assertEquals(listOf(savedUri to false), engine.loads)
        assertEquals(listOf<Float?>(gain), engine.loadSavedGains)
    }

    /** A metadata-only request describes the saved track without starting it. */
    @Test
    fun aMetadataOnlyRequestRestoresNothing() {
        controller.openLibrary(listOf(savedTrack))
        val answer: Resumption = SavedSessionResume(controller = controller, savedSession = { saved() })
            .answer(startPlayback = false)
        assertEquals(Resumption.Resume(savedUri, 7.25), answer)
        assertTrue("no load runs for a metadata-only ask", engine.loads.isEmpty())
        assertTrue("no seek runs for a metadata-only ask", engine.seeks.isEmpty())
    }

    /** With nothing saved the request resumes nothing and the log says so. */
    @Test
    fun nothingSavedResumesNothingAndSaysSo() {
        controller.openLibrary(listOf(savedTrack))
        val answer: Resumption = SavedSessionResume(controller = controller, savedSession = { playSession() })
            .answer(startPlayback = true)
        assertEquals(Resumption.NothingSaved, answer)
        assertTrue(engine.loads.isEmpty())
        assertTrue(
            logged(),
            logged().contains("play request resumes nothing: no session is saved"),
        )
    }

    /** A saved track the finished scan no longer lists resumes nothing, and the log names the missing file. */
    @Test
    fun aSavedTrackTheLibraryNoLongerListsResumesNothing() {
        controller.openLibrary(listOf(Track(uri = "content://invented/alpha/1", displayPath = "Alpha/One.mp3")))
        val answer: Resumption = SavedSessionResume(controller = controller, savedSession = { saved() })
            .answer(startPlayback = true)
        assertEquals(Resumption.SavedTrackGone(savedUri), answer)
        assertTrue("a file the library no longer lists is not opened", engine.loads.isEmpty())
        assertTrue(
            logged(),
            logged().contains("play request resumes nothing: the saved track is gone uri=$savedUri"),
        )
    }

    /** A request that arrives while the scan still runs restores the saved track instead of calling it gone. */
    @Test
    fun aRequestDuringTheScanStillRestoresTheSavedTrack() {
        controller.beginLoad()
        val answer: Resumption = SavedSessionResume(controller = controller, savedSession = { saved() })
            .answer(startPlayback = true)
        assertEquals(Resumption.Resume(savedUri, 7.25), answer)
        assertEquals(listOf(savedUri to false), engine.loads)
    }
}

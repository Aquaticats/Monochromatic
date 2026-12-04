// The case of a resume whose saved file the provider refuses: the load fails, nothing plays, and the person is told
// (D83 keeps a load the person asked for in the app, and a resume is such a load).

// What:     `package dev.monochromatic.musicplayer` places this test beside `PlayerController`, which it drives.
// Why:      The controller logs a failed load through `android.util.Log`, which a plain JVM test cannot call, so this
//           case runs under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

// What:     `class PlayerControllerResumeFailureTest` groups the failed-load half of the resume, kept apart from the
//           plain JVM cases in `PlayerControllerResumeTest`.
// Why:      Only this half needs the Android runtime, so the inexpensive cases stay fast and this one pays for the
//           logger.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("resumeTrack, unreadable file", () => { /* cases */ });
// ```
/** Verifies a resume of a file that cannot be opened reports it and plays nothing. */
@RunWith(RobolectricTestRunner::class)
class PlayerControllerResumeFailureTest {
    /** Engine double that fails the loads of [ReportingAudioEngine.unreadable]. */
    private val engine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller = PlayerController(engine)

    /** URI of the saved track whose file is gone. */
    private val savedUri: String = "content://invented/beta/3"

    /** A saved track whose file the provider refuses reports the failure and plays nothing. */
    @Test
    fun aSavedTrackWhoseFileIsGoneReportsAndPlaysNothing() {
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/alpha/1", displayPath = "Alpha/One.mp3"),
                Track(uri = savedUri, displayPath = "Beta/Three.mp3"),
            ),
        )
        engine.unreadable += savedUri
        controller.resumeTrack(uri = savedUri, positionSecs = 12.0)
        assertNotNull("the person is told the file could not be opened", controller.loadFailure)
        assertNull("nothing stays loaded that cannot be opened", controller.loadedUriSnapshot())
        assertFalse(controller.uiState.playing)
        assertFalse(engine.playing)
    }
}

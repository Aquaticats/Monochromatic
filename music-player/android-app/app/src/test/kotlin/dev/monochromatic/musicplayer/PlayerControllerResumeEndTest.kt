// What happens after the resumed track has played its last frame: the app must leave that track readied at its start,
// and a Play that finds a playhead already at the end must start the track over. The owner's Pixel 6 run of 2026-12-03
// showed the app parked at the end of the saved track with no queue, where nothing is ever heard again (D86).

// What:     `package dev.monochromatic.musicplayer` places this test beside `PlayerController`, which it drives.
// Why:      The controller's natural-end path writes to the Android log, so the cases need Robolectric's Log.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import org.junit.Assert.assertEquals` brings the equality assertion.
// Why:      The seek list and the reported position are compared by value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertFalse` and `assertTrue` bring the boolean assertions.
// Why:      "nothing plays" and "the track plays" are the two states the device run distinguished.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(value).toBe(false) / expect(value).toBe(true)
// ```
import org.junit.Assert.assertFalse

// What:     `import org.junit.Assert.assertTrue` is the second boolean assertion.
// Why:      Used for the play that must start the track over.
//
// In TS you'd write (pseudocode):
// ```ts
// // expect(value).toBe(true)
// ```
import org.junit.Assert.assertTrue

// What:     `import org.junit.Test` marks the methods JUnit runs.
// Why:      The Gradle unit-test task discovers only annotated methods.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from "test";
// ```
import org.junit.Test

// What:     `import org.junit.runner.RunWith` attaches a runner to the class.
// Why:      The controller logs through `android.util.Log`, which only Robolectric provides off a device.
//
// In TS you'd write (pseudocode):
// ```ts
// // (a test harness decorator)
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` brings the runner that fakes the Android framework.
// Why:      Without it the natural-end handler throws on `android.util.Log`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/**
 * Verifies what the resumed track leaves behind once it has ended: a playhead at its start, and a Play that plays it.
 */
@RunWith(RobolectricTestRunner::class)
class PlayerControllerResumeEndTest {
    /** Engine double that carries a playhead and a duration and reports a natural end. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** Controller under test, over [engine]. */
    private val controller: PlayerController = PlayerController(engine)

    /** URI of the saved track of the owner's Pixel 6 run of 2026-12-03, taken from that run's log line. */
    private val savedUri: String = "content://media/external/audio/media/1000348096"

    /**
     * Length of "zz check 2": that run's media session dump reported position 8019 ms at the end of the saved track.
     */
    private val savedTrackDurationSecs: Double = 8.019

    /** The saved second the same run's log line reported, which is 2.566 s before the end of that track. */
    private val savedPositionSecs: Double = 5.453

    /** Display path the app showed for the saved track, which the session store keeps beside the URI. */
    private val savedDisplayPath: String = "Camellia/Another Xronixle.flac"

    /**
     * The device sequence's second half: the resumed track plays its last 2.566 s, reaches the end, and the app has no
     * queue to continue with. The ended track must be left readied at its start, so the next Play starts it over
     * instead of opening the engine's gate at the end it already sits at.
     */
    @Test
    fun aPlayAfterTheResumedTrackReachedItsEndStartsItOver() {
        engine.durationSecValue = savedTrackDurationSecs
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = savedPositionSecs, displayPath = savedDisplayPath)
        controller.setPlayWhenReady(play = true)
        assertTrue("the play request starts the saved track", engine.playing)
        engine.reachTheEnd()
        assertFalse("nothing plays at the end", engine.playing)
        assertEquals(
            "the ended track is readied at its start, so a Play starts it instead of ending at once",
            listOf(savedPositionSecs, 0.0),
            engine.seeks,
        )
        assertFalse("the session reports the readied track paused", controller.snapshot().playWhenReady)
        assertEquals("the deck shows the start of the track", 0L, controller.snapshot().positionMs)
        controller.setPlayWhenReady(play = true)
        assertTrue("the next Play starts the track over", engine.playing)
        assertEquals("and its playhead is still at the start", 0L, controller.snapshot().positionMs)
    }

    /**
     * A session saved at the very end of its track resumes there, so the first Play must start the track over; a play
     * that only opens the engine's gate there reaches the end the playhead already sits at, and nothing is heard.
     */
    @Test
    fun aSavedPositionAtTheEndStartsTheTrackOverOnTheFirstPlay() {
        engine.durationSecValue = savedTrackDurationSecs
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = savedTrackDurationSecs, displayPath = savedDisplayPath)
        controller.setPlayWhenReady(play = true)
        assertEquals(
            "the play restarts a track whose playhead is already at its end",
            listOf(savedTrackDurationSecs, 0.0),
            engine.seeks,
        )
        assertTrue("the saved track plays", engine.playing)
        assertEquals("from its start", 0L, controller.snapshot().positionMs)
    }

    /** A paused resume stays where it was: nothing seeks back to the start until a Play asks for playback. */
    @Test
    fun aResumedTrackThatIsNeverPlayedKeepsItsSavedPosition() {
        engine.durationSecValue = savedTrackDurationSecs
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = savedPositionSecs, displayPath = savedDisplayPath)
        assertEquals("only the saved second was asked for", listOf(savedPositionSecs), engine.seeks)
        assertEquals("the deck shows the saved second", 5453L, controller.snapshot().positionMs)
    }
}

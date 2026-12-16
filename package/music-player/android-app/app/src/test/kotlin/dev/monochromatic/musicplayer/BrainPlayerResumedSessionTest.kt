// What the media session shows for a Play request that resumed a saved track before any scan delivered the library:
// one item named by the saved display path, and a playing state. media3 reports the platform's `STATE_NONE` for a
// player whose playlist is empty, so an empty projection leaves a resumed track invisible and unplayable (D86 keeps
// resume always on).

// What:     `package dev.monochromatic.musicplayer` places this test beside `BrainPlayer`, which it drives.
// Why:      The player's state is media3's own type, so the cases run under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.os.Looper` brings the thread's message loop, which the player is pinned to.
// Why:      `BrainPlayer` takes the looper it must be called on, and Robolectric provides the main one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Looper } from "android/os";
// ```
import android.os.Looper

// What:     `import androidx.media3.common.Player` brings media3's `Player` type, which holds the state constant.
// Why:      The case pins `STATE_READY`, the state that becomes the platform session's `STATE_PLAYING` while playing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Player } from "media3/common";
// ```
import androidx.media3.common.Player

// What:     `import org.junit.Assert.assertEquals` brings the equality assertion.
// Why:      The item count, the URI and the title are compared by value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect } from "test";
// ```
import org.junit.Assert.assertEquals

// What:     `import org.junit.Assert.assertTrue` brings the boolean assertion.
// Why:      "the session shows a playing player" is one boolean the platform reads.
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
// Why:      The cases need the Android framework classes media3 uses, which only Robolectric provides.
//
// In TS you'd write (pseudocode):
// ```ts
// // (a test harness decorator)
// ```
import org.junit.runner.RunWith

// What:     `import org.robolectric.RobolectricTestRunner` brings the runner that fakes the Android framework.
// Why:      `BrainPlayer` builds `MediaItemData` and `State` from media3, which need those classes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RobolectricTestRunner } from "robolectric";
// ```
import org.robolectric.RobolectricTestRunner

/** Verifies the player holds one item and plays it after a resume that happened before the library scan. */
@RunWith(RobolectricTestRunner::class)
class BrainPlayerResumedSessionTest {
    /** Engine double that reports its playing state back through the controller's callback. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** Brain under test, over [engine]. */
    private val controller: PlayerController = PlayerController(engine)

    /** Player under test, projecting [controller] on the main looper Robolectric provides. */
    private val player: BrainPlayer = BrainPlayer(controller, Looper.getMainLooper())

    /** URI of the saved track of the owner's Pixel 6 run of 2026-12-03, taken from that run's log line. */
    private val savedUri: String = "content://media/external/audio/media/1000348096"

    /** Display path the app showed for that track, which the session store keeps beside the URI. */
    private val savedDisplayPath: String = "Camellia/Another Xronixle.flac"

    /** The saved second the Pixel 6 log line reported. */
    private val savedPositionSecs: Double = 5.461

    /** After the resume and the play that follows it, the session holds the one track and calls itself playing. */
    @Test
    fun aResumedTrackOutsideTheLibraryIsTheOneItemTheSessionShows() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = savedPositionSecs, displayPath = savedDisplayPath)
        player.play()
        assertEquals("the resumed track is the one item", 1, player.mediaItemCount)
        assertEquals(
            "the item is the saved track",
            savedUri,
            player.currentMediaItem?.localConfiguration?.uri?.toString(),
        )
        assertEquals(
            "the item is named as the app names that file",
            "Another Xronixle",
            player.currentMediaItem?.mediaMetadata?.title,
        )
        assertTrue("the engine plays the saved track", engine.playing)
        assertEquals("the player is ready, not idle as an empty playlist reports", Player.STATE_READY, player.playbackState)
        assertTrue("the platform session reports this as playing", player.isPlaying)
    }

    /** Before the play that follows the resume, the one item is already shown and the player is paused. */
    @Test
    fun theResumedTrackIsShownPausedBeforeThePlay() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = savedPositionSecs, displayPath = savedDisplayPath)
        assertEquals("the resumed track is the one item", 1, player.mediaItemCount)
        assertEquals("nothing plays yet", false, player.playWhenReady)
        assertEquals("the player is ready", Player.STATE_READY, player.playbackState)
    }
}

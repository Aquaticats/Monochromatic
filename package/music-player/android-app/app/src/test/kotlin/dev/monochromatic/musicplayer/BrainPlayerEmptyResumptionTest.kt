// Cases of the player holding back the `play()` media3 sends after an empty resumption answer, so a pause or tap
// that won while a saved-session resume waited is not undone by a stale play.

// What:     `package dev.monochromatic.musicplayer` places this test beside `BrainPlayer`, which it drives.
// Why:      the player's state is media3's own type, so the case runs under Robolectric.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.os.Looper
import androidx.media3.common.MediaItem
import dev.monochromatic.musicplayer.core.Resumption
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

/** Verifies the follow-up play of an empty resumption changes nothing while a real offered item still plays. */
@RunWith(RobolectricTestRunner::class)
class BrainPlayerEmptyResumptionTest {
    /** Engine double that records playing state. */
    private val engine: ReportingAudioEngine = ReportingAudioEngine()

    /** Controller under test. */
    private val controller: PlayerController = PlayerController(engine)

    /** Player under test, pinned to the main looper Robolectric provides. */
    private val player: BrainPlayer = BrainPlayer(controller, Looper.getMainLooper())

    /** URI of the saved track loaded paused before the stale play arrives. */
    private val savedUri: String = "content://invented/beta/3"

    /** The marker item lets media3 reach the player before its follow-up play of an empty answer. */
    @Test
    fun theEmptyResumptionIsOfferedAsTheMarkerItem() {
        /** What media3 is offered for an empty answer. */
        val answer = mediaItemsForResumption(Resumption.NothingSaved)
        assertEquals(1, answer.mediaItems.size)
        assertEquals(NO_RESUMPTION_MEDIA_URI, answer.mediaItems[0].localConfiguration?.uri?.toString())
    }

    /** The play media3 sends after the marker item changes nothing, even with a paused track loaded. */
    @Test
    fun thePlayAfterTheEmptyResumptionMarkerDoesNotStartTheLoadedTrack() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = 5.461)
        player.setMediaItem(MediaItem.fromUri(NO_RESUMPTION_MEDIA_URI))
        player.play()
        assertFalse("the stale follow-up play starts nothing", engine.playing)
    }

    /** A real offered item leaves the suppression off, so the play that follows resumes the loaded track. */
    @Test
    fun aRealOfferedItemStillPlaysTheLoadedTrack() {
        controller.beginLoad()
        controller.resumeTrack(uri = savedUri, positionSecs = 5.461)
        player.setMediaItem(MediaItem.fromUri(savedUri))
        player.play()
        assertTrue("the play after a real item resumes the loaded track", engine.playing)
    }
}

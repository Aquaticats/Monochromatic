// Cases of the media-button start entering the foreground at once only when the player holds no track, so a Play
// request waiting for the cache to unlock still meets Android's foreground-service rule while a loaded track keeps
// media3's own notification and handling.

// What:     `package dev.monochromatic.musicplayer` places this test beside `MediaButtonForeground`, which it drives.
// Why:      starting a foreground notification needs Android's service and notification manager, which Robolectric
//           provides.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.app.Service
import android.content.Intent
import android.os.IBinder
import android.os.Looper
import androidx.media3.session.DefaultMediaNotificationProvider
import dev.monochromatic.musicplayer.core.Session
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows

// What:     `private class PlainService` is a minimal Android service whose foreground state the case reads.
// Why:      the production service also builds the native audio engine, which a host JVM test must not start.
//
// In TS you'd write (pseudocode):
// ```ts
// class PlainService extends Service { onBind() { return null; } }
// ```
private class PlainService : Service() {
    /** Not a bound service; the case only reads its foreground notification. */
    override fun onBind(intent: Intent?): IBinder? = null
}

/** Verifies a media-button start posts the waiting foreground notice only for an empty player. */
@RunWith(RobolectricTestRunner::class)
class MediaButtonForegroundTest {
    /** URI of the track loaded in a player whose media button must leave media3's handling alone. */
    private val savedUri: String = "content://invented/beta/3"

    /** Display path of that loaded track so the player reports it as its current item. */
    private val savedDisplay: String = "Beta/Three.mp3"

    /** Builds a player over a freshly loaded [uri] paused, or an empty player when [uri] is null. */
    private fun playerWithLoadedTrack(uri: String?): Pair<BrainPlayer, ReportingAudioEngine> {
        /** Engine double that records whether a play reaches it. */
        val engine: ReportingAudioEngine = ReportingAudioEngine()
        /** Controller the player projects. */
        val controller: PlayerController = PlayerController(engine)
        if (uri != null) {
            controller.beginLoad()
            controller.resumeTrack(uri = uri, positionSecs = 0.0, displayPath = savedDisplay)
        }
        /** Player under test on Robolectric's main looper. */
        val player: BrainPlayer = BrainPlayer(controller, Looper.getMainLooper())
        return player to engine
    }

    /** A media-button start with nothing loaded promotes the service before any resumption answer. */
    @Test
    fun aMediaButtonStartWithNothingLoadedReachesForegroundBeforeAnyAnswer() {
        /** Service the case starts in the foreground. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Empty player whose lack of a current item allows the promotion. */
        val (player, _) = playerWithLoadedTrack(uri = null)
        assertNull("the player holds no current item", player.currentMediaItem)
        /** Whether the promotion callback ran. */
        var promoted: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = Intent(Intent.ACTION_MEDIA_BUTTON),
            hasLoadedTrack = { player.currentMediaItem != null },
            onPromoted = { promoted = true },
        )
        assertTrue("the empty-player media-button start promoted the service", promoted)
        /** Robolectric shadow that records the service's foreground notification. */
        val shadow = Shadows.shadowOf(service)
        assertEquals(DefaultMediaNotificationProvider.DEFAULT_NOTIFICATION_ID, shadow.lastForegroundNotificationId)
        assertNotNull("the foreground notification was posted", shadow.lastForegroundNotification)
        assertNotNull(
            "the waiting channel exists before the notification is posted",
            service.getSystemService(android.app.NotificationManager::class.java)
                .getNotificationChannel("playback_resume"),
        )
    }

    /** An ordinary start command promotes nothing and posts no notice. */
    @Test
    fun anotherStartCommandPostsNoForegroundNotice() {
        /** Service the case hands an ordinary intent. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Whether the promotion callback ran. */
        var promoted: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = Intent(Intent.ACTION_VIEW),
            hasLoadedTrack = { false },
            onPromoted = { promoted = true },
        )
        assertFalse("an ordinary intent promotes nothing", promoted)
        /** Robolectric shadow of the service. */
        val shadow = Shadows.shadowOf(service)
        assertNull("no foreground notification was posted", shadow.lastForegroundNotification)
    }

    /** A media-button start with a loaded track posts no waiting notice and lets media3 play the track. */
    @Test
    fun aMediaButtonStartWithALoadedTrackPostsNoNoticeAndMedia3PlaysTheTrack() {
        /** Service already running the player. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Player holding the loaded track paused. */
        val (player, engine) = playerWithLoadedTrack(uri = savedUri)
        assertNotNull("the player holds the loaded track as its current item", player.currentMediaItem)
        /** Whether the promotion callback ran. */
        var promoted: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = Intent(Intent.ACTION_MEDIA_BUTTON),
            hasLoadedTrack = { player.currentMediaItem != null },
            onPromoted = { promoted = true },
        )
        assertFalse("a loaded track is left to media3's play path", promoted)
        /** Robolectric shadow of the service. */
        val shadow = Shadows.shadowOf(service)
        assertNull("no waiting foreground notice replaced the player's notification", shadow.lastForegroundNotification)
        player.play()
        assertTrue("media3's play starts the loaded track", engine.playing)
    }

    /** An empty-player media-button request that resumes nothing removes the waiting notice it posted. */
    @Test
    fun anEmptyPlayerWhoseRequestResumesNothingRemovesTheWaitingNotice() {
        /** Service the media button started in the foreground. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Empty player whose request goes to the saved-session answer. */
        val (player, _) = playerWithLoadedTrack(uri = null)
        /** Whether the waiting notice is currently posted. */
        var promoted: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = Intent(Intent.ACTION_MEDIA_BUTTON),
            hasLoadedTrack = { player.currentMediaItem != null },
            onPromoted = { promoted = true },
        )
        assertTrue("the empty-player media-button start promoted the service", promoted)
        /** Saved-session answer whose store holds nothing, so the request resumes nothing. */
        val resume: SavedSessionResume = SavedSessionResume(
            controller = PlayerController(ReportingAudioEngine()),
            source = FixedSessionSource(savedSession = { Session() }),
            onNothingResumed = {
                if (promoted) {
                    promoted = false
                    removePlaybackResumeNotice(service)
                }
            },
        )
        val answer = resume.answerAsync(startPlayback = true).get()
        assertEquals(dev.monochromatic.musicplayer.core.Resumption.NothingSaved, answer)
        assertFalse("the waiting notice flag is cleared", promoted)
        /** Robolectric shadow after the empty answer removed the foreground notice. */
        val shadow = Shadows.shadowOf(service)
        assertTrue("the waiting foreground notice was removed", shadow.isForegroundStopped)
    }
}

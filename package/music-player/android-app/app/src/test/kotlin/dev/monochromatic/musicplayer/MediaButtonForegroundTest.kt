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
import dev.monochromatic.musicplayer.core.playSession

// What:     `import android.app.Notification` is a notification as Android holds it.
// Why:      the cases compare which one the service entered the foreground with.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Notification } from "android/app";
// ```
import android.app.Notification

// What:     `import android.app.NotificationChannel` is the channel a notification needs from Android 8 on.
// Why:      the stand-in for the player's notification is posted on one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationChannel } from "android/app";
// ```
import android.app.NotificationChannel

// What:     `import android.app.NotificationManager` shows and lists this app's notifications.
// Why:      the cases show the stand-in for the player's notification through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationManager } from "android/app";
// ```
import android.app.NotificationManager

// What:     `import android.view.KeyEvent` is one press of a media key.
// Why:      a start carries the key press the case is about.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEvent } from "android/view";
// ```
import android.view.KeyEvent

import android.app.ForegroundServiceStartNotAllowedException
import android.app.Service
import android.content.Intent
import android.util.Log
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
import org.robolectric.shadows.ShadowLog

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
            player = player,
            onLoadedPlay = {},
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

    /** A refused promotion for an empty player logs its cause, posts nothing, and calls no promotion hook. */
    @Test
    fun aRefusedPromotionForAnEmptyPlayerLogsAndPostsNothing() {
        /** Service the case asks to enter the foreground. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Player holding no track. */
        val (player, _) = playerWithLoadedTrack(uri = null)
        /** Platform refusal the service meets. */
        val refusal = ForegroundServiceStartNotAllowedException("invented media-button refusal")
        Shadows.shadowOf(service).setThrowInStartForeground(refusal)
        ShadowLog.clear()
        /** Whether the empty-player promotion hook ran. */
        var promoted: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = Intent(Intent.ACTION_MEDIA_BUTTON),
            player = player,
            onLoadedPlay = {},
            onPromoted = { promoted = true },
        )
        assertFalse("a refused notice is not reported as posted", promoted)
        assertNull("a refused promotion posts no notification", Shadows.shadowOf(service).lastForegroundNotification)
        /** Warning line the helper logged for the refusal. */
        val warning = ShadowLog.getLogs().firstOrNull { line ->
            line.tag == LOG_TAG && line.type == Log.WARN && line.throwable === refusal
        }
        assertNotNull("the refusal was logged with its cause", warning)
    }

    /** A refused promotion for a loaded track's play key logs its cause and posts nothing. */
    @Test
    fun aRefusedPromotionForALoadedTrackLogsAndPostsNothing() {
        /** Service the case asks to enter the foreground. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Player holding a loaded track paused. */
        val (player, _) = playerWithLoadedTrack(uri = savedUri)
        /** Platform refusal the service meets. */
        val refusal = ForegroundServiceStartNotAllowedException("invented loaded-track refusal")
        Shadows.shadowOf(service).setThrowInStartForeground(refusal)
        ShadowLog.clear()
        /** Whether the loaded-track callback ran. */
        var loadedPlay: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = keyStart(KeyEvent.KEYCODE_MEDIA_PLAY),
            player = player,
            onLoadedPlay = { loadedPlay = true },
            onPromoted = {},
        )
        assertFalse("a refused promotion runs no loaded-track update", loadedPlay)
        assertNull("a refused promotion posts no notification", Shadows.shadowOf(service).lastForegroundNotification)
        /** Warning line the helper logged for the refusal. */
        val warning = ShadowLog.getLogs().firstOrNull { line ->
            line.tag == LOG_TAG && line.type == Log.WARN && line.throwable === refusal
        }
        assertNotNull("the refusal was logged with its cause", warning)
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
            player = null,
            onLoadedPlay = {},
            onPromoted = { promoted = true },
        )
        assertFalse("an ordinary intent promotes nothing", promoted)
        /** Robolectric shadow of the service. */
        val shadow = Shadows.shadowOf(service)
        assertNull("no foreground notification was posted", shadow.lastForegroundNotification)
    }

    /** Builds a media-button start that carries one press of [keyCode], as media3 sends it. */
    private fun keyStart(keyCode: Int): Intent =
        Intent(Intent.ACTION_MEDIA_BUTTON)
            .putExtra(Intent.EXTRA_KEY_EVENT, KeyEvent(KeyEvent.ACTION_DOWN, keyCode))

    /** Shows a notification titled [title] under media3's id, as the player's own notification is shown. */
    private fun showPlayerNotification(service: Service, title: String) {
        /** Owner of this app's notifications. */
        val manager = service.getSystemService(NotificationManager::class.java)
        manager.createNotificationChannel(
            NotificationChannel("invented_player", "Invented player", NotificationManager.IMPORTANCE_LOW),
        )
        manager.notify(
            DefaultMediaNotificationProvider.DEFAULT_NOTIFICATION_ID,
            Notification.Builder(service, "invented_player")
                .setSmallIcon(R.drawable.ic_stat_analysis)
                .setContentTitle(title)
                .build(),
        )
    }

    /** A play key for a paused loaded track enters the foreground under the notification the player shows. */
    @Test
    fun aPlayKeyForALoadedTrackEntersTheForegroundUnderThePlayersNotification() {
        for (keyCode in listOf(
            KeyEvent.KEYCODE_MEDIA_PLAY,
            KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE,
            KeyEvent.KEYCODE_HEADSETHOOK,
        )) {
            /** Service already running the player. */
            val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
            /** Player holding the loaded track paused. */
            val (player, engine) = playerWithLoadedTrack(uri = savedUri)
            assertNotNull("the player holds the loaded track as its current item", player.currentMediaItem)
            showPlayerNotification(service = service, title = savedDisplay)
            /** Whether the empty-player callback ran. */
            var promoted: Boolean = false
            /** Whether the loaded-track callback ran. */
            var loadedPlay: Boolean = false
            promoteMediaButtonStart(
                service = service,
                intent = keyStart(keyCode),
                player = player,
                onLoadedPlay = { loadedPlay = true },
                onPromoted = { promoted = true },
            )
            assertFalse("a loaded track waits for no cache", promoted)
            assertTrue("the service brings the notification up to date later", loadedPlay)
            /** Notification the service entered the foreground with. */
            val shown: Notification? = Shadows.shadowOf(service).lastForegroundNotification
            assertEquals(
                "the player's own notification stays",
                savedDisplay,
                shown?.extras?.getString(Notification.EXTRA_TITLE),
            )
            player.play()
            assertTrue("media3's play starts the loaded track", engine.playing)
        }
    }

    /** A play key for a loaded track whose notification is not shown still enters the foreground. */
    @Test
    fun aPlayKeyForALoadedTrackWithoutANotificationStillEntersTheForeground() {
        /** Service already running the player. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Player holding the loaded track paused. */
        val (player, _) = playerWithLoadedTrack(uri = savedUri)
        promoteMediaButtonStart(
            service = service,
            intent = keyStart(KeyEvent.KEYCODE_MEDIA_PLAY),
            player = player,
            onLoadedPlay = {},
            onPromoted = {},
        )
        assertNotNull("the service met the deadline", Shadows.shadowOf(service).lastForegroundNotification)
    }

    /** A stop key, which a swiped-away notification sends, and a skip key bring no notification back. */
    @Test
    fun otherKeysForALoadedTrackPostNothing() {
        for (keyCode in listOf(KeyEvent.KEYCODE_MEDIA_STOP, KeyEvent.KEYCODE_MEDIA_NEXT)) {
            /** Service already running the player. */
            val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
            /** Player holding the loaded track paused. */
            val (player, _) = playerWithLoadedTrack(uri = savedUri)
            /** Whether the loaded-track callback ran. */
            var loadedPlay: Boolean = false
            promoteMediaButtonStart(
                service = service,
                intent = keyStart(keyCode),
                player = player,
                onLoadedPlay = { loadedPlay = true },
                onPromoted = {},
            )
            assertFalse("key $keyCode has no deadline", loadedPlay)
            assertNull("key $keyCode posts nothing", Shadows.shadowOf(service).lastForegroundNotification)
        }
    }

    /** A play/pause key while the track plays leaves the foreground service as it is. */
    @Test
    fun aPlayPauseKeyWhileTheTrackPlaysPostsNothing() {
        /** Service already running the player. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Player holding the loaded track, set to play. */
        val (player, _) = playerWithLoadedTrack(uri = savedUri)
        player.play()
        assertTrue("the player is set to play", player.playWhenReady)
        promoteMediaButtonStart(
            service = service,
            intent = keyStart(KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE),
            player = player,
            onLoadedPlay = {},
            onPromoted = {},
        )
        assertNull("nothing replaces the player's notification", Shadows.shadowOf(service).lastForegroundNotification)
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
            player = player,
            onLoadedPlay = {},
            onPromoted = { promoted = true },
        )
        assertTrue("the empty-player media-button start promoted the service", promoted)
        /** Saved-session answer whose store holds nothing, so the request resumes nothing. */
        val resume: SavedSessionResume = SavedSessionResume(
            controller = PlayerController(ReportingAudioEngine()),
            source = FixedSessionSource(savedSession = { playSession() }),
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

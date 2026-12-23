// Case of the media-button start entering the foreground at once, so a Play request waiting for the cache to unlock
// still meets Android's foreground-service rule.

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
import androidx.media3.session.DefaultMediaNotificationProvider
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

/** Verifies a media-button start posts the waiting foreground notice and another start posts none. */
@RunWith(RobolectricTestRunner::class)
class MediaButtonForegroundTest {
    /** A media-button intent promotes the service to media-playback foreground with the waiting notice. */
    @Test
    fun aMediaButtonStartReachesForegroundBeforeAnyAnswer() {
        /** Service the case starts in the foreground. */
        val service: PlainService = Robolectric.buildService(PlainService::class.java).create().get()
        /** Whether the promotion callback ran. */
        var promoted: Boolean = false
        promoteMediaButtonStart(
            service = service,
            intent = Intent(Intent.ACTION_MEDIA_BUTTON),
            onPromoted = { promoted = true },
        )
        assertTrue("the media-button start promoted the service", promoted)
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
            onPromoted = { promoted = true },
        )
        assertFalse("an ordinary intent promotes nothing", promoted)
        /** Robolectric shadow of the service. */
        val shadow = Shadows.shadowOf(service)
        assertNull("no foreground notification was posted", shadow.lastForegroundNotification)
    }
}

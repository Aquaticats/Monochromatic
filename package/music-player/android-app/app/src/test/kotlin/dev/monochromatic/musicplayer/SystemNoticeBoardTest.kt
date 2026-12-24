package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.SystemNotice
import dev.monochromatic.musicplayer.core.SystemNoticeKind
import dev.monochromatic.musicplayer.core.lastTrackNotReopenedNotice
import dev.monochromatic.musicplayer.core.measuringAgainNotice
import dev.monochromatic.musicplayer.core.selectedTrackRemovedNotice
import dev.monochromatic.musicplayer.core.soundOutputLostNotice
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf

/** D148: what came about by itself is a notification, posted and withdrawn by one board. */
@RunWith(RobolectricTestRunner::class)
class SystemNoticeBoardTest {
    /** Application context of the Robolectric app. */
    private val context: Context = ApplicationProvider.getApplicationContext()

    /** The system notification service of the Robolectric app. */
    private val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)

    /** Board under test. */
    private val board = SystemNoticeBoard(context)

    /** Grants the notification permission, which a Robolectric app does not hold by default. */
    @Before
    fun grantTheNotificationPermission() {
        shadowOf(context as Application).grantPermissions(Manifest.permission.POST_NOTIFICATIONS)
    }

    /** Ids of the notifications in the shade now. */
    private fun shownIds(): Set<Int> = shadowOf(manager).activeNotifications.map { active -> active.id }.toSet()

    /** The notification of [kind], which must be in the shade. */
    private fun shown(kind: SystemNoticeKind): Notification =
        shadowOf(manager).getNotification(systemNoticeId(kind))

    /** Plain text of the extra [key] of [notification]. */
    private fun extra(notification: Notification, key: String): String? =
        notification.extras.getCharSequence(key)?.toString()

    /** Whether [notification] stays until the app takes it away. */
    private fun isOngoing(notification: Notification): Boolean =
        notification.flags and Notification.FLAG_ONGOING_EVENT != 0

    /** Only the keystore notice is persistent, and each sits on its channel with its words. */
    @Test(timeout = 60_000)
    fun eachNoticeIsSortedPersistentOrNot() {
        board.begin(measuringAgainNotice())
        board.begin(soundOutputLostNotice())
        board.happened(selectedTrackRemovedNotice("a.mp3", wasPlaying = true))
        board.happened(lastTrackNotReopenedNotice())
        assertTrue(isOngoing(shown(SystemNoticeKind.MEASURING_AGAIN)))
        assertEquals(KEYSTORE_CHANNEL_ID, shown(SystemNoticeKind.MEASURING_AGAIN).channelId)
        assertEquals("Measuring again", extra(shown(SystemNoticeKind.MEASURING_AGAIN), Notification.EXTRA_TITLE))
        for (kind in SystemNoticeKind.entries - SystemNoticeKind.MEASURING_AGAIN) {
            assertFalse("$kind is not persistent", isOngoing(shown(kind)))
            assertTrue("$kind goes when tapped", shown(kind).flags and Notification.FLAG_AUTO_CANCEL != 0)
            assertEquals(PLAYBACK_PROBLEMS_CHANNEL_ID, shown(kind).channelId)
            assertNotNull(shown(kind).contentIntent)
        }
        assertEquals(
            "a.mp3 was removed from the folder, so playback stopped.",
            extra(shown(SystemNoticeKind.SELECTED_TRACK_REMOVED), Notification.EXTRA_TEXT),
        )
        assertEquals(
            "The last track couldn't be reopened",
            extra(shown(SystemNoticeKind.LAST_TRACK_NOT_REOPENED), Notification.EXTRA_TITLE),
        )
        assertEquals(
            NotificationManager.IMPORTANCE_LOW,
            manager.getNotificationChannel(PLAYBACK_PROBLEMS_CHANNEL_ID).importance,
        )
    }

    /** A paused track's removal does not claim that playback stopped. */
    @Test
    fun aPausedTracksRemovalSaysOnlyThatItWasRemoved() {
        assertEquals("a.mp3 was removed from the folder.", selectedTrackRemovedNotice("a.mp3", false).text)
    }

    /** A lasting state is posted once while it lasts, and a dismissed notification does not come back. */
    @Test(timeout = 60_000)
    fun aLastingStateIsPostedOnceAndNotAgainAfterADismissal() {
        board.begin(soundOutputLostNotice())
        manager.cancel(systemNoticeId(SystemNoticeKind.SOUND_OUTPUT_LOST))
        board.begin(soundOutputLostNotice())
        assertTrue(shownIds().isEmpty())
    }

    /** The end withdraws the notification, and the next beginning posts again. */
    @Test(timeout = 60_000)
    fun theEndWithdrawsItAndANewBeginningPostsAgain() {
        board.begin(soundOutputLostNotice())
        board.end(SystemNoticeKind.SOUND_OUTPUT_LOST)
        assertTrue(shownIds().isEmpty())
        board.begin(soundOutputLostNotice())
        assertEquals(setOf(systemNoticeId(SystemNoticeKind.SOUND_OUTPUT_LOST)), shownIds())
    }

    /** The keystore decision's flags become the two notices, and only the persistent one is withdrawn. */
    @Test(timeout = 60_000)
    fun theKeystoreDecisionBecomesNotices() {
        /** Decision with both player notices on. */
        val both = KeystoreNoticeDecision(measuringAgain = true, lastTrackNotReopened = true)
        board.followKeystoreDecision(KeystoreNoticeDecision.HIDDEN, both)
        assertEquals(
            setOf(
                systemNoticeId(SystemNoticeKind.MEASURING_AGAIN),
                systemNoticeId(SystemNoticeKind.LAST_TRACK_NOT_REOPENED),
            ),
            shownIds(),
        )
        manager.cancel(systemNoticeId(SystemNoticeKind.MEASURING_AGAIN))
        board.followKeystoreDecision(both, both)
        assertEquals(setOf(systemNoticeId(SystemNoticeKind.LAST_TRACK_NOT_REOPENED)), shownIds())
        board.followKeystoreDecision(both, KeystoreNoticeDecision.HIDDEN)
        assertEquals(setOf(systemNoticeId(SystemNoticeKind.LAST_TRACK_NOT_REOPENED)), shownIds())
        board.followKeystoreDecision(KeystoreNoticeDecision.HIDDEN, KeystoreNoticeDecision(measuringAgain = true))
        assertTrue(systemNoticeId(SystemNoticeKind.MEASURING_AGAIN) in shownIds())
        board.followKeystoreDecision(KeystoreNoticeDecision(measuringAgain = true), KeystoreNoticeDecision.HIDDEN)
        assertFalse(systemNoticeId(SystemNoticeKind.MEASURING_AGAIN) in shownIds())
    }

    /** A new process withdraws the lasting notices an earlier one left, and no other. */
    @Test(timeout = 60_000)
    fun leftoverLastingNoticesAreWithdrawn() {
        board.begin(measuringAgainNotice())
        board.begin(soundOutputLostNotice())
        board.happened(lastTrackNotReopenedNotice())
        SystemNoticeBoard(context).withdrawLeftovers()
        assertEquals(setOf(systemNoticeId(SystemNoticeKind.LAST_TRACK_NOT_REOPENED)), shownIds())
    }

    /** Without the permission nothing is posted. */
    @Test(timeout = 60_000)
    fun withoutThePermissionNothingIsPosted() {
        shadowOf(context as Application).denyPermissions(Manifest.permission.POST_NOTIFICATIONS)
        for (notice in everyNotice()) {
            board.happened(notice)
        }
        assertTrue(shownIds().isEmpty())
    }

    /** A channel the person switched off stays off and receives nothing that shows. */
    @Test(timeout = 60_000)
    fun aSwitchedOffChannelStaysOff() {
        manager.createNotificationChannel(
            NotificationChannel(KEYSTORE_CHANNEL_ID, KEYSTORE_CHANNEL_NAME, NotificationManager.IMPORTANCE_NONE),
        )
        board.begin(measuringAgainNotice())
        assertTrue(shownIds().isEmpty())
        assertEquals(
            NotificationManager.IMPORTANCE_NONE,
            manager.getNotificationChannel(KEYSTORE_CHANNEL_ID).importance,
        )
    }

    /** One notice of each kind. */
    private fun everyNotice(): List<SystemNotice> = listOf(
        measuringAgainNotice(),
        soundOutputLostNotice(),
        selectedTrackRemovedNotice("a.mp3", wasPlaying = false),
        lastTrackNotReopenedNotice(),
    )
}

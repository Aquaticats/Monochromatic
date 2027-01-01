package dev.monochromatic.musicplayer

import android.Manifest
import android.app.Application
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.util.Log
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.core.ReadOnlyFolderNotice
import dev.monochromatic.musicplayer.core.ReadOnlyFolderSituation
import dev.monochromatic.musicplayer.core.isReadOnlyFolderChangeSituation
import dev.monochromatic.musicplayer.core.readOnlyFolderFingerprint
import dev.monochromatic.musicplayer.core.readOnlyFolderHelpUrl
import dev.monochromatic.musicplayer.core.readOnlyFolderNotice
import java.util.concurrent.Executor
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.shadows.ShadowLog

/** D147: the read-only folder message is a system notification, remembered per folder and situation. */
@RunWith(RobolectricTestRunner::class)
class ReadOnlyFolderNotificationTest {
    /** Application context of the Robolectric app. */
    private val context: Application = ApplicationProvider.getApplicationContext()

    /** The system notification service of the Robolectric app. */
    private val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)

    /** Worker executor saved by the non-blocking case so it can restore the production one. */
    private var savedExecutor: Executor? = null

    /** Clears the preferences and posted notifications so each case starts from no memory. */
    @Before
    fun clearState() {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE).edit().clear().commit()
        manager.cancelAll()
        shadowOf(context).grantPermissions(Manifest.permission.POST_NOTIFICATIONS)
        ShadowLog.clear()
    }

    /** Restores the production worker executor if a case replaced it. */
    @After
    fun restoreExecutor() {
        savedExecutor?.let { executor -> ReadOnlyFolderNotificationWorker.executor = executor }
        savedExecutor = null
    }

    /** Notifications the app has posted now, as the shadow records them. */
    private fun posted(): List<Notification> = shadowOf(manager).allNotifications

    /** Text of an extra of [notification] as plain text. */
    private fun extra(notification: Notification, key: String): String =
        notification.extras.getCharSequence(key).toString()

    /** Warning lines the app logged under its read-only folder tag. */
    private fun warnings(): List<String> = ShadowLog.getLogs()
        .filter { entry -> entry.type == Log.WARN && entry.tag == READ_ONLY_FOLDER_LOG_TAG }
        .map { entry -> entry.msg }

    /** The version name the installed test package reports, which every help address must name. */
    private fun appVersion(): String =
        context.packageManager.getPackageInfo(context.packageName, 0).versionName.toString()

    /** Posts one situation and waits until the background worker has finished it. */
    private fun postAndFinish(
        folder: String,
        situation: ReadOnlyFolderSituation,
        appName: String = "",
        systemReason: String = "",
    ) {
        postReadOnlyFolderNotification(
            context = context,
            folder = folder,
            situation = situation,
            appName = appName,
            systemReason = systemReason,
        )
        assertTrue("the worker finishes", ReadOnlyFolderNotificationWorker.awaitIdle(limitMs = CASE_WAIT_MS))
    }

    /** The notice text builder's answer for [situation] under the test package's own version. */
    private fun expectedNotice(
        situation: ReadOnlyFolderSituation,
        appName: String = "",
        systemReason: String = "",
    ): ReadOnlyFolderNotice = readOnlyFolderNotice(
        situation = situation,
        versionName = appVersion(),
        appName = appName,
        systemReason = systemReason,
    )

    @Test(timeout = CASE_WAIT_MS)
    fun theNotificationShowsTheTitleAndParagraphWholeWithLearnMoreAndOpensTheApp() {
        /** One invented folder identity whose text must not appear in the notification or memory. */
        val folder: String = "content://invented/tree/Music%20Album"
        /** Situation the notification reports. */
        val situation: ReadOnlyFolderSituation = ReadOnlyFolderSituation.SHARED_FOLDER
        postAndFinish(folder = folder, situation = situation)
        /** Notice the notification should carry. */
        val notice: ReadOnlyFolderNotice = expectedNotice(situation)
        /** The single notification posted for the folder. */
        val notification: Notification = posted().single()
        assertEquals(notice.title, extra(notification, Notification.EXTRA_TITLE))
        assertEquals(notice.body, extra(notification, Notification.EXTRA_TEXT))
        assertEquals(notice.body, extra(notification, Notification.EXTRA_BIG_TEXT))
        assertEquals(READ_ONLY_FOLDER_CHANNEL_ID, notification.channelId)
        assertTrue(notification.flags and Notification.FLAG_AUTO_CANCEL != 0)
        assertFalse(notification.flags and Notification.FLAG_ONGOING_EVENT != 0)
        assertNotNull(notification.contentIntent)
        /** The one action of the notification. */
        val action = notification.actions.single()
        assertEquals("Learn more", action.title.toString())
        /** Intent the action opens. */
        val actionIntent = shadowOf(action.actionIntent).savedIntent
        assertEquals("android.intent.action.VIEW", actionIntent.action)
        assertEquals(notice.helpPageUrl, actionIntent.dataString)
        assertEquals(readOnlyFolderHelpUrl(appVersion()), actionIntent.dataString)
    }

    @Test(timeout = CASE_WAIT_MS)
    fun theThreeChangeSituationsUseTheDefaultChannelAndTheOthersLow() {
        assertNotEquals(READ_ONLY_FOLDER_CHANNEL_ID, READ_ONLY_FOLDER_CHANGE_CHANNEL_ID)
        assertNotEquals(READ_ONLY_FOLDER_CHANNEL_ID, ANALYSIS_CHANNEL_ID)
        assertNotEquals(READ_ONLY_FOLDER_CHANNEL_ID, ANALYSIS_FAILURE_CHANNEL_ID)
        assertNotEquals(READ_ONLY_FOLDER_CHANGE_CHANNEL_ID, ANALYSIS_CHANNEL_ID)
        assertNotEquals(READ_ONLY_FOLDER_CHANGE_CHANNEL_ID, ANALYSIS_FAILURE_CHANNEL_ID)
        assertNotEquals(READ_ONLY_FOLDER_CHANNEL_NAME, READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME)
        for (situation in ReadOnlyFolderSituation.entries) {
            manager.cancelAll()
            /** Inputs the two named situations need to build their text. */
            val appName: String = if (situation == ReadOnlyFolderSituation.APP_TAKES_NO_FILES) "Notes" else ""
            /** The system reason the fallback situation needs. */
            val systemReason: String = if (situation == ReadOnlyFolderSituation.ANYTHING_ELSE) "Permission denied." else ""
            postAndFinish(
                folder = "content://invented/situation/${situation.name}",
                situation = situation,
                appName = appName,
                systemReason = systemReason,
            )
            /** Notification posted for this situation. */
            val notification: Notification = posted().single()
            /** Channel the situation must use. */
            val expectedChannel: String = if (isReadOnlyFolderChangeSituation(situation)) {
                READ_ONLY_FOLDER_CHANGE_CHANNEL_ID
            } else {
                READ_ONLY_FOLDER_CHANNEL_ID
            }
            assertEquals("${situation.name} uses its channel", expectedChannel, notification.channelId)
            /** Importance the chosen channel must have. */
            val expectedImportance: Int = if (isReadOnlyFolderChangeSituation(situation)) {
                NotificationManager.IMPORTANCE_DEFAULT
            } else {
                NotificationManager.IMPORTANCE_LOW
            }
            assertEquals(
                "${situation.name} channel importance",
                expectedImportance,
                manager.getNotificationChannel(expectedChannel).importance,
            )
        }
        assertEquals(
            READ_ONLY_FOLDER_CHANNEL_NAME,
            manager.getNotificationChannel(READ_ONLY_FOLDER_CHANNEL_ID).name.toString(),
        )
        assertEquals(
            READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME,
            manager.getNotificationChannel(READ_ONLY_FOLDER_CHANGE_CHANNEL_ID).name.toString(),
        )
    }

    @Test(timeout = CASE_WAIT_MS)
    fun theSameFolderAndSituationPostsOnceAndChangedSituationPostsAgain() {
        /** One invented folder. */
        val folder: String = "/invented/album"
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.MEDIA_LIBRARY)
        assertEquals(1, posted().size)
        manager.cancelAll()
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.MEDIA_LIBRARY)
        assertTrue("the same situation posts nothing again", posted().isEmpty())
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.FULL_DRIVE)
        /** The single notification now posted for the changed situation. */
        val changed: Notification = posted().single()
        assertEquals(
            expectedNotice(ReadOnlyFolderSituation.FULL_DRIVE).title,
            extra(changed, Notification.EXTRA_TITLE),
        )
        assertEquals(READ_ONLY_FOLDER_CHANGE_CHANNEL_ID, changed.channelId)
        manager.cancelAll()
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.FULL_DRIVE)
        assertTrue("the changed situation posts nothing again", posted().isEmpty())
    }

    @Test(timeout = CASE_WAIT_MS)
    fun theRememberedSituationHoldsNoReadableFolderPathAndSurvivesAnotherPass() {
        /** One invented folder whose readable path must not be stored. */
        val folder: String = "/storage/invented/Secret Album/My Music"
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.MEDIA_LIBRARY)
        /** Preferences file the remembered situation is written into. */
        val preferences = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        /** Text of every stored key and value together. */
        val stored: String = preferences.all.entries.joinToString(separator = "\n") { entry ->
            "${entry.key}=${entry.value}"
        }
        assertFalse("the remembered state holds no slash", stored.contains("/"))
        assertFalse("the remembered state holds no folder word", stored.contains("Secret"))
        assertFalse("the remembered state holds no album word", stored.contains("Album"))
        assertFalse("the remembered state holds no music word", stored.contains("Music"))
        assertFalse("the remembered state holds no full path", stored.contains(folder))
        assertTrue(
            "the remembered state holds the folder fingerprint",
            preferences.all.keys.any { key -> key.contains(readOnlyFolderFingerprint(folder)) },
        )
        manager.cancelAll()
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.MEDIA_LIBRARY)
        assertTrue("the remembered situation survives another pass", posted().isEmpty())
    }

    @Test(timeout = CASE_WAIT_MS)
    fun aDeniedPermissionPostsNothingLogsOneWarningWithoutTheFolderNameAndRemembersNothing() {
        shadowOf(context).denyPermissions(Manifest.permission.POST_NOTIFICATIONS)
        ShadowLog.clear()
        /** One invented folder whose name must stay out of every log line and the memory. */
        val folder: String = "/invented/Secret Folder"
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.SHARED_FOLDER)
        assertTrue(posted().isEmpty())
        assertEquals("one warning line is logged", 1, warnings().size)
        assertTrue(warnings().single().contains("PERMISSION_DENIED"))
        assertTrue(
            "no log line holds the folder name",
            ShadowLog.getLogs().none { entry -> entry.msg.contains("Secret Folder") },
        )
        /** Preferences file checked for no remembered situation. */
        val preferences = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        assertFalse(
            "a refused post remembers nothing",
            preferences.all.keys.any { key -> key.contains(readOnlyFolderFingerprint(folder)) },
        )
        shadowOf(context).grantPermissions(Manifest.permission.POST_NOTIFICATIONS)
        ShadowLog.clear()
        postAndFinish(folder = folder, situation = ReadOnlyFolderSituation.SHARED_FOLDER)
        assertEquals("a later allowed post still posts", 1, posted().size)
        assertTrue(warnings().isEmpty())
    }

    @Test(timeout = CASE_WAIT_MS)
    fun notificationsOffAndAChannelOffEachLogOneWarningAndSwitchOffOnlyTheirChannel() {
        shadowOf(manager).setNotificationsEnabled(false)
        ShadowLog.clear()
        postAndFinish(folder = "/invented/off", situation = ReadOnlyFolderSituation.SHARED_FOLDER)
        assertTrue(posted().isEmpty())
        assertEquals(1, warnings().size)
        assertTrue(warnings().single().contains("NOTIFICATIONS_DISABLED"))
        shadowOf(manager).setNotificationsEnabled(true)
        manager.createNotificationChannel(
            NotificationChannel(
                READ_ONLY_FOLDER_CHANGE_CHANNEL_ID,
                READ_ONLY_FOLDER_CHANGE_CHANNEL_NAME,
                NotificationManager.IMPORTANCE_NONE,
            ),
        )
        ShadowLog.clear()
        postAndFinish(folder = "/invented/low-still-on", situation = ReadOnlyFolderSituation.SHARED_FOLDER)
        assertEquals("the low channel still posts while the change channel is off", 1, posted().size)
        assertTrue(warnings().isEmpty())
        manager.cancelAll()
        ShadowLog.clear()
        postAndFinish(folder = "/invented/change-off", situation = ReadOnlyFolderSituation.FULL_DRIVE)
        assertTrue("the switched-off change channel posts nothing", posted().isEmpty())
        assertEquals(1, warnings().size)
        assertTrue(warnings().single().contains("CHANNEL_DISABLED"))
    }

    @Test(timeout = CASE_WAIT_MS)
    fun postingReturnsBeforeTheWorkerRunsAndTwoFoldersEachGetTheirOwnNotification() {
        /** Tasks the capturing executor holds instead of running them. */
        val queued = ArrayList<Runnable>()
        /** Production executor replaced for this case and restored before another case runs. */
        val productionExecutor: Executor = ReadOnlyFolderNotificationWorker.executor
        savedExecutor = productionExecutor
        ReadOnlyFolderNotificationWorker.executor = Executor { command -> queued.add(command) }
        postReadOnlyFolderNotification(
            context = context,
            folder = "/invented/first",
            situation = ReadOnlyFolderSituation.SHARED_FOLDER,
        )
        assertEquals("the call queues one task and returns before it runs", 1, queued.size)
        assertTrue("nothing is posted before the task runs", posted().isEmpty())
        queued.single().run()
        assertEquals(1, posted().size)
        queued.clear()
        ReadOnlyFolderNotificationWorker.executor = productionExecutor
        savedExecutor = null
        postAndFinish(folder = "/invented/second", situation = ReadOnlyFolderSituation.SHARED_FOLDER)
        assertEquals("two folders each get their own notification", 2, posted().size)
    }
}

/** Longest wait one case gives the background worker, in milliseconds. */
private const val CASE_WAIT_MS: Long = 30_000L

/** Preferences file name the remembered state is written into. */
private const val PREFS_NAME: String = "session"

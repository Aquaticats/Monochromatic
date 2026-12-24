// The one place that posts and withdraws the notifications about things that came about by themselves (D148).

// What:     `package dev.monochromatic.musicplayer` places this beside the other notification code.
// Why:      This file maps a notice onto Android types; the words live in `core`.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     The notification types are Android's: a channel is a group the person can switch off, the manager
//           posts and cancels.
// Why:      Every post and withdrawal goes through them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Notification, NotificationChannel, NotificationManager } from "android/app";
// ```
import android.Manifest
import android.app.NotificationChannel
import android.app.NotificationManager

// What:     `Context` is Android's handle on the running app.
// Why:      It reaches the notification service and the app's resources.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Context } from "android/content";
// ```
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build

// What:     `Log` writes lines to Android's log.
// Why:      A post the system refuses is told there and nowhere else.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: console.warn.
// ```
import android.util.Log

// What:     `NotificationCompat` builds a notification the same way on every Android release.
// Why:      The other notifications of this app are built with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationCompat } from "androidx/core";
// ```
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat

// What:     The notice record, its kinds and the two keystore wordings' sources, from this project's `core`.
// Why:      What is posted is decided there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeystoreNoticeDecision, SystemNotice, SystemNoticeKind } from "./core";
// ```
import dev.monochromatic.musicplayer.core.KeystoreNoticeDecision
import dev.monochromatic.musicplayer.core.NotificationPostVerdict
import dev.monochromatic.musicplayer.core.notificationPostVerdict
import dev.monochromatic.musicplayer.core.SystemNotice
import dev.monochromatic.musicplayer.core.SystemNoticeKind
import dev.monochromatic.musicplayer.core.lastTrackNotReopenedNotice
import dev.monochromatic.musicplayer.core.measuringAgainNotice

/** Channel of the notices about playing: the sound output and tracks that are gone. */
internal const val PLAYBACK_PROBLEMS_CHANNEL_ID: String = "playback-problems"

/** Name the system settings show for [PLAYBACK_PROBLEMS_CHANNEL_ID]. */
internal const val PLAYBACK_PROBLEMS_CHANNEL_NAME: String = "Playback problems"

/** Channel of the notices about the keystore. */
internal const val KEYSTORE_CHANNEL_ID: String = "keystore"

/** Name the system settings show for [KEYSTORE_CHANNEL_ID]. */
internal const val KEYSTORE_CHANNEL_NAME: String = "Keystore"

/** Logcat tag of this file's warnings. */
private const val BOARD_TAG: String = "SystemNotices"

/** Fixed id of the measuring-again notification. */
private const val MEASURING_AGAIN_NOTIFICATION_ID: Int = 4205

/** Fixed id of the lost sound output's notification. */
private const val SOUND_OUTPUT_LOST_NOTIFICATION_ID: Int = 4206

/** Fixed id of the removed track's notification. */
private const val SELECTED_TRACK_REMOVED_NOTIFICATION_ID: Int = 4207

/** Fixed id of the notification of a last track that could not be reopened. */
private const val LAST_TRACK_NOTIFICATION_ID: Int = 4208

/** Returns the fixed notification id of [kind], apart from every other notification of the app. */
internal fun systemNoticeId(kind: SystemNoticeKind): Int = when (kind) {
    SystemNoticeKind.MEASURING_AGAIN -> MEASURING_AGAIN_NOTIFICATION_ID
    SystemNoticeKind.SOUND_OUTPUT_LOST -> SOUND_OUTPUT_LOST_NOTIFICATION_ID
    SystemNoticeKind.SELECTED_TRACK_REMOVED -> SELECTED_TRACK_REMOVED_NOTIFICATION_ID
    SystemNoticeKind.LAST_TRACK_NOT_REOPENED -> LAST_TRACK_NOTIFICATION_ID
}

/**
 * Posts and withdraws the app's notices. Call it from the main thread.
 *
 * A notice the system refuses (no permission, notifications or the channel switched off) is not shown in any
 * other way: that is the person's choice.
 *
 * @param context any context of this app
 */
internal class SystemNoticeBoard(private val context: Context) {
    /** Lasting states that have begun and not ended, so each is posted once. */
    private val begun: MutableSet<SystemNoticeKind> = mutableSetOf()

    /** The system's notification service. */
    private val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)

    /** A lasting state began: posts [notice], unless this state is already on. */
    fun begin(notice: SystemNotice) {
        // What:     `MutableSet.add` answers false when the value was in the set already.
        // Why:      A state that lasts is posted once, so a dismissed notification does not come back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.begun.has(notice.kind)) return; this.begun.add(notice.kind);
        // ```
        if (!begun.add(notice.kind)) {
            return
        }
        post(notice)
    }

    /** A lasting state is over: withdraws its notification, so the next time it begins is posted again. */
    fun end(kind: SystemNoticeKind) {
        begun.remove(kind)
        manager.cancel(systemNoticeId(kind))
    }

    /** Something happened once: posts [notice] and leaves it for the person to clear. */
    fun happened(notice: SystemNotice) {
        post(notice)
    }

    /**
     * Turns a change of the keystore decision into notices.
     *
     * @param previous decision before the change
     * @param next decision after it
     */
    fun followKeystoreDecision(previous: KeystoreNoticeDecision, next: KeystoreNoticeDecision) {
        if (next.measuringAgain && !previous.measuringAgain) {
            begin(measuringAgainNotice())
        }
        if (!next.measuringAgain && previous.measuringAgain) {
            end(SystemNoticeKind.MEASURING_AGAIN)
        }
        if (next.lastTrackNotReopened && !previous.lastTrackNotReopened) {
            happened(lastTrackNotReopenedNotice())
        }
    }

    /** Withdraws lasting notices an earlier process left behind, whose states this process has not seen begin. */
    fun withdrawLeftovers() {
        manager.cancel(systemNoticeId(SystemNoticeKind.MEASURING_AGAIN))
        manager.cancel(systemNoticeId(SystemNoticeKind.SOUND_OUTPUT_LOST))
    }

    /** Posts [notice] on its channel; a refusal is logged and nothing else happens. */
    private fun post(notice: SystemNotice) {
        // What:     `val (channelId, channelName) = if (...) a to b else c to d` picks a pair and unpacks it.
        // Why:      The channel follows from the kind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const [channelId, channelName] = isKeystore ? [KEYSTORE_ID, KEYSTORE_NAME] : [PLAYBACK_ID, PLAYBACK_NAME];
        // ```
        val (channelId: String, channelName: String) = if (notice.kind == SystemNoticeKind.MEASURING_AGAIN) {
            KEYSTORE_CHANNEL_ID to KEYSTORE_CHANNEL_NAME
        } else {
            PLAYBACK_PROBLEMS_CHANNEL_ID to PLAYBACK_PROBLEMS_CHANNEL_NAME
        }
        // Creating a channel that exists changes nothing, so the person's settings stay.
        manager.createNotificationChannel(
            NotificationChannel(channelId, channelName, NotificationManager.IMPORTANCE_LOW),
        )
        /** The channel as the person left it. */
        val channel: NotificationChannel? = manager.getNotificationChannel(channelId)
        /** Whether the system would show it, and if not, why. */
        val verdict: NotificationPostVerdict = notificationPostVerdict(
            sdkInt = Build.VERSION.SDK_INT,
            permissionGranted = ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) ==
                PackageManager.PERMISSION_GRANTED,
            notificationsEnabled = manager.areNotificationsEnabled(),
            channelDisabled = channel?.importance == NotificationManager.IMPORTANCE_NONE,
        )
        // The person's choice stands: the log says why, and nothing takes the notification's place.
        if (verdict != NotificationPostVerdict.POST) {
            Log.w(BOARD_TAG, "a notice is not posted kind=${notice.kind.name} reason=${verdict.name}")
            return
        }
        /** Whether this one stays in the shade until the app takes it away. */
        val lasting: Boolean = notice.kind == SystemNoticeKind.MEASURING_AGAIN
        /** Builder with every part of the notification. */
        val builder: NotificationCompat.Builder = NotificationCompat.Builder(context, channelId)
            .setContentTitle(notice.title)
            .setSmallIcon(R.drawable.ic_stat_analysis)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setOngoing(lasting)
            .setAutoCancel(!lasting)
        if (notice.text != null) {
            builder.setContentText(notice.text).setStyle(NotificationCompat.BigTextStyle().bigText(notice.text))
        }
        openAppIntent(context)?.let { openApp -> builder.setContentIntent(openApp) }
        // What:     `runCatching { ... }.onFailure { ... }` is a try/catch written as two calls.
        // Why:      A refused post must not stop playback or the library work that reported it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { manager.notify(id, built) } catch (refused) { console.warn(refused) }
        // ```
        runCatching { manager.notify(systemNoticeId(notice.kind), builder.build()) }
            .onFailure { refused -> Log.w(BOARD_TAG, "a notice could not be posted kind=${notice.kind.name}", refused) }
    }
}

// What:     `object` declares a single shared instance, like a module-level constant object.
// Why:      The service, the keystore notices and the application must share one record of what has begun.
//
// In TS you'd write (pseudocode):
// ```ts
// let board: SystemNoticeBoard | null = null; export const systemNotices = (context) => board ??= new ...;
// ```
/** Holds the process's one board. */
internal object SystemNotices {
    /** The application the board was made for, and the board. */
    private var held: Pair<Context, SystemNoticeBoard>? = null

    /** Returns the board of [context]'s application, making it on first use. */
    fun of(context: Context): SystemNoticeBoard {
        /** The application, which outlives any activity or service that asks. */
        val application: Context = context.applicationContext
        /** The board made earlier, when it was made for this application. */
        val known: SystemNoticeBoard? = held?.takeIf { pair -> pair.first === application }?.second
        if (known != null) {
            return known
        }
        /** A new board for this application. */
        val made: SystemNoticeBoard = SystemNoticeBoard(application)
        held = application to made
        return made
    }
}

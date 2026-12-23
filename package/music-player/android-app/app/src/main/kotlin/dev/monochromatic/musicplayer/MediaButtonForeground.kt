// Promotes a media-button start of PlaybackService to the foreground at once when the player holds no track, so a Play
// request waiting for the cache to unlock still meets Android's rule that a service started with startForegroundService
// enters the foreground; a Play key for a loaded track enters it under the player's own notification, whose controls
// stay.

// What:     `package dev.monochromatic.musicplayer` places this helper beside `PlaybackService`, which calls it.
// Why:      the notification channel, builder and `startForeground` call belong to the Android service layer.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Intent` names the media-button action constant.
// Why:      only a service start whose intent carries `ACTION_MEDIA_BUTTON` came through `startForegroundService`
//           on a media key.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.view.KeyEvent` is one press of a media key, with the number of that key.
// Why:      only the keys that ask to play come through `startForegroundService`, so the key must be read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { KeyEvent } from "android/view";
// ```
import android.view.KeyEvent

// What:     `import androidx.core.content.IntentCompat` reads a typed object out of an `Intent` on every release.
// Why:      the platform's own typed read exists only from API 33, and the minSdk is 26.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IntentCompat } from "androidx/core/content";
// ```
import androidx.core.content.IntentCompat

// What:     `import androidx.media3.common.Player` is media3's stable interface of a player.
// Why:      whether a track is loaded and whether it is set to play are asked through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Player } from "androidx/media3/common";
// ```
import androidx.media3.common.Player

// What:     `import android.app.Notification` is the object `startForeground` posts.
// Why:      the helper builds one notification saying playback is being resumed.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Notification } from "android/app";
// ```
import android.app.Notification

// What:     `import android.app.NotificationChannel` declares the channel on which the notice shows.
// Why:      Android 8 and later require a channel before a notification is posted.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationChannel } from "android/app";
// ```
import android.app.NotificationChannel

// What:     `import android.app.NotificationManager` owns the channel and notification records.
// Why:      the channel is created through it before the first notification.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationManager } from "android/app";
// ```
import android.app.NotificationManager

// What:     `import android.app.Service` is the service whose foreground state is promoted.
// Why:      `startForeground` is a `Service` method.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Service } from "android/app";
// ```
import android.app.Service

// What:     `import android.content.Context` gives the application context the channel is created from.
// Why:      `Service` is a `Context`, and the notification builder needs one.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.content.pm.ServiceInfo` names the `mediaPlayback` foreground service type constant.
// Why:      API 34 and later require the type matching the manifest's declared foreground service type.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ServiceInfo } from "android/content/pm";
// ```
import android.content.pm.ServiceInfo

// What:     `import android.os.Build` gives the runtime API level for the typed `startForeground` overload.
// Why:      the typed call exists only from API 29.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Build } from "android/os";
// ```
import android.os.Build

// What:     `import android.util.Log` writes warnings about a refused foreground promotion to logcat.
// Why:      the caught platform refusal must be logged with its cause, never swallowed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import androidx.annotation.OptIn` declares that this file knowingly uses media3's unstable API.
// Why:      `DefaultMediaNotificationProvider.DEFAULT_NOTIFICATION_ID` is marked unstable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { OptIn } from "androidx/annotation";
// ```
import androidx.annotation.OptIn

// What:     `import androidx.media3.common.util.UnstableApi` names the marker annotation for unstable media3 API.
// Why:      the notification id constant carries that marker.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnstableApi } from "media3/common/util";
// ```
import androidx.media3.common.util.UnstableApi

// What:     `import androidx.core.app.NotificationCompat` builds notifications compatibly back to API 26.
// Why:      the minSdk is 26, below the platform builder's modern API levels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NotificationCompat } from "androidx/core/app";
// ```
import androidx.core.app.NotificationCompat

// What:     `import androidx.core.app.ServiceCompat` calls the typed `startForeground` on every supported release.
// Why:      one call carries the service type where the platform accepts it and falls back on older releases.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ServiceCompat } from "androidx/core/app";
// ```
import androidx.core.app.ServiceCompat

// What:     `import androidx.media3.session.DefaultMediaNotificationProvider` names media3's default notification id.
// Why:      posting the waiting notice under the same id lets media3's own media notification replace it once playback
//           starts, instead of leaving a second notification behind.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DefaultMediaNotificationProvider } from "androidx/media3/session";
// ```
import androidx.media3.session.DefaultMediaNotificationProvider

// What:     `private fun playbackResumeNotificationId()` reads media3's default notification id.
// Why:      one function keeps the promotion and media3's replacement on the same notification id.
//
// In TS you'd write (pseudocode):
// ```ts
// function playbackResumeNotificationId(): number { return DefaultMediaNotificationProvider.DEFAULT_NOTIFICATION_ID; }
// ```
@OptIn(UnstableApi::class)
/** Returns media3's default media notification id, shared with the waiting foreground notice. */
private fun playbackResumeNotificationId(): Int = DefaultMediaNotificationProvider.DEFAULT_NOTIFICATION_ID

// What:     `private const val PLAYBACK_RESUME_CHANNEL_ID` names this notice's own silent channel.
// Why:      it keeps the waiting notice apart from media3's channel and from the analysis channel.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAYBACK_RESUME_CHANNEL_ID = "playback_resume";
// ```
/** Id of the silent notification channel of the waiting notice. */
private const val PLAYBACK_RESUME_CHANNEL_ID: String = "playback_resume"

// What:     `private const val PLAYBACK_RESUME_CHANNEL_NAME` is the channel name the system settings show.
// Why:      a person looking at the app's notification settings needs a plain name.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAYBACK_RESUME_CHANNEL_NAME = "Playback";
// ```
/** User-visible name of the waiting notice's channel. */
private const val PLAYBACK_RESUME_CHANNEL_NAME: String = "Playback"

// What:     `private const val RESUMING_PLAYBACK_TEXT` is the single line the waiting notice shows.
// Why:      the notice names no track and says what the app is doing while the Play request waits.
//
// In TS you'd write (pseudocode):
// ```ts
// const RESUMING_PLAYBACK_TEXT = "Resuming playback";
// ```
/** Text of the foreground notice shown while a Play request waits for the cache to unlock. */
private const val RESUMING_PLAYBACK_TEXT: String = "Resuming playback"

// What:     `internal fun ensurePlaybackResumeChannel(context)` creates the silent low-importance channel once.
// Why:      Android refuses to post a notification on a channel that does not exist yet.
//
// In TS you'd write (pseudocode):
// ```ts
// function ensurePlaybackResumeChannel(context) { /* create channel if missing */ }
// ```
/** Creates the waiting notice's silent channel when it is missing. */
internal fun ensurePlaybackResumeChannel(context: Context) {
    /** The system notification service that owns the channels. */
    val manager: NotificationManager = context.getSystemService(NotificationManager::class.java)
    if (manager.getNotificationChannel(PLAYBACK_RESUME_CHANNEL_ID) != null) {
        return
    }
    /** The silent channel, with no sound, no vibration and no launcher badge. */
    val channel = NotificationChannel(
        PLAYBACK_RESUME_CHANNEL_ID,
        PLAYBACK_RESUME_CHANNEL_NAME,
        NotificationManager.IMPORTANCE_LOW,
    )
    channel.setSound(null, null)
    channel.enableVibration(false)
    channel.setShowBadge(false)
    manager.createNotificationChannel(channel)
}

// What:     `internal fun buildPlaybackResumeNotification(context)` builds the short waiting notification.
// Why:      the service must hand `startForeground` a valid notification before the Play request answers.
//
// In TS you'd write (pseudocode):
// ```ts
// function buildPlaybackResumeNotification(context) {
//   return new NotificationCompat.Builder(context, PLAYBACK_RESUME_CHANNEL_ID)
//     .setContentTitle(RESUMING_PLAYBACK_TEXT).setSmallIcon(R.drawable.ic_stat_analysis)
//     .setSilent(true).setOngoing(true).setForegroundServiceBehavior(IMMEDIATE).build();
// }
// ```
/** Builds the ongoing silent notice the service posts while a Play request waits for the cache. */
internal fun buildPlaybackResumeNotification(context: Context): Notification {
    /** Builder on the waiting channel with an icon, no sound and the foreground immediate flag. */
    val builder: NotificationCompat.Builder = NotificationCompat.Builder(context, PLAYBACK_RESUME_CHANNEL_ID)
        .setContentTitle(RESUMING_PLAYBACK_TEXT)
        .setSmallIcon(R.drawable.ic_stat_analysis)
        .setSilent(true)
        .setOnlyAlertOnce(true)
        .setOngoing(true)
        .setForegroundServiceBehavior(NotificationCompat.FOREGROUND_SERVICE_IMMEDIATE)
    openAppIntent(context)?.let { openApp -> builder.setContentIntent(openApp) }
    return builder.build()
}

// What:     `private fun promoteMediaButtonStartToForeground(service, notification)` calls `startForeground` with the
//           media-playback service type and answers whether Android allowed it.
// Why:      Android requires a media-button start through `startForegroundService` to enter the foreground within its
//           window, even while the resumption request waits for the cache to unlock; a refusal in the background
//           must not throw out of `onStartCommand` and end the app.
//
// In TS you'd write (pseudocode):
// ```ts
// function promoteMediaButtonStartToForeground(service, notification): boolean {
//   ensurePlaybackResumeChannel(service);
//   try {
//     ServiceCompat.startForeground(service, PLAYBACK_RESUME_NOTIFICATION_ID,
//       notification, FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
//     return true;
//   } catch (refusal) {
//     if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
//     Log.w(LOG_TAG, "...", refusal);
//     return false;
//   }
// }
// ```
/**
 * Promotes [service] to a media-playback foreground service that shows [notification], or answers false when Android
 * refuses the promotion.
 */
private fun promoteMediaButtonStartToForeground(service: Service, notification: Notification): Boolean {
    ensurePlaybackResumeChannel(service)
    /** Foreground service type the manifest declares, which API 29 and later accept with `startForeground`. */
    val foregroundType: Int = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
    } else {
        0
    }
    // What:     `return try { ServiceCompat.startForeground(...); true } catch (refusal: IllegalStateException)`
    //           answers whether the service entered the foreground.
    // Why:      Android 12 and later refuse this call from the background; the caller must not let that exception
    //           escape and end the app.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ServiceCompat.startForeground(...); return true; }
    // catch (refusal) {
    //   if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
    //   Log.w(LOG_TAG, "...", refusal); return false;
    // }
    // ```
    return try {
        ServiceCompat.startForeground(
            service,
            playbackResumeNotificationId(),
            notification,
            foregroundType,
        )
        true
    } catch (refusal: IllegalStateException) {
        // What:     `if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal` rethrows failures that are not
        //           Android's background refusal.
        // Why:      other errors must stay visible instead of being mistaken for the background rule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
        // ```
        if (!isForegroundServiceStartNotAllowed(refusal)) {
            throw refusal
        }
        Log.w(LOG_TAG, "PlaybackService could not enter the foreground for a media key", refusal)
        false
    }
}

// What:     `internal fun stopPlaybackServiceAfterForegroundRefusal(service, playing)` logs media3's foreground refusal
//           and stops the started playback service when nothing plays.
// Why:      a service that was started and has nothing to play would stay behind for nothing. One that plays goes on:
//           Android lets it run for a while without the foreground, and stopping it would end the music at once.
//
// In TS you'd write (pseudocode):
// ```ts
// function stopPlaybackServiceAfterForegroundRefusal(service, playing) {
//   Log.w(LOG_TAG, "...");
//   if (!playing) service.stopSelf();
// }
// ```
/** Logs media3's foreground refusal and stops [service] unless it is [playing]. */
internal fun stopPlaybackServiceAfterForegroundRefusal(service: Service, playing: Boolean) {
    // What:     `Log.w(LOG_TAG, "...")` writes the warning for media3's handled refusal.
    // Why:      the refusal must leave a trace even though media3 caught the exception itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // Log.w(LOG_TAG, "PlaybackService could not enter the foreground");
    // ```
    Log.w(
        LOG_TAG,
        "PlaybackService could not enter the foreground: media3 reported " +
            "ForegroundServiceStartNotAllowedException; playing=$playing",
    )
    // What:     `if (!playing) service.stopSelf()` asks Android to stop the service when nothing plays.
    // Why:      music that plays must not end because of a refused notification.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!playing) service.stopSelf();
    // ```
    if (!playing) {
        service.stopSelf()
    }
}

// What:     `internal fun removePlaybackResumeNotice(service)` removes the waiting foreground notice.
// Why:      a media-button Play that resumed nothing leaves no media3 notification to replace the notice.
//
// In TS you'd write (pseudocode):
// ```ts
// function removePlaybackResumeNotice(service) {
//   ServiceCompat.stopForeground(service, ServiceCompat.STOP_FOREGROUND_REMOVE);
// }
// ```
/** Removes the waiting foreground notice from [service]. */
internal fun removePlaybackResumeNotice(service: Service) {
    // What:     `ServiceCompat.stopForeground(service, ServiceCompat.STOP_FOREGROUND_REMOVE)` stops the foreground
    //           state and removes the notice on every supported release.
    // Why:      no media3 playback replaces the notice after an empty resumption.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ServiceCompat.stopForeground(service, ServiceCompat.STOP_FOREGROUND_REMOVE);
    // ```
    ServiceCompat.stopForeground(service, ServiceCompat.STOP_FOREGROUND_REMOVE)
}

// What:     `private val PLAY_KEYS: Set<Int> = setOf(...)` holds the numbers of the three keys that can start playback.
// Why:      media3 1.11.1 starts the service through `startForegroundService` for these keys only, in
//           `MediaButtonReceiver` and `PlaybackPendingIntentBuilder`; the other keys, and a swiped-away notification,
//           which arrives as a stop key, have no deadline.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAY_KEYS = new Set([KEYCODE_MEDIA_PLAY, KEYCODE_MEDIA_PLAY_PAUSE, KEYCODE_HEADSETHOOK]);
// ```
/** Key codes that can start playback, the only ones Android gives a foreground deadline. */
private val PLAY_KEYS: Set<Int> = setOf(
    KeyEvent.KEYCODE_MEDIA_PLAY,
    KeyEvent.KEYCODE_MEDIA_PLAY_PAUSE,
    KeyEvent.KEYCODE_HEADSETHOOK,
)

// What:     `private fun carriesPlayKey(intent: Intent): Boolean` reads the key press out of [intent] and answers
//           whether it is one of the play keys; an intent without a key press answers false.
// Why:      entering the foreground for a stop key would put back a notification the person has just swiped away.
//
// In TS you'd write (pseudocode):
// ```ts
// function carriesPlayKey(intent: Intent): boolean {
//   const key = intent.extras?.[Intent.EXTRA_KEY_EVENT] as KeyEvent | undefined;
//   return key !== undefined && PLAY_KEYS.has(key.keyCode);
// }
// ```
/** Whether [intent] carries a key that can start playback. */
private fun carriesPlayKey(intent: Intent): Boolean {
    /** Key press the system or the notification sent, or null when there is none. */
    val key: KeyEvent? = IntentCompat.getParcelableExtra(intent, Intent.EXTRA_KEY_EVENT, KeyEvent::class.java)
    return key != null && key.keyCode in PLAY_KEYS
}

// What:     `private fun shownPlayerNotification(context: Context): Notification?` looks among the notifications this
//           app shows now for the one with media3's id, and answers null when it is not shown.
// Why:      entering the foreground needs a notification, and handing over the one that is shown keeps its controls.
//
// In TS you'd write (pseudocode):
// ```ts
// function shownPlayerNotification(context: Context): Notification | null {
//   const shown = manager.activeNotifications.find((one) => one.id === playbackResumeNotificationId());
//   return shown?.notification ?? null;
// }
// ```
/** The player's notification as it is shown now, or null when none is shown. */
private fun shownPlayerNotification(context: Context): Notification? =
    context.getSystemService(NotificationManager::class.java).activeNotifications
        .firstOrNull { shown -> shown.id == playbackResumeNotificationId() }
        ?.notification

// What:     `internal fun promoteMediaButtonStart(service, intent, player, onLoadedPlay, onPromoted)` brings a
//           media-button start into the foreground. With nothing loaded it shows the waiting notice and calls
//           [onPromoted]. With a loaded track that is not set to play, a play key enters the foreground under the
//           notification that is shown already and calls [onLoadedPlay].
// Why:      Android ends an app whose service was started with `startForegroundService` and did not enter the
//           foreground in time. media3 enters it only once the player is set to play, and the player is not when
//           another app holds the audio, during a phone call for example.
//
// In TS you'd write (pseudocode):
// ```ts
// function promoteMediaButtonStart(service, intent, player, onLoadedPlay, onPromoted) {
//   if (intent?.action !== Intent.ACTION_MEDIA_BUTTON) return;
//   if (player?.currentMediaItem == null) {
//     promoteMediaButtonStartToForeground(service, buildPlaybackResumeNotification(service));
//     onPromoted();
//     return;
//   }
//   if (carriesPlayKey(intent) && !player.playWhenReady) {
//     const shown = shownPlayerNotification(service) ?? buildPlaybackResumeNotification(service);
//     promoteMediaButtonStartToForeground(service, shown);
//     onLoadedPlay();
//   }
// }
// ```
/** Brings a media-button start of [service] into the foreground, with a notice only when [player] is empty. */
internal fun promoteMediaButtonStart(
    service: Service,
    intent: Intent?,
    player: Player?,
    onLoadedPlay: () -> Unit,
    onPromoted: () -> Unit,
) {
    // What:     `if (intent?.action != Intent.ACTION_MEDIA_BUTTON) return` ignores every other start command.
    // Why:      an ordinary bind or start has no system foreground deadline and must not post a notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (intent?.action !== Intent.ACTION_MEDIA_BUTTON) return;
    // ```
    if (intent?.action != Intent.ACTION_MEDIA_BUTTON) {
        return
    }
    // What:     `player?.currentMediaItem == null` is true for no player and for a player without a track.
    // Why:      only then can the Play request wait for the cache, so only then is the waiting notice true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (player?.currentMediaItem == null) { ...; return; }
    // ```
    if (player?.currentMediaItem == null) {
        /** Whether the waiting notice entered the foreground. */
        val promoted: Boolean = promoteMediaButtonStartToForeground(service, buildPlaybackResumeNotification(service))
        if (promoted) {
            onPromoted()
        }
        return
    }
    // What:     `carriesPlayKey(intent) && !player.playWhenReady` is a play key for a loaded track that does not play.
    // Why:      a service whose player is set to play is in the foreground already, and other keys have no deadline.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (carriesPlayKey(intent) && !player.playWhenReady) { ... }
    // ```
    if (carriesPlayKey(intent) && !player.playWhenReady) {
        /** The player's own notification, or the waiting notice when the player shows none. */
        val shown: Notification = shownPlayerNotification(service) ?: buildPlaybackResumeNotification(service)
        /** Whether the player's notification entered the foreground. */
        val promoted: Boolean = promoteMediaButtonStartToForeground(service, shown)
        if (promoted) {
            onLoadedPlay()
        }
    }
}

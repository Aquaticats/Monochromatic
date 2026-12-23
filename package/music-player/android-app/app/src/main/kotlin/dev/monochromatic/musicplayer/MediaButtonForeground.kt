// Promotes a media-button start of PlaybackService to the foreground at once when the player holds no track, so a Play
// request waiting for the cache to unlock still meets Android's rule that a service started with startForegroundService
// enters the foreground; a start with a loaded track leaves media3's own notification and handling untouched.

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

// What:     `internal fun promoteMediaButtonStartToForeground(service)` calls `startForeground` with the media-playback
//           service type.
// Why:      Android requires a media-button start through `startForegroundService` to enter the foreground within its
//           window, even while the resumption request waits for the cache to unlock.
//
// In TS you'd write (pseudocode):
// ```ts
// function promoteMediaButtonStartToForeground(service) {
//   ensurePlaybackResumeChannel(service);
//   ServiceCompat.startForeground(service, PLAYBACK_RESUME_NOTIFICATION_ID,
//     buildPlaybackResumeNotification(service), FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK);
// }
// ```
/** Promotes [service] to a media-playback foreground service with the waiting notice. */
internal fun promoteMediaButtonStartToForeground(service: Service) {
    ensurePlaybackResumeChannel(service)
    /** Foreground service type the manifest declares, which API 29 and later accept with `startForeground`. */
    val foregroundType: Int = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
        ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PLAYBACK
    } else {
        0
    }
    ServiceCompat.startForeground(
        service,
        playbackResumeNotificationId(),
        buildPlaybackResumeNotification(service),
        foregroundType,
    )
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

// What:     `internal fun promoteMediaButtonStart(service, intent, hasLoadedTrack, onPromoted)` promotes the service
//           only when [intent] is a media-button start and the player holds no loaded track, then calls [onPromoted].
//           `hasLoadedTrack: () -> Boolean` is a function the caller evaluates to ask media3's player whether a current
//           media item exists.
// Why:      a start with a loaded track is handled by media3's own play path and keeps its notification and controls;
//           only a start that finds nothing loaded may wait for the cache and needs the waiting notice.
//
// In TS you'd write (pseudocode):
// ```ts
// function promoteMediaButtonStart(service, intent, hasLoadedTrack, onPromoted) {
//   if (intent?.action !== Intent.ACTION_MEDIA_BUTTON) return;
//   if (hasLoadedTrack()) return;
//   promoteMediaButtonStartToForeground(service);
//   onPromoted();
// }
// ```
/** Promotes [service] when [intent] is a media-button start and [hasLoadedTrack] is false, then runs [onPromoted]. */
internal fun promoteMediaButtonStart(
    service: Service,
    intent: Intent?,
    hasLoadedTrack: () -> Boolean,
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
    // What:     `if (hasLoadedTrack()) return` leaves a start whose player already holds a current item to media3.
    // Why:      media3's own play path handles that loaded track and updates its media notification, while posting the
    //           waiting notice here would replace the player's notification and controls until the player's next
    //           change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (hasLoadedTrack()) return;
    // ```
    if (hasLoadedTrack()) {
        return
    }
    promoteMediaButtonStartToForeground(service)
    onPromoted()
}

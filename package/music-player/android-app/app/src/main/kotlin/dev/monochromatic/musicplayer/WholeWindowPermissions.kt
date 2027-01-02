// What:     `package dev.monochromatic.musicplayer` places the window's Permissions page beside the host that calls it.
// Why:      The generated page shows what Android allows; this part reads it anew and carries out each press.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import android.Manifest
import android.content.Context
import android.content.pm.PackageManager
import android.os.Build
import android.util.Log
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.core.content.ContextCompat
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import dev.monochromatic.musicplayer.core.PERMISSIONS_BACK_DESCRIPTION
import dev.monochromatic.musicplayer.core.PERMISSION_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PERMISSION_NOT_ALLOWED_TEXT
import dev.monochromatic.musicplayer.core.PermissionKind
import dev.monochromatic.musicplayer.core.PermissionPress
import dev.monochromatic.musicplayer.core.permissionPress

// What:     `private const val WHOLE_WINDOW_PERMISSIONS_LOG_TAG` names this part's log source.
// Why:      Each reading and press is logged under one tag, as the hand-written page logged its own.
//
// In TS you'd write (pseudocode):
// ```ts
// const LOG_TAG = "PermissionsPage";
// ```
/** Log tag of the window's Permissions part. */
private const val WHOLE_WINDOW_PERMISSIONS_LOG_TAG: String = "PermissionsPage"

/** Returns the state words of one permission entry. */
private fun wholeWindowPermissionStatusText(allowed: Boolean): String =
    if (allowed) PERMISSION_ALLOWED_TEXT else PERMISSION_NOT_ALLOWED_TEXT

// What:     `fun wholeWindowPermissions(window, isOpen, settingsIsWide, onGo)` reads both permissions, hands their
//           states over, and carries out each press with the system's prompt or settings page.
// Why:      The page itself stays free of Android calls; this part owns the reading and the presses, anew at every
//           resume and every opening, as the hand-written page did (D152).
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowPermissions(window, isOpen, settingsIsWide, onGo): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands the Permissions page's states to [window] and carries out its presses. */
@Composable
internal fun wholeWindowPermissions(
    // The generated window.
    window: WholeWindow,
    // Whether this page is the open one.
    isOpen: Boolean,
    // Whether Settings shows its pages beside its list.
    settingsIsWide: Boolean,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    CompositionTestHook.record("wholeWindowPermissions")
    /** Context the checks and intents go through. */
    val context: Context = LocalContext.current
    /** The activity that hosts the page, whose lifecycle and rationale rule the presses need. */
    val activity: ComponentActivity = checkNotNull(context as? ComponentActivity) {
        "The Permissions page must run inside a ComponentActivity."
    }
    /** What the page shows, replaced at each resume, opening and answered prompt. */
    var allowed: PermissionsAllowed by remember { mutableStateOf(readPermissionsAllowed(context)) }
    /** Opens the prompt for the music of the device. */
    val musicPrompt = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        Log.i(WHOLE_WINDOW_PERMISSIONS_LOG_TAG, "audio permission granted=$granted")
        SessionStore.saveAudioAccessRequested(context, requested = true)
        allowed = readPermissionsAllowed(context)
    }
    /** Opens the prompt for notifications. */
    val notificationPrompt = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        Log.i(WHOLE_WINDOW_PERMISSIONS_LOG_TAG, "notification permission granted=$granted")
        NotificationQuestion.answered()
        allowed = readPermissionsAllowed(context)
    }
    DisposableEffect(activity) {
        /** Reads anew each time the activity reaches the front. */
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                allowed = readPermissionsAllowed(context)
            }
        }
        activity.lifecycle.addObserver(observer)
        onDispose {
            activity.lifecycle.removeObserver(observer)
        }
    }
    LaunchedEffect(isOpen) {
        if (isOpen) {
            allowed = readPermissionsAllowed(context)
        }
    }
    /** Carries out a press on the entry of [kind]. */
    fun press(kind: PermissionKind) {
        /** Name of the runtime permission behind the entry. */
        val name: String = when (kind) {
            PermissionKind.MUSIC -> audioPermission()
            PermissionKind.NOTIFICATIONS -> Manifest.permission.POST_NOTIFICATIONS
        }
        /** Destination by the pure rule, from facts read at the moment of the press. */
        val destination: PermissionPress = permissionPress(
            kind = kind,
            sdkInt = Build.VERSION.SDK_INT,
            granted = ContextCompat.checkSelfPermission(context, name) == PackageManager.PERMISSION_GRANTED,
            requestedBefore = when (kind) {
                PermissionKind.MUSIC -> SessionStore.loadAudioAccessRequested(context)
                PermissionKind.NOTIFICATIONS -> SessionStore.loadNotificationAccessRequested(context)
            },
            shouldShowRationale = activity.shouldShowRequestPermissionRationale(name),
        )
        Log.i(WHOLE_WINDOW_PERMISSIONS_LOG_TAG, "press kind=$kind destination=$destination")
        when (destination) {
            PermissionPress.PROMPT -> when (kind) {
                PermissionKind.MUSIC -> musicPrompt.launch(name)
                PermissionKind.NOTIFICATIONS -> {
                    // The flag is saved before the prompt opens, as at the first measuring (D107).
                    SessionStore.saveNotificationAccessRequested(context, requested = true)
                    // The message says what the permission is for while the prompt waits (D170).
                    NotificationQuestion.asked()
                    notificationPrompt.launch(name)
                }
            }
            PermissionPress.APP_SETTINGS -> context.startActivity(appDetailsSettingsIntent(context.packageName))
            PermissionPress.NOTIFICATION_SETTINGS ->
                context.startActivity(appNotificationSettingsIntent(context.packageName))
        }
    }
    // Read here and not in the effect: only what a composition reads makes it run again.
    /** State words of the music entry. */
    val musicStatus: String = wholeWindowPermissionStatusText(allowed.music)
    /** State words of the notifications entry. */
    val notificationsStatus: String = wholeWindowPermissionStatusText(allowed.notifications)
    handToWindow("permissions") {
        window.state.pageBackSpokenName.setIfChanged(PERMISSIONS_BACK_DESCRIPTION)
        window.state.musicRow.setIfChanged(true)
        window.state.notificationsRow.setIfChanged(true)
        window.state.musicStatus.setIfChanged(musicStatus)
        window.state.notificationsStatus.setIfChanged(notificationsStatus)
        window.state.permissionsNotificationsExplanation.setIfChanged(PermissionKind.NOTIFICATIONS.explanation)
        window.state.musicPressed.f = { press(PermissionKind.MUSIC) }
        window.state.notificationsPressed.f = { press(PermissionKind.NOTIFICATIONS) }
        window.state.permissionsPageShown.f = { allowed = readPermissionsAllowed(context) }
        window.state.permissionsBack.f = {
            if (settingsIsWide) {
                closeWideSettingsFromSubPage(window = window, onGo = onGo)
            } else {
                window.state.settingsStartOnPermissions.setIfChanged(true)
                onGo(PlayerRoute.Settings)
            }
        }
    }
}

// The Android side of the Permissions page (D152): reads whether each permission is allowed, anew at every resume,
// and carries out a press with the system's prompt or the matching page of Android's settings.

// What:     `package` places this file beside the page and the other Android wrappers.
// Why:      `hasAudioPermission`, `appDetailsSettingsIntent` and `SessionStore` are used without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.Manifest
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.os.Build
import android.provider.Settings
import android.util.Log
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat
import dev.monochromatic.musicplayer.core.notificationsAllowed

/** Log tag of the Permissions page. */
private const val PERMISSIONS_LOG_TAG: String = "PermissionsPage"

/** Whether each permission of the page is allowed, as read at one moment. */
internal data class PermissionsAllowed(
    /** Access to the music of the device. */
    val music: Boolean,
    /** Notifications of the app. */
    val notifications: Boolean,
)

// What:     A top-level function returning `Boolean`; `==` compares the integer status with "granted".
// Why:      Both the reading and the press need the notification permission alone.
// Gotcha:   Below Android 13 the permission does not exist, and callers must not read this as "not allowed".
//
// In TS you'd write (pseudocode):
// ```ts
// const holds = (ctx) => checkSelfPermission(ctx, POST_NOTIFICATIONS) === PERMISSION_GRANTED;
// ```
/** Returns whether the notification permission is held. */
private fun holdsNotificationPermission(context: Context): Boolean =
    ContextCompat.checkSelfPermission(context, Manifest.permission.POST_NOTIFICATIONS) ==
        PackageManager.PERMISSION_GRANTED

// What:     `sdkInt: Int = Build.VERSION.SDK_INT` is a parameter with a default, the running Android version.
// Why:      A test names an older version, whose framework the offline test run does not hold.
//
// In TS you'd write (pseudocode):
// ```ts
// function read(context, sdkInt = os.apiLevel): PermissionsAllowed
// ```
/** Reads both states from Android now. */
internal fun readPermissionsAllowed(context: Context, sdkInt: Int = Build.VERSION.SDK_INT): PermissionsAllowed {
    /** The reading, logged before it is handed on. */
    val read = PermissionsAllowed(
        music = hasAudioPermission(context),
        notifications = notificationsAllowed(
            sdkInt = sdkInt,
            permissionGranted = holdsNotificationPermission(context),
            switchOn = NotificationManagerCompat.from(context).areNotificationsEnabled(),
        ),
    )
    Log.i(PERMISSIONS_LOG_TAG, "permissions read music=${read.music} notifications=${read.notifications}")
    return read
}

/** Returns the intent that opens the app's notification page in Android's settings. */
internal fun appNotificationSettingsIntent(packageName: String): Intent =
    Intent(Settings.ACTION_APP_NOTIFICATION_SETTINGS).putExtra(Settings.EXTRA_APP_PACKAGE, packageName)

// The pure rules and words of the Permissions page of Settings (D152): what an entry says, whether notifications count
// as allowed, and where a press leads. No Android imports, so the JVM tests cover every combination.

// What:     `package ...core` places these rules beside the other platform-independent decisions.
// Why:      `firstRunCanPrompt` and `NOTIFICATION_PERMISSION_MIN_SDK` live in this package and are used here as is.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

/** Title of the Permissions row in Settings and of the Permissions page. */
const val PERMISSIONS_TITLE: String = "Permissions"

/** Supporting line of the Permissions row, which names what the page holds and never its state. */
const val PERMISSIONS_ROW_SUPPORTING_TEXT: String = "Music and notifications"

/** Spoken label of the Back button of the Permissions page. */
const val PERMISSIONS_BACK_DESCRIPTION: String = "Back to Settings"

/** State words of a permission that is held. */
const val PERMISSION_ALLOWED_TEXT: String = "Allowed"

/** State words of a permission that is not held; a state, not a fault. */
const val PERMISSION_NOT_ALLOWED_TEXT: String = "Not allowed"

/**
 * What notifications tell, said by the Permissions page and while the system's question waits: the app posts about
 * measuring and about problems (files that can't be played, lost sound output, read-only folders, the keystore).
 */
private const val NOTIFICATIONS_TELL_ABOUT: String = "about measuring and about problems, such as a file that can't be played"

/** The one sentence shown while the system's question about notifications waits (D170); the Mac says the same. */
const val NOTIFICATIONS_REASON_SENTENCE: String = "Notifications tell you $NOTIFICATIONS_TELL_ABOUT."

// What:     `enum class PermissionKind(val title: String, val explanation: String)` is a closed set of two values,
//           each carrying two read-only strings. Sibling: `sealed interface`, for cases with different data.
// Why:      Both entries have the same data, so an enum is enough and the page can loop over `entries`.
//
// In TS you'd write (pseudocode):
// ```ts
// const PERMISSION_KINDS = [{ kind: "MUSIC", title, explanation }, { kind: "NOTIFICATIONS", title, explanation }];
// ```
/** The permissions a person can give or take, in the order the page lists them. */
enum class PermissionKind(
    /** Title of the entry. */
    val title: String,
    /** What the permission is for and what goes without it. */
    val explanation: String,
) {
    /** Access to the music library of the device. */
    MUSIC(
        title = "Music on this device",
        explanation = "Shows this device's own music library. A folder you open works without this.",
    ),

    /** System notifications. */
    NOTIFICATIONS(
        title = "Notifications",
        explanation = "Tell you $NOTIFICATIONS_TELL_ABOUT. The player works without them.",
    ),
}

// What:     `enum class PermissionPress` names the three places a press on an entry can lead.
// Why:      The rule stays free of Android types; the composable turns a value into a prompt or an intent.
//
// In TS you'd write (pseudocode):
// ```ts
// type PermissionPress = "PROMPT" | "APP_SETTINGS" | "NOTIFICATION_SETTINGS";
// ```
/** Where a press on an entry leads. */
enum class PermissionPress {
    /** Android's permission prompt. */
    PROMPT,

    /** The app's page in Android's settings. */
    APP_SETTINGS,

    /** The app's notification page in Android's settings. */
    NOTIFICATION_SETTINGS,
}

// What:     `fun notificationsAllowed(...): Boolean = <expression>` is a function whose body is one expression, which
//           is its return value. `sdkInt` is the Android API level as an `Int` (32-bit integer, not `Long`).
// Why:      From Android 13 both the permission and the app's notification switch must be on; before it there is
//           only the switch.
//
// In TS you'd write (pseudocode):
// ```ts
// const notificationsAllowed = (sdk, granted, switchOn) => switchOn && (sdk < 33 || granted);
// ```
/** Returns whether notifications of the app can appear. */
fun notificationsAllowed(sdkInt: Int, permissionGranted: Boolean, switchOn: Boolean): Boolean =
    switchOn && (sdkInt < NOTIFICATION_PERMISSION_MIN_SDK || permissionGranted)

// What:     `fun permissionPress(...)` picks the destination of a press; `when` is a `switch` that yields a value.
// Why:      Android's prompt is used while Android still shows it, else the settings page of that permission. A held
//           permission has no prompt, so its press leads to the settings, where it can be taken back.
//
// In TS you'd write (pseudocode):
// ```ts
// function permissionPress(a): PermissionPress {
//   const exists = a.kind === "MUSIC" || a.sdkInt >= 33;
//   if (!a.granted && exists && canPrompt(a.requestedBefore, a.shouldShowRationale)) return "PROMPT";
//   return a.kind === "MUSIC" ? "APP_SETTINGS" : "NOTIFICATION_SETTINGS";
// }
// ```
/**
 * Decides where a press on the entry of [kind] leads.
 *
 * @param granted whether the runtime permission is held
 * @param requestedBefore whether the app has asked for it before
 * @param shouldShowRationale Android's rationale rule for it
 */
fun permissionPress(
    kind: PermissionKind,
    sdkInt: Int,
    granted: Boolean,
    requestedBefore: Boolean,
    shouldShowRationale: Boolean,
): PermissionPress {
    /** Whether this Android version has a runtime permission for the entry at all. */
    val exists: Boolean = kind == PermissionKind.MUSIC || sdkInt >= NOTIFICATION_PERMISSION_MIN_SDK
    if (!granted && exists && firstRunCanPrompt(requestedBefore, shouldShowRationale)) {
        // What:     `return` leaves the function early with the enum value.
        // Why:      The settings destinations below apply only when no prompt can appear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "PROMPT";
        // ```
        return PermissionPress.PROMPT
    }
    return when (kind) {
        PermissionKind.MUSIC -> PermissionPress.APP_SETTINGS
        PermissionKind.NOTIFICATIONS -> PermissionPress.NOTIFICATION_SETTINGS
    }
}

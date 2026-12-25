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

// What:     `import android.Manifest` brings in the class that holds the names of all Android permissions.
// Why:      The notification permission is checked and asked for by its name.
//
// In TS you'd write (pseudocode):
// ```ts
// const Manifest = { permission: { POST_NOTIFICATIONS: "..." } };
// ```
import android.Manifest

// What:     `import android.content.Context` brings in Android's handle to the running app.
// Why:      The permission checks and the settings pages need it.
//
// In TS you'd write (pseudocode):
// ```ts
// type Context = AppHandle;
// ```
import android.content.Context

// What:     `import android.content.Intent` brings in a message that asks Android to open something.
// Why:      A press that shows no prompt opens a settings page with one.
//
// In TS you'd write (pseudocode):
// ```ts
// const intent = { action, extras };
// ```
import android.content.Intent

// What:     `import android.content.pm.PackageManager` brings in the class with the integer that means "granted".
// Why:      The permission check answers with an integer, not a boolean.
//
// In TS you'd write (pseudocode):
// ```ts
// const PERMISSION_GRANTED = 0;
// ```
import android.content.pm.PackageManager

// What:     `import android.os.Build` brings in the OS version of the device.
// Why:      Android 13 is where notifications gained a permission.
//
// In TS you'd write (pseudocode):
// ```ts
// const sdk = os.apiLevel;
// ```
import android.os.Build

// What:     `import android.provider.Settings` brings in the names of Android's settings pages and their extras.
// Why:      The notification press opens the app's notification page.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_NOTIFICATION_SETTINGS = "...";
// ```
import android.provider.Settings

// What:     `import android.util.Log` brings in Android's logger.
// Why:      Each state read and press is logged.
//
// In TS you'd write (pseudocode):
// ```ts
// console.info(...)
// ```
import android.util.Log

// What:     `import androidx.activity.ComponentActivity` brings in the screen object of the app.
// Why:      Its lifecycle says when the page is back in front, and it answers the rationale rule.
//
// In TS you'd write (pseudocode):
// ```ts
// type Activity = { lifecycle; shouldShowRationale(name): boolean };
// ```
import androidx.activity.ComponentActivity

// What:     `import androidx.activity.compose.rememberLauncherForActivityResult` brings in a hook that registers a
//           request with a callback for the answer.
// Why:      The permission prompt answers through it.
//
// In TS you'd write (pseudocode):
// ```ts
// const launch = useRequest(onAnswer);
// ```
import androidx.activity.compose.rememberLauncherForActivityResult

// What:     `import androidx.activity.result.contract.ActivityResultContracts` brings in the ready-made request kinds.
// Why:      `RequestPermission` asks for one permission.
//
// In TS you'd write (pseudocode):
// ```ts
// const RequestPermission = contract;
// ```
import androidx.activity.result.contract.ActivityResultContracts

// What:     `import androidx.compose.runtime.Composable` brings in the annotation that marks a UI function.
// Why:      The functions below are called while the page is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React component
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.DisposableEffect` brings in an effect with a cleanup.
// Why:      The resume observer is added once and removed with the page.
//
// In TS you'd write (pseudocode):
// ```ts
// useEffect(() => cleanup, [activity]);
// ```
import androidx.compose.runtime.DisposableEffect

// What:     `import androidx.compose.runtime.getValue` brings in the reader that lets `by` unwrap a state.
// Why:      The state below is read as a plain value.
//
// In TS you'd write (pseudocode):
// ```ts
// const [value] = state;
// ```
import androidx.compose.runtime.getValue

// What:     `import androidx.compose.runtime.mutableStateOf` brings in a value whose change redraws what read it.
// Why:      A new reading must change the drawn words.
//
// In TS you'd write (pseudocode):
// ```ts
// useState(initial)
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.runtime.remember` brings in keeps a value across redraws.
// Why:      The reading is held until the next resume or answer.
//
// In TS you'd write (pseudocode):
// ```ts
// useRef / useState
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.runtime.setValue` brings in the writer that lets `by` set a state.
// Why:      Resume and answers store a new reading.
//
// In TS you'd write (pseudocode):
// ```ts
// const [, setValue] = state;
// ```
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.Modifier` brings in the chain of layout and drawing changes a UI element takes.
// Why:      The wide pane pads the page away from the crease.
//
// In TS you'd write (pseudocode):
// ```ts
// style?: CSSProperties
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.platform.LocalContext` brings in the context of the composition around this
//           function.
// Why:      The page finds its activity through it.
//
// In TS you'd write (pseudocode):
// ```ts
// useContext(AppContext)
// ```
import androidx.compose.ui.platform.LocalContext

// What:     `import androidx.core.app.NotificationManagerCompat` brings in AndroidX's version-independent
//           notification service.
// Why:      It answers whether the app's notification switch is on, on every version.
//
// In TS you'd write (pseudocode):
// ```ts
// const notifications = { enabled(): boolean };
// ```
import androidx.core.app.NotificationManagerCompat

// What:     `import androidx.core.content.ContextCompat` brings in AndroidX's version-independent context helpers.
// Why:      It checks a permission.
//
// In TS you'd write (pseudocode):
// ```ts
// const checkSelfPermission = (name) => code;
// ```
import androidx.core.content.ContextCompat

// What:     `import androidx.lifecycle.Lifecycle` brings in the stages of a screen's life.
// Why:      The page reads anew at the resume stage.
//
// In TS you'd write (pseudocode):
// ```ts
// type Event = "ON_RESUME" | ...;
// ```
import androidx.lifecycle.Lifecycle

// What:     `import androidx.lifecycle.LifecycleEventObserver` brings in a listener for those stages.
// Why:      It triggers the new reading.
//
// In TS you'd write (pseudocode):
// ```ts
// addEventListener("resume", ...)
// ```
import androidx.lifecycle.LifecycleEventObserver

// What:     `import dev.monochromatic.musicplayer.core.PermissionKind` brings in the two entries, from this project.
// Why:      A press says which entry it was.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionKind } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PermissionKind

// What:     `import dev.monochromatic.musicplayer.core.PermissionPress` brings in the three destinations of a press.
// Why:      The press is carried out by destination.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PermissionPress } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.PermissionPress

// What:     `import dev.monochromatic.musicplayer.core.notificationsAllowed` brings in the rule for the notification
//           state.
// Why:      The reading uses it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { notificationsAllowed } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.notificationsAllowed

// What:     `import dev.monochromatic.musicplayer.core.permissionPress` brings in the rule for where a press leads.
// Why:      The press uses it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { permissionPress } from "./core/PermissionsModel";
// ```
import dev.monochromatic.musicplayer.core.permissionPress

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

// What:     `@Composable internal fun permissionsRoute(...)` draws the page with live state. `(() -> Unit)?` is a
//           function without arguments, or null. `by remember { mutableStateOf(...) }` is a state variable that
//           survives redraws.
// Why:      The page itself stays free of Android calls; this wrapper owns the reading and the presses.
//
// In TS you'd write (pseudocode):
// ```ts
// function PermissionsRoute({ onBack }) {
//   const [allowed, setAllowed] = useState(() => read());
//   useOnResume(() => setAllowed(read()));
//   return <PermissionsPage allowed={allowed} onPress={press} onBack={onBack} />;
// }
// ```
/** Draws the Permissions page over what Android says now; [onBack] is null in the two-pane form. */
@Composable
internal fun permissionsRoute(onBack: (() -> Unit)?, modifier: Modifier = Modifier) {
    /** Context the checks and intents go through. */
    val context: Context = LocalContext.current
    // What:     `checkNotNull(x as? T) { message }`: `as?` casts or yields null, and null throws with the message.
    // Why:      The rationale rule and the lifecycle exist only on an activity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(context instanceof Activity)) throw new Error("...");
    // ```
    /** The activity that hosts the page. */
    val activity: ComponentActivity = checkNotNull(context as? ComponentActivity) {
        "The Permissions page must run inside a ComponentActivity."
    }
    /** What the page shows, replaced at each resume and after each answered prompt. */
    var allowed: PermissionsAllowed by remember { mutableStateOf(readPermissionsAllowed(context)) }
    // What:     The trailing `{ granted -> ... }` block is the callback; `_` would ignore its argument.
    // Why:      The answer changes what the page says. The ask for music is recorded once it is answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const askMusic = useRequest((granted) => { save(true); setAllowed(read()); });
    // ```
    /** Opens the prompt for the music of the device. */
    val musicPrompt = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        Log.i(PERMISSIONS_LOG_TAG, "audio permission granted=$granted")
        SessionStore.saveAudioAccessRequested(context, requested = true)
        allowed = readPermissionsAllowed(context)
    }
    /** Opens the prompt for notifications. */
    val notificationPrompt = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) { granted ->
        Log.i(PERMISSIONS_LOG_TAG, "notification permission granted=$granted")
        NotificationQuestion.answered()
        allowed = readPermissionsAllowed(context)
    }
    // What:     `DisposableEffect` runs its block when the page appears; `onDispose` is the cleanup. Adding an
    //           observer to a resumed lifecycle delivers `ON_RESUME` at once.
    // Why:      A person changes a permission in Android's settings and comes back; the words must follow.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { const off = activity.onResume(() => setAllowed(read())); return off; }, [activity]);
    // ```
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
        Log.i(PERMISSIONS_LOG_TAG, "press kind=$kind destination=$destination")
        when (destination) {
            PermissionPress.PROMPT -> when (kind) {
                PermissionKind.MUSIC -> musicPrompt.launch(name)
                PermissionKind.NOTIFICATIONS -> {
                    // What:     The flag is saved before the prompt opens, as at the first measuring (D107).
                    // Why:      Asked here counts as the one ask, so the first measuring does not ask again.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // saveNotificationAsked(true);
                    // ```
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

    // What:     `::press` passes the local function itself as a value.
    // Why:      The page calls it with the pressed entry.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onPress={press}
    // ```
    permissionsPage(allowed = allowed, onPress = ::press, onBack = onBack, modifier = modifier)
}

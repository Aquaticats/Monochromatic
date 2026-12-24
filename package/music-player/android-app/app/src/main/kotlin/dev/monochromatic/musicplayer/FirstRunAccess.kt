// What:     `package dev.monochromatic.musicplayer` places the first-run access helpers beside the activity that uses
//           them.
// Why:      The helpers read the activity, the saved request flag, and the document id, and the activity calls them.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Intent` builds the intent that opens the app's settings page.
// Why:      The declined state's Allow access button opens that page once Android stops showing its prompt.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.net.Uri` names the package and the folder tree.
// Why:      The settings intent addresses the package by URI, and the folder tree arrives as a URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` reads the document id of a folder tree.
// Why:      The folder's display name is the last segment of that id, so the copy can name the folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.provider.Settings` names the settings action for the app's page.
// Why:      The action constant is the standard way to reach an app's page in Android's settings.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Settings } from "android/provider";
// ```
import android.provider.Settings

// What:     `import androidx.compose.runtime.Composable` marks the pane content as a function that emits UI.
// Why:      The pane content is a composable lambda, so the player host can draw it inside its own layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FC } from "react";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.activity.ComponentActivity` is the activity type that asks for the permission.
// Why:      Only an activity can report the permission rationale rule, so the helper takes the activity itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ComponentActivity } from "androidx/activity";
// ```
import androidx.activity.ComponentActivity

// What:     `import dev.monochromatic.musicplayer.core.firstRunCanPrompt` and `folderNameFromDocumentId` are the pure
//           rules.
// Why:      The Android reads stay here, and the rules that decide what they mean stay in core and are tested there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { firstRunCanPrompt, folderNameFromDocumentId } from "./core/FirstRunDecision";
// ```
// What:     `import android.util.Log` is Android's logger.
// Why:      Each answer of the prompt and each recheck is logged.
//
// In TS you'd write (pseudocode):
// ```ts
// const log = console;
// ```
import android.util.Log

// What:     `import androidx.activity.compose.rememberLauncherForActivityResult` registers a request whose answer
//           comes back to a callback, also after the screen was made anew.
// Why:      The permission prompt is such a request.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useActivityResult } from "activity";
// ```
import androidx.activity.compose.rememberLauncherForActivityResult

// What:     `import androidx.activity.result.contract.ActivityResultContracts` holds the standard request kinds.
// Why:      `RequestPermission` is the kind that asks for one permission.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RequestPermission } from "activity/contracts";
// ```
import androidx.activity.result.contract.ActivityResultContracts

// What:     `import androidx.compose.runtime.DisposableEffect` runs setup when the screen appears and teardown
//           when it leaves, like a React effect with a cleanup.
// Why:      The resume observer has to be removed again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from "react";
// ```
import androidx.compose.runtime.DisposableEffect

// What:     `import androidx.compose.runtime.getValue` lets a `by` variable be read as a plain value.
// Why:      The held facts below are read that way.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a state value is read directly.
// ```
import androidx.compose.runtime.getValue

// What:     `import androidx.compose.runtime.mutableStateOf` creates a value that redraws the screen when it changes.
// Why:      Grant, question and prompt rule change while the screen shows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState } from "react";
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.runtime.remember` keeps a value across redraws.
// Why:      The facts are read once and then updated, not read on every redraw.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useRef } from "react";
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.runtime.setValue` lets a `by` variable be assigned.
// Why:      The callbacks below store the new facts that way.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: the setter of useState.
// ```
import androidx.compose.runtime.setValue

// What:     `import androidx.compose.ui.platform.LocalContext` gives the Android context the screen runs in.
// Why:      The permission check and the settings intent need it.
//
// In TS you'd write (pseudocode):
// ```ts
// const context = useContext(LocalContext);
// ```
import androidx.compose.ui.platform.LocalContext

// What:     `import androidx.lifecycle.Lifecycle` names the moments of a screen's life, such as coming
//           back to the front.
// Why:      Only the resume moment rechecks the grant.
//
// In TS you'd write (pseudocode):
// ```ts
// type Lifecycle = "resume" | "pause";
// ```
import androidx.lifecycle.Lifecycle

// What:     `import androidx.lifecycle.LifecycleEventObserver` is a callback told about those moments.
// Why:      The recheck is one.
//
// In TS you'd write (pseudocode):
// ```ts
// type Observer = (event: Lifecycle) => void;
// ```
import androidx.lifecycle.LifecycleEventObserver

// What:     `import dev.monochromatic.musicplayer.core.AllowAccessAction` is what the Allow access button performs.
// Why:      The callback below performs it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { AllowAccessAction } from "./core/FirstRunDecision";
// ```
import dev.monochromatic.musicplayer.core.AllowAccessAction

import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.firstRunCanPrompt
import dev.monochromatic.musicplayer.core.folderNameFromDocumentId

// What:     `internal fun heldFolderNameOf(treeUri: Uri): String` names the folder that a tree URI grants.
// Why:      The first-run copy names the folder, and the name comes from the tree's document id.
//
// In TS you'd write (pseudocode):
// ```ts
// function heldFolderNameOf(treeUri: URL): string { return folderNameFromDocumentId(treeDocumentId(treeUri)); }
// ```
/**
 * Returns the display name of the folder that a persisted tree URI grants.
 *
 * @param treeUri tree URI of the folder that the user chose
 * @return the folder name, never blank
 */
internal fun heldFolderNameOf(treeUri: Uri): String =
    folderNameFromDocumentId(DocumentsContract.getTreeDocumentId(treeUri))

// What:     `internal fun canPromptAudioAccess(activity: ComponentActivity): Boolean` reads whether Android still
//           shows the permission prompt.
// Why:      The saved request flag and the activity's rationale rule are the two facts the pure rule needs.
//
// In TS you'd write (pseudocode):
// ```ts
// function canPromptAudioAccess(activity: Activity): boolean { return firstRunCanPrompt(saved, rationale(activity)); }
// ```
/**
 * Returns whether Android still shows its permission prompt for music access.
 *
 * @param activity activity that asks for the permission and reports the rationale rule
 * @return true while the prompt can still appear, false once Android stops showing it
 */
internal fun canPromptAudioAccess(activity: ComponentActivity): Boolean = firstRunCanPrompt(
    requestedBefore = SessionStore.loadAudioAccessRequested(activity),
    shouldShowRationale = activity.shouldShowRequestPermissionRationale(audioPermission()),
)

// What:     `private const val ACCESS_LOG_TAG` is the name the log lines below are filed under.
// Why:      A device run can read the access lines alone.
//
// In TS you'd write (pseudocode):
// ```ts
// const ACCESS_LOG_TAG = "MusicPlayerAccess";
// ```
/** Name the access log lines are filed under. */
private const val ACCESS_LOG_TAG: String = "MusicPlayerAccess"

// What:     `internal class AudioAccess(...)` bundles the facts about music access with the button's action.
//           `(AllowAccessAction) -> Unit` is a function that takes the action and returns nothing.
// Why:      The screen reads all of them together.
//
// In TS you'd write (pseudocode):
// ```ts
// type AudioAccess = { granted: boolean; askedBefore: boolean; canPrompt: boolean;
//   allowAccess: (action: AllowAccessAction) => void };
// ```
/** What the app knows about access to the device's music, and the one way to ask for it. */
internal class AudioAccess(
    /** True when Android grants access. */
    val granted: Boolean,
    /** True once the permission prompt has been answered. */
    val askedBefore: Boolean,
    /** True while Android still shows its prompt. */
    val canPrompt: Boolean,
    /** Performs the action of the Allow access button; nothing else opens the prompt. */
    val allowAccess: (AllowAccessAction) -> Unit,
)

// What:     `@Composable internal fun rememberAudioAccess(): AudioAccess` reads and keeps the access facts for the
//           screen. `var x by remember { mutableStateOf(v) }` is a value kept across redraws that redraws on change.
// Why:      The prompt opens only from `allowAccess`, which only a press calls (D151): composing the screen, at the
//           first start or after a turn or unfolding, asks nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// function useAudioAccess(): AudioAccess { const [granted, setGranted] = useState(hasAudioPermission()); ... }
// ```
/**
 * Returns the access facts of this screen, rechecked after each answer of the prompt and each resume.
 *
 * @return the facts and the action of the Allow access button
 */
@Composable
internal fun rememberAudioAccess(): AudioAccess {
    /** Android context of the screen. */
    val context = LocalContext.current
    // What:     `checkNotNull(context as? ComponentActivity) { ... }`: `as?` narrows the type or gives null, and
    //           `checkNotNull` throws with the message on null.
    // Why:      The rationale rule and the lifecycle exist only on an activity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(context instanceof ComponentActivity)) throw new Error("...");
    // ```
    /** Activity that hosts this screen. */
    val activity: ComponentActivity = checkNotNull(context as? ComponentActivity) {
        "The first-run screen must run inside a ComponentActivity."
    }
    /** Whether Android grants access to music on this device. */
    var granted by remember { mutableStateOf(hasAudioPermission(context)) }
    /** Whether the prompt has been answered once. */
    var askedBefore by remember { mutableStateOf(SessionStore.loadAudioAccessRequested(context)) }
    /** Whether Android still shows its prompt. */
    var canPrompt by remember { mutableStateOf(canPromptAudioAccess(activity)) }
    // What:     `rememberLauncherForActivityResult(...) { answer -> ... }` registers the prompt; the block after it
    //           is the callback that receives the answer.
    // Why:      The answer is recorded when it arrives, not when the prompt opens, so the screen behind the prompt
    //           does not claim a refusal before there is one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const launcher = useActivityResult(RequestPermission, (answer) => { ... });
    // ```
    /** Launcher of the permission prompt. */
    val launcher = rememberLauncherForActivityResult(
        ActivityResultContracts.RequestPermission(),
    ) { answer ->
        Log.i(ACCESS_LOG_TAG, "audio permission granted=$answer")
        SessionStore.saveAudioAccessRequested(context, requested = true)
        askedBefore = true
        granted = answer
        canPrompt = canPromptAudioAccess(activity)
    }
    // What:     `DisposableEffect(activity) { ... onDispose { ... } }` adds an observer and removes it again.
    // Why:      Android's settings page can change the grant while the app is in the background.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { const off = onResume(recheck); return off; }, [activity]);
    // ```
    DisposableEffect(activity) {
        /** Observer that rechecks the facts when the activity resumes. */
        val observer = LifecycleEventObserver { _, event ->
            if (event == Lifecycle.Event.ON_RESUME) {
                Log.i(ACCESS_LOG_TAG, "audio access rechecked after resume")
                granted = hasAudioPermission(context)
                askedBefore = SessionStore.loadAudioAccessRequested(context)
                canPrompt = canPromptAudioAccess(activity)
            }
        }
        activity.lifecycle.addObserver(observer)
        onDispose {
            activity.lifecycle.removeObserver(observer)
        }
    }
    return AudioAccess(
        granted = granted,
        askedBefore = askedBefore,
        canPrompt = canPrompt,
        allowAccess = { action ->
            // What:     `when (action) { ... }` picks a branch by which kind of action it is, like a `switch`.
            // Why:      The decision chose the prompt while Android still shows it, and the settings page after that.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // action === "requestPermission" ? launcher.launch(AUDIO_PERMISSION) : openSettings();
            // ```
            when (action) {
                AllowAccessAction.RequestPermission -> launcher.launch(audioPermission())
                AllowAccessAction.OpenAppSettings -> {
                    Log.i(ACCESS_LOG_TAG, "opening app settings for audio access")
                    context.startActivity(appDetailsSettingsIntent(context.packageName))
                }
            }
        },
    )
}

// What:     `internal fun appDetailsSettingsIntent(packageName: String): Intent` builds the intent for the app's page.
// Why:      Once Android stops showing its prompt, this page is where the user can still grant music access.
//
// In TS you'd write (pseudocode):
// ```ts
// function appDetailsSettingsIntent(packageName: string): Intent { /* settings page for the package */ }
// ```
/**
 * Returns the intent that opens this app's page in Android's settings.
 *
 * @param packageName package name of this app, which addresses its settings page
 * @return the settings intent for the package
 */
internal fun appDetailsSettingsIntent(packageName: String): Intent =
    Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", packageName, null))

// What:     `internal fun firstRunPaneContent(...)` returns the composable that draws the first-run pane for one state.
// Why:      The player host draws the pane inside its own layout, and the returned lambda carries the pane's actions,
//           with Settings supplied by the host because only the host owns the Settings route.
//
// In TS you'd write (pseudocode):
// ```ts
// function firstRunPaneContent(state, folderName, onAllowAccess, onOpenFolder): (onSettings) => UIElement {
//   return (onSettings) => FirstRunPane({ state, folderName, actions: { onAllowAccess, onOpenFolder, onSettings } });
// }
// ```
/**
 * Returns the composable that draws the first-run pane for one state, wiring its actions to the given callbacks.
 *
 * @param state first-run screen to draw
 * @param folderName display name of the held folder, required for the folder no-audio state
 * @param onAllowAccess runs the action that the Allow access button performs
 * @param onOpenFolder opens the folder picker
 * @return the pane content, which takes the callback that opens the Settings route
 */
internal fun firstRunPaneContent(
    state: FirstRunState,
    folderName: String?,
    onAllowAccess: () -> Unit,
    onOpenFolder: () -> Unit,
): @Composable (onSettings: () -> Unit) -> Unit = { onSettings ->
    firstRunPane(
        state = state,
        folderName = folderName,
        actions = FirstRunActions(
            onAllowAccess = onAllowAccess,
            onOpenFolder = onOpenFolder,
            onSettings = onSettings,
        ),
    )
}

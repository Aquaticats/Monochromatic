// What:     `package dev.monochromatic.musicplayer` places the window's Settings subpages beside the host that calls
//           it.
// Why:      One entry hands Text size, Memory, Permissions and Licenses to the generated window and takes their
//           presses, so the host has one call for all four pages.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts and the app's own models.
// Why:      This part of the window calls each page's own part and guards Back while a number is typed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// ```
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import dev.monochromatic.musicplayer.core.TextSizes
import dev.monochromatic.musicplayer.core.TrackLevelMemoryLimit
import dev.monochromatic.musicplayer.generated.support.SlintKey

// What:     `fun wholeWindowSettingsPages(window, route, settingsIsWide, ...)` hands the four Settings subpages to
//           the generated window and sends their changes to the host.
// Why:      Each page has a part file of its own; the host keeps every state and calls this once inside the window.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowSettingsPages(window, route, settingsIsWide, textSizes, ...): void { /* call each part */ }
// ```
/** Hands Text size, Memory, Permissions and Licenses to [window] and sends their changes to the host. */
@Composable
internal fun wholeWindowSettingsPages(
    // The generated window.
    window: WholeWindow,
    // The page the host has open.
    route: PlayerRoute,
    // Whether Settings shows its pages beside its list.
    settingsIsWide: Boolean,
    // The sizes the listener chose.
    textSizes: TextSizes,
    // Saves other sizes.
    onSizesChange: (TextSizes) -> Unit,
    // The current memory limit choice.
    trackLevelMemoryLimit: TrackLevelMemoryLimit,
    // The device's total memory in whole megabytes.
    deviceMemoryMb: Int,
    // Receives each changed memory limit.
    onChooseTrackLevelMemoryLimit: (TrackLevelMemoryLimit) -> Unit,
    // Reads the whole notice text off the main thread.
    readLicenseNotices: suspend () -> String,
    // Opens another page.
    onGo: (PlayerRoute) -> Unit,
) {
    CompositionTestHook.record("wholeWindowSettingsPages")
    wholeWindowTextSizes(
        window = window,
        sizes = textSizes,
        onSizesChange = onSizesChange,
        settingsIsWide = settingsIsWide,
        onGo = onGo,
    )
    wholeWindowMemory(
        window = window,
        limit = trackLevelMemoryLimit,
        deviceMemoryMb = deviceMemoryMb,
        onChoose = onChooseTrackLevelMemoryLimit,
        settingsIsWide = settingsIsWide,
        onGo = onGo,
    )
    wholeWindowPermissions(
        window = window,
        isOpen = route == PlayerRoute.Permissions,
        settingsIsWide = settingsIsWide,
        onGo = onGo,
    )
    wholeWindowLicenses(
        window = window,
        isOpen = route == PlayerRoute.Licenses,
        settingsIsWide = settingsIsWide,
        onGo = onGo,
        readNotices = readLicenseNotices,
    )
    // What:     `BackHandler(enabled = editingNow)` takes system Back before the host's route Back handler.
    // Why:      Back while typing puts the old number back and stays on the page; the page's own field is told through
    //           the window's cancel tick, as the hand-written pages did (D144, D215).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useBackHandler(editing && numberPageOpen, () => window.cancelNumberEditingTick++);
    // ```
    /** True while a number field of the open page is being typed in. */
    val editingNow: Boolean = window.state.numberEditing.value
    /** The route read at the moment of the Back press. */
    val currentRoute by rememberUpdatedState(route)
    BackHandler(enabled = editingNow && (currentRoute == PlayerRoute.TextSize || currentRoute == PlayerRoute.Memory)) {
        /** How often the window was asked to end a number that is being typed; one more asks again. */
        val tick = window.state.cancelNumberEditingTick.value
        window.state.cancelNumberEditingTick.setIfChanged(tick + 1)
    }
    // What:     `window.state.keyPressed` handles Escape on the four subpages, as Back does on the desktop.
    // Why:      The generated window delivers keys through its own key scope; Escape closes the wide Settings or
    //           returns to the narrow list, and while a number is typed the field keeps the key for itself (D106).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // window.keyPressed = (key, ctrl, meta, alt) => {
    //   if (key !== SlintKey.Escape || ctrl || meta || alt) return false;
    //   if (route === "textSize") { if (window.numberEditing) return false; leave("textSize"); return true; }
    //   ...
    // };
    // ```
    handToWindow("settingsPages") {
        window.state.keyPressed.f = { key, ctrl, meta, alt, _shift, _repeat, _menuOpen ->
            if (key != SlintKey.Escape || ctrl || meta || alt) {
                false
            } else if (route == PlayerRoute.Licenses) {
                if (settingsIsWide) {
                    closeWideSettingsFromSubPage(window = window, onGo = onGo)
                } else {
                    window.state.settingsStartOnLicenses.setIfChanged(true)
                    onGo(PlayerRoute.Settings)
                }
                true
            } else if (route == PlayerRoute.Permissions) {
                if (settingsIsWide) {
                    closeWideSettingsFromSubPage(window = window, onGo = onGo)
                } else {
                    window.state.settingsStartOnPermissions.setIfChanged(true)
                    onGo(PlayerRoute.Settings)
                }
                true
            } else if (route == PlayerRoute.TextSize) {
                if (window.state.numberEditing.value) {
                    false
                } else {
                    if (settingsIsWide) {
                        closeWideSettingsFromSubPage(window = window, onGo = onGo)
                    } else {
                        window.state.settingsStartOnTextSize.setIfChanged(true)
                        onGo(PlayerRoute.Settings)
                    }
                    true
                }
            } else if (route == PlayerRoute.Memory) {
                if (window.state.numberEditing.value) {
                    false
                } else {
                    if (settingsIsWide) {
                        closeWideSettingsFromSubPage(window = window, onGo = onGo)
                    } else {
                        window.state.settingsStartOnMemory.setIfChanged(true)
                        onGo(PlayerRoute.Settings)
                    }
                    true
                }
            } else {
                false
            }
        }
    }
}

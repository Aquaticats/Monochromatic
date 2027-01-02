// What:     `package dev.monochromatic.musicplayer` places the window's top headers beside the host that calls it.
// Why:      The folder title trigger, Search, Open folder and Settings are generated; the host owns what each
//           press does.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts and the records the generated window reads.
// Why:      This part of the window turns the host's actions into the window's callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable

// What:     `fun wholeWindowHeaders(window, actions, hasFolders, showTrigger)` takes the folder title's press and says
//           whether there is a folder to pick and whether the trigger shows.
// Why:      The window's `toggle-picker` argument only says whether the keyboard pressed it, never the state to
//           reach, so every press toggles the host's picker exactly as the desktop's handler flips its own.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowHeaders(window, actions, hasFolders, showTrigger): void {
//   useEffect(() => {
//     window.togglePicker = () => actions.togglePicker();
//     window.folderTriggerEnabled = hasFolders;
//     window.foldedHeader.showTrigger = showTrigger;
//   });
// }
// ```
/** Takes the presses of the headers at the top of [window] and sends them to the host's [actions]. */
@Composable
internal fun wholeWindowHeaders(
    // The generated window.
    window: WholeWindow,
    // What the host does for the player page's own buttons.
    actions: PlayerContentActions,
    // True while the library has a folder to pick, which switches the trigger off when it has none.
    hasFolders: Boolean,
    // True while the narrow bar names a folder, which draws the trigger at all.
    showTrigger: Boolean,
) {
    CompositionTestHook.record("wholeWindowHeaders")
    handToWindow("headers") {
        window.state.togglePicker.f = { _ -> actions.onToggleFolderPicker() }
        window.state.folderTriggerEnabled.setIfChanged(hasFolders)
        window.state.foldedHeader.showTrigger.setIfChanged(showTrigger)
    }
}

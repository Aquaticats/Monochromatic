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
import androidx.compose.runtime.SideEffect

// What:     `fun wholeWindowHeaders(window, actions, hasFolders, returnFocusToSearch)` takes the folder title
//           trigger's press, sets whether there is a folder to pick, and hands leaving Search's focus return over.
// Why:      The window's `toggle-picker` argument only says whether the keyboard pressed it, never the state to
//           reach, so every press toggles the host's picker exactly as the desktop's handler flips its own; the
//           generated Search button cannot take the host's focus requester, so the window returns focus itself
//           while the host's flag stands.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowHeaders(window, actions, hasFolders, returnFocusToSearch): void {
//   useEffect(() => {
//     window.togglePicker = () => actions.togglePicker();
//     window.folderTriggerEnabled = hasFolders;
//     window.returnFocusToSearch = returnFocusToSearch;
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
    // True while leaving Search should return focus to its button (D79), as the host's flag already says.
    returnFocusToSearch: Boolean,
) {
    SideEffect {
        window.state.togglePicker.f = { _ -> actions.onToggleFolderPicker() }
        window.state.folderTriggerEnabled.setIfChanged(hasFolders)
        window.state.returnFocusToSearch.setIfChanged(returnFocusToSearch)
    }
}

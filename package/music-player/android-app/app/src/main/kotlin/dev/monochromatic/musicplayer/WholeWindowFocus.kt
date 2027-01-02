// What:     `package dev.monochromatic.musicplayer` places the window's keyboard focus part beside the host that calls it.
// Why:      The generated window keeps its focus stops, while the host knows which list holds the keyboard; this part
//           joins the two through the window's own properties.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's effect hook, the generated window's state type and the host's zone names.
// Why:      The part writes the window's properties only after composition, never while the window composes, and it
//           turns the window's zone numbers into the host's zones.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.withFrameNanos
import dev.monochromatic.musicplayer.core.HostKeyZone

// What:     `internal fun wholeWindowFocus(window)` tells the generated window how the app-drawn lists and focus zones
//           stand.
// Why:      The app draws its song list inside the window, so the window's stop round that list must hand the host's
//           pending focus request to the drawn list, whose own keys then work as they do in the hand-written pages.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFocus(window, zone, pending, request, report) {
//   useEffect(() => {
//     window.state.hostTrackList.setIfChanged(true);
//     window.state.listFocused = (code) => { if (code === 2) { report("tracks", true); request("tracks"); } };
//   });
// }
// ```
/** Hands [window] the focus answers the app-drawn lists need. */
@Composable
internal fun wholeWindowFocus(
    // The generated window.
    window: WholeWindow,
    // The list that holds keyboard focus in the host now, or none.
    zoneFocused: HostKeyZone,
    // The list that a focus chord asked to take keyboard focus and has not yet done so, or null.
    pendingFocus: HostKeyZone?,
    // Asks a list to take keyboard focus, as a focus chord does.
    requestFocusZone: (HostKeyZone) -> Unit,
    // Reports a list focus change from the window to the host's key state.
    reportZone: (HostKeyZone, Boolean) -> Unit,
    // Whether the window draws the Settings list now.
    settingsListShown: Boolean,
) {
    // What:     `LaunchedEffect(window, settingsListShown)` waits for the Settings page state the window makes when
    //           Settings opens and sets its Tab behaviour once.
    // Why:      On Android Tab moves the keyboard position from row to row in Settings (as in the hand-written
    //           list), while the desktop list is one Tab stop; the shared page calls that difference
    //           `tab-moves-rows`, false by default.
    LaunchedEffect(window, settingsListShown) {
        if (!settingsListShown) {
            return@LaunchedEffect
        }
        /** The Settings page state, made by the window while it draws the page, or null until then. */
        var page = window.state.scope_AppWindow_settingsPanesState?.scope_AppWindow_settingsPageState
        while (page == null) {
            withFrameNanos { }
            page = window.state.scope_AppWindow_settingsPanesState?.scope_AppWindow_settingsPageState
        }
        page.tabMovesRows.setIfChanged(true)
    }
    SideEffect {
        // What:     Shown from the desk's `app_window.slint`, `host-track-list` tells the window that the app draws the
        //           song list, so the stop round `TrackListPane` is a Tab stop and reports the track zone.
        // Why:      Without it Tab never reaches the drawn song list, which is no Slint scope of its own.
        window.state.hostTrackList.setIfChanged(true)
        // What:     `window.state.listFocused.f` reports a list stop's gain: 1 is the folder list, 2 the song list.
        // Why:      A Tab onto the stop round the drawn song list must move the host's keyboard state there and ask the
        //           drawn list to take the focus, so its arrows, Enter and letters work as they do today.
        window.state.listFocused.f = { code ->
            when (code) {
                // `2` is the song list stop.
                2 -> {
                    reportZone(HostKeyZone.TRACKS, true)
                    requestFocusZone(HostKeyZone.TRACKS)
                }
                // `1` is the folder list stop; on this host that is the names list.
                1 -> reportZone(HostKeyZone.NAMES, true)
                else -> Unit
            }
        }
        // What:     `window.state.focusRequest` carries the host's asked or holding zone back to the window: 2 for the
        //           song list, 1 for a folder list, 0 for none.
        // Why:      The window's own wants-focus stops read it, so a host focus chord and a Tab stop agree on the zone.
        val asked: HostKeyZone = pendingFocus ?: zoneFocused
        window.state.focusRequest.setIfChanged(
            when (asked) {
                HostKeyZone.TRACKS -> 2
                HostKeyZone.FOLDERS, HostKeyZone.NAMES -> 1
                HostKeyZone.NONE -> 0
            },
        )
    }
}

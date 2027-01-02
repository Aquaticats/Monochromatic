// What:     `package dev.monochromatic.musicplayer` places the window's keyboard focus part beside the host that calls it.
// Why:      The generated window keeps its focus stops, while the host knows which list holds the keyboard; this part
//           joins the two through the window's own properties.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's effect hook and the generated window's state type.
// Why:      The part writes the window's properties only after composition, never while the window composes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect

// What:     `internal fun wholeWindowFocus(window)` tells the generated window how the app-drawn lists and focus zones
//           stand.
// Why:      The app draws its song list inside the window and, on Android, stops at the letter strip, the folder names
//           and the song list itself; the window needs the stops and the zone that its own shared controls report.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFocus(window: WholeWindow): void { useEffect(() => { window.state.hostTrackList.setIfChanged(true); }); }
// ```
/** Hands [window] the focus answers the app-drawn lists need. */
@Composable
internal fun wholeWindowFocus(
    // The generated window.
    window: WholeWindow,
) {
    SideEffect {
        // What:     Shown from the desk's `app_window.slint`, `host-track-list` tells the window that the app draws the
        //           song list, so the stop round `TrackListPane` is a Tab stop and reports the track zone.
        // Why:      Without it Tab never reaches the drawn song list, which is no Slint scope of its own.
        window.state.hostTrackList.setIfChanged(true)
    }
}

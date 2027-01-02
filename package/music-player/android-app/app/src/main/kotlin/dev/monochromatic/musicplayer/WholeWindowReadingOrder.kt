// What:     `package dev.monochromatic.musicplayer` places the window's reading-order switches beside the host.
// Why:      The host keeps the one copy of every state; this part only tells the window how a listener meets it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts and the generated window's state.
// Why:      This part writes one property of that state, after the composition, so nothing reads it half written.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable

// What:     `fun wholeWindowReadingOrder(window)` turns off the panes the Search page covers.
// Why:      The desktop leaves those panes in its tree and says only "Dismiss"; the hand-drawn player shows none
//           of the covered panes and names the kind each dismiss closes, so both switches keep a listener's
//           stops and words (D213).
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowReadingOrder(window): void {
//   useEffect(() => { window.state.coveredPaneStaysAccessible = false; });
// }
// ```
/**
 * Tells [window] that a pane another page covers is not a stop for a listener, and that the message overlay names
 * the kind each dismiss control closes, as the hand-drawn overlay does.
 */
@Composable
internal fun wholeWindowReadingOrder(
    // The generated window.
    window: WholeWindow,
) {
    CompositionTestHook.record("wholeWindowReadingOrder")
    handToWindow("readingOrder") {
        window.state.coveredPaneStaysAccessible.setIfChanged(false)
        window.state.nameDismissByKind.setIfChanged(true)
    }
}

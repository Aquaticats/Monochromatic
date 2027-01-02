// What:     `package dev.monochromatic.musicplayer` places the window's first start beside the host that calls it.
// Why:      The host decides the message of a player without tracks; the window draws its words and buttons.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect

// What:     `fun wholeWindowFirstStart(window, message)` hands over what stands in place of the songs while there are none.
// Why:      Without tracks the window shows one message, its buttons and its loading words.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFirstStart(window, message): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the message of a player without tracks to [window], or takes it away when [message] is null. */
@Composable
internal fun wholeWindowFirstStart(
    // The generated window.
    window: WholeWindow,
    // What the host says while it has no track, or null.
    message: TrackListMessage?,
) {
    SideEffect {
        window.state.firstRunState.setIfChanged(if (message == null) 0 else 1)
        window.state.firstRunTitle.setIfChanged(message?.copy?.title.orEmpty())
        window.state.firstRunBody.setIfChanged(message?.copy?.body.orEmpty())
        window.state.firstRunPrimaryLabel.setIfChanged(message?.copy?.primaryAction.orEmpty())
        window.state.firstRunSecondaryLabel.setIfChanged(message?.copy?.secondaryAction.orEmpty())
        window.state.firstRunPrimary.f = { message?.onPrimary?.invoke() }
        window.state.firstRunSecondary.f = { message?.onSecondary?.invoke() }
    }
}

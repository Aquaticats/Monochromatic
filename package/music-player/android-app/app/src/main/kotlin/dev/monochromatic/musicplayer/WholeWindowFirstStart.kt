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
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import kotlinx.coroutines.delay

// What:     `fun wholeWindowFirstStart(window, message, loading)` hands over what stands in place of the songs while
//           there are none.
// Why:      Without tracks the window shows one message, its buttons and its loading words.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFirstStart(window, message, loading): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the message of a player without tracks to [window], or takes it away when [message] is null. */
@Composable
internal fun wholeWindowFirstStart(
    // The generated window.
    window: WholeWindow,
    // What the host says while it has no track, or null.
    message: TrackListMessage?,
    // True while the open library is still being read.
    loading: Boolean,
) {
    // True while nothing but the running load can be said, so the notice is the only thing shown after its wait.
    val reading: Boolean = message == null && loading
    // Whether the load lasted long enough to be worth naming.
    var loadingShown: Boolean by remember { mutableStateOf(false) }
    LaunchedEffect(reading) {
        loadingShown = false
        if (reading) {
            delay(LOADING_NOTICE_DELAY_MS)
            loadingShown = true
        }
    }
    // Label of the loading notice while it shows, or empty for none.
    val loadingLabel: String = if (reading && loadingShown) LOADING_NOTICE_TEXT else ""
    SideEffect {
        window.state.firstRunState.setIfChanged(if (message == null && !reading) 0 else 1)
        window.state.firstRunTitle.setIfChanged(message?.copy?.title.orEmpty())
        window.state.firstRunBody.setIfChanged(message?.copy?.body.orEmpty())
        window.state.firstRunPrimaryLabel.setIfChanged(message?.copy?.primaryAction.orEmpty())
        window.state.firstRunSecondaryLabel.setIfChanged(message?.copy?.secondaryAction.orEmpty())
        window.state.firstRunLoadingLabel.setIfChanged(loadingLabel)
        window.state.firstRunPrimary.f = { message?.onPrimary?.invoke() }
        window.state.firstRunSecondary.f = { message?.onSecondary?.invoke() }
    }
}

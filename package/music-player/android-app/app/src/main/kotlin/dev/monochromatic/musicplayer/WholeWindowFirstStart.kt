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
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.tieShortWords
import kotlinx.coroutines.delay

/** Inset of a track title from its pane's edge, which the message's words and buttons share. */
private val FIRST_RUN_INSET: Dp = 16.dp

/** Space above a track row's title inside its row. */
private val FIRST_RUN_TOP: Dp = 12.dp

// What:     `fun wholeWindowFirstStart(window, message, loading)` hands over what stands in place of the songs while
//           there are none.
// Why:      Without tracks the window shows one message, its buttons and its loading words.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFirstStart(window, message, loading): void {
//   useEffect(() => { /* write each property that differs */ });
// }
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
    CompositionTestHook.record("wholeWindowFirstStart")
    /** True while nothing but the running load can be said, so the notice is the only thing shown after its wait. */
    val reading: Boolean = message == null && loading
    /** Whether the load lasted long enough to be worth naming. */
    var loadingShown: Boolean by remember { mutableStateOf(false) }
    LaunchedEffect(reading) {
        loadingShown = false
        if (reading) {
            delay(LOADING_NOTICE_DELAY_MS)
            loadingShown = true
        }
    }
    /** Label of the loading notice while it shows, or empty for none. */
    val loadingLabel: String = if (reading && loadingShown) LOADING_NOTICE_TEXT else ""
    /** Headline as drawn, with short words tied to the word after them. */
    val drawnTitle: String = message?.let { shown -> tieShortWords(shown.copy.title) }.orEmpty()
    /** Sentence as drawn, with short words tied, so no line ends in a word of one or two letters. */
    val drawnBody: String = message?.let { shown -> tieShortWords(shown.copy.body) }.orEmpty()
    /** Words a screen reader hears for the message, with the spaces as written. */
    val spokenLabel: String = message?.let { shown -> spokenMessage(shown.copy) }.orEmpty()
    /** Reading direction of the window, which decides which physical edge the pane clearance is on. */
    val direction: LayoutDirection = LocalLayoutDirection.current
    /** Inset at the pane's reading start. */
    val startInset: Dp = paneStartInset(FIRST_RUN_INSET)
    /** Inset at the pane's reading end. */
    val endInset: Dp = paneEndInset(FIRST_RUN_INSET)
    /** Inset on the physical left edge the shared pane pads. */
    val leftInset: Dp = if (direction == LayoutDirection.Rtl) endInset else startInset
    /** Inset on the physical right edge the shared pane pads. */
    val rightInset: Dp = if (direction == LayoutDirection.Rtl) startInset else endInset
    /** Window density and system text scale, which the measured distances use. */
    val density = LocalDensity.current
    /** Space above the message that centres the headline's first line on the first track title's line. */
    val wordsTop: Dp = with(density) {
        (
            FIRST_RUN_TOP + (
                MaterialTheme.typography.bodyLarge.lineHeight.toDp() -
                    MaterialTheme.typography.titleLarge.lineHeight.toDp()
                ) / 2
            ).coerceAtLeast(0.dp)
    }
    handToWindow("firstStart") {
        window.state.firstRunState.setIfChanged(if (message == null && !reading) 0 else 1)
        window.state.firstRunTitle.setIfChanged(drawnTitle)
        window.state.firstRunBody.setIfChanged(drawnBody)
        window.state.firstRunSpokenLabel.setIfChanged(spokenLabel)
        window.state.firstRunPrimaryLabel.setIfChanged(message?.copy?.primaryAction.orEmpty())
        window.state.firstRunSecondaryLabel.setIfChanged(message?.copy?.secondaryAction.orEmpty())
        window.state.firstRunLoadingLabel.setIfChanged(loadingLabel)
        window.state.firstRunLeftInset.setIfChanged(leftInset.value)
        window.state.firstRunRightInset.setIfChanged(rightInset.value)
        window.state.firstRunWordsTop.setIfChanged(wordsTop.value)
        window.state.firstRunPrimary.f = { message?.onPrimary?.invoke() }
        window.state.firstRunSecondary.f = { message?.onSecondary?.invoke() }
    }
}

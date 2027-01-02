// What:     `package dev.monochromatic.musicplayer` places the window's player panel beside the host that calls it.
// Why:      The panel is generated; what plays and what its buttons do comes from the host.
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
import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.runtime.Composable
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.generated.DeckState
import dev.monochromatic.musicplayer.queue.PlaybackMode

/** Gap between the transport and mode groups that Android's stacked outlines keep. */
internal const val DECK_STACKED_GAP_DP: Float = 16f

/** How far the open card follows Android's Back gesture, as a share of the gesture's progress. */
internal const val BACK_PREVIEW: Float = 0.3f

/** Name the shared file gives the position slider's stop, which the screen reader's place is compared with. */
private const val SEEK_STOP_NAME: String = "seek-stop"

// What:     `fun wholeWindowDeck(window, deck, actions)` hands the playing song over and takes the panel's presses.
// Why:      The host plays; the window shows it.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowDeck(window, deck, actions): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands [deck] to [window] and sends the panel's presses to the host. */
@Composable
internal fun wholeWindowDeck(
    // The generated window.
    window: WholeWindow,
    // What the player panel shows.
    deck: TransportDeckModel,
    // What the host does for the panel's buttons.
    actions: TransportDeckActions,
) {
    CompositionTestHook.record("wholeWindowDeck")
    /** What the position slider's spoken time belongs to; another song makes the reader's place be looked up again. */
    val trackKey: String = listOf(deck.title, deck.folderLabel, deck.subtitle, deck.durationSec).joinToString("\n")
    /** Whether the screen reader rests on the position slider. */
    val readerOnSlider: Boolean = rememberScreenReaderFocusName(changesWith = trackKey) == SEEK_STOP_NAME
    /** Whether the device reads from right to left. */
    val rightToLeft: Boolean = LocalLayoutDirection.current == LayoutDirection.Rtl
    wholeWindowDeckClosesOnBack(window)
    handToWindow("deck") {
        window.state.rightToLeft.setIfChanged(rightToLeft)
        window.state.playbackAreaStop.setIfChanged(true)
        window.state.deckSideInset.setIfChanged(DECK_HORIZONTAL_PADDING.value)
        window.state.deckStackedGap.setIfChanged(DECK_STACKED_GAP_DP)
        window.state.deckTalkbackSteps.setIfChanged(true)
        window.state.deckReaderOnSlider.setIfChanged(readerOnSlider)
        DeckState.disabled.setIfChanged(!deck.enabled)
        window.state.deckTitle.setIfChanged(deck.title)
        window.state.deckFolder.setIfChanged(deck.folderLabel)
        window.state.deckSubtitle.setIfChanged(deck.subtitle)
        window.state.shuffleFolderLabel.setIfChanged(deck.shuffleFolderLabel)
        window.state.position.setIfChanged(deck.positionSec.toFloat())
        window.state.duration.setIfChanged(deck.durationSec.toFloat())
        window.state.playing.setIfChanged(deck.playing)
        window.state.playbackMode.setIfChanged(deck.mode.ordinal)
        window.state.soundOutputMissing.setIfChanged(deck.outputMissing)
        window.state.togglePlay.f = { actions.onTogglePlay() }
        window.state.prev.f = { actions.onPrevious() }
        window.state.next.f = { actions.onNext() }
        window.state.seek.f = { seconds -> actions.onSeek(seconds.toDouble()) }
        window.state.selectMode.f = { index -> PlaybackMode.entries.getOrNull(index)?.let(actions.onSelectMode) }
        window.state.revealPlaying.f = { actions.onRevealPlaying?.invoke() }
        window.state.revealFolder.f = { actions.onRevealFolder?.invoke() }
    }
}

// What:     `PredictiveBackHandler` receives Android's Back gesture while it is being made: `progress` is a stream of
//           events that ends when the person lets go, and is cancelled when they take it back.
// Why:      The card the round button opened shows where it is going, and Back closes it before it leaves a page.
//
// In TS you'd write (pseudocode):
// ```ts
// function useDeckClosesOnBack(window): void {
//   useBackGesture({ enabled: open, onProgress: pull, onDone: close, onCancel: reset });
// }
// ```
/** Closes the open card of [window] for Back, and lets it follow the gesture. */
@Composable
private fun wholeWindowDeckClosesOnBack(window: WholeWindow) {
    /** Whether the card stands over the list, opened from the round button. */
    val opened: Boolean = window.state.deckShort.value && window.state.deckOpen.value
    PredictiveBackHandler(enabled = opened) { progress ->
        try {
            progress.collect { event ->
                if (!window.state.reducedMotion.value) {
                    window.state.deckBackGesture.value = event.progress * BACK_PREVIEW
                }
            }
            window.state.deckOpen.value = false
        } finally {
            window.state.deckBackGesture.value = 0f
        }
    }
}

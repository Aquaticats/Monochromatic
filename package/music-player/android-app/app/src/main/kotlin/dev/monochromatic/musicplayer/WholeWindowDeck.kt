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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import dev.monochromatic.musicplayer.core.TransportDeckModel
import dev.monochromatic.musicplayer.queue.PlaybackMode

// What:     `fun wholeWindowDeck(window, deck, actions)` hands the playing song over and takes the panel's presses.
// Why:      The host plays; the window shows it.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowDeck(window, deck, actions): void { useEffect(() => { /* write each property that differs */ }); }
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
    SideEffect {
        window.state.deckTitle.setIfChanged(deck.title)
        window.state.deckFolder.setIfChanged(deck.folderLabel)
        window.state.deckSubtitle.setIfChanged(deck.subtitle)
        window.state.shuffleFolderLabel.setIfChanged(deck.shuffleFolderLabel)
        window.state.position.setIfChanged(deck.positionSec.toFloat())
        window.state.duration.setIfChanged(deck.durationSec.toFloat())
        window.state.positionText.setIfChanged(deckClockLabel(deck.positionSec))
        window.state.durationText.setIfChanged(deckClockLabel(deck.durationSec))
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

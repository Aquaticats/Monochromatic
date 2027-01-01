// What:     `package dev.monochromatic.musicplayer` places the transport deck's shared model beside the generated
//           deck route and the screens that use its labels and colour.
// Why:      Callers pass a playback snapshot and callbacks to the generated deck without reaching into the player
//           controller.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `queue` bring in the four-state playback mode type.
// Why:      The deck displays and reports the same mode that playback uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "queue/PlaybackMode";
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.theme.RoleSet

// What:     `internal const val TRANSPORT_DECK_TAG: String = "transport-deck"` names the drawn deck for tests.
// Why:      The wiring tests measure the deck's bounds to pin the feedback overlay's distance above it (D29).
//
// In TS you'd write (pseudocode):
// ```ts
// const TRANSPORT_DECK_TAG = "transport-deck";
// ```
/** Test tag of the transport deck's outer box, which is the box the overlay floats above. */
internal const val TRANSPORT_DECK_TAG: String = "transport-deck"

// What:     `internal val DECK_HORIZONTAL_PADDING: Dp = 16.dp` names the deck's outer horizontal inset.
// Why:      On a phone, with no crease, the deck had no side inset at all, so the clocks, the slider and the mode
//           control touched the screen edges while the list rows and the top bar keep 16dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const DECK_HORIZONTAL_PADDING = 16;
// ```
/** Outer horizontal inset of the deck's content, equal to the list rows'; a larger crease clearance wins. */
internal val DECK_HORIZONTAL_PADDING: Dp = 16.dp

// What:     `internal const val SHUFFLE_PREFIX: String = "Shuffle "` is the fixed label prefix.
// Why:      The round button names the shuffle mode with the same prefix as the deck's mode segment.
//
// In TS you'd write (pseudocode):
// ```ts
// const SHUFFLE_PREFIX = "Shuffle ";
// ```
/** Fixed prefix of the Shuffle segment's visible and spoken label. */
internal const val SHUFFLE_PREFIX: String = "Shuffle "

/** Match the deck's 150 ms selection transition on desktop. Compose applies the system animator scale. */
internal const val MODE_SLIDE_MILLIS = 150

// What:     `data class TransportDeckModel(...)` is the immutable state the deck displays.
// Why:      The caller owns playback state and passes one snapshot per frame.
//
// In TS you'd write (pseudocode):
// ```ts
// type TransportDeckModel = { title: string; subtitle: string; positionSec: number;
//   durationSec: number; playing: boolean; mode: PlaybackMode; shuffleFolderLabel: string;
//   folderLabel: string };
// ```
/** Snapshot of playback state rendered by [transportDeck]. */
data class TransportDeckModel(
    // What:     `val title: String` is the playing track title.
    // Why:      The heading names the track the deck controls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // title: string;
    // ```
    /** Title of the playing track shown in the heading. */
    val title: String,
    /** Preformatted line drawn under the title, such as the track index and true peak. */
    val subtitle: String,
    /** Current playhead position in seconds. */
    val positionSec: Double,
    /** Total track length in seconds. */
    val durationSec: Double,
    /** True while playback is running. */
    val playing: Boolean,
    /** Playback mode whose segment is marked selected. */
    val mode: PlaybackMode,
    /** Folder name shown after the shuffle prefix in the shuffle-folder segment. */
    val shuffleFolderLabel: String,
    /** Name of the directory that holds the playing track, or an empty text when no track is playing. */
    val folderLabel: String = "",
    /** True while the sound output is missing, which the line under the title then says (D150). */
    val outputMissing: Boolean = false,
    /** False while the player has no track, which switches every control of the deck off. */
    val enabled: Boolean = true,
)

// What:     `data class TransportDeckActions(...)` bundles the callbacks the deck reports through.
// Why:      The deck never mutates playback itself; the caller decides what each action does.
//
// In TS you'd write (pseudocode):
// ```ts
// type TransportDeckActions = { onSeek(sec: number): void; onPrevious(): void;
//   onTogglePlay(): void; onNext(): void; onSelectMode(mode: PlaybackMode): void;
//   onRevealPlaying?(): void; onRevealFolder?(): void };
// ```
/** Callbacks the deck invokes when the user acts on it. */
data class TransportDeckActions(
    /** Requests a seek to an absolute position in seconds. */
    val onSeek: (Double) -> Unit,
    /** Requests the previous track. */
    val onPrevious: () -> Unit,
    /** Requests a play or pause toggle. */
    val onTogglePlay: () -> Unit,
    /** Requests the next track. */
    val onNext: () -> Unit,
    /** Requests selection of one playback mode. */
    val onSelectMode: (PlaybackMode) -> Unit,
    /** Requests that the list shows the playing track, or null when the heading is not tappable. */
    val onRevealPlaying: (() -> Unit)? = null,
    /** Requests that the list shows the folder of the playing track, or null when the folder part is not tappable. */
    val onRevealFolder: (() -> Unit)? = null,
)

// What:     `internal fun modeLabelFor(...)` maps one playback mode to its visible label.
// Why:      Visible labels are fixed except the folder name, which the caller supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// function modeLabelFor(mode: PlaybackMode, folder: string): string { ... }
// ```
/** Returns the visible segment text for one playback mode. */
internal fun modeLabelFor(mode: PlaybackMode, shuffleFolderLabel: String): String = when (mode) {
    PlaybackMode.REPEAT -> "Repeat"
    PlaybackMode.IN_ORDER -> "In order"
    PlaybackMode.SHUFFLE_PAGE -> SHUFFLE_PREFIX + shuffleFolderLabel
    PlaybackMode.SHUFFLE_ALL -> "Shuffle all"
}

// What:     `internal fun deckContainerColorOf(roles)` picks the deck ground from the derived roles.
// Why:      The deck is a gray, and every gray carries the accent's hue unless the root is completely neutral
//           (D118), so both appearances read the derived `deck` role instead of a fixed literal.
//
// In TS you'd write (pseudocode):
// ```ts
// const deckContainerColorOf = (roles: RoleSet): Color => toColor(roles.deck);
// ```
/** Returns the deck background of the derived [roles]: a gray with the accent's hue, in both appearances (D118). */
internal fun deckContainerColorOf(roles: RoleSet): Color = roles.deck.toComposeColor()

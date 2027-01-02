//! The host around the generated `DeckAsAButton` screen: it fills the generated properties from the app's face,
//! insets, fold and reading direction, draws the app's hand-written deck in the generated children slot, carries the
//! Android-only back gesture pull into the generated screen, and answers its first-character label from the app's face.
package dev.monochromatic.musicplayer

// What:     `android.icu.text.BreakIterator` finds the borders between characters as a reader sees them (Unicode
//           "grapheme clusters", UAX #29). Its sibling `java.text.BreakIterator` follows the JDK's older rules.
// Why:      A family emoji or a letter with combining marks must count as one first character.
//
// In TS you'd write (pseudocode):
// ```ts
// const segmenter = new Intl.Segmenter(undefined, { granularity: 'grapheme' });
// ```
import android.icu.text.BreakIterator

// What:     `import androidx.compose.animation.core.Animatable` is the value the back gesture pulls back and returns.
// Why:      The pull is a fraction the host animates back to zero when the gesture is cancelled.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Animatable } from '@compose/animation';
// ```
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.AnimationVector1D

// What:     `import androidx.compose.foundation.layout.fillMaxSize` makes the generated root take the stage's size.
// Why:      The generated screen is placed in the stage's card slot and spans the whole window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize

// What:     `import androidx.compose.runtime.Composable` marks the host as a drawn function.
// Why:      It is called from the stage's subcomposition after the deck has been measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider

// What:     `import androidx.compose.runtime.LaunchedEffect` runs effects keyed on the generated state.
// Why:      The arrival and button-room outputs are studied outside composition and copied to the stage.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.LaunchedEffect

// What:     `import androidx.compose.runtime.SideEffect` runs after each successful composition.
// Why:      Changed face values, insets and callbacks are copied into generated properties without writing during
//           composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from '@compose/runtime';
// ```
import androidx.compose.runtime.SideEffect

// What:     `import androidx.compose.runtime.getValue`, `mutableFloatStateOf`, `mutableStateOf`, `remember`, `setValue`
//           bring Compose's remembered and mutable state helpers.
// Why:      The card remembers its generated state and keeps the slot height and first-frame gate as state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo, useState } from '@compose/runtime';
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos

// What:     `import androidx.compose.ui.Modifier` attaches the card's fill size and reading-order semantics.
// Why:      The generated root takes a modifier from its caller.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.semantics.isTraversalGroup` and `traversalIndex` mark a reading-order region.
// Why:      In the unfolded player the round button takes the deck's region number before the track list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { isTraversalGroup, traversalIndex } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex

// What:     `import androidx.compose.ui.platform.LocalDensity` converts the measured deck height from pixels to dp.
// Why:      Generated layout lengths are Slint logical pixels, which equal dp in this host.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import dev.monochromatic.musicplayer.core.CreaseState` carries the fold report the generated screen reads.
// Why:      The stage synthesizes the same fold the hand-written deck used from its pane clearance and tabletop band.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { CreaseState } from './core/CreaseReading';
// ```
import dev.monochromatic.musicplayer.core.CreaseState

// What:     `import dev.monochromatic.musicplayer.core.DeckStatus` names the status the hand-written face selected.
// Why:      It maps onto the generated DeckStatus enum for the same status words and mark.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DeckStatus } from './core/DeckButtonModel';
// ```
import dev.monochromatic.musicplayer.core.DeckStatus
import dev.monochromatic.musicplayer.core.deckStatus

// What:     `import dev.monochromatic.musicplayer.generated.DeckAsAButton` is the generated screen from the desktop
//           `.slint` file.
// Why:      The generated component draws the button, the motion, the card, the quarters and the screen-reader tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DeckAsAButton } from './generated/DeckAsAButton';
// ```
import dev.monochromatic.musicplayer.generated.DeckAsAButton

// What:     `import dev.monochromatic.musicplayer.generated.DeckLabels` is the generated global of labels the shared
//           screens compute.
// Why:      The generated round face asks it for the first character of the folder and title names.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DeckLabels } from './generated/DeckLabels';
// ```
import dev.monochromatic.musicplayer.generated.DeckLabels

// What:     `import dev.monochromatic.musicplayer.generated.DeckAsAButtonState` holds the generated screen's
//           properties.
// Why:      The host sets the face, deck place, insets, motion and callbacks on that record.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DeckAsAButtonState } from './generated/DeckAsAButton';
// ```
import dev.monochromatic.musicplayer.generated.DeckAsAButtonState

// What:     `import dev.monochromatic.musicplayer.generated.E_DeckStatus` is the generated enum of the round face's
//           status mark.
// Why:      The generated screen's status property takes that enum, while the hand-written model keeps its own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { E_DeckStatus } from './generated/DeckAsAButton';
// ```
import dev.monochromatic.musicplayer.generated.E_DeckStatus

// What:     `import dev.monochromatic.musicplayer.generated.support.LayoutInfo` is the pure layout budget record.
// Why:      The hand-written deck is one layout cell in the generated vertical holder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutInfo } from './generated/support/LayoutInfo';
// ```
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow
import dev.monochromatic.musicplayer.generated.support.LayoutInfo

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintBoxCell` carries one layout cell's pure info.
// Why:      The generated holder asks both its cells and its drawn children for the deck's height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintBoxCell } from './generated/support/SlintBoxLayout';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintBoxCell

// What:     `import dev.monochromatic.musicplayer.generated.support.SlintMotionRuntime` is the generated clock and
//           motion switch shared by a screen.
// Why:      A card that starts at the docked deck sets its open animation value before its first frame, and turning
//           motion off for that one setup makes the generated animation tracks jump there instead of travelling.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintMotionRuntime } from './generated/support/SlintMotion';
// ```
import dev.monochromatic.musicplayer.generated.support.SlintMotionRuntime

// What:     `import dev.monochromatic.musicplayer.queue.PlaybackMode` names the four playback orders.
// Why:      The hand-written model's mode maps onto the integer the shared `.slint` file numbers the same orders with.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from './queue/PlaybackMode';
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode

/** Maps the hand-written face's status enum to the generated status enum of the shared screen. */
private fun slintStatusOf(status: DeckStatus): E_DeckStatus = when (status) {
    DeckStatus.PLAYING -> E_DeckStatus.Playing
    DeckStatus.PAUSED -> E_DeckStatus.Paused
    DeckStatus.NOTHING_CHOSEN -> E_DeckStatus.NothingChosen
    DeckStatus.NO_TRACKS -> E_DeckStatus.NoTracks
    DeckStatus.NO_SOUND_OUTPUT -> E_DeckStatus.NoSoundOutput
    DeckStatus.CANNOT_BE_PLAYED -> E_DeckStatus.CannotPlay
}

/** Deck mode number of Shuffle all in the shared screen's four-number order. */
private const val SLINT_MODE_SHUFFLE_ALL: Int = 3

/** Maps the hand-written face's playback mode to the shared screen's mode number. */
private fun slintModeOf(mode: PlaybackMode): Int = when (mode) {
    PlaybackMode.REPEAT -> 0
    PlaybackMode.IN_ORDER -> 1
    PlaybackMode.SHUFFLE_PAGE -> 2
    PlaybackMode.SHUFFLE_ALL -> SLINT_MODE_SHUFFLE_ALL
}

/**
 * Code points that draw nothing although they are neither spaces nor control characters.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const INVISIBLE = new Set([0x200B, /* .. */ 0x200F, 0x2060, 0xFEFF]);
 * ```
 */
private val INVISIBLE: Set<Int> = (0x200B..0x200F).toSet() + setOf(0x2060, 0xFEFF)

/**
 * The first character of [text] that shows something, or an empty string. No case change.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function firstShownCharacter(text: string): string
 * ```
 */
internal fun firstShownCharacter(text: String): String {
    /** Cursor over the character borders of the text. */
    val borders: BreakIterator = BreakIterator.getCharacterInstance()
    borders.setText(text)
    /** Where the cluster being looked at begins. */
    var start: Int = borders.first()
    /** Where that cluster ends. */
    var end: Int = borders.next()
    // What:     `BreakIterator.DONE` is the value `next()` returns after the last border.
    while (end != BreakIterator.DONE) {
        /** One character as a reader sees it, which may be several code points. */
        val cluster: String = text.substring(start, end)
        // What:     `codePoints()` walks whole Unicode characters; `allMatch` is TS's `every`.
        /** True when the cluster shows nothing. */
        val blank: Boolean = cluster.codePoints().allMatch { point ->
            Character.isWhitespace(point) || Character.isSpaceChar(point) ||
                Character.isISOControl(point) || point in INVISIBLE
        }
        if (!blank) {
            return cluster
        }
        start = end
        end = borders.next()
    }
    return ""
}

/**
 * What:     `data class DeckFace(..)` is the record of everything the button shows.
 * Why:      The stage draws the button from one value, built from the same model the deck is drawn from.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckFace = { folder: string; title: string; status: DeckStatus; mode: PlaybackMode };
 * ```
 */
data class DeckFace(val folder: String, val title: String, val status: DeckStatus, val mode: PlaybackMode)

/** What the button shows for [deck], with [failed] saying the last track asked for did not open. */
internal fun deckFaceOf(deck: TransportDeckModel, failed: Boolean): DeckFace = DeckFace(
    folder = deck.folderLabel,
    title = deck.title,
    status = deckStatus(
        hasTracks = deck.enabled,
        outputMissing = deck.outputMissing,
        failed = failed,
        chosen = deck.title.isNotEmpty(),
        playing = deck.playing,
    ),
    mode = deck.mode,
)

/**
 * Draws the generated `DeckAsAButton` over the stage, filling its face, deck place, insets, fold and motion from
 * the host and putting the app's hand-written deck in the generated children slot.
 *
 * @param state the app's round-button state, which keeps the open flag, decisions and measured deck height.
 * @param face what the button's quarters show and what a screen reader hears.
 * @param fold the fold report the generated screen reads for clearance and lying-fold lift.
 * @param deckWidthDp width of the deck's place in logical pixels.
 * @param heightDp height of the stage in logical pixels.
 * @param keptAboveDp height kept uncovered at the window's top in logical pixels.
 * @param bottomInsetDp system-bar or keyboard inset at the window's foot in logical pixels.
 * @param endInsetDp system-bar or cutout inset at the deck place's end in logical pixels.
 * @param deckLeftDp where the deck place begins in the window in logical pixels.
 * @param rightToLeft true when the reading direction is right to left.
 * @param faceTraversalIndex reading-order number of the button in the unfolded player, or null to keep bounds order.
 * @param backPull the back gesture's pull fraction, alive while the gesture runs.
 * @param deck the hand-written deck drawn inside the card.
 * @param onArrived reports whether the generated card has arrived at its open place.
 * @param onButtonRoom reports the button's logical height and foot distance so lists and messages keep clear.
 */
@Composable
internal fun generatedDeckCard(
    state: DeckButtonState,
    face: DeckFace,
    fold: CreaseState,
    deckWidthDp: Float,
    heightDp: Float,
    keptAboveDp: Float,
    bottomInsetDp: Float,
    endInsetDp: Float,
    deckLeftDp: Float,
    rightToLeft: Boolean,
    faceTraversalIndex: Float?,
    backPull: Animatable<Float, AnimationVector1D>,
    deck: @Composable () -> Unit,
    onArrived: (Boolean) -> Unit,
    onButtonRoom: (Float) -> Unit,
) {
    /** Density of the composition, used to read the measured deck height in logical pixels. */
    val density = LocalDensity.current
    /** Desired open state: the user's choice in a short window, always open while the card travels to a tall deck. */
    val desiredOpen: Boolean = if (state.short) state.open else true
    /** True when the card first appears from a docked tall deck and must close to the button by motion. */
    val closesFromDeck: Boolean = remember { (state.settled || state.restoredShort == false) && !desiredOpen }
    /** True after the first frame has shown the card at its initial place. */
    var firstFramePassed: Boolean by remember { mutableStateOf(!closesFromDeck) }
    /** Height of the measured deck in logical pixels, capped by the room below the kept-above area. */
    val deckHeightDp: Float = minOf(
        with(density) { state.dockedPx.toDp().value },
        (heightDp - keptAboveDp).coerceAtLeast(0f),
    )
    /** Mutable copy of the deck height so one remembered cell follows a turn, fold or text-size change. */
    val deckHeightState = remember { mutableFloatStateOf(deckHeightDp) }
    /** The one layout cell describing the hand-written deck in the generated vertical holder. */
    val deckCell: SlintBoxCell = remember {
        SlintBoxCell(
            infoH = { LayoutInfo(min = 0f, preferred = 0f, max = Float.POSITIVE_INFINITY, stretch = 0f) },
            infoV = {
                LayoutInfo(
                    min = 0f,
                    preferred = deckHeightState.floatValue,
                    max = deckHeightState.floatValue,
                    stretch = 0f,
                )
            },
        )
    }
    /** Generated state, created before the first generated binding reads it. */
    val cardState: DeckAsAButtonState = remember {
        // A card that starts at the docked deck stands open at once, without playing the opening motion:
        // the generated animation tracks jump to the open value while motion is switched off for this setup.
        /** Motion setting in force before the card's initial values are set. */
        val previousReducedMotion: Boolean = SlintMotionRuntime.reducedMotion
        if (closesFromDeck) {
            SlintMotionRuntime.reducedMotion = true
        }
        try {
            DeckAsAButtonState().apply {
                open.value = if (closesFromDeck) true else desiredOpen
                album.value = face.folder
                track.value = face.title
                status.value = slintStatusOf(face.status)
                mode.value = slintModeOf(face.mode)
                this.deckWidth.value = deckWidthDp
                this.keptAbove.value = keptAboveDp
                this.bottomInset.value = bottomInsetDp
                this.endInset.value = endInsetDp
                this.deckLeft.value = deckLeftDp
                this.rightToLeft.value = rightToLeft
                slintContentCells = { listOf(deckCell) }
                openRequested.f = {
                    state.open = true
                    open.value = true
                }
                closeRequested.f = {
                    state.open = false
                    open.value = false
                }
            }
        } finally {
            SlintMotionRuntime.reducedMotion = previousReducedMotion
        }
    }
    // The first frame that starts at the docked deck draws the deck in place before the close motion begins.
    LaunchedEffect(cardState) {
        if (!firstFramePassed) {
            withFrameNanos { }
            firstFramePassed = true
        }
    }
    // Arrival and button room change rarely and are copied out of the generated state outside composition.
    LaunchedEffect(cardState) {
        snapshotFlow { cardState.arrived.value }.collect { arrived -> onArrived(arrived) }
    }
    LaunchedEffect(cardState) {
        snapshotFlow { cardState.buttonRoom.value }.collect { room -> onButtonRoom(room) }
    }
    // The back gesture's pull follows the host's Animatable frame by frame without recomposing the stage.
    LaunchedEffect(cardState, backPull) {
        snapshotFlow { backPull.value }.collect { pull ->
            if (cardState.backGesture.value != pull) {
                cardState.backGesture.value = pull
            }
        }
    }
    // Read the gate during composition so its flip to true runs the side effect that begins the motion.
    /** True once the card may follow the desired open state. */
    val ready: Boolean = firstFramePassed
    /** True when the card must not travel from the stage's current frame. */
    val frozen: Boolean = !ready
    // Copy every changed input into the generated state after composition, never while it runs.
    SideEffect {
        if (deckHeightState.floatValue != deckHeightDp) {
            deckHeightState.floatValue = deckHeightDp
        }
        if (!frozen && cardState.open.value != desiredOpen) {
            cardState.open.value = desiredOpen
        }
        if (cardState.album.value != face.folder) cardState.album.value = face.folder
        if (cardState.track.value != face.title) cardState.track.value = face.title
        /** The generated status of this face. */
        val status: E_DeckStatus = slintStatusOf(face.status)
        if (cardState.status.value != status) cardState.status.value = status
        /** The shared mode number of this face. */
        val mode: Int = slintModeOf(face.mode)
        if (cardState.mode.value != mode) cardState.mode.value = mode
        if (cardState.deckWidth.value != deckWidthDp) cardState.deckWidth.value = deckWidthDp
        if (cardState.keptAbove.value != keptAboveDp) cardState.keptAbove.value = keptAboveDp
        if (cardState.bottomInset.value != bottomInsetDp) cardState.bottomInset.value = bottomInsetDp
        if (cardState.endInset.value != endInsetDp) cardState.endInset.value = endInsetDp
        if (cardState.deckLeft.value != deckLeftDp) cardState.deckLeft.value = deckLeftDp
        if (cardState.rightToLeft.value != rightToLeft) cardState.rightToLeft.value = rightToLeft
        cardState.openRequested.f = {
            state.open = true
            cardState.open.value = true
        }
        cardState.closeRequested.f = {
            state.open = false
            cardState.open.value = false
        }
    }
    /** Outer modifier that carries the reading-order number of the button in the unfolded player. */
    val modifier: Modifier = if (faceTraversalIndex == null) {
        Modifier.fillMaxSize()
    } else {
        Modifier.fillMaxSize().semantics {
            isTraversalGroup = true
            traversalIndex = faceTraversalIndex
        }
    }
    // The shared round face asks this global for each name's first character; the host answers before it draws.
    DeckLabels.firstCharacter.f = { name -> firstShownCharacter(name) }
    CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
        generatedScreenHost(fold = fold, reducedMotionProperty = cardState.reducedMotion) {
            DeckAsAButton(cardState, modifier) {
                Cell(infoH = deckCell.infoH, infoV = deckCell.infoV) {
                    deck()
                }
            }
        }
    }
}

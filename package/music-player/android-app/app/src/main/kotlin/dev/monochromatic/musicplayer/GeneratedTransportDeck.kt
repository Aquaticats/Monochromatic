// The Android route of the shared TransportDeck from the desktop's deck.slint. It copies the playback snapshot and
// callbacks into the generated state after composition, keeps the deck scrollable and clear of the system bars, and
// answers the deck's heading and Shuffle-cut callbacks with the app's font measurements.

package dev.monochromatic.musicplayer

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.WindowInsetsSides
import androidx.compose.foundation.layout.only
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.foundation.layout.systemGestures
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInWindow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.dp
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId
import androidx.compose.ui.text.rememberTextMeasurer
import dev.monochromatic.musicplayer.generated.DeckLabels
import dev.monochromatic.musicplayer.generated.DeckState
import dev.monochromatic.musicplayer.generated.TransportDeck
import dev.monochromatic.musicplayer.generated.TransportDeckState
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow
import dev.monochromatic.musicplayer.queue.PlaybackMode

/** Gap between the transport and mode groups that Android's stacked outlines keep. */
private const val DECK_STACKED_GAP_DP: Float = 16f

/** The deck mode number of Repeat in the shared deck's four-number order. */
private const val MODE_REPEAT_NUMBER: Int = 0

/** The deck mode number of In order. */
private const val MODE_IN_ORDER_NUMBER: Int = 1

/** The deck mode number of Shuffle folder. */
private const val MODE_SHUFFLE_FOLDER_NUMBER: Int = 2

/** The deck mode number of Shuffle all. */
private const val MODE_SHUFFLE_ALL_NUMBER: Int = 3

/** The deck mode number of one playback mode, in the shared deck's 0 to 3 order. */
private fun deckModeIndexOf(mode: PlaybackMode): Int = when (mode) {
    PlaybackMode.REPEAT -> MODE_REPEAT_NUMBER
    PlaybackMode.IN_ORDER -> MODE_IN_ORDER_NUMBER
    PlaybackMode.SHUFFLE_PAGE -> MODE_SHUFFLE_FOLDER_NUMBER
    PlaybackMode.SHUFFLE_ALL -> MODE_SHUFFLE_ALL_NUMBER
}

/** The playback mode of one shared deck mode number. */
private fun playbackModeOfDeckNumber(number: Int): PlaybackMode = when (number) {
    MODE_REPEAT_NUMBER -> PlaybackMode.REPEAT
    MODE_IN_ORDER_NUMBER -> PlaybackMode.IN_ORDER
    MODE_SHUFFLE_FOLDER_NUMBER -> PlaybackMode.SHUFFLE_PAGE
    else -> PlaybackMode.SHUFFLE_ALL
}

/**
 * Draws the shared transport deck behind the Android host answers.
 *
 * The deck keeps its content height and scrolls when the room is shorter, below the system bars, and its state lives
 * across turns of the window and changes of the fold.
 *
 * @param model playback snapshot to display
 * @param actions callbacks invoked on user actions
 * @param modifier outer modifier applied before the deck background and scroll
 */
@Composable
fun transportDeck(
    model: TransportDeckModel,
    actions: TransportDeckActions,
    modifier: Modifier = Modifier,
) {
    /** Deck background resolved from the derived roles of the current appearance. */
    val containerColor = deckContainerColorOf(LocalThemeRoles.current)
    /** Device density and system text scale of this window. */
    val density = LocalDensity.current
    /** The window's widening hinge band, or null when the window is not half-opened. */
    val tabletopBand = LocalTabletopBand.current
    /** Room the pane keeps free of an upright fold at its start edge. */
    val startClearance = LocalPaneStartClearance.current.value
    /** Room the pane keeps free of an upright fold at its end edge. */
    val endClearance = LocalPaneEndClearance.current.value
    /** Scroll position of the deck when its content is taller than the room it is given. */
    val scroll = rememberScrollState()
    /** Track identity the position slider's spoken time belongs to. */
    val trackKey: String = listOf(model.title, model.folderLabel, model.subtitle, model.durationSec).joinToString("\n")
    /** What the screen reader is on, shared with the feedback overlay's reader. */
    val readerFocusName: String? = rememberScreenReaderFocusName(changesWith = trackKey)
    /** Whether the screen reader rests on the position slider. */
    val readerOnSlider: Boolean = readerFocusName == "seek-stop"
    /** Top edge of the deck in the window, in logical pixels, before any hinge strip. */
    var windowTopDp by remember { mutableFloatStateOf(0f) }
    /** Generated deck state, kept across redraws, turns and folds. */
    val state: TransportDeckState = remember {
        TransportDeckState().apply {
            title.value = model.title
            folder.value = model.folderLabel
            subtitle.value = model.subtitle
            positionSeconds.value = model.positionSec.toFloat()
            durationSeconds.value = model.durationSec.toFloat()
            playing.value = model.playing
            mode.value = deckModeIndexOf(model.mode)
            shuffleFolderLabel.value = model.shuffleFolderLabel
            keepsTab.value = false
            stackedGap.value = DECK_STACKED_GAP_DP
            talkbackSteps.value = true
            this.readerOnSlider.value = readerOnSlider
            sideInset.value = DECK_HORIZONTAL_PADDING.value
            this.startClearance.value = startClearance
            this.endClearance.value = endClearance
            revealEnabled.value = model.enabled && (actions.onRevealFolder != null || actions.onRevealPlaying != null)
            outputMissing.value = model.outputMissing
            folderMissing.value = false
            bandTop.value = tabletopBand?.topPx?.toFloat()?.div(density.density) ?: 0f
            bandBottom.value = tabletopBand?.bottomPx?.toFloat()?.div(density.density) ?: 0f
            windowTop.value = windowTopDp
            seek.f = { seconds -> actions.onSeek(seconds.toDouble()) }
            previous.f = { actions.onPrevious() }
            togglePlay.f = { actions.onTogglePlay() }
            next.f = { actions.onNext() }
            selectMode.f = { number -> actions.onSelectMode(playbackModeOfDeckNumber(number)) }
            revealFolder.f = { actions.onRevealFolder?.invoke() }
            revealPlaying.f = { actions.onRevealPlaying?.invoke() }
        }
    }
    // Copy every changed value after composition, never while it runs.
    SideEffect {
        if (state.title.value != model.title) state.title.value = model.title
        if (state.folder.value != model.folderLabel) state.folder.value = model.folderLabel
        if (state.subtitle.value != model.subtitle) state.subtitle.value = model.subtitle
        if (state.positionSeconds.value != model.positionSec.toFloat()) {
            state.positionSeconds.value = model.positionSec.toFloat()
        }
        if (state.durationSeconds.value != model.durationSec.toFloat()) {
            state.durationSeconds.value = model.durationSec.toFloat()
        }
        if (state.playing.value != model.playing) state.playing.value = model.playing
        if (state.mode.value != deckModeIndexOf(model.mode)) state.mode.value = deckModeIndexOf(model.mode)
        if (state.shuffleFolderLabel.value != model.shuffleFolderLabel) {
            state.shuffleFolderLabel.value = model.shuffleFolderLabel
        }
        if (state.revealEnabled.value !=
            (model.enabled && (actions.onRevealFolder != null || actions.onRevealPlaying != null))
        ) {
            state.revealEnabled.value =
                model.enabled && (actions.onRevealFolder != null || actions.onRevealPlaying != null)
        }
        if (state.outputMissing.value != model.outputMissing) state.outputMissing.value = model.outputMissing
        if (state.sideInset.value != DECK_HORIZONTAL_PADDING.value) {
            state.sideInset.value = DECK_HORIZONTAL_PADDING.value
        }
        if (state.startClearance.value != startClearance) state.startClearance.value = startClearance
        if (state.endClearance.value != endClearance) state.endClearance.value = endClearance
        if (state.bandTop.value != (tabletopBand?.topPx?.toFloat()?.div(density.density) ?: 0f)) {
            state.bandTop.value = tabletopBand?.topPx?.toFloat()?.div(density.density) ?: 0f
        }
        if (state.bandBottom.value != (tabletopBand?.bottomPx?.toFloat()?.div(density.density) ?: 0f)) {
            state.bandBottom.value = tabletopBand?.bottomPx?.toFloat()?.div(density.density) ?: 0f
        }
        if (state.windowTop.value != windowTopDp) state.windowTop.value = windowTopDp
        if (state.talkbackSteps.value != true) state.talkbackSteps.value = true
        if (state.readerOnSlider.value != readerOnSlider) state.readerOnSlider.value = readerOnSlider
        if (state.stackedGap.value != DECK_STACKED_GAP_DP) state.stackedGap.value = DECK_STACKED_GAP_DP
        if (DeckState.disabled.value != !model.enabled) DeckState.disabled.value = !model.enabled
        state.seek.f = { seconds -> actions.onSeek(seconds.toDouble()) }
        state.previous.f = { actions.onPrevious() }
        state.togglePlay.f = { actions.onTogglePlay() }
        state.next.f = { actions.onNext() }
        state.selectMode.f = { number -> actions.onSelectMode(playbackModeOfDeckNumber(number)) }
        state.revealFolder.f = { actions.onRevealFolder?.invoke() }
        state.revealPlaying.f = { actions.onRevealPlaying?.invoke() }
    }
    /** Distance the lying fold's strip moves the deck's groups, in logical pixels. */
    val foldShift: Float = state.deckHeading.foldShift.value + state.foldControls.shift.value
    // What:     `BoxWithConstraints` reports the pane's width during composition, before the deck's first measure.
    // Why:      the generated deck reads its root width to pick the mode control's rows; without a known width the
    //           first frame lays the four play orders out at zero width and jumps to their rows one frame later.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <BoxWithConstraints modifier={modifier} onConstraints={(constraints) => seedWidth(state, constraints)}>
    //   {children}
    // </BoxWithConstraints>
    // ```
    BoxWithConstraints(
        modifier = modifier
            // The strip grows the deck upward in its bottom-anchored slot; moving the box down by the same
            // distance keeps its top and lets the crossed group hop clear of the band in the window.
            .offset(y = foldShift.dp)
            .testTag(TRANSPORT_DECK_TAG)
            .background(color = containerColor)
            .windowInsetsPadding(WindowInsets.systemGestures.only(WindowInsetsSides.Horizontal))
            .windowInsetsPadding(WindowInsets.navigationBars)
            .verticalScroll(scroll)
            .onGloballyPositioned { coordinates ->
                /** Top edge of the deck in the window, converted to logical pixels. */
                val top: Float = coordinates.positionInWindow().y / density.density
                if (windowTopDp != top) windowTopDp = top
            }
            .semantics { testTagsAsResourceId = true },
    ) {
        // What:     `constraints` is the width and height Compose offers this box before its children are drawn.
        // Why:      the deck root reads its own width while composing its first frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const width = constraints.hasBoundedWidth ? constraints.maxWidth / density.density : undefined;
        // ```
        if (constraints.hasBoundedWidth) {
            /** Logical width Compose will give the deck in this frame. */
            val widthDp: Float = constraints.maxWidth / density.density
            if (state.assignedWidth != widthDp) state.assignedWidth = widthDp
        }
        CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
            generatedScreenHost(fold = rememberCrease()) {
                /** Inner density of the generated screen, whose font scale is one. */
                val innerDensity = LocalDensity.current
                /** Text measurer the generated deck's pure callbacks use at the drawn text size. */
                val measurer = rememberTextMeasurer()
                /** Android answers to the shared deck's heading and Shuffle-cut callbacks. */
                val labels = remember(measurer, innerDensity) { DeckLabelsHost(measurer, innerDensity) }
                // The generated binding reads the callbacks during composition, so they stand before the state is
                // drawn.
                DeckLabels.heading.f = labels::heading
                DeckLabels.splitShuffleLabel.f = labels::splitShuffleLabel
                TransportDeck(state = state, modifier = Modifier.fillMaxWidth())
            }
        }
    }
}

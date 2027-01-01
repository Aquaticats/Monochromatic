// What:     `package dev.monochromatic.musicplayer` places the feedback overlay beside the other player composables.
// Why:      The overlay is wrapped in the app's theme, fold, text size and insets by the generated-screen host.
//
// The drawing itself comes from the desktop's `overlays.slint`, which the Android build writes as
// `generated.FeedbackOverlay`. This file supplies what only Android knows: the available width, the lying fold's
// window band, the inset-aware screen reader hold, Android's per-kind dismiss words and the stability of old test names.

// What:     `package dev.monochromatic.musicplayer` places this file beside the host and theme it works with.
// Why:      The wrapper reads the package's theme, fold and screen-reader helpers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Imports from androidx.compose.foundation.layout` bring in the box that measures the available width.
// Why:      The shared overlay takes its widest message as a width property, which the placement box's constraint is.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BoxWithConstraints } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.BoxWithConstraints

// What:     `import androidx.compose.runtime.*` brings in the composable marker, remembered state, side effects and
//           the downloadable-state reader.
// Why:      The generated state is created once per open and every property is copied after composition, never while
//           it runs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo, useEffect, useRef, useState } from 'react';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState

// What:     `import androidx.compose.ui.Modifier` carries the semantics modifier to the generated root.
// Why:      Android's screen reader reports a control's tag as its resource id only under that flag.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Modifier } from '@compose/ui';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Modifier

// What:     `import androidx.compose.ui.focus.FocusDirection` and `FocusManager` move the keyboard past the overlay.
// Why:      The generated focus host walks Tab among its own stops and wraps; at a message's first and last stop the
//           wrapper hands Tab back to the window so a keyboard user can leave the message.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useFocusManager } from 'compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusDirection
import androidx.compose.ui.focus.FocusManager

// What:     `import androidx.compose.ui.input.key.*` reads the Tab key and whether Shift is held.
// Why:      Forward Tab leaves after the dismiss control and Shift+Tab leaves before the first control.
//
// In TS you'd write (pseudocode):
// ```ts
// // keyboard event listeners
// ```
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.isShiftPressed
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type

// What:     `import androidx.compose.ui.layout.layout` builds the placement wrapper that reports the stack height.
// Why:      The overlay's card draws down by a fold strip without moving its top edge, so the placed root reports
//           the height without the strip and lets the strip overflow downward.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from 'compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout

// What:     `import androidx.compose.ui.unit.Constraints` carries the unbounded height the drawn root is measured at.
// Why:      The bottom placement keeps the top fixed while the fold strip draws below it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints

// What:     `import androidx.compose.ui.unit.dp` turns the stack's logical height into Compose dp.
// Why:      The reported height is the generated stack's own preferred height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What:     `import androidx.compose.ui.semantics.semantics` attaches semantics to the generated root.
// Why:      `testTagsAsResourceId` lets the shared screen reader helper see the id of the focused message part.
//
// In TS you'd write (pseudocode):
// ```ts
// import { semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.testTagsAsResourceId

// What:     `import androidx.compose.ui.platform.LocalDensity` reads the device density.
// Why:      The hinge band arrives in physical pixels and the shared overlay takes logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager

// What:     `import dev.monochromatic.musicplayer.generated.Focus` reads the generated focus label of the message control.
// Why:      Knowing which control holds focus tells the wrapper when Tab reaches a message edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Focus } from './generated/Focus';
// ```
import dev.monochromatic.musicplayer.generated.Focus

// What:     `import dev.monochromatic.musicplayer.core.*` brings in the message model the wrapper maps to the shared
//           item record.
// Why:      The Android queue keeps its own immutable message type and its kind enum, and the generated record uses
//           Slint's int kind.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackKind, FeedbackMessage } from './core/FeedbackQueue';
// ```
import dev.monochromatic.musicplayer.core.CreaseSource
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage

// What:     `import dev.monochromatic.musicplayer.generated.FeedbackOverlay` is the composable the build writes from
//           the desktop's Slint file.
// Why:      Android draws the shared overlay instead of the hand-written copy.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackOverlay } from './generated/FeedbackOverlay';
// ```
import dev.monochromatic.musicplayer.generated.FeedbackOverlay

// What:     `import dev.monochromatic.musicplayer.generated.FeedbackOverlayState` holds the overlay's written
//           properties and callbacks.
// Why:      The wrapper copies the message list, width, fold band and callbacks onto that state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FeedbackOverlayState } from './generated/FeedbackOverlay';
// ```
import dev.monochromatic.musicplayer.generated.FeedbackOverlayState

// What:     `import dev.monochromatic.musicplayer.generated.S_FeedbackItem` is the shared struct of one message.
// Why:      The generated overlay reads one record per message in display order.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { S_FeedbackItem } from './generated/S_FeedbackItem';
// ```
import dev.monochromatic.musicplayer.generated.S_FeedbackItem

// What:     `import dev.monochromatic.musicplayer.generated.support.Prop` is one generated property.
// Why:      The wrapper writes the message part's test tag, which is a generated `Prop<String>`.
//
// In TS you'd write (pseudocode):
// ```ts
// // A mutable reference cell.
// ```
import dev.monochromatic.musicplayer.generated.support.Prop

/** Test tag of one message's floating card, whose bottom edge the overlay floats above the deck. */
internal const val FEEDBACK_MESSAGE_TAG: String = "feedback-message"

/** Test tag of the error message's warning glyph, whose layout box the size and gap constants set. */
internal const val FEEDBACK_ICON_TAG: String = "feedback-icon"

/** Fold report of a window with no fold, used by a direct caller that passes none. */
private val NO_FOLD: CreaseState = CreaseState(
    present = false,
    reportedWidthPx = 0f,
    fold = null,
    source = CreaseSource.FOLDING_FEATURE,
    tabletopBand = null,
)

// What:     `internal fun feedbackDismissDescription(kind: FeedbackKind): String` names the dismiss control for a kind.
// Why:      TalkBack hears which message the dismiss control closes, which Android names per kind where the desktop
//           says Dismiss; the shared `.slint` expression and this helper are held together by the wiring tests.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackDismissDescription(kind: FeedbackKind): string { ... }
// ```
/** Returns the accessibility label of the dismiss control for [kind]. */
internal fun feedbackDismissDescription(kind: FeedbackKind): String = when (kind) {
    FeedbackKind.ERROR -> "Dismiss message"
    FeedbackKind.UNDO -> "Dismiss Undo message"
    FeedbackKind.NOTICE -> "Dismiss notice"
}

// What:     `private fun FeedbackMessage.toSlintItem()` turns one Android message into the shared record.
// Why:      The shared file speaks Slint's kind numbers (0 error, 1 pill) while Android's enum has three kinds; the
//           wrapper is the one place that maps them.
//
// In TS you'd write (pseudocode):
// ```ts
// const toSlintItem = (m: FeedbackMessage): S_FeedbackItem => ({
//   id: m.id, text: m.text, kind: m.kind === "ERROR" ? 0 : 1, actionLabel: m.actionLabel ?? "", dismissible: true,
// });
// ```
/** Returns the shared item record that draws [this] message. */
private fun FeedbackMessage.toSlintItem(): S_FeedbackItem = S_FeedbackItem(
    id = id,
    text = text,
    kind = if (kind == FeedbackKind.ERROR) 0 else 1,
    actionLabel = actionLabel.orEmpty(),
    dismissible = true,
)

// What:     `private fun Prop<String>.setIfChanged(value)` writes a generated property only when it changed.
// Why:      Every generated `Prop` is Compose state, so an unchanged write would redraw for nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// function setIfChanged(prop: Ref<string>, value: string): void { if (prop.value !== value) prop.value = value; }
// ```
/** Writes [next] into this property unless it already holds it. */
private fun Prop<String>.setIfChanged(next: String) {
    if (value != next) {
        value = next
    }
}

// What:     `fun feedbackOverlay(...)` draws the visible messages with the generated shared overlay.
// Why:      The caller places this in an overlay container, so the content beneath never changes size.
//
// In TS you'd write (pseudocode):
// ```ts
// function feedbackOverlay(input: {
//   messages: FeedbackMessage[]; onDismiss: (id: string) => void; onAction: (id: string) => void;
//   onInUseChange: (id: string, inUse: boolean) => void;
// }): UIElement;
// ```
/**
 * Draws [messages] top to bottom, each at its content width and left aligned.
 * The overlay takes no width of its own: the box wraps the widest message, so the caller's container is what bounds
 * it, and the overlay never reserves space in the content beneath it.
 * [onAction] receives the message id; the caller decides whether that action also dismisses the message.
 * [onInUseChange] reports that the pointer is over a pill, a finger is down on it, the screen reader's focus is inside
 * it or keyboard focus is inside the message, and that none of these is true once all have left, so the caller can stop
 * and restart the pill's visible time (D8 as amended on 2026-12-04).
 * [fold] is the window's fold report; the caller passes the one the page already reads.
 */
@Composable
internal fun feedbackOverlay(
    messages: List<FeedbackMessage>,
    onDismiss: (String) -> Unit,
    onAction: (String) -> Unit,
    onInUseChange: (id: String, inUse: Boolean) -> Unit = { _, _ -> },
    fold: CreaseState = NO_FOLD,
) {
    if (messages.isEmpty()) {
        return
    }
    /** Device density, which turns the hinge band's physical pixels into logical pixels. */
    val density = LocalDensity.current
    /** Widened hinge band of tabletop posture in window pixels, or null when the window is not half-opened. */
    val band = LocalTabletopBand.current
    /** Top edge of the lying fold's widened band in logical pixels, or zero when there is none. */
    val bandTop: Float = if (band == null) 0f else band.topPx / density.density
    /** Bottom edge of the lying fold's widened band in logical pixels, or zero when there is none. */
    val bandBottom: Float = if (band == null) 0f else band.bottomPx / density.density
    // What:     `rememberScreenReaderFocusName(messages)` says what a screen reader such as TalkBack is on.
    // Why:      Its focus is neither the keyboard's nor the pointer's, and it must hold a pill's time as they do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const readerOn = useScreenReaderFocusName(messages);
    // ```
    /** Name of what the screen reader is on, or null. */
    val readerOn: String? = rememberScreenReaderFocusName(changesWith = messages)
    /** Id of the message the screen reader is inside, or empty when it is on none of them. */
    val readerMessageId: String = if (readerOn != null && readerOn.startsWith(FEEDBACK_PART_TAG_PREFIX)) {
        readerOn.removePrefix(FEEDBACK_PART_TAG_PREFIX)
    } else {
        ""
    }
    // What:     `latestDismiss`, `latestAction` and `latestInUse` hold the newest callbacks across redraws.
    // Why:      The generated callbacks are assigned once, and reading a State inside them gets the current lambda
    //           without restarting the state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const latestDismiss = useRef(onDismiss); latestDismiss.current = onDismiss;
    // ```
    /** The newest dismiss callback. */
    val latestDismiss = rememberUpdatedState(onDismiss)
    /** The newest action callback. */
    val latestAction = rememberUpdatedState(onAction)
    /** The newest in-use report callback. */
    val latestInUse = rememberUpdatedState(onInUseChange)
    // What:     `inUseIds` remembers which messages last reported being in use.
    // Why:      The old hand-written overlay released a pill when its card left composition; the generated card has no
    //           disposal callback, so the wrapper reports false for each still-held id as the overlay goes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const inUseIds = useRef(new Set<string>());
    // ```
    /** Ids that last reported being in use and have not yet reported leaving. */
    val inUseIds = remember { mutableSetOf<String>() }
    /** Window focus manager that takes Tab past a message edge. */
    val focusManager: FocusManager = LocalFocusManager.current
    // What:     `BoxWithConstraints` measures the width the placement box leaves the messages.
    // Why:      The shared overlay takes that width as `available-width` so its cards cap and wrap at it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <Measure>{({ width }) => <FeedbackOverlay availableWidth={width} />}</Measure>
    // ```
    BoxWithConstraints {
        /** Widest a message may be in logical pixels, from the placement box's own constraint. */
        val availableWidth: Float = maxWidth.value
        // What:     `items` maps the Android messages to the shared item records in display order.
        // Why:      The generated overlay reads Slint's flat item struct and draws one card per record.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const items = messages.map(toSlintItem);
        // ```
        /** Messages of this frame in the shared record type. */
        val items: List<S_FeedbackItem> = messages.map { message -> message.toSlintItem() }
        // What:     `state` holds the generated overlay state for as long as the overlay stands.
        // Why:      The card rows, hover and focus survive a redraw of the window, a change of the fold and a turn of
        //           the device, and nothing of the generated screen is created before a message appears.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const state = useMemo(() => new FeedbackOverlayState(), []);
        // ```
        /** Generated overlay state, kept across redraws of this overlay. */
        val state: FeedbackOverlayState = remember {
            FeedbackOverlayState().apply {
                animateEnter.value = true
                this.availableWidth.value = availableWidth
                this.bandTop.value = bandTop
                this.bandBottom.value = bandBottom
                this.items.value = items
                nameDismissByKind.value = true
                this.readerMessageId.value = readerMessageId
                this.dismiss.f = { id -> latestDismiss.value(id) }
                this.action.f = { id -> latestAction.value(id) }
                pillInUse.f = { id, inUse ->
                    if (inUse) inUseIds.add(id) else inUseIds.remove(id)
                    latestInUse.value(id, inUse)
                }
            }
        }
        // What:     `drawnItems` reads the generated item list during composition.
        // Why:      a new row is created after the side effect writes the list, and reading it here recomposes the
        //           wrapper so every row, including the new one, gets its test and screen-reader names.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const drawnItems = state.items.value;
        // ```
        /** Items the generated overlay last drew, read so adding a row recomposes this wrapper. */
        val drawnItems: List<S_FeedbackItem> = state.items.value
        // What:     `SideEffect` copies every property that changed after composition.
        // Why:      Writing generated state while composing is forbidden, and the overlay follows window width, fold
        //           and message changes after each committed frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // useEffect(() => { state.availableWidth.value = availableWidth; ... });
        // ```
        SideEffect {
            if (state.availableWidth.value != availableWidth) state.availableWidth.value = availableWidth
            if (state.bandTop.value != bandTop) state.bandTop.value = bandTop
            if (state.bandBottom.value != bandBottom) state.bandBottom.value = bandBottom
            /** Whether the visible messages changed this frame. */
            val messagesChanged: Boolean = drawnItems != items
            if (messagesChanged) state.items.value = items
            if (state.readerMessageId.value != readerMessageId) {
                state.readerMessageId.value = readerMessageId
            }
            // A replacement message with the same id keeps the same card row, so the shared file's shown-id does not
            // change; report the hold again for its fresh queue entry while the pointer or focus is still on it.
            if (messagesChanged) {
                for (id in inUseIds) {
                    if (messages.any { message -> message.id == id }) {
                        latestInUse.value(id, true)
                    }
                }
            }
            if (!state.nameDismissByKind.value) state.nameDismissByKind.value = true
            // The shared file writes its own ids; Android's tests and the screen reader helper keep their established
            // names for the card, the text, the action and the dismiss control of each message.
            for (row in state.scope_FeedbackOverlay_cardRows.instances()) {
                /** Id of the message this row draws now. */
                val messageId: String = row.item.value.id
                /** Test and resource id all parts of the message share, as the hand-written overlay named them. */
                val part: String = feedbackPartTag(messageId)
                row.slintTestId.setIfChanged(FEEDBACK_MESSAGE_TAG)
                row.messageText.slintTestId.setIfChanged(part)
                row.scope_FeedbackOverlay_verticalLayoutState?.let { warningScope ->
                    warningScope.warningGlyph.slintTestId.setIfChanged(FEEDBACK_ICON_TAG)
                }
                row.scope_FeedbackOverlay_verticalLayout1State?.let { actionScope ->
                    actionScope.actionTouch.slintTestId.setIfChanged(part)
                    actionScope.actionStop.slintTestId.setIfChanged(part)
                }
                row.scope_FeedbackOverlay_verticalLayout2State?.let { dismissScope ->
                    dismissScope.dismissTouch.slintTestId.setIfChanged(part)
                    dismissScope.dismissStop.slintTestId.setIfChanged(part)
                }
            }
        }
        // What:     `DisposableEffect(state)` releases every message still reported in use when the overlay leaves.
        // Why:      A message replaced or dismissed takes its own held entry with it; one still in the queue when the
        //           player page goes must not stay held forever.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // useEffect(() => () => { for (const id of inUseIds.current) latestInUse.current(id, false); }, []);
        // ```
        DisposableEffect(state) {
            onDispose {
                for (id in inUseIds.toList()) {
                    latestInUse.value(id, false)
                }
                inUseIds.clear()
            }
        }
        /** The overlay's own stack height, which decides how high the placement stands above the deck. */
        val reportsContentHeight: Modifier = Modifier.layout { measurable, constraints ->
            /** The drawn root at its own height, including a fold strip below the stack. */
            val placed = measurable.measure(constraints.copy(minHeight = 0, maxHeight = Constraints.Infinity))
            /** Height the placement sees, which leaves out the strip so the top edge stays put. */
            val reportedHeightPx: Int = with(density) { state.contentHeight.value.dp.roundToPx() }.coerceAtLeast(0)
            layout(placed.width, reportedHeightPx) {
                placed.place(0, 0)
            }
        }
        Box(
            modifier = Modifier.onPreviewKeyEvent { event ->
                if (event.type != KeyEventType.KeyDown || event.key != Key.Tab) {
                    return@onPreviewKeyEvent false
                }
                /** Name the generated FocusStop publishes while one of the message's controls holds focus. */
                val focusLabel: String = Focus.label.value
                if (focusLabel != "feedback-action" && focusLabel != "feedback-dismiss") {
                    return@onPreviewKeyEvent false
                }
                /** Whether Shift is held, so Tab walks backward. */
                val backward: Boolean = event.isShiftPressed
                /** Whether the message carries an action control before its dismiss control. */
                val hasAction: Boolean = messages.any { message ->
                    message.id == Focus.messageId.value && message.actionLabel != null
                }
                /** Whether Tab leaves the message after its last control. */
                val leavingAfterLast: Boolean = !backward && focusLabel == "feedback-dismiss"
                /** Whether Shift+Tab leaves the message before its first control. */
                val leavingBeforeFirst: Boolean = backward &&
                    (focusLabel == "feedback-action" || (focusLabel == "feedback-dismiss" && !hasAction))
                if (leavingAfterLast) {
                    focusManager.moveFocus(FocusDirection.Next)
                    return@onPreviewKeyEvent true
                }
                if (leavingBeforeFirst) {
                    focusManager.moveFocus(FocusDirection.Previous)
                    return@onPreviewKeyEvent true
                }
                false
            },
        ) {
            generatedScreenHost(fold = fold) {
                FeedbackOverlay(
                    state,
                    reportsContentHeight.semantics { testTagsAsResourceId = true },
                )
            }
        }
    }
}

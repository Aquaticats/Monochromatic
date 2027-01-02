// What:     `package dev.monochromatic.musicplayer` places the window's messages beside the host that calls it.
// Why:      The host queues a message and takes it away; the window draws it and reports what was pressed.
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
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.generated.S_FeedbackItem

// What:     `private fun slintFeedbackOf(messages)` turns the visible messages into the shared feedback records.
// Why:      The generated overlay draws the same messages the hand-written one does.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintFeedbackOf(messages: FeedbackMessage[]): S_FeedbackItem[] { /* map kind numbers */ }
// ```
/** Returns the shared record of every visible message, with 0 for an error and 1 for a pill. */
private fun slintFeedbackOf(messages: List<FeedbackMessage>): List<S_FeedbackItem> = messages.map { message ->
    S_FeedbackItem(
        id = message.id,
        text = message.text,
        kind = if (message.kind == FeedbackKind.ERROR) 0 else 1,
        actionLabel = message.actionLabel.orEmpty(),
        dismissible = true,
    )
}

// What:     `fun wholeWindowMessages(window, feedback, onAction)` hands the standing messages over and takes their presses.
// Why:      A message held by a finger, the keyboard or a screen reader must not run out, and TalkBack hears Android's
//           own names and sizes on the generated overlay.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowMessages(window, feedback, onAction): void { useEffect(() => { /* write each property that differs */ }); }
// ```
/** Hands the standing messages to [window] and sends their presses to the host. */
@Composable
internal fun wholeWindowMessages(
    // The generated window.
    window: WholeWindow,
    // The host's queue of messages.
    feedback: FeedbackHostState,
    // Runs the action of the message with this id.
    onAction: (String) -> Unit,
) {
    /** The messages that stand now. */
    val messages: List<FeedbackMessage> = feedback.queue.visible()
    /** Whether the reading order is right to left, so the messages' start edge is the window's right one. */
    val rightToLeft: Boolean = LocalLayoutDirection.current == LayoutDirection.Rtl
    /** The overlay inside the window, whose nested state the host writes. */
    val overlay = window.state.feedbackOverlay
    /** Messages of this frame in the shared record type. */
    val items: List<S_FeedbackItem> = slintFeedbackOf(messages)
    /** Items the overlay last drew, read so a new row recomposes this wrapper and gets its names. */
    val drawnItems: List<S_FeedbackItem> = overlay.items.value
    /** Newest action callback across redraws. */
    val latestAction = rememberUpdatedState(onAction)
    /** Ids that last reported being in use and have not yet reported leaving. */
    val inUseIds = remember { mutableSetOf<String>() }
    /** Name of what the screen reader is on, or null. */
    val readerOn: String? = rememberScreenReaderFocusName(changesWith = messages)
    /** Id of the message the screen reader is inside, or empty when it is on none of them. */
    val readerMessageId: String = if (readerOn != null && readerOn.startsWith(FEEDBACK_PART_TAG_PREFIX)) {
        readerOn.removePrefix(FEEDBACK_PART_TAG_PREFIX)
    } else {
        ""
    }
    SideEffect {
        window.state.feedbackItems.setIfChanged(items)
        // Android's messages keep 16 dp from the edges they float over, and their start edge follows reading order.
        window.state.feedbackEdgeInset.setIfChanged(FEEDBACK_EDGE_INSET.value)
        window.state.feedbackRightToLeft.setIfChanged(rightToLeft)
        if (messages.isNotEmpty()) {
            println(
                "PROBE x=${overlay.x.value} endInset=${window.state.feedbackEndInset.value} " +
                    "startInset=${window.state.feedbackStartInset.value} safeLeft=${window.state.safeLeft.value} " +
                    "safeRight=${window.state.safeRight.value} edge=${window.state.feedbackEdgeInset.value} " +
                    "rtl=$rightToLeft width=${overlay.width.value} avail=${overlay.availableWidth.value} " +
                    "overlayAssigned=${overlay.assignedWidth} vAssigned=${overlay.verticalLayout.assignedWidth} " +
                    "mAssigned=${overlay.messagesRow.assignedWidth} sAssigned=${overlay.stack.assignedWidth} " +
                    "vW=${overlay.verticalLayout.width.value} mW=${overlay.messagesRow.width.value} sW=${overlay.stack.width.value} " +
                    "rowW=${overlay.scope_FeedbackOverlay_cardRows.instances().firstOrNull()?.width?.value} " +
                    "rowAssigned=${overlay.scope_FeedbackOverlay_cardRows.instances().firstOrNull()?.assignedWidth}", 
            )
        }
        window.state.feedbackDismiss.f = { id -> feedback.dismiss(id) }
        window.state.feedbackAction.f = { id -> latestAction.value(id) }
        window.state.feedbackPillInUse.f = { id, inUse ->
            if (inUse) inUseIds.add(id) else inUseIds.remove(id)
            if (inUse) feedback.hold(id) else feedback.release(id)
        }
        // Android keeps its old hand-written Material message geometry: 8 dp air around the lines, no
        // two-and-a-half-line floor in the text box, a tight row with no gaps between the text and controls, and
        // 12 dp side padding inside the Undo control. The names of the dismiss control come from the message kind.
        overlay.animateEnter.setIfChanged(true)
        overlay.messageTextInset.setIfChanged(8f)
        overlay.messageTextMinHeight.setIfChanged(0f)
        overlay.messageControlGap.setIfChanged(0f)
        overlay.messageActionPadding.setIfChanged(12f)
        overlay.nameDismissByKind.setIfChanged(true)
        overlay.readerMessageId.setIfChanged(readerMessageId)
        /** Whether the visible messages changed this frame. */
        val messagesChanged: Boolean = drawnItems != items
        // A replacement message with the same id keeps the same card row, so the shared file's shown-id does not
        // change; report the hold again for its fresh queue entry while the pointer or focus is still on it.
        if (messagesChanged) {
            for (id in inUseIds.toList()) {
                if (messages.none { message -> message.id == id }) {
                    inUseIds.remove(id)
                    feedback.release(id)
                } else {
                    feedback.hold(id)
                }
            }
        }
        // The shared file writes its own ids; Android's tests and the screen reader helper keep their established
        // names for the card, the text, the action and the dismiss control of each message.
        for (row in overlay.scope_FeedbackOverlay_cardRows.instances()) {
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
    DisposableEffect(window) {
        onDispose {
            for (id in inUseIds.toList()) {
                feedback.release(id)
            }
            inUseIds.clear()
        }
    }
}

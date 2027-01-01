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
import androidx.compose.runtime.SideEffect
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
        kind = if (message.kind == dev.monochromatic.musicplayer.core.FeedbackKind.ERROR) 0 else 1,
        actionLabel = message.actionLabel.orEmpty(),
        dismissible = true,
    )
}

// What:     `fun wholeWindowMessages(window, feedback, onAction)` hands the standing messages over and takes their presses.
// Why:      A message held by a finger, the keyboard or a screen reader must not run out.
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
    SideEffect {
        window.state.feedbackItems.setIfChanged(slintFeedbackOf(messages))
        window.state.feedbackDismiss.f = { id -> feedback.dismiss(id) }
        window.state.feedbackAction.f = { id -> onAction(id) }
        window.state.feedbackPillInUse.f = { id, inUse -> if (inUse) feedback.hold(id) else feedback.release(id) }
    }
}

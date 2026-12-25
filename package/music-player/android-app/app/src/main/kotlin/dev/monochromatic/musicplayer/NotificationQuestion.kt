// What the app says while Android's question about notifications waits for an answer (decision D170), and the
// memory of a measuring that no window saw.

// What:     `package dev.monochromatic.musicplayer` places these beside the activity that asks.
// Why:      The asker, the Permissions page and the player host all use them.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.content.Context
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.asPaddingValues
import androidx.compose.foundation.layout.navigationBars
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.edit
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FeedbackMessage
import dev.monochromatic.musicplayer.core.NOTIFICATIONS_REASON_SENTENCE
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.launch

/** Message id of the reason, by which the overlay dismisses it and lets its text take as many lines as it needs. */
internal const val NOTIFICATION_REASON_ID: String = "notification-reason"

/** Preferences file of the one remembered fact below. */
private const val QUESTION_PREFS: String = "notification-question"

/** Key of the number of tracks a measuring began with. */
private const val KEY_MEASURED_TOTAL: String = "measuredTotal"

// What:     `object NotificationQuestion` is one value for the whole process, like a module-level singleton.
// Why:      The activity, the Permissions page and the player host share whether the system's question waits, and
//           it has to outlive the activity that a rotation replaces.
//
// In TS you'd write (pseudocode):
// ```ts
// export const notificationQuestion = { waiting: observable(false) };
// ```
/** Whether Android's question about notifications waits for an answer, and what was measured. */
object NotificationQuestion {
    // What:     `var waiting by mutableStateOf(false)` is a field Compose redraws for; `private set` lets only this
    //           object write it.
    // Why:      The message appears and goes with it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let waiting = signal(false);
    // ```
    /** True from the moment the question is put until the person or the system ended it. */
    var waiting: Boolean by mutableStateOf(false)
        private set

    /** The system was just asked. */
    fun asked() {
        waiting = true
    }

    /** The question is over: answered, left, or closed by the system; or its message was dismissed. */
    fun answered() {
        waiting = false
    }

    // What:     `FeedbackMessage?` is "a message or null".
    // Why:      The overlay draws the reason like its other messages; it stays out of the queue, so no time ends it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // message(): FeedbackMessage | null
    // ```
    /** The message to draw now, or null. */
    fun message(): FeedbackMessage? = if (waiting) {
        FeedbackMessage(
            id = NOTIFICATION_REASON_ID,
            text = NOTIFICATIONS_REASON_SENTENCE,
            kind = FeedbackKind.NOTICE,
            actionLabel = null,
        )
    } else {
        null
    }

    // What:     `launch(Dispatchers.Unconfined)` runs the collector at once on whichever thread changes the value;
    //           `filter` passes only the values that pass the test.
    // Why:      A measuring that runs and ends while no window is open must still be followed by the question when a
    //           window opens, also after the process ended in between, so the fact is written down.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // activeTotal.filter(total => total > 0).subscribe(total => prefs.set('measuredTotal', total));
    // ```
    /** Remembers from now on that a measuring began. Called once, by the application. */
    fun rememberMeasuring(context: Context) {
        CoroutineScope(Dispatchers.Unconfined).launch {
            AnalysisControl.activeTotal.filter { total -> total > 0 }.collect { total ->
                context.getSharedPreferences(QUESTION_PREFS, Context.MODE_PRIVATE).edit {
                    putInt(KEY_MEASURED_TOTAL, total)
                }
            }
        }
    }

    /** Tracks a measuring of this or an earlier process began with, or zero when none ever did. */
    fun measuredTotal(context: Context): Int =
        context.getSharedPreferences(QUESTION_PREFS, Context.MODE_PRIVATE).getInt(KEY_MEASURED_TOTAL, 0)
}

// What:     `fun BoxScope.notificationReasonOverlay(...)` draws inside a `Box`, at its bottom start.
// Why:      The player draws the reason among its own messages; every other page, such as Permissions, has no
//           message overlay, and the question can be put or wait while one of them is shown.
//
// In TS you'd write (pseudocode):
// ```tsx
// function NotificationReasonOverlay({ unfolded, creaseWidthPx }) { ... }
// ```
/** The reason on a page without the player's messages, above the navigation bar. */
@Composable
internal fun BoxScope.notificationReasonOverlay(unfolded: Boolean, creaseWidthPx: Float?) {
    /** The message, or null while no question waits. */
    val message: FeedbackMessage = NotificationQuestion.message() ?: return
    feedbackOverlayPlacement(
        deckHeightDp = WindowInsets.navigationBars.asPaddingValues().calculateBottomPadding(),
        unfolded = unfolded,
        creaseWidthPx = creaseWidthPx,
    ) {
        feedbackOverlay(
            messages = listOf(message),
            onDismiss = { NotificationQuestion.answered() },
            onAction = { },
        )
    }
}

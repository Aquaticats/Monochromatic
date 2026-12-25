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
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import androidx.core.content.edit
import dev.monochromatic.musicplayer.core.NOTIFICATIONS_REASON_SENTENCE
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.filter
import kotlinx.coroutines.launch

/** Below this window height the dialog reaches nearly to the top and the bottom (Material's compact height). */
private val SHORT_WINDOW_HEIGHT = 480.dp

/**
 * Share of a short window's width free beside the system's dialog: on a phone on its side at twice the text size
 * the camera's inset took 152 px and the dialog began at 540 px of 2424 (Android 17 emulator, 2026-12-24).
 */
private const val REASON_WIDTH_SHARE_IN_A_SHORT_WINDOW: Float = 0.16f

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

// What:     `fun notificationReasonStyle(room)` measures each word of the sentence with a `TextMeasurer`, which lays
//           text out without drawing it.
// Why:      The message is set in the catalog's large title, bold (D161, D150): the size that still counts as large
//           text for contrast. A strip too narrow for its longest word would break that word, so the strip then
//           takes the catalog's medium title. Line heights come with the styles.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = words.every(w => measure(w, titleLarge) <= room) ? titleLarge : titleMedium;
// ```
/** The reason's text style where its line may be [room] wide, or unbounded when [room] is null. */
@Composable
private fun notificationReasonStyle(room: Dp?): TextStyle {
    /** The catalog's large title, bold. */
    val large: TextStyle = MaterialTheme.typography.titleLarge.copy(fontWeight = FontWeight.Bold)
    /** Lays words out to learn their width at the current text size. */
    val measurer: TextMeasurer = rememberTextMeasurer()
    if (room == null) {
        return large
    }
    /** The room in pixels. */
    val roomPx: Int = with(LocalDensity.current) { room.roundToPx() }
    /** Whether every word fits on a line of its own. */
    val whole: Boolean = NOTIFICATIONS_REASON_SENTENCE.split(' ').all { word ->
        measurer.measure(text = word, style = large).size.width <= roomPx
    }
    return if (whole) large else MaterialTheme.typography.titleMedium.copy(fontWeight = FontWeight.Bold)
}

// What:     `fun BoxScope.notificationReasonOverlay(...)` draws inside a `Box`, at its bottom start.
// Why:      Android's dialog stands in the middle of the screen over a dark scrim, and covered the message at the
//           place of the other messages (D29) in every posture tried. The bottom edge stays clear, and in a short
//           window the strip beside the dialog does. It has the look of the player's other messages, except for
//           black and white, which keep the most contrast the scrim leaves, and for having no control, since no
//           touch reaches the app while the dialog is up.
//
// In TS you'd write (pseudocode):
// ```tsx
// function NotificationReasonOverlay() { return waiting ? <Message>{SENTENCE}</Message> : null; }
// ```
/** The reason at the bottom of whichever page is shown, while the question waits. */
@Composable
internal fun BoxScope.notificationReasonOverlay(unfolded: Boolean, creaseWidthPx: Float?) {
    if (!NotificationQuestion.waiting) {
        return
    }
    /** The window's size, which says where the dialog leaves room. */
    val window: DpSize = LocalWindowInfo.current.containerDpSize
    /** Widest the message may be beside the dialog of a short window, or null in a taller one. */
    val strip: Dp? = if (window.height < SHORT_WINDOW_HEIGHT) {
        window.width * REASON_WIDTH_SHARE_IN_A_SHORT_WINDOW - FEEDBACK_EDGE_INSET
    } else {
        null
    }
    /** Whether the app is drawn dark, and the message therefore light. */
    val dark: Boolean = MaterialTheme.colorScheme.surface.luminance() < HALF_LUMINANCE
    Box(
        modifier = Modifier
            .matchParentSize()
            .windowInsetsPadding(WindowInsets.safeDrawing),
    ) {
        // No deck is kept clear: the dialog takes every touch, and the message must stand below it.
        feedbackOverlayPlacement(deckHeightDp = 0.dp, unfolded = unfolded, creaseWidthPx = creaseWidthPx) {
            Text(
                text = NOTIFICATIONS_REASON_SENTENCE,
                color = if (dark) Color.Black else Color.White,
                style = notificationReasonStyle(strip?.let { width -> width - FEEDBACK_START_INSET * 2 }),
                modifier = Modifier
                    .then(if (strip == null) Modifier else Modifier.widthIn(max = strip))
                    .semantics { liveRegion = LiveRegionMode.Polite }
                    .feedbackMessageContainer(if (dark) Color.White else Color.Black)
                    .defaultMinSize(minHeight = FEEDBACK_TOUCH_TARGET)
                    .padding(horizontal = FEEDBACK_START_INSET, vertical = FEEDBACK_TEXT_VERTICAL_INSET),
            )
        }
    }
}

/** Relative luminance that parts a dark surface from a light one. */
private const val HALF_LUMINANCE: Float = 0.5f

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
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.BoxWithConstraints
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
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.liveRegion
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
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
 * Share of a short window's width, without the camera's inset, free on either side of the system's dialog: on a
 * phone on its side the dialog was 1496 px of 2272 px wide, leaving 388 px on each side (Android 17 emulator,
 * 2026-12-25).
 */
private const val REASON_WIDTH_SHARE_IN_A_SHORT_WINDOW: Float = 0.17f

/**
 * How far the system's dialog reaches below the middle of the area between the system bars in a taller window, which
 * the app cannot ask for: the tallest measured, 877 px high at 390 dpi, on a narrow screen at twice the text size;
 * 761 px on the unfolded screen (Android 17 emulator, 2026-12-25).
 */
private val DIALOG_REACH_BELOW_THE_MIDDLE = 180.dp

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

// What:     `fun TextLayoutResult.keepsEveryWordWhole` looks at where each line of a laid-out text ends.
// Why:      A line that does not end after a space broke a word apart.
//
// In TS you'd write (pseudocode):
// ```ts
// const keepsEveryWordWhole = lines.slice(0, -1).every(line => line.endsWith(" "));
// ```
/** Whether every line but the last ends between two words of [sentence]. */
internal fun TextLayoutResult.keepsEveryWordWhole(sentence: String): Boolean =
    (0 until lineCount - 1).all { line -> sentence[getLineEnd(line) - 1].isWhitespace() }

// What:     `fun notificationReasonStyle(width, height)` lays the sentence out with a `TextMeasurer`, which draws
//           nothing, once for each of the catalog's titles from the largest down.
// Why:      The sentence is always whole: every word on one line and the last line visible. The large title, bold,
//           also counts as large text for contrast (D161, D150). Where no title fits at the person's text size, the
//           medium title is set without their enlargement, because a whole small sentence says more than a broken
//           large one.
//
// In TS you'd write (pseudocode):
// ```ts
// const style = titles.find(title => fitsWhole(measure(sentence, title, width), height)) ?? unscaled(titleMedium);
// ```
/** The reason's text style where its text may be [width] wide and [height] high. */
@Composable
private fun notificationReasonStyle(width: Dp, height: Dp): TextStyle {
    /** The catalog's titles, the largest first. */
    val titles: List<TextStyle> = with(MaterialTheme.typography) { listOf(titleLarge, titleMedium, titleSmall) }
        .map { title -> title.copy(fontWeight = FontWeight.Bold) }
    /** Lays the sentence out at the current text size. */
    val measurer: TextMeasurer = rememberTextMeasurer()
    /** Turns dp into pixels, and into the text units the person's text size does not enlarge. */
    val density: Density = LocalDensity.current
    /** The first title with which the whole sentence fits. */
    val fitting: TextStyle? = with(density) {
        titles.firstOrNull { title ->
            /** The sentence as it would stand in this title. */
            val laidOut: TextLayoutResult = measurer.measure(
                text = NOTIFICATIONS_REASON_SENTENCE,
                style = title,
                constraints = Constraints(maxWidth = width.roundToPx().coerceAtLeast(0)),
            )
            laidOut.size.height <= height.roundToPx() && laidOut.keepsEveryWordWhole(NOTIFICATIONS_REASON_SENTENCE)
        }
    }
    if (fitting != null) {
        return fitting
    }
    /** The medium title, bold. */
    val medium: TextStyle = titles[1]
    return with(density) {
        medium.copy(fontSize = medium.fontSize.value.dp.toSp(), lineHeight = medium.lineHeight.value.dp.toSp())
    }
}

// What:     `fun BoxScope.notificationReasonOverlay(...)` draws inside a `Box`.
// Why:      Android's dialog stands in the middle of the screen over a dark scrim, so the message keeps below it, or
//           beside it in a short window. With two halves it stands in the right one like every other message (D162):
//           at the bottom of that half, or in the short window's free strip right of the dialog, clear of the camera
//           on whichever side that is. A right-to-left layout mirrors both. It has the look of the player's other
//           messages, except for black and white, which keep the most contrast the scrim leaves, and for having no
//           control, since no touch reaches the app while the dialog is up.
//
// In TS you'd write (pseudocode):
// ```tsx
// function NotificationReasonOverlay() { return waiting ? <Message>{SENTENCE}</Message> : null; }
// ```
/** The reason on whichever page is shown, while the question waits. */
@Composable
internal fun BoxScope.notificationReasonOverlay(unfolded: Boolean, creaseWidthPx: Float?) {
    if (!NotificationQuestion.waiting) {
        return
    }
    /** Whether the dialog reaches nearly to the top and the bottom of the window. */
    val short: Boolean = LocalWindowInfo.current.containerDpSize.height < SHORT_WINDOW_HEIGHT
    /** Whether the app is drawn dark, and the message therefore light. */
    val dark: Boolean = MaterialTheme.colorScheme.surface.luminance() < HALF_LUMINANCE
    BoxWithConstraints(
        modifier = Modifier
            .matchParentSize()
            .windowInsetsPadding(WindowInsets.safeDrawing),
    ) {
        /** Widest the message may be beside the dialog, or null where it stands below the dialog. */
        val strip: Dp? = if (short && unfolded) {
            maxWidth * REASON_WIDTH_SHARE_IN_A_SHORT_WINDOW - FEEDBACK_EDGE_INSET
        } else {
            null
        }
        /** Height the message may take: beside the dialog nearly all of it, else what is left below the dialog. */
        val roomHeight: Dp = if (strip != null) {
            maxHeight - FEEDBACK_EDGE_INSET
        } else {
            maxHeight / 2 - DIALOG_REACH_BELOW_THE_MIDDLE - FEEDBACK_DECK_GAP
        }
        /** The message at whatever width its place gives it. */
        val message: @Composable () -> Unit = {
            BoxWithConstraints {
                Text(
                    text = NOTIFICATIONS_REASON_SENTENCE,
                    color = if (dark) Color.Black else Color.White,
                    style = notificationReasonStyle(
                        width = maxWidth - FEEDBACK_START_INSET * 2,
                        height = roomHeight - FEEDBACK_TEXT_VERTICAL_INSET * 2,
                    ),
                    modifier = Modifier
                        .semantics { liveRegion = LiveRegionMode.Polite }
                        .feedbackMessageContainer(if (dark) Color.White else Color.Black)
                        .defaultMinSize(minHeight = FEEDBACK_TOUCH_TARGET)
                        .padding(horizontal = FEEDBACK_START_INSET, vertical = FEEDBACK_TEXT_VERTICAL_INSET),
                )
            }
        }
        if (strip != null) {
            Box(
                modifier = Modifier
                    .align(Alignment.BottomEnd)
                    .padding(end = FEEDBACK_EDGE_INSET, bottom = FEEDBACK_EDGE_INSET)
                    .widthIn(max = strip),
            ) {
                message()
            }
        } else {
            // No deck is kept clear: the dialog takes every touch, and the message must stand below it.
            feedbackOverlayPlacement(deckHeightDp = 0.dp, unfolded = unfolded, creaseWidthPx = creaseWidthPx) {
                message()
            }
        }
    }
}

// What:     `internal val FEEDBACK_START_INSET: Dp = 16.dp` insets the reasoning text from its surface edge.
// Why:      The accepted study keeps 16dp between the floating message surface and its first element.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_START_INSET = 16; // dp
// ```
/** Inset between the leading surface edge and the first element of a message. */
internal val FEEDBACK_START_INSET: Dp = 16.dp

// What:     `internal val FEEDBACK_TEXT_VERTICAL_INSET: Dp = 8.dp` pads the reasoning text above and below.
// Why:      Two lines of body text need this vertical room to stay clear of the surface edges.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_TEXT_VERTICAL_INSET = 8; // dp
// ```
/** Vertical padding above and below the reasoning message's text. */
internal val FEEDBACK_TEXT_VERTICAL_INSET: Dp = 8.dp

// What:     `internal val FEEDBACK_TOUCH_TARGET: Dp = 48.dp` is the least height of the reasoning message.
// Why:      D83 and the accessibility floor keep every floating message at least one touch target tall.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_TOUCH_TARGET = 48; // dp
// ```
/** Minimum height of the reasoning message surface. */
internal val FEEDBACK_TOUCH_TARGET: Dp = 48.dp

// What:     `private val FEEDBACK_CORNER_RADIUS: Dp = 24.dp` rounds the reasoning message surface.
// Why:      The accepted study uses the same 24dp radius for every floating message.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_CORNER_RADIUS = 24;
// ```
/** Corner radius of the reasoning message surface. */
private val FEEDBACK_CORNER_RADIUS: Dp = 24.dp

// What:     `private val FEEDBACK_SHADOW_ELEVATION: Dp = 3.dp` lifts the reasoning message from the dialog scrim.
// Why:      The accepted study uses a 3dp shadow so a floating message reads as separate from what lies behind it.
//
// In TS you'd write (pseudocode):
// ```ts
// const FEEDBACK_SHADOW_ELEVATION = 3;
// ```
/** Shadow elevation that separates the reasoning message from the content beneath it. */
private val FEEDBACK_SHADOW_ELEVATION: Dp = 3.dp

// What:     `private fun Modifier.feedbackMessageContainer(color)` gives the reasoning message its shape, shadow
//           and fill.
// Why:      The notification question's message is not drawn by the shared Slint overlay, so it keeps its own
//           Material container.
//
// In TS you'd write (pseudocode):
// ```ts
// const feedbackMessageContainer = (color: string) => (el) => el
//   .shadow(3, rounded(24)).background(color, rounded(24));
// ```
/** The shape, shadow and fill the notification question's message stands on, in [color]. */
private fun Modifier.feedbackMessageContainer(color: Color): Modifier {
    /** Shape of the message container. */
    val shape = RoundedCornerShape(FEEDBACK_CORNER_RADIUS)
    return this
        .shadow(elevation = FEEDBACK_SHADOW_ELEVATION, shape = shape)
        .background(color = color, shape = shape)
}

/** Relative luminance that parts a dark surface from a light one. */
private const val HALF_LUMINANCE: Float = 0.5f

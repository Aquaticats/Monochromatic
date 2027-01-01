// What: the vertical scroll bar of the Slint list: a drawn track and thumb that reads a list's content-y and
// content-height and writes content-y while dragged or paged.
// Why: a listener can drag the thumb over a million rows and the thumb and list stay in step both ways.
package screensonce.runtime

// What: `androidx.compose.foundation.Canvas` draws the track and thumb without child layout nodes.
// Why: the scroll bar is a painted overlay that takes no room from rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Canvas } from '@compose/foundation';
// ```
import androidx.compose.foundation.Canvas
// What: `awaitEachGesture` and `awaitFirstDown` read pointer down, move and up events.
// Why: dragging the thumb must follow the finger without stealing a click on the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { awaitEachGesture, awaitFirstDown } from '@compose/foundation/gestures';
// ```
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
// What: `androidx.compose.material3.MaterialTheme` supplies the theme colors of the track and thumb.
// Why: the scroll bar follows the app's Material color roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.Composable` marks the scroll bar composable.
// Why: generated screens call it inside a composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` configures the scroll bar node.
// Why: size, tag and semantics attach through its modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.geometry.CornerRadius`, `Offset` and `Size` describe the drawn rectangles.
// Why: the track and rounded thumb are drawn at exact pixel rectangles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CornerRadius, Offset, Size } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
// What: `androidx.compose.ui.input.pointer.pointerInput` attaches the drag and page gesture handler.
// Why: pointer events on the thumb and track move the list's content-y.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pointerInput } from '@compose/ui/input/pointer';
// ```
import androidx.compose.ui.input.pointer.pointerInput
// What: `androidx.compose.ui.platform.LocalDensity` converts the scroll bar's logical sizes to pixels.
// Why: Slint scrollbar numbers are logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.semantics` gives the scroll bar its slider-like fraction and label.
// Why: TalkBack and tests read the current fraction as the thumb moves.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ProgressBarRangeInfo, contentDescription, progressBarRangeInfo, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.progressBarRangeInfo
import androidx.compose.ui.semantics.semantics
// What: `kotlin.math.max` keeps the thumb centered inside the bar's width.
// Why: a narrow bar still draws its thumb inside its own bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.max
// ```
import kotlin.math.max

// What: `SlintScrollbar` draws Slint's vertical scroll bar over a list and drives the list's content-y.
// Why: the player drags a thumb over a million rows and pages by a track click, with the thumb following scrolls.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintScrollbar(state, modifier = Modifier, minThumb = 48, touch = false)
// ```
@Composable
fun SlintScrollbar(
    // The list state whose content-y and content-height the scroll bar reads and writes.
    state: SlintListViewState,
    // The written geometry of the scroll bar node.
    modifier: Modifier = Modifier,
    // The shortest thumb height in logical pixels, Slint's 48 px touch rule.
    minThumb: Float = 48f,
    // Whether the bar is the thin non-interactive touch bar.
    touch: Boolean = false,
) {
    val colors = MaterialTheme.colorScheme
    val localDensity = LocalDensity.current
    val scale = localDensity.density
    val viewportHeight = state.viewportHeight
    val geometry = state.scrollbarGeometry(viewportHeight, minThumb)
    // What: `fraction` is the screen-reader and drawing fraction of the current scroll.
    // Why: reading it in composition makes the scroll bar follow every list scroll.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fraction = state.contentY / range;
    // ```
    val fraction = geometry.fraction
    val barModifier = modifier
        .semantics {
            contentDescription = "Scroll position"
            progressBarRangeInfo = ProgressBarRangeInfo(current = fraction, range = 0f..1f)
        }
        .pointerInput(state, minThumb, touch) {
            awaitEachGesture {
                val down = awaitFirstDown()
                if (touch) return@awaitEachGesture
                val heightLogical = size.height.toFloat() / scale
                val yLogical = down.position.y / scale
                val startGeometry = state.scrollbarGeometry(heightLogical, minThumb)
                if (!startGeometry.scrollable) return@awaitEachGesture
                val dragStartY = yLogical
                val dragThumbTop = startGeometry.thumbTop
                val dragging = yLogical >= startGeometry.thumbTop &&
                    yLogical <= startGeometry.thumbTop + startGeometry.thumbHeight
                if (!dragging) {
                    val direction = if (yLogical < startGeometry.thumbTop) 1f else -1f
                    val target = (state.contentY + direction * heightLogical * 0.9f)
                        .coerceIn(-startGeometry.range, 0f)
                    state.scrollToContentY(target)
                }
                down.consume()
                while (true) {
                    val event = awaitPointerEvent()
                    val change = event.changes.firstOrNull { pointer -> pointer.id == down.id } ?: break
                    if (!change.pressed) break
                    if (dragging && startGeometry.travel > 0f) {
                        val moved = change.position.y / scale - dragStartY
                        val newThumbTop = (dragThumbTop + moved).coerceIn(0f, startGeometry.travel)
                        val targetFraction = newThumbTop / startGeometry.travel
                        state.scrollToContentY(-startGeometry.range * targetFraction)
                        change.consume()
                    }
                }
            }
        }
    Canvas(modifier = barModifier) {
        val heightLogical = size.height / scale
        val drawn = computeScrollbarGeometry(state.contentY, state.contentHeight, heightLogical, minThumb)
        if (!drawn.scrollable) return@Canvas
        val trackWidth = 4f * scale
        val trackLeft = max(0f, (size.width - trackWidth) / 2f)
        drawRoundRect(
            color = colors.outlineVariant,
            topLeft = Offset(trackLeft, 0f),
            size = Size(trackWidth, size.height),
            cornerRadius = CornerRadius(trackWidth / 2f),
        )
        val thumbWidth = 4f * scale
        val thumbLeft = max(0f, (size.width - thumbWidth) / 2f)
        drawRoundRect(
            color = colors.outline,
            topLeft = Offset(thumbLeft, drawn.thumbTop * scale),
            size = Size(thumbWidth, drawn.thumbHeight * scale),
            cornerRadius = CornerRadius(thumbWidth / 2f),
        )
    }
}

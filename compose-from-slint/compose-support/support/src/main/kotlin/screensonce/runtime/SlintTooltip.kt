// What: the Compose tooltip that stands in for Slint's Tooltip: a hovering pointer shows its authored Tip after
// Slint's 500 ms delay and 8 px offset, and a device with no hovering pointer keeps the screen whole with no tip.
// Why: the player writes every tip as a Tooltip with a Tip child; Android mostly has no resting pointer, so the tip's
// part falls away there while the desktop keeps the tip.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.Box` sizes the hover target and wraps its content.
// Why: the tooltip observes pointer events over the target's own bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.runtime` remembers the pointer position, visibility and target origin.
// Why: hovering changes tooltip visibility and position without rebuilding the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, LaunchedEffect, getValue, mutableStateOf, remember, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` attaches the hover input and position tracking to the wrapper.
// Why: pointer input and the window origin sit on the one wrapper node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.geometry.Offset` holds pointer and target positions.
// Why: the tooltip is placed 8 logical pixels from the pointer inside the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset
// What: `androidx.compose.ui.input.pointer.PointerEventPass`, `PointerEventType` and `pointerInput` observe the pointer.
// Why: enter and move set the pointer position and exit clears it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PointerEventPass, PointerEventType, pointerInput } from '@compose/ui/input/pointer';
// ```
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
// What: `androidx.compose.ui.layout.onGloballyPositioned` reads the target's origin in the window.
// Why: the popup position provider works in window coordinates, while the pointer is local to the target.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onGloballyPositioned, positionInWindow } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onGloballyPositioned
// What: `androidx.compose.ui.layout.positionInWindow` converts the target's coordinates to window coordinates.
// Why: `onGloballyPositioned` hands local layout coordinates and this extension places them in the window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { positionInWindow } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.positionInWindow
// What: `androidx.compose.ui.platform.LocalDensity` converts logical pixels to Compose pixels.
// Why: Slint's delay and offset are in logical pixels and PopupPositionProvider returns device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.unit.IntOffset`, `IntRect`, `IntSize` and `LayoutDirection` type the position provider.
// Why: the provider's result and inputs use these Compose geometry types.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IntOffset, IntRect, IntSize, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
// What: `androidx.compose.ui.window.Popup`, `PopupPositionProvider` and `PopupProperties` draw the tip window.
// Why: the tip is a non-focusable popup near the pointer and does not take keyboard focus or outside clicks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Popup, PopupPositionProvider, PopupProperties } from '@compose/ui/window';
// ```
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
// What: `kotlinx.coroutines.delay` waits Slint TooltipArea's 500 ms hover delay.
// Why: a tip that appeared at once would flash under every passing pointer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { delay } from 'kotlinx.coroutines';
// ```
import kotlinx.coroutines.delay
// What: `kotlin.math.max`, `min` and `roundToInt` clamp the tip inside the window.
// Why: the tip stays whole near the screen edges and converts its offset to device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { max, min, roundToInt } from 'kotlin/math';
// ```
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

// What: `const val SLINT_TOOLTIP_DELAY_MS` is Slint TooltipArea's hover delay.
// Why: Slint's viewer showed its tip absent at 300 ms and present at 700 ms, matching this 500 ms default.
//
// In TS you'd write (pseudocode):
// ```ts
// const SLINT_TOOLTIP_DELAY_MS = 500;
// ```
private const val SLINT_TOOLTIP_DELAY_MS: Long = 500L

// What: `const val SLINT_TOOLTIP_OFFSET_PX` is Slint TooltipArea's pointer offset in logical pixels.
// Why: the authored tip stands 8 pixels from the pointer, as Slint's builtin element metadata names.
//
// In TS you'd write (pseudocode):
// ```ts
// const SLINT_TOOLTIP_OFFSET_PX = 8f;
// ```
private const val SLINT_TOOLTIP_OFFSET_PX: Float = 8f

// What: `fun SlintTooltip` wraps an element with its authored Tip as a hovering tooltip.
// Why: generated screens pass the authored Tip content and the element the Tooltip child belongs to, and the device
// capability decides whether a pointer can rest on it at all.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintTooltip(hasHover, windowWidth, windowHeight, modifier, tooltip, content) { ... }
// ```
@Composable
fun SlintTooltip(
    // True when the device offers a pointer that can hover and rest on an element.
    hasHover: Boolean,
    // Window width in logical pixels, used to keep the tip inside the window.
    windowWidth: Float,
    // Window height in logical pixels, used to keep the tip inside the window.
    windowHeight: Float,
    // Modifier applied to the hover target wrapper.
    modifier: Modifier = Modifier,
    // Whether the authored tooltip's condition holds; false draws no tip at all.
    enabled: Boolean = true,
    // The authored Tip content shown when the tip is visible.
    tooltip: @Composable () -> Unit,
    // The element that owns the tooltip.
    content: @Composable () -> Unit,
) {
    // Without a hovering pointer or with a false condition the tooltip's part falls away and only the element is drawn.
    if (!hasHover || !enabled) {
        Box(modifier = modifier) {
            content()
        }
        return
    }
    // The pointer position in the target's local logical pixels, or null when the pointer is outside.
    var pointer by remember { mutableStateOf<Offset?>(null) }
    // Whether the tip is currently visible.
    var visible by remember { mutableStateOf(false) }
    // The target's origin in the window's logical pixels.
    var origin by remember { mutableStateOf(Offset.Zero) }
    // Wait the hover delay before showing the tip and hide it at once when the pointer leaves.
    LaunchedEffect(pointer) {
        if (pointer == null) {
            visible = false
        } else {
            visible = false
            delay(SLINT_TOOLTIP_DELAY_MS)
            visible = true
        }
    }
    // A small logical-to-device density value for placement.
    val density = LocalDensity.current
    Box(
        modifier = modifier
            .onGloballyPositioned { coordinates ->
                val position = coordinates.positionInWindow()
                origin = Offset(
                    x = position.x / density.density,
                    y = position.y / density.density,
                )
            }
            .pointerInput(hasHover) {
                awaitPointerEventScope {
                    while (true) {
                        val event = awaitPointerEvent(PointerEventPass.Main)
                        when (event.type) {
                            PointerEventType.Enter,
                            PointerEventType.Move,
                            -> {
                                val local = event.changes.first().position
                                pointer = Offset(local.x / density.density, local.y / density.density)
                            }
                            PointerEventType.Exit -> pointer = null
                            else -> {}
                        }
                    }
                }
            },
    ) {
        content()
        // The tip is drawn only after the hover delay while the pointer rests on the target.
        val at = pointer
        if (visible && at != null) {
            // The tip's window position from the pointer, offset 8 px and clamped inside the window.
            val positionProvider = remember(at, origin, windowWidth, windowHeight, density) {
                object : PopupPositionProvider {
                    // What: `calculatePosition` answers the tip's window offset for its measured size.
                    // Why: the tip is kept inside the window using its real measured size.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // calculatePosition(anchorBounds, windowSize, layoutDirection, popupContentSize): IntOffset { ... }
                    // ```
                    override fun calculatePosition(
                        anchorBounds: IntRect,
                        windowSize: IntSize,
                        layoutDirection: LayoutDirection,
                        popupContentSize: IntSize,
                    ): IntOffset {
                        // The tip's measured size in logical pixels.
                        val logicalWidth = popupContentSize.width.toFloat() / density.density
                        val logicalHeight = popupContentSize.height.toFloat() / density.density
                        // The pointer in window logical pixels.
                        val pointerX = origin.x + at.x
                        val pointerY = origin.y + at.y
                        // Keep the tip 8 px past the pointer and whole inside the window, leaving an unanswered axis unclamped.
                        val wantedX = pointerX + SLINT_TOOLTIP_OFFSET_PX
                        val wantedY = pointerY + SLINT_TOOLTIP_OFFSET_PX
                        val x = if (windowWidth.isNaN()) wantedX else wantedX.coerceIn(0f, max(0f, windowWidth - logicalWidth))
                        val y = if (windowHeight.isNaN()) wantedY else wantedY.coerceIn(0f, max(0f, windowHeight - logicalHeight))
                        return IntOffset(
                            x = (x * density.density).roundToInt(),
                            y = (y * density.density).roundToInt(),
                        )
                    }
                }
            }
            Popup(
                popupPositionProvider = positionProvider,
                properties = PopupProperties(
                    focusable = false,
                    dismissOnBackPress = false,
                    dismissOnClickOutside = false,
                ),
            ) {
                tooltip()
            }
        }
    }
}

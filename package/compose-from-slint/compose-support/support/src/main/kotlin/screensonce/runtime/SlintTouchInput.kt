// What: the Compose touch area support: Slint's TouchArea pointer, hover, press, click, scroll and cursor behavior,
// with a hit target of at least 48 dp that leaves the picture beside it drawn at its own size.
// Why: a shared `.slint` screen binds hover, pressed, pointer events, clicks and wheel scrolls to its TouchAreas,
// and a finger on a phone must behave like the desktop pointer without clicking a row that was scrolled.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.Box` and `Alignment` hold the authored box and center an expanded target.
// Why: the touch area fills its Slint parent while its hit target can grow to 48 dp around the authored center.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, Alignment, fillMaxSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Alignment` centers the expanded target inside the authored box.
// Why: a 32 px picture stays where it was drawn while the 48 dp target grows around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment } from '@compose/ui';
// ```
import androidx.compose.ui.Alignment
// What: `androidx.compose.ui.Modifier` carries layout, pointer input, hover icon and positioning.
// Why: every touch area behavior attaches to one Compose node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.input.pointer` holds pointer events, passes, buttons, icons and pointerInput.
// Why: Slint's TouchArea callbacks are built from raw pointer down, move, up, cancel, hover and scroll events.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PointerEventPass, PointerEventType, PointerIcon, PointerType, isPrimaryPressed, isSecondaryPressed, isTertiaryPressed, isBackPressed, isForwardPressed, pointerHoverIcon, pointerInput } from '@compose/ui/input/pointer';
// ```
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.PointerIcon
import androidx.compose.ui.input.pointer.PointerType
import androidx.compose.ui.input.pointer.isBackPressed
import androidx.compose.ui.input.pointer.isForwardPressed
import androidx.compose.ui.input.pointer.isPrimaryPressed
import androidx.compose.ui.input.pointer.isSecondaryPressed
import androidx.compose.ui.input.pointer.isTertiaryPressed
import androidx.compose.ui.input.pointer.pointerHoverIcon
import androidx.compose.ui.input.pointer.pointerInput
// What: `androidx.compose.ui.layout.layout` and `onGloballyPositioned` grow the hit target and report the absolute place.
// Why: the touch target keeps the authored layout bounds while its hit region is 48 dp, and `absolute-position` is readable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout, onGloballyPositioned, positionInRoot } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
// What: `androidx.compose.ui.platform.LocalDensity` converts device pixels to Slint logical pixels.
// Why: pointer coordinates and touch targets are logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.unit.Constraints` and `dp` size the expanded pointer node.
// Why: the hit target is at least 48 dp in each direction.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
// What: `kotlin.math.abs` and `maxOf` build a nonzero touch finger id and enlarge a target dimension.
// Why: Slint says touch events carry a nonzero finger id and a target is at least 48 dp.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs; Math.max;
// ```
import kotlin.math.abs
import kotlin.math.max

// What: `enum class SlintPointerEventKind` is Slint's `PointerEventKind`.
// Why: a pointer-event callback checks whether the pointer went down, up, moved or was cancelled.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintPointerEventKind { Cancel, Down, Up, Move }
// ```
enum class SlintPointerEventKind {
    // The press was cancelled, such as when the area became disabled or a scroll took the pointer.
    Cancel,
    // A button or finger went down.
    Down,
    // A button or finger went up.
    Up,
    // The pointer moved.
    Move,
}

// What: `enum class SlintPointerEventButton` is Slint's `PointerEventButton`.
// Why: the player opens the track menu only for the right button.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintPointerEventButton { Other, Left, Right, Middle, Back, Forward }
// ```
enum class SlintPointerEventButton {
    // Any other button or a plain move.
    Other,
    // The left mouse button, or a touch finger.
    Left,
    // The right mouse button.
    Right,
    // The middle button.
    Middle,
    // The back button.
    Back,
    // The forward button.
    Forward,
}

// What: `enum class SlintMouseCursor` names the pointer cursors the player's `.slint` files set.
// Why: `mouse-cursor: pointer` turns the pointer into a hand while hovering a control.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintMouseCursor { Default, Pointer, Text, Crosshair, Grab, Grabbing, NotAllowed, None }
// ```
enum class SlintMouseCursor {
    // The normal arrow.
    Default,
    // No cursor.
    None,
    // A hand pointer.
    Pointer,
    // An I-beam.
    Text,
    // A crosshair.
    Crosshair,
    // A grab hand.
    Grab,
    // A grabbing hand.
    Grabbing,
    // A forbidden action cursor.
    NotAllowed,
}

// What: `data class SlintPointerEvent` is Slint's `PointerEvent`: kind, button, local coordinates and touch finger id.
// Why: a pointer-event callback reads the kind, the button and whether the pointer is a finger.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintPointerEvent = { kind: SlintPointerEventKind; button: SlintPointerEventButton; x: number; y: number; touchFingerId: number };
// ```
data class SlintPointerEvent(
    // What kind of pointer event this is.
    val kind: SlintPointerEventKind,
    // Which button caused or accompanied the event.
    val button: SlintPointerEventButton,
    // Mouse x inside the touch area in logical pixels.
    val x: Float,
    // Mouse y inside the touch area in logical pixels.
    val y: Float,
    // Nonzero for a touch finger, zero for a mouse.
    val touchFingerId: Int = 0,
)

// What: `data class SlintPointerScrollEvent` is Slint's `PointerScrollEvent`: wheel deltas and modifiers.
// Why: a scroll-event callback decides whether to accept a wheel event before its parent scrolls.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintPointerScrollEvent = { deltaX: number; deltaY: number };
// ```
data class SlintPointerScrollEvent(
    // Horizontal scroll in Slint logical pixels.
    val deltaX: Float,
    // Vertical scroll in Slint logical pixels.
    val deltaY: Float,
)

// What: `class SlintTouchAreaState` holds one TouchArea's written properties, state and callbacks.
// Why: generated screens bind these fields and callbacks to the TouchArea element.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTouchAreaState {
//   enabled = true; pressed = false; hasHover = false; mouseCursor = Default;
//   mouseX = 0; mouseY = 0; pressedX = 0; pressedY = 0; absoluteX = 0; absoluteY = 0;
//   clicked?: () => void; moved?: () => void; pointerEvent?: (event) => void; scrollEvent?: (event) => SlintEventResult;
// }
// ```
class SlintTouchAreaState {
    // Whether the area accepts touches.
    var enabled: Boolean by mutableStateOf(true)
    // Whether the primary button or a finger is currently held on the area.
    var pressed: Boolean by mutableStateOf(false)
    // Whether a mouse pointer is hovering the area.
    var hasHover: Boolean by mutableStateOf(false)
    // The pointer cursor shown while hovering.
    var mouseCursor: SlintMouseCursor by mutableStateOf(SlintMouseCursor.Default)
    // Mouse x inside the area in logical pixels.
    var mouseX: Float by mutableStateOf(0f)
    // Mouse y inside the area in logical pixels.
    var mouseY: Float by mutableStateOf(0f)
    // Mouse x at the moment of the last primary press.
    var pressedX: Float by mutableStateOf(0f)
    // Mouse y at the moment of the last primary press.
    var pressedY: Float by mutableStateOf(0f)
    // Absolute x of the area in its window in logical pixels.
    var absoluteX: Float by mutableStateOf(0f)
    // Absolute y of the area in its window in logical pixels.
    var absoluteY: Float by mutableStateOf(0f)
    // Fired on a click, a press released on the area without a parent scroll taking it.
    var clicked: (() -> Unit)? = null
    // Fired on each pointer move while a button or finger is held.
    var moved: (() -> Unit)? = null
    // Fired for every pointer down, up, move and cancel.
    var pointerEvent: ((SlintPointerEvent) -> Unit)? = null
    // Fired for wheel scrolls; accepting stops the parent from scrolling.
    var scrollEvent: ((SlintPointerScrollEvent) -> SlintEventResult)? = null
    // Fired when pressed flips, including a press and release inside one frame.
    var pressedChanged: (() -> Unit)? = null
    // Fired when hasHover flips.
    var hasHoverChanged: (() -> Unit)? = null

    // What: `updatePressed(value)` writes pressed and reports a flip.
    // Why: Slint's `changed pressed` sees both edges even when both happen before the next frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // updatePressed(value) { if (this.pressed !== value) { this.pressed = value; this.pressedChanged?.(); } }
    // ```
    internal fun updatePressed(value: Boolean) {
        if (pressed != value) {
            pressed = value
            pressedChanged?.invoke()
        }
    }

    // What: `updateHover(value)` writes hasHover and reports a flip.
    // Why: Slint's `changed has-hover` fires at each hover edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // updateHover(value) { if (this.hasHover !== value) { this.hasHover = value; this.hasHoverChanged?.(); } }
    // ```
    internal fun updateHover(value: Boolean) {
        if (hasHover != value) {
            hasHover = value
            hasHoverChanged?.invoke()
        }
    }
}

// What: `class SlintTouchGesture` keeps one pressed pointer's state between the Main and Final pointer passes.
// Why: the Final pass sees whether a scrollable parent consumed the drag, so a scrolled row cancels its press and is not clicked.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTouchGesture { active = false; pointerId = 0; button = Other; pressed = false; clickCandidate = false; cancelled = false; touchFingerId = 0; }
// ```
private class SlintTouchGesture {
    // Whether a pointer press is being followed.
    var active: Boolean = false
    // The Compose pointer id being followed.
    var pointerId: Long = 0L
    // The button of the active press.
    var button: SlintPointerEventButton = SlintPointerEventButton.Other
    // Whether the press set the `pressed` property (primary button or touch).
    var primary: Boolean = false
    // Whether a release inside the area may click it.
    var clickCandidate: Boolean = false
    // Whether a parent scrollable consumed movement during this press.
    var cancelledByParent: Boolean = false
    // Slint's touch finger id for this press, or zero for a mouse.
    var touchFingerId: Int = 0
    // The press's horizontal place inside the target in logical pixels.
    var downX: Float = 0f
    // The press's vertical place inside the target in logical pixels.
    var downY: Float = 0f

    // What: `reset()` clears this press's state after a release or cancel.
    // Why: the next press starts fresh with no old pointer or cancellation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reset() { this.active = false; this.clickCandidate = false; this.primary = false; this.cancelledByParent = false; this.touchFingerId = 0; }
    // ```
    fun reset() {
        active = false
        pointerId = 0L
        button = SlintPointerEventButton.Other
        primary = false
        clickCandidate = false
        cancelledByParent = false
        touchFingerId = 0
        downX = 0f
        downY = 0f
    }
}

// What: `endActivePressAsCancelled(state)` clears pressed and hover and reports one Cancel pointer event.
// Why: Slint's TouchArea on MouseEvent::Exit sets pressed false and, when it was grabbed, sends Cancel with button Other.
//
// In TS you'd write (pseudocode):
// ```ts
// function endActivePressAsCancelled(state) { const wasPressed = state.pressed; state.updatePressed(false); state.updateHover(false); if (wasPressed) state.pointerEvent?.(new SlintPointerEvent(Cancel, Other, state.mouseX, state.mouseY, 0)); }
// ```
private fun endActivePressAsCancelled(state: SlintTouchAreaState) {
    // Whether this press had set the pressed property before it was taken away.
    val wasPressed = state.pressed
    // Slint clears pressed on Exit before its Cancel callback.
    state.updatePressed(false)
    // Slint clears hover on Exit too.
    state.updateHover(false)
    // A pressed area reports Cancel once, with no finger id, as Slint's TouchArea does.
    if (wasPressed) {
        state.pointerEvent?.invoke(
            SlintPointerEvent(
                kind = SlintPointerEventKind.Cancel,
                button = SlintPointerEventButton.Other,
                x = state.mouseX,
                y = state.mouseY,
                touchFingerId = 0,
            ),
        )
    }
}

// What: `pointerIconFor(cursor)` maps Slint's cursor names to Compose pointer icons.
// Why: a mouse pointer hovering a button shows a hand on the desktop and on a desktop-mode Android device.
//
// In TS you'd write (pseudocode):
// ```ts
// function pointerIconFor(cursor: SlintMouseCursor): PointerIcon { switch (cursor) { case Pointer: return PointerIcon.Hand; ... } }
// ```
private fun pointerIconFor(cursor: SlintMouseCursor): PointerIcon = when (cursor) {
    SlintMouseCursor.Pointer, SlintMouseCursor.Grab, SlintMouseCursor.Grabbing -> PointerIcon.Hand
    SlintMouseCursor.Text -> PointerIcon.Text
    SlintMouseCursor.Crosshair -> PointerIcon.Crosshair
    else -> PointerIcon.Default
}

// What: `expandedTouchTarget(minPx)` makes the pointer node at least `minPx` in each direction.
// Why: a 32 px picture keeps its drawn size while the touch target grows to 48 dp around it, and taller content
//      keeps its own height instead of being fixed to the 48 dp target.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.expandedTouchTarget(minPx: number): Modifier { return this.layout((m, c) => {
//   const boundedW = c.hasBoundedWidth, boundedH = c.hasBoundedHeight;
//   const w = boundedW ? Math.max(c.maxWidth, minPx) : minPx;
//   const h = boundedH ? Math.max(c.maxHeight, minPx) : minPx;
//   const p = m.measure({ minWidth: w, maxWidth: boundedW ? w : c.maxWidth, minHeight: h, maxHeight: boundedH ? h : c.maxHeight });
//   const outW = boundedW ? w : Math.max(w, p.width), outH = boundedH ? h : Math.max(h, p.height);
//   return layout(outW, outH) { p.place(0, 0) };
// }); }
// ```
private fun Modifier.expandedTouchTarget(minPx: Int): Modifier = this.layout { measurable, constraints ->
    // Whether the parent fixes this axis, in which case the target fills that authored box.
    val widthIsBounded = constraints.hasBoundedWidth
    // Whether the parent fixes this axis, in which case the target fills that authored box.
    val heightIsBounded = constraints.hasBoundedHeight
    // The width the target keeps: the parent's box or the minimum touch target.
    val leastWidth = if (widthIsBounded) maxOf(constraints.maxWidth, minPx) else minPx
    // The height the target keeps: the parent's box or the minimum touch target.
    val leastHeight = if (heightIsBounded) maxOf(constraints.maxHeight, minPx) else minPx
    // What: `placeable` measures the content at the target's least size within the parent's room.
    // Why: a bounded axis fills its authored box, while an unbounded axis lets taller content keep its height.
    val placeable = measurable.measure(
        Constraints(
            minWidth = leastWidth,
            maxWidth = if (widthIsBounded) leastWidth else constraints.maxWidth,
            minHeight = leastHeight,
            maxHeight = if (heightIsBounded) leastHeight else constraints.maxHeight,
        ),
    )
    // The target's width follows the authored box when bounded, else the content at least the minimum.
    val width = if (widthIsBounded) leastWidth else maxOf(leastWidth, placeable.width)
    // The target's height follows the authored box when bounded, else the content at least the minimum.
    val height = if (heightIsBounded) leastHeight else maxOf(leastHeight, placeable.height)
    // Place the measured content at the target's origin.
    layout(width, height) {
        placeable.place(0, 0)
    }
}

// What: `SlintTouchArea(state, modifier, minimumTarget)` draws and drives one TouchArea.
// Why: generated screens call it for each TouchArea element and bind its state and callbacks.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintTouchArea(state: SlintTouchAreaState, modifier = Modifier, minimumTarget = 48f, content = {}) { ... }
// ```
@Composable
fun SlintTouchArea(
    // The TouchArea's properties, state and callbacks.
    state: SlintTouchAreaState,
    // Semantics, tags and other modifiers applied to the pointer target node.
    modifier: Modifier = Modifier,
    // The shortest hit target in logical pixels.
    minimumTarget: Float = 48f,
    // Any authored child, such as a tooltip.
    content: @Composable () -> Unit = { },
) {
    // The density converting pointer pixels to logical pixels.
    val density = LocalDensity.current
    // The density value as a number.
    val scale = density.density
    // The minimum target in device pixels.
    val minimumTargetPx = with(density) { minimumTarget.dp.roundToPx() }
    // The one press state shared by the Main and Final pointer passes.
    val gesture = remember { SlintTouchGesture() }
    // The pointer icon of the current cursor property.
    val icon = pointerIconFor(state.mouseCursor)
    // The nearest scroll container's wheel callback, or null outside a SlintScrollContainer.
    val wheelScroll = LocalSlintWheelScroll.current
    // The authored box fills its Slint parent; the pointer node may grow to 48 dp centered inside it.
    Box(
        modifier = Modifier.fillMaxSize(),
        contentAlignment = Alignment.Center,
    ) {
        Box(
            modifier = Modifier
                .expandedTouchTarget(minimumTargetPx)
                .then(modifier)
                .onGloballyPositioned { coordinates ->
                    // The area's absolute place in Slint's logical pixels.
                    val position = coordinates.positionInRoot()
                    state.absoluteX = position.x / scale
                    state.absoluteY = position.y / scale
                }
                .pointerHoverIcon(icon)
                .pointerInput(state.enabled, wheelScroll) {
                    System.err.println("DBG startTouch state=$state enabled=${state.enabled} wheel=$wheelScroll")
                    try {
                    // Wait on each pointer event in the Main pass, where the touch area runs before its parents.
                    awaitPointerEventScope {
                        while (true) {
                            // The pointer event in the Main pass.
                            val event = awaitPointerEvent(PointerEventPass.Main)
                            // The first change of this event.
                            val change = event.changes.firstOrNull() ?: continue
                            // The pointer position in logical pixels inside the target.
                            val x = change.position.x / scale
                            val y = change.position.y / scale
                            // Whether this pointer is a touch finger.
                            val isTouch = change.type == PointerType.Touch
                            // Slint's nonzero touch finger id, or zero for a mouse.
                            val fingerId = if (isTouch) abs(change.id.hashCode()) + 1 else 0
                            // The button this event carries.
                            val button = when {
                                change.type == PointerType.Touch || event.buttons.isPrimaryPressed -> SlintPointerEventButton.Left
                                event.buttons.isSecondaryPressed -> SlintPointerEventButton.Right
                                event.buttons.isTertiaryPressed -> SlintPointerEventButton.Middle
                                event.buttons.isBackPressed -> SlintPointerEventButton.Back
                                event.buttons.isForwardPressed -> SlintPointerEventButton.Forward
                                else -> SlintPointerEventButton.Other
                            }
                            when (event.type) {
                                PointerEventType.Enter -> {
                                    state.updateHover(true)
                                    state.mouseX = x
                                    state.mouseY = y
                                }
                                PointerEventType.Exit -> {
                                    state.updateHover(false)
                                }
                                PointerEventType.Press -> {
                                    System.err.println("DBG press state=$state x=$x y=$y")
                                    state.mouseX = x
                                    state.mouseY = y
                                    gesture.reset()
                                    gesture.active = true
                                    gesture.pointerId = change.id.value
                                    gesture.button = button
                                    gesture.touchFingerId = fingerId
                                    gesture.downX = x
                                    gesture.downY = y
                                    gesture.primary = button == SlintPointerEventButton.Left
                                    gesture.clickCandidate = gesture.primary
                                    if (gesture.primary) {
                                        state.updatePressed(true)
                                        state.pressedX = x
                                        state.pressedY = y
                                    }
                                    // A press claims the pointer so a parent FocusScope does not also focus.
                                    change.consume()
                                    state.pointerEvent?.invoke(
                                        SlintPointerEvent(
                                            kind = SlintPointerEventKind.Down,
                                            button = button,
                                            x = x,
                                            y = y,
                                            touchFingerId = fingerId,
                                        ),
                                    )
                                }
                                PointerEventType.Move -> {
                                    state.mouseX = x
                                    state.mouseY = y
                                    if (gesture.active) {
                                        // A held pointer reports moves until a scrolling parent cancels its press.
                                        if (gesture.pointerId == change.id.value && !gesture.cancelledByParent) {
                                            state.moved?.invoke()
                                            state.pointerEvent?.invoke(
                                                SlintPointerEvent(
                                                    kind = SlintPointerEventKind.Move,
                                                    button = gesture.button,
                                                    x = x,
                                                    y = y,
                                                    touchFingerId = gesture.touchFingerId,
                                                ),
                                            )
                                        }
                                    } else {
                                        // A hovering mouse also reports pointer-event move.
                                        state.pointerEvent?.invoke(
                                            SlintPointerEvent(
                                                kind = SlintPointerEventKind.Move,
                                                button = SlintPointerEventButton.Other,
                                                x = x,
                                                y = y,
                                                touchFingerId = fingerId,
                                            ),
                                        )
                                    }
                                }
                                PointerEventType.Release -> {
                                    System.err.println("DBG release state=$state active=${gesture.active} id=${change.id.value} pid=${gesture.pointerId} cancelled=${gesture.cancelledByParent}")
                                    state.mouseX = x
                                    state.mouseY = y
                                    if (gesture.active && gesture.pointerId == change.id.value) {
                                        if (gesture.cancelledByParent) {
                                            // A cancelled press already reported Cancel and has no up or click.
                                            gesture.reset()
                                        } else {
                                            // The target's logical size, to tell a release inside from one outside.
                                            val width = size.width / scale
                                            val height = size.height / scale
                                            // Whether this release is on the target.
                                            val inside = x >= 0f && x <= width && y >= 0f && y <= height
                                            val clicks = gesture.clickCandidate && gesture.primary && inside
                                            if (clicks) {
                                                state.clicked?.invoke()
                                            }
                                            if (gesture.primary) {
                                                state.updatePressed(false)
                                            }
                                            state.pointerEvent?.invoke(
                                                SlintPointerEvent(
                                                    kind = SlintPointerEventKind.Up,
                                                    button = gesture.button,
                                                    x = x,
                                                    y = y,
                                                    touchFingerId = gesture.touchFingerId,
                                                ),
                                            )
                                            // The release is claimed like the press.
                                            change.consume()
                                            gesture.reset()
                                        }
                                    }
                                }
                                PointerEventType.Scroll -> {
                                    // The wheel deltas in Slint's sign: a wheel-down is a negative delta-y.
                                    val deltaX = -change.scrollDelta.x / scale
                                    val deltaY = -change.scrollDelta.y / scale
                                    // Slint forwards the wheel to the parent unless the callback accepts it.
                                    val result = state.scrollEvent?.invoke(
                                        SlintPointerScrollEvent(deltaX = deltaX, deltaY = deltaY),
                                    ) ?: SlintEventResult.Reject
                                    if (result == SlintEventResult.Accept) {
                                        change.consume()
                                    } else if (wheelScroll != null) {
                                        // The parent is a SlintScrollContainer, so hand it the Slint pixel delta rather
                                        // than letting Compose multiply the wheel by Android's scroll factor.
                                        change.consume()
                                        wheelScroll(change.scrollDelta.x, change.scrollDelta.y)
                                    }
                                }
                                else -> {
                                    state.mouseX = x
                                    state.mouseY = y
                                }
                            }
                        }
                    }
                    } finally {
                        System.err.println("DBG finally state=$state active=${gesture.active} cancelled=${gesture.cancelledByParent}")
                        // Becoming disabled while pressed cancels the press and clears hover, as Slint documents.
                        if (gesture.active) {
                            if (!gesture.cancelledByParent) {
                                endActivePressAsCancelled(state)
                            } else {
                                state.updateHover(false)
                            }
                            gesture.reset()
                        }
                    }
                }
                .pointerInput(state.enabled) {
                    // Watch the Final pass for a parent scrollable consuming movement past the touch slop.
                    awaitPointerEventScope {
                        // The touch slop in logical pixels, used to leave a press inside it alone.
                        val touchSlop = viewConfiguration.touchSlop / scale
                        while (true) {
                            // The pointer event after all Main handlers ran.
                            val event = awaitPointerEvent(PointerEventPass.Final)
                            if (gesture.active && !gesture.cancelledByParent &&
                                event.type == PointerEventType.Move &&
                                event.changes.any { consumedChange ->
                                    if (consumedChange.id.value != gesture.pointerId || !consumedChange.isConsumed) {
                                        return@any false
                                    }
                                    // The pointer's distance from where the press began.
                                    val dx = consumedChange.position.x / scale - gesture.downX
                                    val dy = consumedChange.position.y / scale - gesture.downY
                                    return@any dx * dx + dy * dy > touchSlop * touchSlop
                                }
                            ) {
                                // A scrolling parent took this press past the slop: report Slint's Cancel once.
                                gesture.cancelledByParent = true
                                endActivePressAsCancelled(state)
                            }
                        }
                    }
                },
        ) {
            content()
        }
    }
}

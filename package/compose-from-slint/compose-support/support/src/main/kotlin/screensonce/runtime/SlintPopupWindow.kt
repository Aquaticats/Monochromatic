// What: the Compose popup that holds a Slint PopupWindow and its content: its place and clamped place,
// its show() and close() functions, its close-policy, focus going in and coming back, Escape and Back.
// Why: Slint's PopupWindow places a menu at authored window coordinates, pulls it inside the window, closes it by
// its close-policy and returns focus; Android also has insets, a fold and a back gesture to hold.
package screensonce.runtime

// What: `androidx.compose.foundation.focusable` makes the popup root a keyboard and screen-reader focus stop.
// Why: an open popup takes focus so keys, TalkBack and the back gesture stay with the popup.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusable } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusable
// What: `androidx.compose.foundation.verticalScroll` and `rememberScrollState` scroll a menu taller than its side.
// Why: a menu taller than the screen or the folded side must still reach every row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { rememberScrollState, verticalScroll } from '@compose/foundation';
// ```
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
// What: `androidx.compose.foundation.layout.Box`, `width`, `height`, `widthIn` and `heightIn` size the popup viewport.
// Why: the popup content is clipped to the safe side of the screen and can grow inside its measured bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, height, heightIn, width, widthIn } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
// What: `androidx.compose.runtime` holds the open state, remembered effect and composition lifecycle.
// Why: show() and close() change a state read by composition, and focus moves once per open or close.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, DisposableEffect, LaunchedEffect, Stable, getValue, mutableStateOf, remember, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.Stable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` configures the popup root.
// Why: size, clipping, focus, keys and pointer input attach to the popup's one root node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.draw.clipToBounds` clips content that overflows the popup's viewport.
// Why: a popup wider or taller than the screen shows only the part inside the window, as Slint clips it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clipToBounds } from '@compose/ui';
// ```
import androidx.compose.ui.draw.clipToBounds
// What: `androidx.compose.ui.focus.FocusRequester` focuses the popup on open and the previous element on close.
// Why: Slint takes focus from the parent when a popup opens and gives it back on close.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRequester } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusRequester
// What: `androidx.compose.ui.focus.focusRequester` binds a FocusRequester to the popup root.
// Why: the effect requests focus after the popup root is attached.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusRequester } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.focusRequester
// What: `androidx.compose.ui.input.key.Key`, `KeyEventType`, `onPreviewKeyEvent` and `key` handle Escape.
// Why: Escape closes the popup when its close-policy allows it, before the content sees it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// import { KeyEventType, onPreviewKeyEvent } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
// What: `androidx.compose.ui.input.pointer.PointerEventPass`, `PointerEventType` and `pointerInput` observe clicks.
// Why: the default close-on-click policy closes on a release inside the popup after the row's click ran.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PointerEventPass, PointerEventType, pointerInput } from '@compose/ui/input/pointer';
// ```
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.pointerInput
// What: `androidx.compose.ui.platform.LocalDensity` converts Slint logical pixels to Compose pixels.
// Why: popup positions are authored in logical pixels while PopupPositionProvider returns device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.platform.LocalFocusManager` clears the parent window's focus when a popup opens.
// Why: Slint takes focus from the parent on open; the parent must stop reporting its old element as focused.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalFocusManager } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalFocusManager
// What: `androidx.compose.ui.unit` supplies `dp`, `Density`, `IntOffset`, `IntRect`, `IntSize` and `LayoutDirection`.
// Why: the position provider's types and the dp sizes of the viewport come from these units.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, IntOffset, IntRect, IntSize, LayoutDirection, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntRect
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: `androidx.compose.ui.window.Popup`, `PopupPositionProvider` and `PopupProperties` host the Compose popup.
// Why: the popup is its own Compose window, positioned by our provider and dismissing by its properties.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Popup, PopupPositionProvider, PopupProperties } from '@compose/ui/window';
// ```
import androidx.compose.ui.window.Popup
import androidx.compose.ui.window.PopupPositionProvider
import androidx.compose.ui.window.PopupProperties
// What: `kotlin.math.max`, `min` and `roundToInt` clamp the popup into its safe region.
// Why: clamping and pixel rounding need whole-number safe arithmetic.
//
// In TS you'd write (pseudocode):
// ```ts
// import { max, min, roundToInt } from 'kotlin/math';
// ```
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

// What: `enum class SlintPopupClosePolicy` is Slint's PopupClosePolicy: when a click or Escape closes the popup.
// Why: the authored close-policy property maps one-to-one to these three Slint values.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintPopupClosePolicy { CloseOnClick, CloseOnClickOutside, NoAutoClose }
// ```
enum class SlintPopupClosePolicy {
    // Slint's default: a click inside or outside or Escape closes the popup.
    CloseOnClick,
    // A click outside or Escape closes the popup; an inside click leaves it open.
    CloseOnClickOutside,
    // Only close() closes the popup; clicks and Escape leave it open.
    NoAutoClose,
}

// What: `class SlintPopupWindowState` holds one popup's is-open state and its show() and close() functions.
// Why: Slint's PopupWindow has an is-open output and show()/close(), and generated screens read and call them.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintPopupWindowState {
//   isOpen = false;
//   show() { this.isOpen = true; }
//   close() { this.isOpen = false; }
// }
// ```
@Stable
class SlintPopupWindowState(initialOpen: Boolean = false) {
    // What: `var isOpen: Boolean` is Slint's `is-open` output; true while the popup is on screen.
    // Why: the screen reads it to hide or show the popup and to bind its own opened state, and it is Compose state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let isOpen = false;
    // ```
    var isOpen: Boolean by mutableStateOf(initialOpen)
        private set

    // What: `fun show()` opens the popup as Slint's show() function does.
    // Why: an authored click or init calls show() and the popup appears on the next composition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // show(): void { isOpen = true; }
    // ```
    fun show() {
        isOpen = true
    }

    // What: `fun close()` closes the popup as Slint's close() function does.
    // Why: a menu row selection or Escape calls close() and the popup leaves the screen and returns focus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // close(): void { isOpen = false; }
    // ```
    fun close() {
        isOpen = false
    }
}

// What: `data class SlintPopupPlacement` holds one popup's clamped place and the safe region it must stay in.
// Why: the same rule gives the viewport's maximum size before measuring and the window offset after measuring.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintPopupPlacement = { x: number; y: number; maxWidth: number; maxHeight: number };
// ```
internal data class SlintPopupPlacement(
    // Left edge of the popup in window logical pixels.
    val x: Float,
    // Top edge of the popup in window logical pixels.
    val y: Float,
    // Width of the safe region the popup stays in.
    val maxWidth: Float,
    // Height of the safe region the popup stays in.
    val maxHeight: Float,
)

// What: `fun placeSlintPopup(...)` clamps a popup into the window's safe region and keeps it off the fold band.
// Why: Slint's viewer clamps a 400x300 window popup to [0, 400 - width] and [0, 300 - height];
// Android adds insets and a fold, lying or upright, that the popup must not cross.
//
// In TS you'd write (pseudocode):
// ```ts
// function placeSlintPopup(x, y, popupWidth, popupHeight, windowWidth, windowHeight, insetLeft, insetRight, insetTop, insetBottom, foldTop, foldBottom, foldLeft, foldRight): SlintPopupPlacement
// ```
internal fun placeSlintPopup(
    // Authored left edge in window logical pixels.
    x: Float,
    // Authored top edge in window logical pixels.
    y: Float,
    // Measured popup width in logical pixels.
    popupWidth: Float,
    // Measured popup height in logical pixels.
    popupHeight: Float,
    // Window width in logical pixels.
    windowWidth: Float,
    // Window height in logical pixels.
    windowHeight: Float,
    // Left system or gesture inset in logical pixels.
    insetLeft: Float = 0f,
    // Right system or gesture inset in logical pixels.
    insetRight: Float = 0f,
    // Top system inset in logical pixels.
    insetTop: Float = 0f,
    // Bottom system or keyboard inset in logical pixels.
    insetBottom: Float = 0f,
    // Top of the fold band in window logical pixels, or NaN when the device reports no fold.
    foldTop: Float = Float.NaN,
    // Bottom of the fold band in window logical pixels, or NaN when the device reports no fold.
    foldBottom: Float = Float.NaN,
    // Left of the upright fold band in window logical pixels, or NaN when there is no upright fold.
    foldLeft: Float = Float.NaN,
    // Right of the upright fold band in window logical pixels, or NaN when there is no upright fold.
    foldRight: Float = Float.NaN,
): SlintPopupPlacement {
    // Whether a lying fold band across the height was named by either of its edges.
    val hasLyingFold = !foldTop.isNaN() || !foldBottom.isNaN()
    // Whether an upright fold band across the width was named by either of its edges.
    val hasUprightFold = !foldLeft.isNaN() || !foldRight.isNaN()
    // One popup cannot stay on one side of both a lying fold and an upright fold.
    require(!(hasLyingFold && hasUprightFold)) {
        "a popup cannot be placed against both a lying fold and an upright fold"
    }
    // What: `finiteX`, `finiteY`, `finitePopupWidth` and `finitePopupHeight` treat an unmeasured length as zero.
    // Why: a popup place or measured size that reads an assigned width or height before the first measure is not a
    // number, and the comparisons, clamps and rounding below would fail on it.
    val finiteX = if (x.isFinite()) x else 0f
    val finiteY = if (y.isFinite()) y else 0f
    val finitePopupWidth = if (popupWidth.isFinite()) popupWidth else 0f
    val finitePopupHeight = if (popupHeight.isFinite()) popupHeight else 0f
    // The safe region's four edges after insets, never inverted; an unanswered window size leaves its axis unclamped.
    val safeLeft = max(0f, insetLeft)
    val safeRight = if (windowWidth.isNaN()) Float.POSITIVE_INFINITY else max(safeLeft, windowWidth - insetRight)
    val safeTop = max(0f, insetTop)
    val safeBottom = if (windowHeight.isNaN()) Float.POSITIVE_INFINITY else max(safeTop, windowHeight - insetBottom)
    // The chosen horizontal region; it starts as the whole safe width.
    var regionLeft = safeLeft
    var regionRight = safeRight
    // An upright fold band splits the width into a left and a right side; the authored x picks the side.
    if (!foldLeft.isNaN() && !foldRight.isNaN() && foldRight > foldLeft) {
        // The left side runs from the safe left to the fold's left edge.
        val leftRight = min(safeRight, max(safeLeft, foldLeft))
        // The right side runs from the fold's right edge to the safe right.
        val rightLeft = max(safeLeft, min(safeRight, foldRight))
        // The width available on each side of the fold.
        val leftWidth = max(0f, leftRight - safeLeft)
        val rightWidth = max(0f, safeRight - rightLeft)
        // Choose the side containing the authored left edge; inside the band or with one empty side, take the roomier side.
        val chooseLeft = when {
            leftWidth <= 0f && rightWidth > 0f -> false
            rightWidth <= 0f && leftWidth > 0f -> true
            finiteX <= foldLeft -> true
            finiteX >= foldRight -> false
            else -> leftWidth >= rightWidth
        }
        if (chooseLeft) {
            regionLeft = safeLeft
            regionRight = leftRight
        } else {
            regionLeft = rightLeft
            regionRight = safeRight
        }
    }
    // The chosen vertical region; it starts as the whole safe height.
    var regionTop = safeTop
    var regionBottom = safeBottom
    // A fold band splits the height into an upper and a lower side; the authored y picks the side.
    if (!foldTop.isNaN() && !foldBottom.isNaN() && foldBottom > foldTop) {
        // The upper side runs from the safe top to the fold's top edge.
        val upperBottom = min(safeBottom, max(safeTop, foldTop))
        // The lower side runs from the fold's bottom edge to the safe bottom.
        val lowerTop = max(safeTop, min(safeBottom, foldBottom))
        // The height available on each side of the fold.
        val upperHeight = max(0f, upperBottom - safeTop)
        val lowerHeight = max(0f, safeBottom - lowerTop)
        // Choose the side containing the authored top edge; inside the band or with one empty side, take the roomier side.
        val chooseUpper = when {
            upperHeight <= 0f && lowerHeight > 0f -> false
            lowerHeight <= 0f && upperHeight > 0f -> true
            finiteY <= foldTop -> true
            finiteY >= foldBottom -> false
            else -> upperHeight >= lowerHeight
        }
        if (chooseUpper) {
            regionTop = safeTop
            regionBottom = upperBottom
        } else {
            regionTop = lowerTop
            regionBottom = safeBottom
        }
    }
    // The safe width and height the popup may occupy on its chosen sides.
    val maxWidth = max(0f, regionRight - regionLeft)
    val maxHeight = max(0f, regionBottom - regionTop)
    // Slint's measured clamp inside the chosen sides: never past the right or bottom edge, never negative.
    val maxX = max(regionLeft, regionRight - finitePopupWidth)
    val maxY = max(regionTop, regionBottom - finitePopupHeight)
    val placedX = finiteX.coerceIn(regionLeft, maxX)
    val placedY = finiteY.coerceIn(regionTop, maxY)
    return SlintPopupPlacement(
        x = placedX,
        y = placedY,
        maxWidth = maxWidth,
        maxHeight = maxHeight,
    )
}

// What: `val LocalSlintRootFocus` is the focus requester of the nearest screen root's focus group.
// Why: a generated screen's root holds a focus group so a popup without a return element restores its previous focus.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintRootFocus = createContext<FocusRequester | null>(null);
// ```
val LocalSlintRootFocus = compositionLocalOf<FocusRequester?> { null }

// What: `class SlintPopupTapTracker` remembers one pointer gesture's start and whether it became a scroll or drag.
// Why: a release closes a CloseOnClick popup only when the whole gesture stayed a tap on its row.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintPopupTapTracker {
//   tracking = false; downX = 0; downY = 0; dragged = false;
//   scrollAtDown = false; scrollValueAtDown = 0; scrolled = false; releaseWasTap = false;
// }
// ```
private class SlintPopupTapTracker {
    // Whether a finger is currently down in the popup.
    var tracking: Boolean = false
    // X where the finger went down, in popup pixels.
    var downX: Float = 0f
    // Y where the finger went down, in popup pixels.
    var downY: Float = 0f
    // Whether the finger moved farther than touch slop from where it went down.
    var dragged: Boolean = false
    // Whether the menu was already scrolling or flinging when the finger went down.
    var scrollAtDown: Boolean = false
    // The menu's scroll offset when the finger went down.
    var scrollValueAtDown: Int = 0
    // Whether the menu's scroll offset changed during the gesture.
    var scrolled: Boolean = false
    // Whether the last release finished a tap that should close a CloseOnClick popup.
    var releaseWasTap: Boolean = false
}

// What: `fun SlintPopupWindow` draws one Slint PopupWindow in a Compose Popup.
// Why: generated screens call it with the written x, y, width, height and close-policy, and the player's song menu
// stands where Slint puts it, closes when Slint closes it, and returns focus.
// Beyond Slint: Slint's popup itself never scrolls, so this popup keeps a CloseOnClick menu open after a drag,
// a scroll or a tap that only stops a fling, where Slint would close it on the release.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintPopupWindow(state, x, y, windowWidth, windowHeight, modifier, width, height, closePolicy, insetLeft, insetRight, insetTop, insetBottom, foldTop, foldBottom, foldLeft, foldRight, returnFocus, content) { ... }
// ```
@Composable
fun SlintPopupWindow(
    // The popup's is-open state and show()/close() functions.
    state: SlintPopupWindowState,
    // Authored left edge in window logical pixels.
    x: Float,
    // Authored top edge in window logical pixels.
    y: Float,
    // Window width in logical pixels.
    windowWidth: Float,
    // Window height in logical pixels.
    windowHeight: Float,
    // Modifier applied to the popup root, where test tags and semantics live.
    modifier: Modifier = Modifier,
    // Authored popup width in logical pixels, or NaN when it follows the content.
    width: Float = Float.NaN,
    // Authored popup height in logical pixels, or NaN when it follows the content.
    height: Float = Float.NaN,
    // When a click or Escape closes the popup.
    closePolicy: SlintPopupClosePolicy = SlintPopupClosePolicy.CloseOnClick,
    // Left system or gesture inset in logical pixels.
    insetLeft: Float = 0f,
    // Right system or gesture inset in logical pixels.
    insetRight: Float = 0f,
    // Top system inset in logical pixels.
    insetTop: Float = 0f,
    // Bottom system or keyboard inset in logical pixels.
    insetBottom: Float = 0f,
    // Top of the fold band in window logical pixels, or NaN when there is no fold.
    foldTop: Float = Float.NaN,
    // Bottom of the fold band in window logical pixels, or NaN when there is no fold.
    foldBottom: Float = Float.NaN,
    // Left of the upright fold band in window logical pixels, or NaN when there is no upright fold.
    foldLeft: Float = Float.NaN,
    // Right of the upright fold band in window logical pixels, or NaN when there is no upright fold.
    foldRight: Float = Float.NaN,
    // Element that had focus before the popup opened and takes it back when the popup closes, if given.
    returnFocus: FocusRequester? = null,
    // The popup's content.
    content: @Composable () -> Unit,
) {
    // The parent window's focus manager, used when no focus host owns a hidden sink.
    val focusManager = LocalFocusManager.current
    // The nearest focus host, whose hidden sink holds Compose focus while the popup is open.
    val focusHost = LocalSlintFocusHost.current
    // The nearest root focus group's requester, used to remember and restore the previously focused child.
    val rootFocus = LocalSlintRootFocus.current
    // The focus requester of the popup root, attached while the popup is open.
    val popupFocus = remember { FocusRequester() }
    // Whether the popup has been open, so focus returns once when it closes.
    var wasOpen by remember { mutableStateOf(false) }
    // Remember an open and return focus to the previous element after the popup closes.
    LaunchedEffect(state.isOpen) {
        if (state.isOpen) {
            wasOpen = true
            if (returnFocus == null) {
                rootFocus?.saveFocusedChild()
            }
            val host = focusHost
            if (host != null) {
                host.clearComposeFocus()
            } else {
                focusManager.clearFocus(force = true)
            }
        } else if (wasOpen) {
            wasOpen = false
            val requester = returnFocus
            if (requester != null) {
                requester.requestFocus()
            } else {
                rootFocus?.restoreFocusedChild()
            }
        }
    }
    // A closed popup draws nothing.
    if (!state.isOpen) {
        return
    }
    // The window's density, for logical-pixel conversions.
    val density = LocalDensity.current
    // The safe region chosen by the authored x and y and the fold; the viewport is capped to this before measuring.
    val region = placeSlintPopup(
        x = x,
        y = y,
        popupWidth = 0f,
        popupHeight = 0f,
        windowWidth = windowWidth,
        windowHeight = windowHeight,
        insetLeft = insetLeft,
        insetRight = insetRight,
        insetTop = insetTop,
        insetBottom = insetBottom,
        foldTop = foldTop,
        foldBottom = foldBottom,
        foldLeft = foldLeft,
        foldRight = foldRight,
    )
    // The scroll state of a menu taller than its safe side.
    val scrollState = rememberScrollState()
    // The gesture tracker shared by the initial and final pointer passes of a CloseOnClick popup.
    val tapTracker = remember { SlintPopupTapTracker() }
    // The position provider clamps the measured popup inside the safe region as Slint does.
    val positionProvider = remember(
        x,
        y,
        windowWidth,
        windowHeight,
        insetLeft,
        insetRight,
        insetTop,
        insetBottom,
        foldTop,
        foldBottom,
        foldLeft,
        foldRight,
        density,
    ) {
        object : PopupPositionProvider {
            // What: `calculatePosition` answers the popup's window offset for its measured size.
            // Why: the popup is measured first, so the clamp can use the real content width and height.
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
                // The popup's measured size in Slint logical pixels.
                val logicalWidth = popupContentSize.width.toFloat() / density.density
                val logicalHeight = popupContentSize.height.toFloat() / density.density
                val placed = placeSlintPopup(
                    x = x,
                    y = y,
                    popupWidth = logicalWidth,
                    popupHeight = logicalHeight,
                    windowWidth = windowWidth,
                    windowHeight = windowHeight,
                    insetLeft = insetLeft,
                    insetRight = insetRight,
                    insetTop = insetTop,
                    insetBottom = insetBottom,
                    foldTop = foldTop,
                    foldBottom = foldBottom,
                    foldLeft = foldLeft,
                    foldRight = foldRight,
                )
                return IntOffset(
                    x = (placed.x * density.density).roundToInt(),
                    y = (placed.y * density.density).roundToInt(),
                )
            }
        }
    }
    // The outer viewport width: an authored width capped to the safe width, or the content width capped by widthIn.
    val viewportWidthModifier = when {
        width.isNaN() && region.maxWidth.isFinite() -> Modifier.widthIn(max = region.maxWidth.dp)
        width.isNaN() -> Modifier
        region.maxWidth.isFinite() -> Modifier.width(min(width, region.maxWidth).dp)
        else -> Modifier.width(width.dp)
    }
    // The outer viewport height: an authored height capped to the safe height, or the content height capped by heightIn.
    val viewportHeightModifier = when {
        height.isNaN() && region.maxHeight.isFinite() -> Modifier.heightIn(max = region.maxHeight.dp)
        height.isNaN() -> Modifier
        region.maxHeight.isFinite() -> Modifier.height(min(height, region.maxHeight).dp)
        else -> Modifier.height(height.dp)
    }
    // The inner content width and height keep the authored popup extent, so an oversize menu scrolls inside its viewport.
    val contentWidthModifier = if (width.isNaN()) Modifier else Modifier.width(width.dp)
    val contentHeightModifier = if (height.isNaN()) Modifier else Modifier.height(height.dp)
    Popup(
        popupPositionProvider = positionProvider,
        onDismissRequest = { state.close() },
        properties = PopupProperties(
            focusable = true,
            dismissOnBackPress = closePolicy != SlintPopupClosePolicy.NoAutoClose,
            dismissOnClickOutside = closePolicy != SlintPopupClosePolicy.NoAutoClose,
        ),
    ) {
        LaunchedEffect(Unit) {
            popupFocus.requestFocus()
        }
        Box(
            modifier = modifier
                .clipToBounds()
                .then(viewportWidthModifier)
                .then(viewportHeightModifier)
                .verticalScroll(scrollState)
                .focusRequester(popupFocus)
                .focusable()
                .onPreviewKeyEvent { event ->
                    if (event.type == KeyEventType.KeyDown && event.key == Key.Escape) {
                        if (closePolicy != SlintPopupClosePolicy.NoAutoClose) {
                            state.close()
                        }
                        true
                    } else {
                        false
                    }
                }
                // Record each gesture before the content rows and scroller handle it, so a fling still counts as
                // scrolling when the finger goes down to stop it.
                .pointerInput(closePolicy, scrollState) {
                    if (closePolicy == SlintPopupClosePolicy.CloseOnClick) {
                        // Touch slop of this view, past which the finger has dragged away from its row.
                        val touchSlop = viewConfiguration.touchSlop
                        awaitPointerEventScope {
                            while (true) {
                                // Initial pass runs before the scroller stops a fling or a row sees the press.
                                val event = awaitPointerEvent(PointerEventPass.Initial)
                                if (event.type == PointerEventType.Press) {
                                    // First changed pointer where the finger went down.
                                    val change = event.changes.firstOrNull()
                                    if (change != null) {
                                        tapTracker.tracking = true
                                        tapTracker.downX = change.position.x
                                        tapTracker.downY = change.position.y
                                        tapTracker.dragged = false
                                        tapTracker.scrollAtDown = scrollState.isScrollInProgress
                                        tapTracker.scrollValueAtDown = scrollState.value
                                        tapTracker.scrolled = false
                                        tapTracker.releaseWasTap = false
                                    }
                                } else if (event.type == PointerEventType.Move) {
                                    if (tapTracker.tracking) {
                                        for (change in event.changes) {
                                            // Offset of the pointer from where the finger went down.
                                            val dx = change.position.x - tapTracker.downX
                                            val dy = change.position.y - tapTracker.downY
                                            if (dx * dx + dy * dy > touchSlop * touchSlop) {
                                                tapTracker.dragged = true
                                            }
                                        }
                                        if (scrollState.isScrollInProgress ||
                                            scrollState.value != tapTracker.scrollValueAtDown
                                        ) {
                                            tapTracker.scrolled = true
                                        }
                                    }
                                } else if (event.type == PointerEventType.Release) {
                                    if (tapTracker.tracking) {
                                        // Whether the menu scrolled before or during this release.
                                        val scrolledNow = tapTracker.scrolled ||
                                            scrollState.isScrollInProgress ||
                                            scrollState.value != tapTracker.scrollValueAtDown
                                        tapTracker.releaseWasTap =
                                            !tapTracker.dragged && !tapTracker.scrollAtDown && !scrolledNow
                                        tapTracker.tracking = false
                                    }
                                }
                            }
                        }
                    }
                }
                // Close on a tap only, after the content rows and scroller have handled the same release.
                .pointerInput(closePolicy, scrollState) {
                    if (closePolicy == SlintPopupClosePolicy.CloseOnClick) {
                        awaitPointerEventScope {
                            while (true) {
                                // Final pass runs after the content row's click on the same release.
                                val event = awaitPointerEvent(PointerEventPass.Final)
                                if (event.type == PointerEventType.Release && tapTracker.releaseWasTap) {
                                    tapTracker.releaseWasTap = false
                                    state.close()
                                }
                            }
                        }
                    }
                },
        ) {
            Box(
                modifier = Modifier
                    .then(contentWidthModifier)
                    .then(contentHeightModifier),
            ) {
                content()
            }
        }
    }
}

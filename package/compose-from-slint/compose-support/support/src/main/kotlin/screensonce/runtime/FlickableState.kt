package screensonce.runtime

// What: the live scroll runtime and element states behind generated Flickable and ScrollView elements.
// Why: content offsets, content size, interaction flags and callbacks read and write the same Compose scroll states.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin support file: SlintFlickableState, FlickableElementState, ScrollViewElementState
// ```

// What: `androidx.compose.foundation.ScrollState` holds one axis's pixel scroll position.
// Why: the runtime projects Slint's negative content offsets from it and writes scroll calls to it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ScrollState } from '@compose/foundation';
// ```
import androidx.compose.foundation.ScrollState
// What: `scrollBy` scrolls a ScrollState by a pixel delta from a coroutine.
// Why: focus reveal and page keys move the live scroll state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { scrollBy } from '@compose/foundation/gestures';
// ```
import androidx.compose.foundation.gestures.scrollBy
// What: `Composable` and `remember` create and keep one runtime per composition.
// Why: generated composables call `rememberSlintFlickableState()`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `Rect` is the focused child's pixel rectangle passed to reveal.
// Why: reveal compares its edges against the viewport.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Rect } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Rect
// What: `Key`, `KeyEvent` and `KeyEventType` read keyboard page and home/end keys.
// Why: a focused Flickable scrolls from Page Down, Page Up, Home and End.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key, KeyEvent, KeyEventType } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.input.key.KeyEvent
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.key
import androidx.compose.ui.input.key.type

// What: `CoroutineScope` and `launch` run suspend scroll calls.
// Why: ScrollState.scrollTo, animateScrollTo and scrollBy suspend.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineScope, launch } from 'kotlinx.coroutines';
// ```
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch
// What: `abs`, `max`, `min` and `roundToInt` compute offset clamps and pixel conversions.
// Why: content offsets stay inside the valid range and scroll states store whole pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { abs, max, min, roundToInt } from 'kotlin.math';
// ```
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

// What: `class SlintFlickableState` holds one Flickable's live Compose scroll states, density and clamped offsets.
// Why: generated bindings, `changed` handlers, page keys and the element composable share one live scroll position.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFlickableState {
//   attach(element) {} bindScrollStates(scrollX, scrollY, scope, density) {}
// }
// ```
class SlintFlickableState {
    // The element state whose offsets, size and callback read this runtime.
    internal var element: FlickableElementState? = null
    // The horizontal Compose scroll state, or null before the first composition.
    internal var scrollX: ScrollState? = null
    // The vertical Compose scroll state, or null before the first composition.
    internal var scrollY: ScrollState? = null
    // The composition's coroutine scope for suspend scroll calls.
    private var scope: CoroutineScope? = null
    // Device pixels per logical pixel.
    private var density: Float = 1f
    // Viewport width in logical pixels, recorded from layout.
    internal var viewportWidthPx: Float by mutableStateOf(0f)
    // Viewport height in logical pixels, recorded from layout.
    internal var viewportHeightPx: Float by mutableStateOf(0f)
    // Measured content width in logical pixels when the source computes it.
    internal var measuredContentWidth: Float by mutableStateOf(0f)
    // Measured content height in logical pixels when the source computes it.
    internal var measuredContentHeight: Float by mutableStateOf(0f)
    // A content-x write made before the scroll state existed.
    private var pendingContentX: Float? = null
    // A pending programmatic content-y target that must not fire flicked.
    private var pendingContentY: Float? = null
    // A content-y write made before the scroll state existed.
    private var pendingWrittenContentY: Float? = null
    // The logical content-y of a programmatic scroll, so flicked does not fire for it.
    private var programmaticContentY: Float? = null
    // The logical content-x of a programmatic scroll, so flicked does not fire for it.
    private var programmaticContentX: Float? = null

    // What: `attach(element)` connects this runtime to one generated element state.
    // Why: property writes, change handlers and callbacks reach the element that owns them.
    fun attach(element: FlickableElementState) {
        this.element = element
        element.runtimeState = this
    }

    // What: `bindScrollStates` stores the Compose scroll states created by the element composable.
    // Why: the runtime cannot create remembered states itself and applies pending offsets once they exist.
    fun bindScrollStates(
        scrollX: ScrollState,
        scrollY: ScrollState,
        scope: CoroutineScope,
        density: Float,
    ) {
        this.scrollX = scrollX
        this.scrollY = scrollY
        this.scope = scope
        this.density = density
        val pendingX = pendingContentX
        if (pendingX != null) {
            pendingContentX = null
            scrollToContentX(pendingX, SlintScrollBehavior.Instant)
        }
        val pendingY = pendingWrittenContentY
        if (pendingY != null) {
            pendingWrittenContentY = null
            scrollToContentY(pendingY, SlintScrollBehavior.Instant)
        }
        pendingContentY = null
    }

    // What: `updateDensity` keeps the logical-to-pixel conversion current.
    // Why: a screen on another density converts offsets in the new density.
    fun updateDensity(newDensity: Float) {
        density = newDensity
    }

    // What: `recordViewport` stores the viewport size in logical pixels.
    // Why: content offsets clamp against the viewport and bars use its size.
    fun recordViewport(
        width: Float,
        height: Float,
    ) {
        viewportWidthPx = width
        viewportHeightPx = height
    }

    // What: `recordContent` stores the measured content size in logical pixels.
    // Why: an unset content-width or content-height takes the size the content laid out.
    fun recordContent(
        width: Float,
        height: Float,
    ) {
        measuredContentWidth = width
        measuredContentHeight = height
    }

    // What: `contentOffsetX` reads Slint's content-x from the live scroll state.
    // Why: expressions and bindings read the negative offset.
    fun contentOffsetX(): Float {
        val state = scrollX ?: run {
            val stored = element?.storedContentX ?: 0f
            return if (stored.isFinite()) stored else 0f
        }
        return -state.value.toFloat() / density
    }

    // What: `contentOffsetY` reads Slint's content-y from the live scroll state.
    // Why: expressions and bindings read the negative offset.
    fun contentOffsetY(): Float {
        val state = scrollY ?: run {
            val stored = element?.storedContentY ?: 0f
            return if (stored.isFinite()) stored else 0f
        }
        return -state.value.toFloat() / density
    }

    // What: `contentRangeX` is the total content width in logical pixels.
    // Why: offset clamping and bar geometry use the content width.
    fun contentRangeX(): Float {
        // What: a content width bound to an assigned width before its measure is not a number and counts as none yet.
        // Why: a range outside the arithmetic would be not a number, and the clamp and bar geometry compare and round it.
        val declared = element?.contentWidth?.value ?: 0f
        val finiteDeclared = if (declared.isFinite()) declared else 0f
        return max(finiteDeclared, measuredContentWidth)
    }

    // What: `contentRangeY` is the total content height in logical pixels.
    // Why: offset clamping and bar geometry use the content height.
    fun contentRangeY(): Float {
        // What: a content height bound to an assigned height before its measure is not a number and counts as none yet.
        // Why: a range outside the arithmetic would be not a number, and the clamp and bar geometry compare and round it.
        val declared = element?.contentHeight?.value ?: 0f
        val finiteDeclared = if (declared.isFinite()) declared else 0f
        return max(finiteDeclared, measuredContentHeight)
    }

    // What: `minimumContentX` is the smallest allowed content-x.
    // Why: Slint clamps content-x between 0 and viewport width minus content width.
    private fun minimumContentX(): Float = min(0f, viewportWidthPx - contentRangeX())

    // What: `minimumContentY` is the smallest allowed content-y.
    // Why: Slint clamps content-y between 0 and viewport height minus content height.
    private fun minimumContentY(): Float = min(0f, viewportHeightPx - contentRangeY())

    // What: `scrollToContentX` clamps and moves the horizontal offset.
    // Why: writing content-x or dragging a horizontal bar moves the content to a valid place.
    fun scrollToContentX(
        value: Float,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        // What: a written offset that is not a number is ignored.
        // Why: before the first measure an expression may read an assigned width that is not a number yet, and clamping
        // and rounding that offset would stop the drawing.
        if (!value.isFinite()) return
        val target = value.coerceIn(minimumContentX(), 0f)
        val state = scrollX
        val currentScope = scope
        if (state == null || currentScope == null) {
            pendingContentX = target
            element?.storedContentX = target
            return
        }
        element?.storedContentX = target
        val targetPx = (-target * density).roundToInt()
        if (state.value == targetPx) return
        programmaticContentX = target
        currentScope.launch {
            if (behavior == SlintScrollBehavior.Animated) {
                state.animateScrollTo(targetPx)
            } else {
                state.scrollTo(targetPx)
            }
        }
    }

    // What: `scrollToContentY` clamps and moves the vertical offset.
    // Why: writing content-y or dragging a vertical bar moves the content to a valid place.
    fun scrollToContentY(
        value: Float,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        // What: a written offset that is not a number is ignored.
        // Why: before the first measure an expression may read an assigned height that is not a number yet, and clamping
        // and rounding that offset would stop the drawing.
        if (!value.isFinite()) return
        val target = value.coerceIn(minimumContentY(), 0f)
        val state = scrollY
        val currentScope = scope
        if (state == null || currentScope == null) {
            pendingWrittenContentY = target
            element?.storedContentY = target
            return
        }
        element?.storedContentY = target
        val targetPx = (-target * density).roundToInt()
        if (state.value == targetPx) return
        programmaticContentY = target
        currentScope.launch {
            if (behavior == SlintScrollBehavior.Animated) {
                state.animateScrollTo(targetPx)
            } else {
                state.scrollTo(targetPx)
            }
        }
    }

    // What: `snapContentY` moves the live offset at once for one animation frame.
    // Why: Slint's animate block computes each frame's value and moves the content synchronously without a coroutine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function snapContentY(value: number): void { const target = clamp(value); programmaticContentY = target; scrollY.dispatchRawDelta(delta); }
    // ```
    fun snapContentY(value: Float) {
        // What: a frame offset that is not a number is ignored.
        // Why: an animation target read from an unmeasured assigned height is not a number until the first measure.
        if (!value.isFinite()) return
        val target = value.coerceIn(minimumContentY(), 0f)
        val state = scrollY
        if (state == null) {
            pendingWrittenContentY = target
            element?.storedContentY = target
            return
        }
        element?.storedContentY = target
        val targetPx = (-target * density).roundToInt()
        val delta = targetPx - state.value
        if (delta == 0) return
        programmaticContentY = target
        state.dispatchRawDelta(delta.toFloat())
    }

    // What: `snapContentX` moves the horizontal live offset at once for one animation frame.
    // Why: an animated content-x must move with the frame clock like content-y.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function snapContentX(value: number): void { const target = clamp(value); programmaticContentX = target; scrollX.dispatchRawDelta(delta); }
    // ```
    fun snapContentX(value: Float) {
        // What: a frame offset that is not a number is ignored.
        // Why: an animation target read from an unmeasured assigned width is not a number until the first measure.
        if (!value.isFinite()) return
        val target = value.coerceIn(minimumContentX(), 0f)
        val state = scrollX
        if (state == null) {
            pendingContentX = target
            element?.storedContentX = target
            return
        }
        element?.storedContentX = target
        val targetPx = (-target * density).roundToInt()
        val delta = targetPx - state.value
        if (delta == 0) return
        programmaticContentX = target
        state.dispatchRawDelta(delta.toFloat())
    }

    // What: `scrollByLogical` moves both offsets by a logical pixel delta.
    // Why: wheel input, semantics actions and page keys add a delta to the live position.
    fun scrollByLogical(
        deltaX: Float,
        deltaY: Float,
    ) {
        val stateX = scrollX
        if (stateX != null && abs(deltaX) > 0f) {
            stateX.dispatchRawDelta(deltaX * density)
        }
        val stateY = scrollY
        if (stateY != null && abs(deltaY) > 0f) {
            stateY.dispatchRawDelta(deltaY * density)
        }
    }

    // What: `clampScroll` pulls both offsets back into the allowed range after a size change.
    // Why: growing text or a turned screen changes content height and the old offset must stay valid.
    fun clampScroll() {
        val stateX = scrollX
        if (stateX != null && viewportWidthPx > 0f) {
            val maxPx = max(0f, (contentRangeX() - viewportWidthPx) * density)
            if (stateX.value > maxPx) {
                stateX.dispatchRawDelta(-(stateX.value - maxPx))
            }
        }
        val stateY = scrollY
        if (stateY != null && viewportHeightPx > 0f) {
            val maxPx = max(0f, (contentRangeY() - viewportHeightPx) * density)
            if (stateY.value > maxPx) {
                stateY.dispatchRawDelta(-(stateY.value - maxPx))
            }
        }
    }

    // What: `dispatchScrollChange` runs change observers and the user-action callback.
    // Why: `changed content-y` handlers follow every move while `flicked` runs only for user actions.
    fun dispatchScrollChange() {
        val owner = element ?: return
        owner.contentX.notifyChanged()
        owner.contentY.notifyChanged()
        val currentX = contentOffsetX()
        val currentY = contentOffsetY()
        val skipX = programmaticContentX != null
        val skipY = programmaticContentY != null
        if (skipX && abs(currentX - programmaticContentX!!) <= 1f / density) {
            programmaticContentX = null
        }
        if (skipY && abs(currentY - programmaticContentY!!) <= 1f / density) {
            programmaticContentY = null
        }
        val isProgrammatic = skipX || skipY
        if (!isProgrammatic) {
            owner.contentX.clearBinding()
            owner.contentY.clearBinding()
            owner.onUserScroll()
        }
    }

    // What: `handleKey` scrolls for Page Up, Page Down, Home and End.
    // Why: a focused Flickable scrolls by a page or to its ends from the keyboard.
    fun handleKey(event: KeyEvent): Boolean {
        if (event.type != KeyEventType.KeyDown) return false
        val viewport = viewportHeightPx
        return when (event.key) {
            Key.PageDown -> {
                scrollByLogical(0f, viewport * 0.9f)
                true
            }
            Key.PageUp -> {
                scrollByLogical(0f, -viewport * 0.9f)
                true
            }
            Key.MoveHome -> {
                scrollToContentY(0f, SlintScrollBehavior.Instant)
                true
            }
            Key.MoveEnd -> {
                scrollToContentY(minimumContentY(), SlintScrollBehavior.Animated)
                true
            }
            else -> false
        }
    }

    // What: `bringRectIntoView` scrolls so a focused child's rectangle is inside the viewport.
    // Why: a focused row or field stays visible when the keyboard moves focus.
    fun bringRectIntoView(rect: Rect) {
        val stateX = scrollX
        if (stateX != null && viewportWidthPx > 0f) {
            val viewportPx = viewportWidthPx * density
            var delta = 0f
            if (rect.width >= viewportPx) {
                // A rect at least as wide as the viewport keeps its start edge visible instead of scrolling its far edge into view.
                if (rect.left < 0f || rect.left >= viewportPx) delta = rect.left
            } else if (rect.left < 0f) delta = rect.left
            else if (rect.right > viewportPx) delta = rect.right - viewportPx
            if (abs(delta) > 0.5f) {
                val currentScope = scope
                if (currentScope != null) currentScope.launch { stateX.scrollBy(delta) }
            }
        }
        val stateY = scrollY
        if (stateY != null && viewportHeightPx > 0f) {
            val viewportPx = viewportHeightPx * density
            var delta = 0f
            if (rect.height >= viewportPx) {
                // A rect at least as tall as the viewport keeps its top edge visible instead of scrolling its bottom into view.
                if (rect.top < 0f || rect.top >= viewportPx) delta = rect.top
            } else if (rect.top < 0f) delta = rect.top
            else if (rect.bottom > viewportPx) delta = rect.bottom - viewportPx
            if (abs(delta) > 0.5f) {
                val currentScope = scope
                if (currentScope != null) currentScope.launch { stateY.scrollBy(delta) }
            }
        }
    }
}

// What: `class FlickableElementState` holds one Slint Flickable element's properties over its live scroll runtime.
// Why: generated bindings read and write content-x, content-y, content-width, content-height, interactive,
// mouse-drag-pan-enabled, the viewport aliases and the flicked callback.
//
// In TS you'd write (pseudocode):
// ```ts
// class FlickableElementState extends ItemState { contentX = ...; contentY = ...; }
// ```
open class FlickableElementState : ItemState() {
    // The runtime state the element composable attaches.
    internal var runtimeState: SlintFlickableState? = null
    // A content-x write made before the runtime exists.
    internal var storedContentX: Float = 0f
    // A content-y write made before the runtime exists.
    internal var storedContentY: Float = 0f
    // Whether touch panning is interactive.
    val interactive = FlickableProperty(true)
    // Whether a mouse drag pans the content.
    val mouseDragPanEnabled = FlickableProperty(true)
    // The total content width, bound or measured.
    val contentWidth = FlickableLiveProperty<Float>(
        read = {
            // What: a width bound to an assigned width before its measure counts as no declared content width.
            // Why: the content range compares and rounds it, and an unmeasured assigned width is not a number.
            val declared = width.value
            val finiteDeclared = if (declared.isFinite()) declared else 0f
            runtimeState?.let { runtime -> max(finiteDeclared, runtime.measuredContentWidth) } ?: finiteDeclared
        },
        write = { value -> runtimeState?.measuredContentWidth = value },
    )
    // The total content height, bound or measured.
    val contentHeight = FlickableLiveProperty<Float>(
        read = {
            // What: a height bound to an assigned height before its measure counts as no declared content height.
            // Why: the content range compares and rounds it, and an unmeasured assigned height is not a number.
            val declared = height.value
            val finiteDeclared = if (declared.isFinite()) declared else 0f
            runtimeState?.let { runtime -> max(finiteDeclared, runtime.measuredContentHeight) } ?: finiteDeclared
        },
        write = { value -> runtimeState?.measuredContentHeight = value },
    )
    // The horizontal content offset, 0 at the start and negative when scrolled right.
    val contentX = FlickableLiveProperty<Float>(
        read = {
            // What: a stored offset that is not a number reads as the top.
            // Why: an init expression can read an unmeasured assigned width before the runtime attaches.
            runtimeState?.contentOffsetX() ?: (if (storedContentX.isFinite()) storedContentX else 0f)
        },
        write = { value ->
            storedContentX = value
            runtimeState?.scrollToContentX(value, SlintScrollBehavior.Instant)
        },
        snapWrite = { value ->
            storedContentX = value
            runtimeState?.snapContentX(value)
        },
    )
    // The vertical content offset, 0 at the top and negative when scrolled down.
    val contentY = FlickableLiveProperty<Float>(
        read = {
            // What: a stored offset that is not a number reads as the top.
            // Why: an init expression can read an unmeasured assigned height before the runtime attaches.
            runtimeState?.contentOffsetY() ?: (if (storedContentY.isFinite()) storedContentY else 0f)
        },
        write = { value ->
            storedContentY = value
            runtimeState?.scrollToContentY(value, SlintScrollBehavior.Instant)
        },
        snapWrite = { value ->
            storedContentY = value
            runtimeState?.snapContentY(value)
        },
    )
    // The deprecated viewport-x alias of content-x.
    val viewportX = FlickableLiveProperty<Float>(
        read = { contentX.value },
        write = { value -> contentX.set(value) },
    )
    // The deprecated viewport-y alias of content-y.
    val viewportY = FlickableLiveProperty<Float>(
        read = { contentY.value },
        write = { value -> contentY.set(value) },
    )
    // The deprecated viewport-width alias of content-width.
    val viewportWidth = FlickableLiveProperty<Float>(
        read = { contentWidth.value },
        write = { value -> contentWidth.set(value) },
    )
    // The deprecated viewport-height alias of content-height.
    val viewportHeight = FlickableLiveProperty<Float>(
        read = { contentHeight.value },
        write = { value -> contentHeight.set(value) },
    )
    // Invoked when a user drag, fling or wheel changes the content offset.
    val flicked = FlickableCallback()

    // What: `attach(runtime)` connects this element state to its live scroll runtime.
    // Why: generated composables call attach before reading or drawing the element.
    fun attach(runtime: SlintFlickableState) {
        runtime.attach(this)
    }

    // What: `onUserScroll` invokes the written flicked callback.
    // Why: Slint fires flicked only for user actions and not for programmatic writes.
    open fun onUserScroll() {
        flicked.f?.invoke()
    }
}

// What: `class ScrollViewElementState` holds Slint's ScrollView properties over the same scroll runtime.
// Why: ScrollView adds its visible size, enabled flag, two bar policies and scrolled callback.
//
// In TS you'd write (pseudocode):
// ```ts
// class ScrollViewElementState extends FlickableElementState { enabled = ...; verticalScrollbarPolicy = ...; }
// ```
open class ScrollViewElementState : FlickableElementState() {
    // Whether the view and its bars answer input.
    val enabled = FlickableProperty(true)
    // When the vertical bar is shown.
    val verticalScrollbarPolicy = FlickableProperty(ScrollBarPolicy.AsNeeded)
    // When the horizontal bar is shown.
    val horizontalScrollbarPolicy = FlickableProperty(ScrollBarPolicy.AsNeeded)
    // The visible width of the viewport.
    val visibleWidth = FlickableLiveProperty<Float>(
        read = {
            // What: a width bound to an assigned width before its measure counts as zero visible width.
            // Why: bar geometry and clamps compare and round it, and an unmeasured assigned width is not a number.
            val fallback = width.value
            runtimeState?.viewportWidthPx ?: (if (fallback.isFinite()) fallback else 0f)
        },
        write = { },
    )
    // The visible height of the viewport.
    val visibleHeight = FlickableLiveProperty<Float>(
        read = {
            // What: a height bound to an assigned height before its measure counts as zero visible height.
            // Why: bar geometry and clamps compare and round it, and an unmeasured assigned height is not a number.
            val fallback = height.value
            runtimeState?.viewportHeightPx ?: (if (fallback.isFinite()) fallback else 0f)
        },
        write = { },
    )
    // Invoked when a user scroll changes the content offset.
    val scrolled = FlickableCallback()

    // What: `onUserScroll` invokes both scrolled and flicked handlers.
    // Why: ScrollView forwards its inner Flickable's flicked callback as scrolled.
    override fun onUserScroll() {
        super.onUserScroll()
        scrolled.f?.invoke()
    }
}

// What: `@Composable fun rememberSlintFlickableState()` remembers one live scroll runtime for a composition.
// Why: generated composables create the runtime beside the element state and attach it once.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function rememberSlintFlickableState(): SlintFlickableState { return remember { new SlintFlickableState(); }; }
// ```
@Composable
fun rememberSlintFlickableState(): SlintFlickableState {
    return remember { SlintFlickableState() }
}

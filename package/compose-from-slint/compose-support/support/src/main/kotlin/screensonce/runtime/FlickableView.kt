package screensonce.runtime

// What: the Compose views of Slint's Flickable and ScrollView and the focus reveal modifier.
// Why: a Slint screen's scrolling content is clipped, moves by content-x and content-y, flings, wheels, pages by keys,
// reveals a focused child and draws ScrollView bars over the same viewport.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin support file: SlintFlickableElement, SlintScrollViewElement, FlickableBar, slintBringIntoViewOnFocus
// ```

// What: `androidx.compose.foundation.Canvas` draws ScrollView bars over the viewport.
// Why: a bar is painted without taking a layout cell from the content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Canvas } from '@compose/foundation';
// ```
import androidx.compose.foundation.Canvas
// What: `horizontalScroll`, `verticalScroll`, `ScrollState` and `rememberScrollState` drive both scroll axes.
// Why: Android's drag, fling, overscroll and saved scroll position come with them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ScrollState, horizontalScroll, rememberScrollState, verticalScroll } from '@compose/foundation';
// ```
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
// What: `awaitEachGesture` and `awaitFirstDown` read a bar drag or track click.
// Why: the user drags a thumb or pages by clicking the track.
//
// In TS you'd write (pseudocode):
// ```ts
// import { awaitEachGesture, awaitFirstDown } from '@compose/foundation/gestures';
// ```
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
// What: `Box`, `fillMaxSize`, `fillMaxWidth` and `wrapContentHeight` lay out viewport and content.
// Why: the viewport clips the content and the content box takes the written or measured content size while its layout child keeps its own preferred height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, fillMaxWidth, wrapContentHeight } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.wrapContentHeight
// What: the bring-into-view relocation API reveals a focused child inside the scroll viewport.
// Why: a focused element scrolls into view even when it is below the visible content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BringIntoViewRequester, BringIntoViewResponder, bringIntoViewRequester, bringIntoViewResponder } from '@compose/foundation/relocation';
// ```
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.BringIntoViewResponder
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewResponder
// What: `MaterialTheme` supplies the ScrollView bar colours.
// Why: the bars follow the app's Material color roles.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `Composable`, `LaunchedEffect`, `remember`, `rememberCoroutineScope` and `snapshotFlow` drive the view.
// Why: the view observes live offsets and runs suspend scroll calls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, LaunchedEffect, remember, rememberCoroutineScope, snapshotFlow } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.snapshotFlow
// What: `Modifier` attaches clipping, scroll, pointer, key and semantics modifiers.
// Why: all scrolling behaviour hangs on the viewport node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
// What: `clipToBounds` clips the content at the viewport edge.
// Why: Slint's Flickable clips its content to its own rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clipToBounds } from '@compose/ui';
// ```
import androidx.compose.ui.draw.clipToBounds
// What: `CornerRadius`, `Offset`, `Rect` and `Size` are Compose geometry values.
// Why: bars draw rounded rectangles and reveal passes a child rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CornerRadius, Offset, Rect, Size } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
// What: `onFocusChanged` reports when a node or a child gains focus.
// Why: a focused child asks its scroll container to reveal it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onFocusChanged } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.onFocusChanged
// What: `onKeyEvent` handles Page Up, Page Down, Home and End from the keyboard.
// Why: a focused Flickable scrolls by a page or to its ends.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onKeyEvent } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.onKeyEvent
// What: `pointerInput` and `PointerEventType` read wheel events from the pointer.
// Why: a mouse wheel scrolls a Flickable whatever its interactive flag says.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PointerEventType, pointerInput } from '@compose/ui/input/pointer';
// ```
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.PointerEventType
import androidx.compose.ui.input.pointer.PointerType
import androidx.compose.ui.input.pointer.pointerInput
// What: `layout` builds a modifier that measures and places its child, and `onSizeChanged` reports assigned pixel sizes.
// Why: the content box reads its live content size while measuring, and content height and viewport size decide the scroll range and bar geometry.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout, onSizeChanged } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
// What: `onGloballyPositioned` reports the viewport's place in the window.
// Why: a Flickable whose written source reads absolute-position records its window place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onGloballyPositioned } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
// What: `positionInRoot` reads the viewport's logical offset inside the activity window.
// Why: absolute-position is in window logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { positionInRoot } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.positionInRoot
// What: `LocalDensity` converts between device pixels and logical pixels.
// Why: ScrollState stores pixels while Slint offsets are logical units.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: the semantics scroll actions and ranges expose scrolling to a screen reader.
// Why: TalkBack can scroll the container and reads its range even with touch panning off.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ScrollAxisRange, horizontalScrollAxisRange, scrollBy, semantics, verticalScrollAxisRange } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.ScrollAxisRange
import androidx.compose.ui.semantics.horizontalScrollAxisRange
import androidx.compose.ui.semantics.scrollBy
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.verticalScrollAxisRange
// What: `Constraints`, `LayoutDirection` and `dp` size the content and name the reading direction.
// Why: content sizes are logical units and the content box builds its measured bounds from Constraints.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, LayoutDirection, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
// What: `launch` starts a coroutine for the suspend bringIntoView call.
// Why: a focus event handler is not a coroutine.
//
// In TS you'd write (pseudocode):
// ```ts
// import { launch } from 'kotlinx.coroutines';
// ```
import kotlinx.coroutines.launch
// What: `abs` and `max` compute the bar start and reveal distance.
// Why: geometry clamps at zero and compares pixel distances.
//
// In TS you'd write (pseudocode):
// ```ts
// import { abs, max } from 'kotlin.math';
// ```
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

// What: `LocalSlintFlickableViewportChangeCount` counts the nearest Flickable's viewport size changes.
// Why: a focused text field reveals its caret line again when the keyboard shrinks the viewport around it.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintFlickableViewportChangeCount = createContext(0);
// ```
internal val LocalSlintFlickableViewportChangeCount = compositionLocalOf { 0 }

// What: `@Composable fun SlintFlickableElement` draws a Flickable's clipped, scrollable content.
// Why: generated Flickable elements call it with their state and children.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintFlickableElement(element, modifier, content) { SlintFlickableSurface(element, modifier, false, content); }
// ```
@Composable
fun SlintFlickableElement(
    // The written Flickable properties and its attached runtime.
    element: FlickableElementState,
    // The written geometry and semantics of the node.
    modifier: Modifier = Modifier,
    // The content drawn inside the scrollable area.
    content: @Composable () -> Unit,
) {
    SlintFlickableSurface(element, modifier, showScrollViewBars = false, content = content)
}

// What: `@Composable fun SlintScrollViewElement` draws a ScrollView with its bars over the scrolling content.
// Why: generated ScrollView elements call it with their state and children.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintScrollViewElement(element, modifier, content) { SlintFlickableSurface(element, modifier, true, content); }
// ```
@Composable
fun SlintScrollViewElement(
    // The written ScrollView properties and its attached runtime.
    element: ScrollViewElementState,
    // The written geometry and semantics of the node.
    modifier: Modifier = Modifier,
    // The content drawn inside the scrollable area.
    content: @Composable () -> Unit,
) {
    SlintFlickableSurface(element, modifier, showScrollViewBars = true, content = content)
}

// What: `SlintFlickableSurface` is the shared composable behind Flickable and ScrollView.
// Why: both scroll the same content with the same offsets, fling, wheel, keys and focus reveal.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintFlickableSurface(element, modifier, showScrollViewBars, content) { ... }
// ```
// What: `@Suppress("DEPRECATION")` keeps Compose's deprecated bring-into-view responder out of compiler warnings.
// Why: this support still calls the responder API while the replacement brings scroll requests through the newer node API.
@Suppress("DEPRECATION")
@Composable
private fun SlintFlickableSurface(
    element: FlickableElementState,
    modifier: Modifier,
    showScrollViewBars: Boolean,
    content: @Composable () -> Unit,
) {
    // A hidden element draws nothing.
    if (!element.visible.value) return
    // The runtime is attached by the generated scope composable before this call.
    val runtime = element.runtimeState ?: return
    // Current density converts logical units and device pixels.
    val density = LocalDensity.current
    // The device's reading direction, which the scrolling content keeps while the scroll axes stay physical.
    val deviceLayoutDirection = LocalLayoutDirection.current
    // Initial offsets read from bound content-x and content-y before the runtime takes over;
    // an unbound offset reads the stored value so scrolling does not recompose the surface.
    val rawInitialX = if (element.contentX.hasBinding()) element.contentX.value else element.storedContentX
    val rawInitialY = if (element.contentY.hasBinding()) element.contentY.value else element.storedContentY
    // What: `initialX` and `initialY` are the finite starting offsets, or zero before the element has a measured size.
    // Why: a scroll expression that reads an assigned height before the first measure is not a number, and rounding
    // that offset for the Compose scroll state stopped the screen drawing.
    val initialX = if (rawInitialX.isFinite()) rawInitialX else 0f
    val initialY = if (rawInitialY.isFinite()) rawInitialY else 0f
    // One saved Compose scroll state per axis.
    val scrollX = rememberScrollState(initial = max(0, (-initialX * density.density).roundToInt()))
    val scrollY = rememberScrollState(initial = max(0, (-initialY * density.density).roundToInt()))
    // Counts viewport size changes so a focused text field reveals its caret again after a keyboard inset.
    val viewportChangeCount = remember(runtime) { mutableStateOf(0) }
    // The composition's coroutine scope runs suspend scroll calls.
    val scope = rememberCoroutineScope()
    // Connect the runtime to the live scroll states before children read the offsets.
    runtime.bindScrollStates(scrollX, scrollY, scope, density.density)
    runtime.updateDensity(density.density)
    // A bound content-x follows later binding changes into the scroll state.
    // What: a bound offset is kept only while it is a number.
    // Why: an offset computed from an assigned size before the first measure is not a number, and a NaN effect key
    // restarts the effect on every composition.
    val rawBoundX = if (element.contentX.hasBinding()) element.contentX.value else null
    val boundX = if (rawBoundX != null && rawBoundX.isFinite()) rawBoundX else null
    val appliedBoundX = remember { mutableStateOf(boundX) }
    LaunchedEffect(boundX) {
        if (boundX != null && boundX != appliedBoundX.value) {
            appliedBoundX.value = boundX
            runtime.scrollToContentX(boundX, SlintScrollBehavior.Instant)
        }
    }
    // A bound content-y follows later binding changes into the scroll state.
    // What: a bound offset is kept only while it is a number.
    // Why: an offset computed from an assigned height before the first measure is not a number, and a NaN effect key
    // restarts the effect on every composition.
    val rawBoundY = if (element.contentY.hasBinding()) element.contentY.value else null
    val boundY = if (rawBoundY != null && rawBoundY.isFinite()) rawBoundY else null
    val appliedBoundY = remember { mutableStateOf(boundY) }
    LaunchedEffect(boundY) {
        if (boundY != null && boundY != appliedBoundY.value) {
            appliedBoundY.value = boundY
            runtime.scrollToContentY(boundY, SlintScrollBehavior.Instant)
        }
    }
    // Read content and viewport sizes so a change clamps the offset.
    // What: `contentWidth` and `contentHeight` are zero until the content size is known.
    // Why: a content size bound to an assigned size before the first measure is not a number, and the effect keys and
    // size comparisons need a finite length.
    val rawContentWidth = element.contentWidth.value
    val rawContentHeight = element.contentHeight.value
    val contentWidth = if (rawContentWidth.isFinite()) rawContentWidth else 0f
    val contentHeight = if (rawContentHeight.isFinite()) rawContentHeight else 0f
    val viewportWidth = runtime.viewportWidthPx
    val viewportHeight = runtime.viewportHeightPx
    // Whether the content overflows each axis, so only a scrollable axis can take a drag from its children.
    val canScrollHorizontally = runtime.contentRangeX() > viewportWidth + 0.5f
    // Whether vertical content overflows the viewport.
    val canScrollVertically = runtime.contentRangeY() > viewportHeight + 0.5f
    LaunchedEffect(contentWidth, contentHeight, viewportWidth, viewportHeight) {
        runtime.clampScroll()
    }
    // Watch the live offsets to fire change handlers and the user-action callback.
    LaunchedEffect(runtime) {
        var lastX = scrollX.value
        var lastY = scrollY.value
        snapshotFlow { scrollX.value to scrollY.value }.collect { (nextX, nextY) ->
            if (nextX != lastX || nextY != lastY) {
                lastX = nextX
                lastY = nextY
                runtime.dispatchScrollChange()
            }
        }
    }
    // Authored semantics, an explicit none and the written test tag plus TalkBack scroll actions and scroll ranges.
    val baseSemantics = Modifier.slintSemantics(element).slintTestTag(element)
    // A focusable child calls bringIntoViewRequester; this responder turns that into a scroll.
    val responder = remember(runtime) {
        object : BringIntoViewResponder {
            override fun calculateRectForParent(localRect: Rect): Rect = localRect
            override suspend fun bringChildIntoView(localRect: () -> Rect?) {
                val rect = localRect() ?: return
                runtime.bringRectIntoView(rect)
            }
        }
    }
    // Build the scrolling viewport modifier: size, clip, wheel, keys, responder and semantics.
    // One node carries both the scrolling modifiers and the authored semantics, so a screen reader meets one scroll stop.
    val viewportModifier = modifier
        .fillMaxSize()
        .clipToBounds()
        // Record the size layout assigned to this Flickable, as bindings read its width and height.
        .slintAssignedSize(element)
        .onSizeChanged { size ->
            runtime.recordViewport(size.width / density.density, size.height / density.density)
            viewportChangeCount.value = viewportChangeCount.value + 1
        }
        // Record the window place when the written source reads absolute-position.
        .then(
            if (element.tracksAbsolutePosition) {
                Modifier.onGloballyPositioned { coordinates ->
                    val place = coordinates.positionInRoot()
                    val logicalX = place.x / density.density
                    val logicalY = place.y / density.density
                    element.absoluteX.set(logicalX)
                    element.absoluteY.set(logicalY)
                    element.absolutePosition.set(LogicalPosition(logicalX, logicalY))
                }
            } else {
                Modifier
            },
        )
        // Mouse drag pans only when mouse-drag-pan-enabled is true; touch panning and the wheel stay unaffected.
        .pointerInput(element.mouseDragPanEnabled.value) {
            if (element.mouseDragPanEnabled.value) return@pointerInput
            awaitPointerEventScope {
                var lastMouse: Offset? = null
                while (true) {
                    val event = awaitPointerEvent(PointerEventPass.Initial)
                    for (change in event.changes) {
                        if (change.type != PointerType.Mouse) continue
                        if (!change.pressed) {
                            lastMouse = null
                            continue
                        }
                        val previous = lastMouse
                        if (previous == null) {
                            lastMouse = change.position
                            continue
                        }
                        val moved = abs(change.position.x - previous.x) +
                            abs(change.position.y - previous.y)
                        if (moved > 8f * density.density) {
                            change.consume()
                            lastMouse = change.position
                        }
                    }
                }
            }
        }
        .bringIntoViewResponder(responder)
        .then(baseSemantics)
        // Record the assigned width and height so content width bindings and wrapped rows measure at the layout size.
        .slintAssignedSize(element)
        .semantics {
            verticalScrollAxisRange = ScrollAxisRange(
                value = { scrollY.value.toFloat() / density.density },
                maxValue = { scrollY.maxValue.toFloat() / density.density },
            )
            horizontalScrollAxisRange = ScrollAxisRange(
                value = { scrollX.value.toFloat() / density.density },
                maxValue = { scrollX.maxValue.toFloat() / density.density },
            )
            scrollBy { x, y ->
                runtime.scrollByLogical(x, y)
                true
            }
        }
        // The same node owns the two scroll axes, so their semantics stay on the one stop above rather than a child.
        .verticalScroll(scrollY, enabled = element.interactive.value && canScrollVertically)
        .horizontalScroll(scrollX, enabled = element.interactive.value && canScrollHorizontally)
        .pointerInput(runtime, element.interactive.value, element.mouseDragPanEnabled.value) {
            awaitPointerEventScope {
                var lastMousePosition: Offset? = null
                while (true) {
                    val event = awaitPointerEvent()
                    if (event.type == PointerEventType.Scroll) {
                        var deltaX = 0f
                        var deltaY = 0f
                        for (change in event.changes) {
                            deltaX += change.scrollDelta.x
                            deltaY += change.scrollDelta.y
                        }
                        if (deltaX != 0f || deltaY != 0f) {
                            runtime.scrollByLogical(deltaX, deltaY)
                            for (change in event.changes) change.consume()
                        }
                        continue
                    }
                    // A mouse drag pans when interactive and mouse-drag-pan-enabled are both true.
                    for (change in event.changes) {
                        if (change.type != PointerType.Mouse) continue
                        if (!change.pressed) {
                            lastMousePosition = null
                            continue
                        }
                        val previous = lastMousePosition
                        if (previous == null) {
                            lastMousePosition = change.position
                            continue
                        }
                        val deltaX = change.position.x - previous.x
                        val deltaY = change.position.y - previous.y
                        // Whether each axis has content to pan now, as Slint's mouse drag checks.
                        val canPanX = runtime.contentRangeX() > runtime.viewportWidthPx + 0.5f ||
                            abs(runtime.contentOffsetX()) > 0.5f
                        // Whether vertical content can pan now.
                        val canPanY = runtime.contentRangeY() > runtime.viewportHeightPx + 0.5f ||
                            abs(runtime.contentOffsetY()) > 0.5f
                        // Only drag on an axis that can pan, so a control's own drag is not consumed.
                        val panX = canPanX && abs(deltaX) > 0.5f
                        // Only vertical movements with vertical room pan.
                        val panY = canPanY && abs(deltaY) > 0.5f
                        if (
                            element.interactive.value &&
                            element.mouseDragPanEnabled.value &&
                            (panX || panY)
                        ) {
                            runtime.scrollByLogical(
                                if (panX) -deltaX / density.density else 0f,
                                if (panY) -deltaY / density.density else 0f,
                            )
                            change.consume()
                        }
                        lastMousePosition = change.position
                    }
                }
            }
        }
        .onKeyEvent { event -> runtime.handleKey(event) }
    // Slint's Flickable is physical left to right, so the reading direction never reverses its scroll axis;
    // the scrolling content below gets the device's own reading direction back so its layouts can mirror.
    // Count the local this scroll surface provides while an opening is measured.
    SlintMeasurement.recordCompositionLocals(1)
    CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Ltr) {
        // Box around the viewport so the finite viewport measures both the scrolling content and the bars.
        Box(modifier = Modifier.fillMaxSize()) {
            // The scrolling viewport carries the element's semantics and content and gets the viewport's finite size.
            Box(modifier = viewportModifier) {
                // What: `contentModifier` measures the content at the written content width and at least the written
                // content height, unbounded above, reading content-width and content-height while it measures rather
                // than from an earlier composition.
                // Why: a content height bound to a layout's preferred height changes after composition when a row grows,
                // and a fixed size read before that change stretched or shrank the layout's children for a frame, which
                // moved every fold row in turn. A written height can also fall short of the height the content lays out
                // to for good: a page's `body.preferred-height` is answered before a switch row wraps at the pane width
                // it is drawn at, so the row draws 28 px taller than the sum the Flickable was given (the Settings
                // list in the wide layout). Measuring unbounded above lets the content box take the height it actually
                // lays out to, so the scroll extent and the recorded content size follow the drawn rows and the last
                // row stays reachable; the written height remains the floor for content that lays out shorter.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const contentModifier = Modifier.layout((measurable, constraints) => {
                //   const width = element.contentWidth.value > 0 ? round(element.contentWidth.value * density) : undefined;
                //   const height = element.contentHeight.value > 0 ? round(element.contentHeight.value * density) : undefined;
                //   const placeable = measurable.measure(Constraints(width ?? constraints.minWidth, width ?? constraints.maxWidth, height ?? constraints.minHeight, Infinity));
                //   return layout(placeable.width.coerceIn(constraints.minWidth, constraints.maxWidth), placeable.height.coerceIn(constraints.minHeight, constraints.maxHeight)) { placeable.place(0, 0); };
                // });
                // ```
                val contentModifier = Modifier.layout { measurable, constraints ->
                    // The content takes its own sizes while it is measured, so a content height read before that is read
                    // again afterwards: the Settings list kept one without its last row, which nobody could scroll to.
                    readSizesThenMeasure(
                        read = { element.contentWidth.value to element.contentHeight.value },
                    ) { (liveWidth, liveHeight) ->
                        val widthPx = if (liveWidth > 0f) (liveWidth * density.density).roundToInt() else -1
                        val heightPx = if (liveHeight > 0f) (liveHeight * density.density).roundToInt() else -1
                        val contentConstraints = Constraints(
                            minWidth = if (widthPx >= 0) widthPx else constraints.minWidth,
                            maxWidth = if (widthPx >= 0) widthPx else constraints.maxWidth,
                            minHeight = if (heightPx >= 0) heightPx else constraints.minHeight,
                            // Unbounded above: a child taller than the written height keeps its laid-out height as the
                            // content box height (see the contentModifier note above), never a smaller one.
                            maxHeight = Constraints.Infinity,
                        )
                        val placeable = measurable.measure(contentConstraints)
                        layout(
                            placeable.width.coerceIn(constraints.minWidth, constraints.maxWidth),
                            placeable.height.coerceIn(constraints.minHeight, constraints.maxHeight),
                        ) {
                            placeable.place(0, 0)
                        }
                    }
                }.onSizeChanged { size ->
                    runtime.recordContent(size.width / density.density, size.height / density.density)
                }
                Box(modifier = contentModifier) {
                    // Count the local this content restores while an opening is measured.
                    SlintMeasurement.recordCompositionLocals(1)
                    CompositionLocalProvider(LocalLayoutDirection provides deviceLayoutDirection) {
                        // What: The wrapping `Box` fills the content width and measures the Slint content unbounded in
                        // height, so a layout child takes its own preferred height instead of being stretched to the
                        // content box.
                        // Why: a Flickable's content height decides the scroll extent, and stretching a layout child to a
                        // written content-height that came one frame late moved every fold row below it.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // <Box modifier={Modifier.fillMaxWidth().wrapContentHeight(unbounded = true, align = Alignment.Top)}>{content()}</Box>
                        // ```
                        Box(
                            modifier = Modifier
                                .fillMaxWidth()
                                .wrapContentHeight(unbounded = true, align = Alignment.Top),
                        ) {
                            CompositionLocalProvider(
                                LocalSlintFlickableViewportChangeCount provides viewportChangeCount.value,
                            ) {
                                content()
                            }
                        }
                    }
                }
            }
            // ScrollView draws its two bars over the viewport.
            if (showScrollViewBars && element is ScrollViewElementState) {
                val verticalPolicy = element.verticalScrollbarPolicy.value
                val horizontalPolicy = element.horizontalScrollbarPolicy.value
                if (verticalPolicy != ScrollBarPolicy.AlwaysOff) {
                    FlickableBar(
                        state = runtime,
                        vertical = true,
                        policy = verticalPolicy,
                        enabled = element.enabled.value,
                    )
                }
                if (horizontalPolicy != ScrollBarPolicy.AlwaysOff) {
                    FlickableBar(
                        state = runtime,
                        vertical = false,
                        policy = horizontalPolicy,
                        enabled = element.enabled.value,
                    )
                }
            }
        }
    }
}

// What: `flickableBarGeometry` returns a bar's geometry when its policy shows it, or null.
// Why: drawing and dragging a ScrollView bar share one policy check and range.
//
// In TS you'd write (pseudocode):
// ```ts
// function flickableBarGeometry(policy, viewport, minThumb, content, offset): FlickableScrollbarGeometry | null
// ```
private fun flickableBarGeometry(
    policy: ScrollBarPolicy,
    viewport: Float,
    minThumb: Float,
    content: Float,
    offset: Float,
): FlickableScrollbarGeometry? {
    // Never show an always-off bar.
    if (policy == ScrollBarPolicy.AlwaysOff) return null
    // Compute Slint's geometry for this axis.
    val geometry = computeFlickableScrollbarGeometry(offset, content, viewport, minThumb)
    // An as-needed bar is hidden when the content fits.
    if (policy == ScrollBarPolicy.AsNeeded && !geometry.scrollable) return null
    // An always-on bar is drawn even while it cannot move.
    if (!geometry.scrollable) {
        val length = min(viewport, minThumb)
        return FlickableScrollbarGeometry(0f, false, length, max(0f, viewport - length), 0f, 0f)
    }
    return geometry
}

// What: `FlickableBar` draws one ScrollView bar and turns its drag and track click into scroll offsets.
// Why: a listener sees and drags the bar of a ScrollView, and it follows the content both ways.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FlickableBar(state, vertical, geometry, enabled) { Canvas(Modifier.pointerInput(...)) }
// ```
@Composable
private fun FlickableBar(
    state: SlintFlickableState,
    vertical: Boolean,
    policy: ScrollBarPolicy,
    enabled: Boolean,
) {
    // Current density converts logical bar numbers to pixels.
    val density = LocalDensity.current.density
    // Material bar colours.
    val colors = MaterialTheme.colorScheme
    // Draw and drag the bar at the right or bottom edge of the viewport.
    Canvas(
        modifier = Modifier
            .fillMaxSize()
            .pointerInput(state, vertical, policy, enabled) {
                if (!enabled) return@pointerInput
                awaitEachGesture {
                    val down = awaitFirstDown()
                    val logicalPosition = if (vertical) down.position.y / density else down.position.x / density
                    val trackLogical = if (vertical) state.viewportHeightPx else state.viewportWidthPx
                    val start = if (vertical) {
                        computeFlickableScrollbarGeometry(
                            state.contentOffsetY(),
                            state.contentRangeY(),
                            trackLogical,
                            48f,
                        )
                    } else {
                        computeFlickableScrollbarGeometry(
                            state.contentOffsetX(),
                            state.contentRangeX(),
                            trackLogical,
                            48f,
                        )
                    }
                    if (!start.scrollable) return@awaitEachGesture
                    val onThumb = logicalPosition >= start.thumbStart &&
                        logicalPosition <= start.thumbStart + start.thumbLength
                    if (!onThumb) {
                        val direction = if (logicalPosition < start.thumbStart) 0.9f else -0.9f
                        if (vertical) {
                            state.scrollToContentY(
                                state.contentOffsetY() + direction * state.viewportHeightPx,
                                SlintScrollBehavior.Animated,
                            )
                        } else {
                            state.scrollToContentX(
                                state.contentOffsetX() + direction * state.viewportWidthPx,
                                SlintScrollBehavior.Animated,
                            )
                        }
                    }
                    down.consume()
                    val dragStart = logicalPosition
                    val thumbStart = start.thumbStart
                    while (true) {
                        val event = awaitPointerEvent()
                        val change = event.changes.firstOrNull { pointer -> pointer.id == down.id } ?: break
                        if (!change.pressed) break
                        if (onThumb && start.travel > 0f) {
                            val moved = (if (vertical) change.position.y else change.position.x) / density - dragStart
                            val newStart = (thumbStart + moved).coerceIn(0f, start.travel)
                            val fraction = newStart / start.travel
                            if (vertical) {
                                state.scrollToContentY(-start.range * fraction, SlintScrollBehavior.Instant)
                            } else {
                                state.scrollToContentX(-start.range * fraction, SlintScrollBehavior.Instant)
                            }
                            change.consume()
                        }
                    }
                }
            },
    ) {
        // Compute the bar from the live state inside drawing so a new viewport or content size redraws it.
        val viewport = if (vertical) state.viewportHeightPx else state.viewportWidthPx
        val content = if (vertical) state.contentRangeY() else state.contentRangeX()
        val offset = if (vertical) state.contentOffsetY() else state.contentOffsetX()
        val geometry = flickableBarGeometry(policy, viewport, 48f, content, offset) ?: return@Canvas
        // Skip the thumb drawing on an always-on bar that cannot scroll.
        if (!geometry.scrollable) return@Canvas
        // Bar thickness in pixels.
        val thickness = 8f * density
        // Track line and thumb rectangles on their axis.
        if (vertical) {
            val trackLeft = max(0f, size.width - thickness)
            drawRoundRect(
                color = colors.outlineVariant,
                topLeft = Offset(trackLeft, 0f),
                size = Size(thickness, size.height),
                cornerRadius = CornerRadius(thickness / 2f),
            )
            drawRoundRect(
                color = colors.outline,
                topLeft = Offset(trackLeft, geometry.thumbStart * density),
                size = Size(thickness, geometry.thumbLength * density),
                cornerRadius = CornerRadius(thickness / 2f),
            )
        } else {
            val trackTop = max(0f, size.height - thickness)
            drawRoundRect(
                color = colors.outlineVariant,
                topLeft = Offset(0f, trackTop),
                size = Size(size.width, thickness),
                cornerRadius = CornerRadius(thickness / 2f),
            )
            drawRoundRect(
                color = colors.outline,
                topLeft = Offset(geometry.thumbStart * density, trackTop),
                size = Size(geometry.thumbLength * density, thickness),
                cornerRadius = CornerRadius(thickness / 2f),
            )
        }
    }
}

// What: `Modifier.slintBringIntoViewOnFocus()` asks the enclosing Flickable to reveal this element when it gains focus.
// Why: a focused control scrolls into view in Slint, and generated support views attach this to their nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Modifier.slintBringIntoViewOnFocus(): Modifier {
//   const requester = remember(() => BringIntoViewRequester()); const scope = rememberCoroutineScope();
//   return this.bringIntoViewRequester(requester).onFocusChanged(s => { if (s.hasFocus) scope.launch(() => requester.bringIntoView()); });
// }
// ```
@Composable
fun Modifier.slintBringIntoViewOnFocus(): Modifier {
    // The requester that bubbles this node's rectangle up to the scroll responder.
    val requester = remember { BringIntoViewRequester() }
    // The coroutine scope for the suspend bringIntoView call.
    val scope = rememberCoroutineScope()
    // Observe focus on this node or its children and reveal it.
    return this
        .bringIntoViewRequester(requester)
        .onFocusChanged { state ->
            if (state.hasFocus) {
                scope.launch { requester.bringIntoView() }
            }
        }
}

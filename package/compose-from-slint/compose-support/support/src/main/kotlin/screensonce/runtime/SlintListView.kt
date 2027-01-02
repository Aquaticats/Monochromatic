// What: the Compose list that maps Slint's vertical ListView: a LazyColumn with Slint's content-y,
// content-height and content-width projections and ensure-row-visible.
// Why: Slint's ListView measures rows as it draws and keeps only the visible window, and the Compose list must
// do the same without building a model-sized list or moving the top row when a new row height is measured.
package screensonce.runtime

// What: `androidx.compose.foundation.gestures.scrollBy` scrolls a LazyListState by a pixel delta.
// Why: a small line or page step keeps the current within-row offset instead of re-resolving it from the top.
//
// In TS you'd write (pseudocode):
// ```ts
// import { scrollBy } from '@compose/foundation/gestures';
// ```
import androidx.compose.foundation.gestures.scrollBy
// What: `androidx.compose.foundation.layout.Box`, `Alignment`, `width` and `fillMaxHeight` place the list's bar over its rows.
// Why: Slint draws the ListView's own scroll bar at the end edge without taking width from the rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Alignment, Box, fillMaxHeight, width } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.width
import androidx.compose.ui.Alignment
// What: `androidx.compose.foundation.lazy.LazyColumn` is Compose's keyed lazy vertical list.
// Why: it composes only visible rows and keeps stable keys across data changes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LazyColumn, LazyListLayoutInfo, LazyListState, items, rememberLazyListState } from '@compose/foundation/lazy';
// ```
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListLayoutInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
// What: `androidx.compose.runtime` holds the composable, remembered state and snapshot flow.
// Why: the list reads layout changes without recomposing each row for every scroll frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, LaunchedEffect, remember, rememberCoroutineScope, snapshotFlow } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
// What: `androidx.compose.ui.Modifier` configures the list node.
// Why: tags and semantics passed by generated code stay on the same node as the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.platform.LocalDensity` converts Compose pixels and logical Slint pixels.
// Why: content-y and row heights are Slint logical pixels while LazyListState stores device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.semantics` attaches the vertical list's collection count.
// Why: TalkBack hears the row count of the list, including a million rows, from this one node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CollectionInfo, collectionInfo, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.unit.Density` carries the scale and font scale used for row remeasurement.
// Why: a width or text-size change remeasures rows and must keep the top row's place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
// What: `androidx.compose.ui.unit.dp` gives the scroll bar its 14 logical pixel width.
// Why: the fluent ListView's bar is 14 px wide and floats over the rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `kotlinx.coroutines.CoroutineScope`, `Job` and `launch` run the suspend scroll calls.
// Why: writing content-y and ensure-row-visible schedule the list scroll on the composition's coroutine scope.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineScope, Job, launch } from 'kotlinx.coroutines';
// ```
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
// What: `kotlin.math.abs`, `max`, `min`, `round` and `roundToInt` compute pixel offsets.
// Why: clamping and resolving scroll offsets needs whole-pixel safe arithmetic.
//
// In TS you'd write (pseudocode):
// ```ts
// import { abs, max, min, round, roundToInt } from 'kotlin.math';
// ```
import kotlin.math.abs
import kotlin.math.max
import kotlin.math.min
import kotlin.math.round
import kotlin.math.roundToInt

// What: `private const val BOTTOM_SCROLL_STEPS` bounds the frames `settleAtBottom` waits for the list layout.
// Why: each step moves at least one viewport or lines the last row up, and the list ends the loop as soon as it fits.
private const val BOTTOM_SCROLL_STEPS: Int = 16

// What: `enum class SlintScrollBehavior` selects an immediate or animated programmatic scroll.
// Why: Slint's ensure-row-visible and scroll callbacks take an instant or animated behavior.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintScrollBehavior { Instant, Animated, Smooth }
// ```
enum class SlintScrollBehavior {
    // Jump immediately to the destination row.
    Instant,
    // Animate to the destination row.
    Animated,
    // Animate to the destination row, the name Slint's ScrollBehavior enum uses.
    Smooth,
}

// What: `data class SlintScrollbarGeometry` holds the Slint scrollbar's derived numbers for one viewport height.
// Why: drawing, dragging and semantic value all read the same range, thumb height, travel, fraction and top.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintScrollbarGeometry = { range: number; scrollable: boolean; thumbHeight: number; travel: number; fraction: number; thumbTop: number };
// ```
data class SlintScrollbarGeometry(
    // How far the content can move, in Slint logical pixels.
    val range: Float,
    // Whether the content is taller than the viewport.
    val scrollable: Boolean,
    // Height of the drawn thumb in logical pixels.
    val thumbHeight: Float,
    // Room the thumb can travel inside the viewport.
    val travel: Float,
    // How far down the content is, from 0 to 1.
    val fraction: Float,
    // Top of the thumb in logical pixels inside the viewport.
    val thumbTop: Float,
)

// What: `computeScrollbarGeometry` derives Slint's scrollbar numbers from content-y, content-height and viewport.
// Why: the scrollbar and the list share one formula for range, thumb size and fraction.
//
// In TS you'd write (pseudocode):
// ```ts
// function computeScrollbarGeometry(contentY: number, contentHeight: number, viewportHeight: number, minThumb: number): SlintScrollbarGeometry
// ```
internal fun computeScrollbarGeometry(
    contentY: Float,
    contentHeight: Float,
    viewportHeight: Float,
    minThumb: Float,
): SlintScrollbarGeometry {
    // What: `finiteContentY`, `finiteContentHeight` and `finiteViewportHeight` turn an unmeasured length into zero.
    // Why: a list size or offset bound to an assigned width or height before the first measure is not a number, and
    // the division and comparisons below would spread it through the geometry.
    val finiteContentY = if (contentY.isFinite()) contentY else 0f
    val finiteContentHeight = if (contentHeight.isFinite()) contentHeight else 0f
    val finiteViewportHeight = if (viewportHeight.isFinite()) viewportHeight else 0f
    val range = max(0f, finiteContentHeight - finiteViewportHeight)
    val scrollable = range > 0.5f && finiteViewportHeight > 0f
    val measuredThumb = if (finiteContentHeight > 0f) {
        min(finiteViewportHeight, max(minThumb, round(finiteViewportHeight * finiteViewportHeight / finiteContentHeight) * 1f))
    } else {
        0f
    }
    val thumbHeight = if (scrollable) measuredThumb else 0f
    val travel = max(0f, finiteViewportHeight - thumbHeight)
    val fraction = if (range > 0f) (-finiteContentY / range).coerceIn(0f, 1f) else 0f
    val thumbTop = round(travel * fraction) * 1f
    return SlintScrollbarGeometry(
        range = range,
        scrollable = scrollable,
        thumbHeight = thumbHeight,
        travel = travel,
        fraction = fraction,
        thumbTop = thumbTop,
    )
}

// What: `class SlintListViewState` keeps one LazyListState plus the measured row heights and cached row estimate.
// Why: content-y, content-height and content-width are Slint projections over the lazy list, and writes to
// content-y resolve to an item index and offset without building a model-sized list.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintListViewState { constructor(listState, scope, density, initialRowHeight) {} }
// ```
class SlintListViewState internal constructor(
    // The Compose lazy list state that owns visible rows and the scroll position.
    internal val listState: LazyListState,
    // The composition's coroutine scope used for suspend scroll calls.
    private val scope: CoroutineScope,
    // The density at which the state was created.
    initialDensity: Density,
    // The row height expression's initial estimate in logical pixels, or NaN when unknown.
    private val initialRowHeight: Float,
) {
    // The current density and font scale of the screen showing the list.
    private var density: Density = initialDensity
    // Measured logical heights of rows that have been laid out, keyed by row index.
    private val measuredHeights = HashMap<Int, Float>()
    // The frozen estimate for rows not measured yet, so content-y does not drift as new heights appear.
    private var rowHeightEstimate: Float = initialRowHeight
    // The last recorded item count, to notice data changes.
    private var lastCount: Int = -1
    // The last recorded viewport width in pixels, to notice a width reflow.
    private var lastViewportWidthPx: Int = -1
    // The last recorded font scale, to notice a text-size reflow.
    private var lastFontScale: Float = Float.NaN
    // The first visible row before the latest reflow, restored after rows remeasure.
    private var lastFirstIndex: Int = 0
    // The within-row offset before the latest reflow, clamped to the new row height after rows remeasure.
    private var lastOffsetLogical: Float = 0f
    // A pending reflow restore waiting for the next laid-out frame.
    private var pendingRestoreIndex: Int = -1
    // The old within-row offset that the pending restore clamps.
    private var pendingRestoreOffset: Float = 0f
    // The latest scheduled scroll, cancelled when a newer write replaces it.
    private var scrollJob: Job? = null

    // What: `updateDensity` stores the composition's current density and font scale.
    // Why: recordLayout compares the font scale and converts item pixels into Slint logical pixels.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // updateDensity(newDensity: Density): void { this.density = newDensity; }
    // ```
    internal fun updateDensity(newDensity: Density) {
        density = newDensity
    }

    // What: `recordLayout` remembers visible row heights and notices count, width and font-scale changes.
    // Why: content-height is the sum of measured heights plus the frozen estimate, and a reflow keeps the top row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // recordLayout(info: LazyListLayoutInfo, allowRestore: boolean): void { ... }
    // ```
    internal fun recordLayout(
        info: LazyListLayoutInfo,
        allowRestore: Boolean,
    ) {
        val count = info.totalItemsCount
        val viewportWidthPx = info.viewportSize.width
        val fontScale = density.fontScale
        val firstRecord = lastCount == -1
        // Only the layout flow may start a reflow restore; a getter read during composition must not record stale rows.
        if (allowRestore && !firstRecord) {
            val reflow = viewportWidthPx != lastViewportWidthPx || fontScale != lastFontScale
            if (reflow) {
                measuredHeights.clear()
                rowHeightEstimate = if (initialRowHeight.isNaN()) Float.NaN else initialRowHeight
                pendingRestoreIndex = lastFirstIndex
                pendingRestoreOffset = lastOffsetLogical
            } else if (count != lastCount) {
                measuredHeights.clear()
            }
        }
        val scale = density.density
        var visibleSum = 0f
        var visibleCount = 0
        for (item in info.visibleItemsInfo) {
            if (item.index in 0 until count) {
                val logical = item.size.toFloat() / scale
                measuredHeights[item.index] = logical
                visibleSum += logical
                visibleCount += 1
            }
        }
        if (rowHeightEstimate.isNaN() && visibleCount > 0) {
            rowHeightEstimate = visibleSum / visibleCount
        }
        if (!allowRestore) {
            return
        }
        lastCount = count
        lastViewportWidthPx = viewportWidthPx
        lastFontScale = fontScale
        if (pendingRestoreIndex >= 0 && pendingRestoreIndex < count) {
            val target = pendingRestoreIndex
            val newHeight = measuredHeights[target] ?: estimateValue()
            if (newHeight.isFinite() && newHeight > 0f) {
                val largestOffset = max(0f, newHeight - 1f / scale)
                val clamped = min(pendingRestoreOffset, largestOffset)
                if (clamped < pendingRestoreOffset) {
                    listState.requestScrollToItem(target, (clamped * scale).roundToInt())
                }
            }
            pendingRestoreIndex = -1
        }
        val firstIndex = info.visibleItemsInfo.firstOrNull()?.index ?: listState.firstVisibleItemIndex
        lastFirstIndex = firstIndex
        if (count > 0 && firstIndex in 0 until count) {
            lastOffsetLogical = listState.firstVisibleItemScrollOffset.toFloat() / scale
        }
    }

    // What: `estimateValue` returns the frozen row height estimate in logical pixels.
    // Why: unmeasured rows use one stable number so content-y does not move when other row heights come into view.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private estimateValue(): number { return Number.isNaN(this.rowHeightEstimate) ? 0 : this.rowHeightEstimate; }
    // ```
    private fun estimateValue(): Float {
        if (!rowHeightEstimate.isNaN() && rowHeightEstimate > 0f) return rowHeightEstimate
        if (measuredHeights.isEmpty()) return 0f
        var sum = 0f
        for (value in measuredHeights.values) sum += value
        return sum / measuredHeights.size
    }

    // What: `viewportHeightValue` returns the visible list height in Slint logical pixels.
    // Why: content-y's minimum and scrollbar range subtract this viewport height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private viewportHeightValue(info: LazyListLayoutInfo): number { return info.viewportSize.height / this.density.density; }
    // ```
    private fun viewportHeightValue(info: LazyListLayoutInfo): Float {
        val heightPx = if (info.viewportSize.height > 0) {
            info.viewportSize.height.toFloat()
        } else {
            (info.viewportEndOffset - info.viewportStartOffset).toFloat()
        }
        return heightPx / density.density
    }

    // What: `viewportHeight` is the visible list height in Slint logical pixels.
    // Why: page keys and scrollbar formulas use the list's viewport height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get viewportHeight(): number { return this.viewportHeightValue(this.listState.layoutInfo); }
    // ```
    val viewportHeight: Float
        get() {
            val info = listState.layoutInfo
            recordLayout(info, allowRestore = false)
            return viewportHeightValue(info)
        }

    // What: `visibleHeight` is Slint's visible-height: the list's own viewport height.
    // Why: search.slint reads results.visible-height to keep the ringed row inside the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get visibleHeight(): number { return this.viewportHeight; }
    // ```
    val visibleHeight: Float
        get() = viewportHeight

    // What: `visibleWidth` is Slint's visible-width: the list viewport's own width.
    // Why: a list row measures its text against the width the listener sees.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get visibleWidth(): number { return this.listState.layoutInfo.viewportSize.width / this.density.density; }
    // ```
    val visibleWidth: Float
        get() {
            val info = listState.layoutInfo
            recordLayout(info, allowRestore = false)
            return info.viewportSize.width.toFloat() / density.density
        }

    // What: `visibleRowCount` is how many rows the list currently draws.
    // Why: tests and diagnostics compare the drawn window with the visible row count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get visibleRowCount(): number { return this.listState.layoutInfo.visibleItemsInfo.length; }
    // ```
    val visibleRowCount: Int
        get() {
            val info = listState.layoutInfo
            recordLayout(info, allowRestore = false)
            return info.visibleItemsInfo.size
        }

    // What: `firstVisibleItemIndex` is the first row index drawn in the viewport.
    // Why: content-y -3900 of 20 px rows must make row 195 first, and a kept row keeps this index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get firstVisibleItemIndex(): number { return this.listState.firstVisibleItemIndex; }
    // ```
    val firstVisibleItemIndex: Int
        get() = listState.firstVisibleItemIndex

    // What: `firstVisibleItemScrollOffset` is how far the first visible row is scrolled past the viewport top.
    // Why: the page step expects first visible row 4 at offset 10, and rotation restores offset 12.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get firstVisibleItemScrollOffset(): number { return Math.round(this.listState.firstVisibleItemScrollOffset / this.density.density); }
    // ```
    val firstVisibleItemScrollOffset: Int
        get() = (listState.firstVisibleItemScrollOffset.toFloat() / density.density).roundToInt()

    // What: `sumBefore` sums the row heights before one index using measured heights and the frozen estimate.
    // Why: content-y is the negative of that sum plus the first visible row's offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private sumBefore(index: number): number { ... }
    // ```
    private fun sumBefore(index: Int): Float {
        var sum = 0f
        var measured = 0
        for ((rowIndex, height) in measuredHeights) {
            if (rowIndex in 0 until index) {
                sum += height
                measured += 1
            }
        }
        val missing = index - measured
        if (missing > 0) sum += estimateValue() * missing
        return sum
    }

    // What: `contentHeight` is the total content height in logical pixels.
    // Why: a 200-row list of 20 px rows reports 4000, and a wrapped list reports the sum of its measured rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get contentHeight(): number { ... }
    // ```
    val contentHeight: Float
        get() {
            val info = listState.layoutInfo
            recordLayout(info, allowRestore = false)
            val count = info.totalItemsCount
            if (count <= 0) return 0f
            var sum = 0f
            var measured = 0
            for ((rowIndex, height) in measuredHeights) {
                if (rowIndex in 0 until count) {
                    sum += height
                    measured += 1
                }
            }
            val missing = count - measured
            if (missing <= 0) return sum
            val estimate = estimateValue()
            return if (estimate > 0f) sum + estimate * missing else sum
        }

    // What: `contentWidth` is the list content's width in logical pixels.
    // Why: rows fill the list viewport width, and Slint's content-width reports the same total width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get contentWidth(): number { return this.listState.layoutInfo.viewportSize.width / this.density.density; }
    // ```
    val contentWidth: Float
        get() {
            val info = listState.layoutInfo
            recordLayout(info, allowRestore = false)
            return info.viewportSize.width.toFloat() / density.density
        }

    // What: `viewportWidth` is Slint's deprecated viewport-width alias of content-width.
    // Why: a screen written against Slint's older name reads the same content width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get viewportWidth(): number { return this.contentWidth; }
    // ```
    val viewportWidth: Float
        get() = contentWidth

    // What: `viewportY` reads and writes Slint's deprecated viewport-y alias of content-y.
    // Why: a written binding on viewport-y moves and reads the list as content-y does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get viewportY(): number { return this.contentY; } set viewportY(v: number) { this.contentY = v; }
    // ```
    var viewportY: Float
        get() = contentY
        set(value) {
            contentY = value
        }

    // What: `contentY` reads and writes Slint's negative content offset.
    // Why: scrollbars, page keys and bindings read it and write a new offset to move the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get contentY(): number { ... } set contentY(value: number) { this.scrollToContentY(value); }
    // ```
    var contentY: Float
        get() {
            val info = listState.layoutInfo
            recordLayout(info, allowRestore = false)
            val count = info.totalItemsCount
            if (count <= 0) return 0f
            val firstIndex = info.visibleItemsInfo.firstOrNull()?.index ?: listState.firstVisibleItemIndex
            val offsetLogical = listState.firstVisibleItemScrollOffset.toFloat() / density.density
            return -(sumBefore(firstIndex) + offsetLogical)
        }
        set(value) {
            scrollToContentY(value, SlintScrollBehavior.Instant)
        }

    // What: `resolveTarget` turns a distance from the top into an item index and within-row offset.
    // Why: writing content-y must reach the same row and offset in a lazy list whose rows vary in height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private resolveTarget(distance: number, info: LazyListLayoutInfo): Pair<number, number> { ... }
    // ```
    private fun resolveTarget(
        distance: Float,
        info: LazyListLayoutInfo,
    ): Pair<Int, Float> {
        val count = info.totalItemsCount
        if (count <= 0) return 0 to 0f
        val estimate = estimateValue()
        val step = if (estimate > 0f) estimate else 1f
        var remaining = distance.coerceAtLeast(0f)
        val entries = measuredHeights.entries
            .filter { (index, _) -> index in 0 until count }
            .sortedBy { (index, _) -> index }
        var index = 0
        for ((measuredIndex, height) in entries) {
            if (measuredIndex < index) continue
            val gap = measuredIndex - index
            if (gap > 0) {
                val gapHeight = gap * step
                if (remaining < gapHeight) {
                    val inside = (remaining / step).toInt().coerceIn(0, gap - 1)
                    return (index + inside) to (remaining - inside * step)
                }
                remaining -= gapHeight
                index += gap
            }
            if (remaining < height) return index to remaining
            remaining -= height
            index += 1
        }
        if (index >= count) {
            val lastHeight = measuredHeights[count - 1] ?: step
            return (count - 1) to max(0f, lastHeight - 1f)
        }
        val gap = count - index
        val inside = (remaining / step).toInt().coerceIn(0, gap - 1)
        return (index + inside) to (remaining - inside * step)
    }

    // What: `settleAtBottom` scrolls on to the last row and lines its bottom up with the viewport bottom.
    // Why: content-height adds one frozen estimate for rows not measured yet, so a long jump to the bottom can land
    //      short when the last rows are taller than the first rows; End must still show the last notice line.
    private suspend fun settleAtBottom(count: Int) {
        for (attempt in 0 until BOTTOM_SCROLL_STEPS) {
            // Let Compose lay out the rows the last scroll request placed before reading their bounds.
            withFrameNanos { }
            val after = listState.layoutInfo
            val last = after.visibleItemsInfo.lastOrNull() ?: return
            if (last.index < count - 1) {
                if (!listState.canScrollForward) return
                listState.scrollBy((after.viewportEndOffset - after.viewportStartOffset).toFloat())
                continue
            }
            val gap = (last.offset + last.size - after.viewportEndOffset).toFloat()
            if (abs(gap) < 1f) return
            if (gap > 0f && !listState.canScrollForward) return
            if (gap < 0f && !listState.canScrollBackward) return
            listState.scrollBy(gap)
        }
    }

    // What: `scrollToContentY` clamps a requested content-y and schedules the matching list scroll.
    // Why: a small page step scrolls by its delta, while a long jump resolves to an item and offset.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scrollToContentY(y: number, behavior: SlintScrollBehavior = Instant): void { ... }
    // ```
    fun scrollToContentY(
        y: Float,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        // What: a requested offset that is not a number is ignored.
        // Why: before the first measure an expression can read an assigned height that is not a number yet, and
        // clamping and rounding it would stop the list.
        if (!y.isFinite()) return
        val info = listState.layoutInfo
        recordLayout(info, allowRestore = false)
        val count = info.totalItemsCount
        if (count <= 0) return
        val viewport = viewportHeightValue(info)
        val height = contentHeight
        val minimum = min(0f, viewport - height)
        val target = y.coerceIn(minimum, 0f)
        val current = contentY
        val delta = target - current
        if (abs(delta) < 0.001f) return
        val atBottom = target <= minimum + 0.5f
        scrollJob?.cancel()
        val scale = density.density
        scrollJob = scope.launch {
            if (behavior == SlintScrollBehavior.Animated || behavior == SlintScrollBehavior.Smooth) {
                val resolved = resolveTarget(-target, info)
                listState.animateScrollToItem(resolved.first, (resolved.second * scale).roundToInt())
                if (atBottom) settleAtBottom(count)
            } else if (!atBottom && abs(delta) <= viewport * 1.5f) {
                listState.scrollBy(-delta * scale)
            } else {
                val resolved = resolveTarget(-target, info)
                listState.scrollToItem(resolved.first, (resolved.second * scale).roundToInt())
                if (atBottom) settleAtBottom(count)
            }
        }
    }

    // What: `ensureRowVisible` scrolls a row to the viewport top when it is not already fully visible.
    // Why: Slint's ensure-row-visible reveals an off-screen row, leaves a visible row alone and aligns a tall row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ensureRowVisible(row: number, behavior: SlintScrollBehavior = Instant): void { ... }
    // ```
    fun ensureRowVisible(
        row: Int,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        val info = listState.layoutInfo
        recordLayout(info, allowRestore = false)
        if (row < 0 || row >= info.totalItemsCount) return
        val viewport = (info.viewportEndOffset - info.viewportStartOffset).toFloat()
        val visible = info.visibleItemsInfo.firstOrNull { item -> item.index == row }
        if (visible != null && visible.offset >= 0 && visible.offset + visible.size <= viewport) return
        scrollJob?.cancel()
        scrollJob = scope.launch {
            if (behavior == SlintScrollBehavior.Animated || behavior == SlintScrollBehavior.Smooth) {
                listState.animateScrollToItem(row, 0)
            } else {
                listState.scrollToItem(row, 0)
            }
        }
    }

    // What: `scrollTo` moves the list so a content position sits at its top, as Flickable's scroll-to does.
    // Why: Slint's scroll-to takes a position from the content top while content-y is its negative.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scrollTo(top: number, behavior: SlintScrollBehavior = Instant): void { this.scrollToContentY(-top, behavior); }
    // ```
    fun scrollTo(
        top: Float,
        behavior: SlintScrollBehavior = SlintScrollBehavior.Instant,
    ) {
        scrollToContentY(-top, behavior)
    }

    // What: `scrollbarGeometry` returns the Slint scrollbar numbers for a viewport height.
    // Why: the scrollbar drawing, dragging and semantics all read the same range and fraction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scrollbarGeometry(viewportHeight: number, minThumb: number = 48): SlintScrollbarGeometry { ... }
    // ```
    fun scrollbarGeometry(
        viewportHeight: Float,
        minThumb: Float = 48f,
    ): SlintScrollbarGeometry {
        val info = listState.layoutInfo
        recordLayout(info, allowRestore = false)
        val height = contentHeight
        val y = contentY
        return computeScrollbarGeometry(y, height, viewportHeight, minThumb)
    }
}

// What: `rememberSlintListViewState` creates and remembers one list state for a composition.
// Why: generated list screens call it once and pass the state to the list and its scrollbar.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function rememberSlintListViewState(initialRowHeight = NaN, initialFirstVisibleItemIndex = 0, initialFirstVisibleItemScrollOffset = 0): SlintListViewState
// ```
@Composable
fun rememberSlintListViewState(
    // The row height expression's initial estimate in logical pixels, or NaN when unknown.
    initialRowHeight: Float = Float.NaN,
    // The row index shown first when the list opens, for opening in the middle.
    initialFirstVisibleItemIndex: Int = 0,
    // The within-row offset in logical pixels when the list opens.
    initialFirstVisibleItemScrollOffset: Int = 0,
): SlintListViewState {
    val density = LocalDensity.current
    val scope = rememberCoroutineScope()
    val initialOffsetPx = (initialFirstVisibleItemScrollOffset * density.density).roundToInt()
    val listState = rememberLazyListState(initialFirstVisibleItemIndex, initialOffsetPx)
    val state = remember(listState) { SlintListViewState(listState, scope, density, initialRowHeight) }
    state.updateDensity(density)
    return state
}

// What: `SlintListView` draws a LazyColumn with Slint's list semantics and layout recording.
// Why: the generator maps each Slint ListView to this composable and its row template to the row lambda.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintListView(state, count, modifier = Modifier, key = null, contentType = null, verticalScrollbarPolicy = AsNeeded, horizontalScrollbarPolicy = AsNeeded, row: @Composable (index: number) => void)
// ```
@Composable
fun SlintListView(
    // The list state that holds the scroll position and projections.
    state: SlintListViewState,
    // How many rows the model has; a million is a number, not a list of objects.
    count: Int,
    // The written geometry and semantics of the list node.
    modifier: Modifier = Modifier,
    // The stable key of each row, or null to key rows by index as Slint's keyless rows do.
    // Gotcha: when a caller passes keys, they must differ across rows; Compose ends the app when two rows share one.
    key: ((Int) -> Any)? = null,
    // The row content type, or null to give every row the same type.
    contentType: ((Int) -> Any)? = null,
    // Slint's vertical-scrollbar-policy: when the vertical bar is drawn.
    verticalScrollbarPolicy: ScrollBarPolicy = ScrollBarPolicy.AsNeeded,
    // Slint's horizontal-scrollbar-policy: accepted for written lists; a vertical list never scrolls sideways.
    horizontalScrollbarPolicy: ScrollBarPolicy = ScrollBarPolicy.AsNeeded,
    // The row template drawn for one row index.
    row: @Composable (Int) -> Unit,
) {
    state.updateDensity(LocalDensity.current)
    LaunchedEffect(state) {
        snapshotFlow { state.listState.layoutInfo }.collect { info ->
            state.recordLayout(info, allowRestore = true)
        }
    }
    val listModifier = modifier.semantics {
        collectionInfo = CollectionInfo(rowCount = count, columnCount = 1)
    }
    // The horizontal policy stays in the signature so generated lists pass what Slint declares;
    // a vertical list never scrolls sideways, so it shows no horizontal bar.
    // A mouse wheel turned over a row scrolls the list by Slint's distance.
    SlintScrollContainer(state.listState) {
        // The bar lies over the rows at the list's end edge.
        Box(modifier = Modifier) {
            LazyColumn(
                state = state.listState,
                modifier = listModifier,
            ) {
                items(
                    count = count,
                    key = key ?: { index -> index },
                    contentType = contentType ?: { 0 },
                ) { index ->
                    row(index)
                }
            }
            SlintListVerticalBar(
                state = state,
                policy = verticalScrollbarPolicy,
                modifier = Modifier
                    .align(Alignment.CenterEnd)
                    .width(14.dp)
                    .fillMaxHeight(),
            )
        }
    }
}

// What: `@Composable fun SlintListVerticalBar` draws the list's own vertical bar when its policy asks for it.
// Why: reading content height in its own composable recomposes only the bar on scroll, never the rows.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintListVerticalBar(state, policy, modifier) {
//   const show = policy === AlwaysOn || (policy === AsNeeded && state.contentHeight > state.viewportHeight + 0.5);
//   if (show) SlintScrollbar(state, modifier);
// }
// ```
@Composable
private fun SlintListVerticalBar(
    // The list state whose scroll range decides whether an as-needed bar shows.
    state: SlintListViewState,
    // Slint's vertical-scrollbar-policy.
    policy: ScrollBarPolicy,
    // The bar's place at the list's end edge.
    modifier: Modifier,
) {
    // Show an always-on bar, an as-needed bar only when the rows overflow, and never an always-off bar.
    val show = when (policy) {
        ScrollBarPolicy.AlwaysOff -> false
        ScrollBarPolicy.AlwaysOn -> true
        ScrollBarPolicy.AsNeeded -> state.contentHeight > state.viewportHeight + 0.5f
    }
    if (!show) {
        return
    }
    SlintScrollbar(state = state, modifier = modifier)
}

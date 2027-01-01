// What: the pure size solver for Slint's non-wrapping horizontal and vertical boxes and their layout-info functions.
// Why: a box solves its cells' sizes before Compose measures any child, so each child is measured once with the
// final width and height.
package screensonce.runtime

// What: `LAYOUT_EPSILON` is the tiny room below which the grow and shrink loop stops moving cells.
// Why: floating point division of a row's room can leave a fraction of a pixel that must not spin the loop.
//
// In TS you'd write (pseudocode):
// ```ts
// const LAYOUT_EPSILON = 0.0001;
// ```
private const val LAYOUT_EPSILON: Float = 1e-4f

// What: `data class CellPlacement` holds one cell's solved left, top, width and height in logical pixels.
// Why: the measure policy places every child from this one placement and never asks Compose for its size back.
//
// In TS you'd write (pseudocode):
// ```ts
// type CellPlacement = { x: number; y: number; width: number; height: number };
// ```
internal data class CellPlacement(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `fun applyOverrides(info, horizontal, cell)` merges a cell's explicit size constraints on top of its
// element's own layout info.
// Why: a written width, min, max, preferred, percent or stretch belongs to the cell slot, not the element's inside.
//
// In TS you'd write (pseudocode):
// ```ts
// function applyOverrides(info: LayoutInfo, horizontal: boolean, cell: SlintBoxCell): LayoutInfo { ... }
// ```
internal fun applyOverrides(
    info: LayoutInfo,
    horizontal: Boolean,
    cell: SlintBoxCell,
): LayoutInfo {
    var min = info.min
    var preferred = info.preferred
    var max = info.max
    var minPercent = info.minPercent
    var maxPercent = info.maxPercent
    var stretch = info.stretch
    if (horizontal) {
        val fixed = cell.width
        if (!fixed.isNaN()) {
            min = fixed
            preferred = fixed
            max = fixed
        }
        if (!cell.minWidth.isNaN()) min = cell.minWidth
        if (!cell.maxWidth.isNaN()) max = cell.maxWidth
        if (!cell.preferredWidth.isNaN()) preferred = cell.preferredWidth
        if (!cell.widthPercent.isNaN()) {
            minPercent = cell.widthPercent
            maxPercent = cell.widthPercent
        }
        if (!cell.horizontalStretch.isNaN()) stretch = cell.horizontalStretch
    } else {
        val fixed = cell.height
        if (!fixed.isNaN()) {
            min = fixed
            preferred = fixed
            max = fixed
        }
        if (!cell.minHeight.isNaN()) min = cell.minHeight
        if (!cell.maxHeight.isNaN()) max = cell.maxHeight
        if (!cell.preferredHeight.isNaN()) preferred = cell.preferredHeight
        if (!cell.heightPercent.isNaN()) {
            minPercent = cell.heightPercent
            maxPercent = cell.heightPercent
        }
        if (!cell.verticalStretch.isNaN()) stretch = cell.verticalStretch
    }
    return LayoutInfo(min, preferred, max, minPercent, maxPercent, stretch)
}

// What: `fun effectiveBounds(info, basis)` resolves a cell's minimum and maximum against a finite content basis.
// Why: a percent width or height resolves only when the parent's basis is finite and known.
//
// In TS you'd write (pseudocode):
// ```ts
// function effectiveBounds(info: LayoutInfo, basis: number): [number, number] {
//   let min = info.min; let max = info.max;
//   if (Number.isFinite(basis)) { min = Math.max(min, info.minPercent / 100 * basis); max = Math.min(max, info.maxPercent / 100 * basis); }
//   return [min, Math.max(max, min)];
// }
// ```
internal fun effectiveBounds(
    info: LayoutInfo,
    basis: Float,
): Pair<Float, Float> {
    var min = info.min
    var max = info.max
    if (basis.isFinite()) {
        if (info.minPercent > 0f) {
            min = maxOf(min, info.minPercent / 100f * basis)
        }
        if (info.maxPercent >= 0f && info.maxPercent.isFinite()) {
            max = minOf(max, info.maxPercent / 100f * basis)
        }
    }
    if (max < min) max = min
    return min to max
}

// What: `fun effectiveCrossAlignment(container, cell)` resolves `auto` to the container's setting and the
// container's `auto` to stretch.
// Why: a cell's cross-axis self alignment overrides the container only when it is not `auto`.
//
// In TS you'd write (pseudocode):
// ```ts
// function effectiveCrossAlignment(container: CrossAxisAlignment, cell: CrossAxisAlignment): CrossAxisAlignment {
//   const resolvedContainer = container === Auto ? Stretch : container;
//   return cell === Auto ? resolvedContainer : cell;
// }
// ```
internal fun effectiveCrossAlignment(
    container: CrossAxisAlignment,
    cell: CrossAxisAlignment,
): CrossAxisAlignment {
    val resolvedContainer = if (container == CrossAxisAlignment.Auto) CrossAxisAlignment.Stretch else container
    return if (cell == CrossAxisAlignment.Auto) resolvedContainer else cell
}

// What: `fun solveMainSizes` applies Slint's percent bounds, start clamp, grow/shrink loop and stretch weights.
// Why: this is the one place main-axis sizes are solved, used both by layout draws and by nested box info.
//
// In TS you'd write (pseudocode):
// ```ts
// function solveMainSizes(infos: LayoutInfo[], innerMain: number, spacing: number, alignment: BoxAlignment): number[]
// ```
internal fun solveMainSizes(
    infos: List<LayoutInfo>,
    innerMain: Float,
    spacing: Float,
    alignment: BoxAlignment,
): FloatArray {
    val count = infos.size
    if (count == 0) return FloatArray(0)
    if (!innerMain.isFinite()) {
        return FloatArray(count) { index ->
            val info = infos[index]
            val max = maxOf(info.max, info.min)
            info.preferred.coerceIn(info.min, max)
        }
    }
    val gaps = spacing * (count - 1).coerceAtLeast(0)
    val content = innerMain - gaps
    val basis = if (content.isFinite()) content else Float.NaN
    val mins = FloatArray(count)
    val maxs = FloatArray(count)
    val sizes = FloatArray(count)
    var sum = 0f
    for (index in 0 until count) {
        val info = infos[index]
        val bounds = effectiveBounds(info, basis)
        mins[index] = bounds.first
        maxs[index] = bounds.second
        val size = info.preferred.coerceIn(bounds.first, bounds.second)
        sizes[index] = size
        sum += size
    }
    var free = content - sum
    val growing = free > 0f
    // A start, center or end alignment leaves spare room alone unless some cell asks for it with a stretch weight.
    val anyRequestedStretch = infos.any { cell -> cell.stretch > LAYOUT_EPSILON }
    if (growing && alignment != BoxAlignment.Stretch && !anyRequestedStretch) return sizes
    if (kotlin.math.abs(free) <= LAYOUT_EPSILON) return sizes
    // What: `candidates` and `deltas` are reused per round of the grow or shrink loop.
    // Why: cells that reach their bound leave the open set and the leftover room is shared again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const candidates: number[] = []; const deltas: number[] = [];
    // ```
    val candidates = IntArray(count)
    val deltas = FloatArray(count)
    while (kotlin.math.abs(free) > LAYOUT_EPSILON) {
        var candidateCount = 0
        var anyStretch = false
        for (index in 0 until count) {
            val canMove = if (growing) {
                sizes[index] < maxs[index] - LAYOUT_EPSILON
            } else {
                sizes[index] > mins[index] + LAYOUT_EPSILON
            }
            if (canMove) {
                candidates[candidateCount] = index
                candidateCount += 1
                if (infos[index].stretch > LAYOUT_EPSILON) anyStretch = true
            }
        }
        if (candidateCount == 0) break
        var totalWeight = 0f
        for (item in 0 until candidateCount) {
            val index = candidates[item]
            val weight = if (anyStretch) maxOf(0f, infos[index].stretch) else 1f
            totalWeight += weight
        }
        if (totalWeight <= LAYOUT_EPSILON) break
        var moved = 0f
        for (item in 0 until candidateCount) {
            val index = candidates[item]
            val weight = if (anyStretch) maxOf(0f, infos[index].stretch) else 1f
            if (weight <= LAYOUT_EPSILON) {
                deltas[item] = 0f
                continue
            }
            val share = free * weight / totalWeight
            val capacity = if (growing) maxs[index] - sizes[index] else sizes[index] - mins[index]
            val delta = if (growing) minOf(share, capacity) else maxOf(share, -capacity)
            deltas[item] = delta
            moved += delta
        }
        if (kotlin.math.abs(moved) <= LAYOUT_EPSILON) break
        for (item in 0 until candidateCount) {
            sizes[candidates[item]] += deltas[item]
        }
        free -= moved
    }
    return sizes
}

// What: `fun placeMain` turns solved main-axis sizes into cell offsets along the main axis.
// Why: Slint's six alignment values place cells differently; space-between, space-around and space-evenly divide
// the whole remaining inner length rather than adding spacing separately.
//
// In TS you'd write (pseudocode):
// ```ts
// function placeMain(sizes: number[], orders: number[], innerMain: number, spacing: number, alignment: BoxAlignment): number[]
// ```
internal fun placeMain(
    sizes: FloatArray,
    orders: IntArray,
    innerMain: Float,
    spacing: Float,
    alignment: BoxAlignment,
): FloatArray {
    val count = sizes.size
    val offsets = FloatArray(count)
    if (count == 0) return offsets
    // What: `visualOrder` is the declaration indexes sorted stably by their layout order.
    // Why: layout-order changes visual placement while semantics and focus stay in declaration order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visualOrder = [...sizes.keys()].sort((a, b) => orders[a] - orders[b]);
    // ```
    val visualOrder = (0 until count).sortedBy { orders[it] }
    var total = 0f
    for (size in sizes) total += size
    when (alignment) {
        BoxAlignment.SpaceBetween,
        BoxAlignment.SpaceAround,
        BoxAlignment.SpaceEvenly -> {
            val available = innerMain - total
            val gap = when (alignment) {
                BoxAlignment.SpaceBetween -> if (count > 1) available / (count - 1) else 0f
                BoxAlignment.SpaceAround -> available / count
                else -> available / (count + 1)
            }
            var cursor = when (alignment) {
                BoxAlignment.SpaceAround -> gap / 2f
                BoxAlignment.SpaceEvenly -> gap
                else -> 0f
            }
            for (index in visualOrder) {
                offsets[index] = cursor
                cursor += sizes[index] + gap
            }
        }
        else -> {
            val used = total + spacing * (count - 1)
            val spare = innerMain - used
            var cursor = when (alignment) {
                BoxAlignment.Center -> spare / 2f
                BoxAlignment.End -> spare
                else -> 0f
            }
            for (index in visualOrder) {
                offsets[index] = cursor
                cursor += sizes[index] + spacing
            }
        }
    }
    return offsets
}

// What: `fun boxInfoH` answers a box's horizontal budget: the main sum for a row, the cross merge for a column.
// Why: a parent asks this before assigning any width or height.
//
// In TS you'd write (pseudocode):
// ```ts
// function boxInfoH(horizontal, paddingLeft, paddingRight, paddingTop, paddingBottom, spacing, alignment, crossAxisAlignment, cells, ownHeight): LayoutInfo
// ```
fun boxInfoH(
    // True for a horizontal box, false for a vertical one.
    horizontal: Boolean,
    // Padding on the four physical sides in logical pixels.
    paddingLeft: Float = 0f,
    paddingRight: Float = 0f,
    paddingTop: Float = 0f,
    paddingBottom: Float = 0f,
    // Spacing between consecutive cells in logical pixels.
    spacing: Float = 0f,
    // Main-axis alignment.
    alignment: BoxAlignment = BoxAlignment.Stretch,
    // Container cross-axis alignment.
    crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Stretch,
    // Cells in declaration order.
    cells: List<SlintBoxCell>,
    // The box's own settled height, or NaN when unknown.
    ownHeight: Float = Float.NaN,
): LayoutInfo {
    if (horizontal) {
        val extra = paddingLeft + paddingRight + spacing * (cells.size - 1).coerceAtLeast(0)
        var minSum = 0f
        var preferredSum = 0f
        var maxSum = 0f
        var stretchSum = 0f
        for (cell in cells) {
            val raw = applyOverrides(cell.infoH(ownHeight), true, cell)
            minSum += raw.min
            val boundedMax = maxOf(raw.max, raw.min)
            preferredSum += raw.preferred.coerceIn(raw.min, boundedMax)
            maxSum += raw.max
            stretchSum += raw.stretch
        }
        val min = minSum + extra
        val preferred = preferredSum + extra
        val max = if (alignment == BoxAlignment.Stretch) {
            maxOf(maxSum + extra, min)
        } else {
            Float.POSITIVE_INFINITY
        }
        return LayoutInfo(min, preferred, max, 0f, 100f, stretchSum)
    }
    val horizontalPadding = paddingLeft + paddingRight
    if (cells.isEmpty()) {
        return LayoutInfo(horizontalPadding, horizontalPadding, Float.POSITIVE_INFINITY, 0f, 100f, 0f)
    }
    var minMerge = Float.NEGATIVE_INFINITY
    var maxMerge = Float.POSITIVE_INFINITY
    var preferredMerge = 0f
    var stretchMerge = Float.POSITIVE_INFINITY
    for (cell in cells) {
        val raw = applyOverrides(cell.infoH(ownHeight), true, cell)
        minMerge = maxOf(minMerge, raw.min)
        maxMerge = minOf(maxMerge, raw.max)
        preferredMerge = maxOf(preferredMerge, raw.preferred)
        stretchMerge = minOf(stretchMerge, raw.stretch)
    }
    maxMerge = maxOf(maxMerge, minMerge)
    preferredMerge = preferredMerge.coerceIn(minMerge, maxMerge)
    return LayoutInfo(
        minMerge + horizontalPadding,
        preferredMerge + horizontalPadding,
        maxMerge + horizontalPadding,
        0f,
        100f,
        stretchMerge,
    )
}

// What: `fun boxInfoV` answers a box's vertical budget at an assigned width: the cross merge for a row, the main sum
// for a column.
// Why: a parent with a solved width asks a row how tall its wrapped children make it.
//
// In TS you'd write (pseudocode):
// ```ts
// function boxInfoV(horizontal, paddingLeft, paddingRight, paddingTop, paddingBottom, spacing, alignment, crossAxisAlignment, cells, assignedWidth): LayoutInfo
// ```
fun boxInfoV(
    // True for a horizontal box, false for a vertical one.
    horizontal: Boolean,
    // Padding on the four physical sides in logical pixels.
    paddingLeft: Float = 0f,
    paddingRight: Float = 0f,
    paddingTop: Float = 0f,
    paddingBottom: Float = 0f,
    // Spacing between consecutive cells in logical pixels.
    spacing: Float = 0f,
    // Main-axis alignment.
    alignment: BoxAlignment = BoxAlignment.Stretch,
    // Container cross-axis alignment.
    crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Stretch,
    // Cells in declaration order.
    cells: List<SlintBoxCell>,
    // The width assigned by the parent in logical pixels.
    assignedWidth: Float,
): LayoutInfo {
    val verticalPadding = paddingTop + paddingBottom
    if (!horizontal) {
        val innerWidth = if (assignedWidth.isFinite()) assignedWidth - paddingLeft - paddingRight else Float.NaN
        val extra = verticalPadding + spacing * (cells.size - 1).coerceAtLeast(0)
        var minSum = 0f
        var preferredSum = 0f
        var maxSum = 0f
        var stretchSum = 0f
        for (cell in cells) {
            val rawH = applyOverrides(cell.infoH(Float.NaN), true, cell)
            val bounds = effectiveBounds(rawH, if (innerWidth.isFinite()) innerWidth else Float.NaN)
            val crossAlignment = effectiveCrossAlignment(crossAxisAlignment, cell.crossAxisAlignment)
            val cellWidth = if (innerWidth.isFinite() && crossAlignment == CrossAxisAlignment.Stretch) {
                innerWidth.coerceIn(bounds.first, bounds.second)
            } else {
                val max = maxOf(rawH.max, rawH.min)
                rawH.preferred.coerceIn(rawH.min, max)
            }
            val rawV = applyOverrides(cell.infoV(cellWidth), false, cell)
            minSum += rawV.min
            val boundedMax = maxOf(rawV.max, rawV.min)
            preferredSum += rawV.preferred.coerceIn(rawV.min, boundedMax)
            maxSum += rawV.max
            stretchSum += rawV.stretch
        }
        val min = minSum + extra
        val preferred = preferredSum + extra
        val max = if (alignment == BoxAlignment.Stretch) {
            maxOf(maxSum + extra, min)
        } else {
            Float.POSITIVE_INFINITY
        }
        return LayoutInfo(min, preferred, max, 0f, 100f, stretchSum)
    }
    if (cells.isEmpty()) {
        return LayoutInfo(verticalPadding, verticalPadding, Float.POSITIVE_INFINITY, 0f, 100f, 0f)
    }
    val innerWidth = if (assignedWidth.isFinite()) assignedWidth - paddingLeft - paddingRight else Float.NaN
    val rawHorizontal = ArrayList<LayoutInfo>(cells.size)
    for (index in cells.indices) {
        rawHorizontal.add(applyOverrides(cells[index].infoH(Float.NaN), true, cells[index]))
    }
    val widths = if (innerWidth.isFinite()) {
        solveMainSizes(rawHorizontal, innerWidth, spacing, alignment)
    } else {
        FloatArray(cells.size) { index ->
            val raw = rawHorizontal[index]
            raw.preferred.coerceIn(raw.min, maxOf(raw.max, raw.min))
        }
    }
    var minMerge = Float.NEGATIVE_INFINITY
    var maxMerge = Float.POSITIVE_INFINITY
    var preferredMerge = 0f
    var stretchMerge = Float.POSITIVE_INFINITY
    for (index in cells.indices) {
        val raw = applyOverrides(cells[index].infoV(widths[index]), false, cells[index])
        minMerge = maxOf(minMerge, raw.min)
        maxMerge = minOf(maxMerge, raw.max)
        preferredMerge = maxOf(preferredMerge, raw.preferred)
        stretchMerge = minOf(stretchMerge, raw.stretch)
    }
    maxMerge = maxOf(maxMerge, minMerge)
    preferredMerge = preferredMerge.coerceIn(minMerge, maxMerge)
    return LayoutInfo(
        minMerge + verticalPadding,
        preferredMerge + verticalPadding,
        maxMerge + verticalPadding,
        0f,
        100f,
        stretchMerge,
    )
}

// What: `fun solveBox` places every cell of a box at a finite assigned width and height.
// Why: the measure policy measures and places children from these placements once per frame.
//
// In TS you'd write (pseudocode):
// ```ts
// function solveBox(horizontal, paddingLeft, ..., width, height, cells, rightToLeft): CellPlacement[]
// ```
internal fun solveBox(
    horizontal: Boolean,
    paddingLeft: Float,
    paddingRight: Float,
    paddingTop: Float,
    paddingBottom: Float,
    spacing: Float,
    alignment: BoxAlignment,
    crossAxisAlignment: CrossAxisAlignment,
    cells: List<SlintBoxCell>,
    width: Float,
    height: Float,
    rightToLeft: Boolean,
): List<CellPlacement> {
    val count = cells.size
    val placements = ArrayList<CellPlacement>(count)
    if (count == 0) return placements
    val orders = IntArray(count) { cells[it].layoutOrder }
    if (horizontal) {
        val innerWidth = width - paddingLeft - paddingRight
        val innerHeight = height - paddingTop - paddingBottom
        val rawHorizontal = ArrayList<LayoutInfo>(count)
        for (cell in cells) {
            rawHorizontal.add(applyOverrides(cell.infoH(height), true, cell))
        }
        val widths = solveMainSizes(rawHorizontal, innerWidth, spacing, alignment)
        val offsets = placeMain(widths, orders, innerWidth, spacing, alignment)
        for (index in 0 until count) {
            val cell = cells[index]
            val rawVertical = applyOverrides(cell.infoV(widths[index]), false, cell)
            val bounds = effectiveBounds(rawVertical, innerHeight)
            val crossAlignment = effectiveCrossAlignment(crossAxisAlignment, cell.crossAxisAlignment)
            val cellHeight = if (crossAlignment == CrossAxisAlignment.Stretch) {
                innerHeight.coerceIn(bounds.first, bounds.second)
            } else {
                rawVertical.preferred.coerceIn(bounds.first, bounds.second)
            }
            val yOffset = when (crossAlignment) {
                CrossAxisAlignment.Center -> (innerHeight - cellHeight) / 2f
                CrossAxisAlignment.End -> innerHeight - cellHeight
                else -> 0f
            }
            var x = paddingLeft + offsets[index]
            if (rightToLeft) x = width - (x + widths[index])
            placements.add(
                CellPlacement(
                    x = x,
                    y = paddingTop + yOffset,
                    width = widths[index],
                    height = cellHeight,
                ),
            )
        }
        return placements
    }
    val innerWidth = width - paddingLeft - paddingRight
    val innerHeight = height - paddingTop - paddingBottom
    val widths = FloatArray(count)
    val xs = FloatArray(count)
    val rawVertical = ArrayList<LayoutInfo>(count)
    for (index in 0 until count) {
        val cell = cells[index]
        val rawHorizontal = applyOverrides(cell.infoH(height), true, cell)
        val bounds = effectiveBounds(rawHorizontal, innerWidth)
        val crossAlignment = effectiveCrossAlignment(crossAxisAlignment, cell.crossAxisAlignment)
        val cellWidth = if (crossAlignment == CrossAxisAlignment.Stretch) {
            innerWidth.coerceIn(bounds.first, bounds.second)
        } else {
            rawHorizontal.preferred.coerceIn(bounds.first, bounds.second)
        }
        widths[index] = cellWidth
        xs[index] = when (crossAlignment) {
            CrossAxisAlignment.Center -> paddingLeft + (innerWidth - cellWidth) / 2f
            CrossAxisAlignment.End -> if (rightToLeft) paddingLeft else paddingLeft + innerWidth - cellWidth
            CrossAxisAlignment.Start -> if (rightToLeft) width - paddingRight - cellWidth else paddingLeft
            CrossAxisAlignment.Stretch -> paddingLeft
            CrossAxisAlignment.Auto -> paddingLeft
        }
        rawVertical.add(applyOverrides(cell.infoV(cellWidth), false, cell))
    }
    val heights = solveMainSizes(rawVertical, innerHeight, spacing, alignment)
    val offsets = placeMain(heights, orders, innerHeight, spacing, alignment)
    for (index in 0 until count) {
        placements.add(
            CellPlacement(
                x = xs[index],
                y = paddingTop + offsets[index],
                width = widths[index],
                height = heights[index],
            ),
        )
    }
    return placements
}

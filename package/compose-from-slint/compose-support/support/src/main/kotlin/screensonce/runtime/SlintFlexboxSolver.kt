// What: the pure size and placement solver for Slint's FlexboxLayout, written from the layout rules in the planning
// document and checked against Slint 1.19.1's measured numbers.
// Why: a flexbox solves every cell's place and size before Compose measures any child once, and reads no Compose
// intrinsic.
package screensonce.runtime

// What: `FLEX_EPSILON` is the tiny room below which grow and shrink loops stop moving cells.
// Why: floating point division can leave a fraction of a pixel that must not spin a loop.
//
// In TS you'd write (pseudocode):
// ```ts
// const FLEX_EPSILON = 0.0001;
// ```
private const val FLEX_EPSILON: Float = 1e-4f

// What: `FlexLineRange` is one wrapped line's half-open range in the visual-order cell list.
// Why: line breaking and placement work in visual order while geometry is written back to declaration slots.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlexLineRange = { start: number; end: number };
// ```
internal data class FlexLineRange(
    val start: Int,
    val end: Int,
)

// What: `resolveFlexLineSizes` solves one line's main-axis sizes by growing or shrinking its cells.
// Why: grow distributes spare room by stretch weight and shrink takes room in proportion to each cell's basis,
// with cells leaving the open set when they reach a bound.
//
// In TS you'd write (pseudocode):
// ```ts
// function resolveLineSizes(bases, mins, maxs, grows, containerMain, mainGap): number[] { ... }
// ```
internal fun resolveFlexLineSizes(
    bases: FloatArray,
    mins: FloatArray,
    maxs: FloatArray,
    grows: FloatArray,
    containerMain: Float,
    mainGap: Float,
    allowShrink: Boolean = true,
): FloatArray {
    val count = bases.size
    val sizes = bases.copyOf()
    if (count == 0 || !containerMain.isFinite()) return sizes
    val totalGap = mainGap * (count - 1)
    val content = containerMain - totalGap
    var free = content
    for (size in sizes) free -= size
    if (kotlin.math.abs(free) <= FLEX_EPSILON) return sizes
    if (free > 0f) {
        // What: `open` and `weights` are reused per round of the grow loop.
        // Why: cells that reach a max leave the set and the remaining room is shared again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const open: number[] = []; const weights: number[] = [];
        // ```
        val open = IntArray(count)
        val weights = FloatArray(count)
        var rounds = 0
        while (kotlin.math.abs(free) > FLEX_EPSILON && rounds < count + 1) {
            rounds += 1
            var openCount = 0
            var totalWeight = 0f
            for (index in 0 until count) {
                if (sizes[index] < maxs[index] - FLEX_EPSILON && grows[index] > FLEX_EPSILON) {
                    open[openCount] = index
                    weights[openCount] = grows[index]
                    totalWeight += grows[index]
                    openCount += 1
                }
            }
            if (openCount == 0 || totalWeight <= FLEX_EPSILON) break
            var moved = 0f
            for (item in 0 until openCount) {
                val index = open[item]
                val share = free * weights[item] / totalWeight
                val capacity = maxs[index] - sizes[index]
                val delta = minOf(share, capacity)
                sizes[index] += delta
                moved += delta
            }
            if (moved <= FLEX_EPSILON) break
            free -= moved
        }
        return sizes
    }
    if (!allowShrink) return sizes
    // What: `open` and `weights` are reused per round of the shrink loop.
    // Why: CSS flex-shrink scales each cell's weight by its basis, so larger cells give up more room.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const open: number[] = []; const weights: number[] = [];
    // ```
    val open = IntArray(count)
    val weights = FloatArray(count)
    var rounds = 0
    while (kotlin.math.abs(free) > FLEX_EPSILON && rounds < count + 1) {
        rounds += 1
        var openCount = 0
        var totalWeight = 0f
        for (index in 0 until count) {
            val basis = maxOf(0f, bases[index])
            if (sizes[index] > mins[index] + FLEX_EPSILON && basis > FLEX_EPSILON) {
                open[openCount] = index
                weights[openCount] = basis
                totalWeight += basis
                openCount += 1
            }
        }
        if (openCount == 0 || totalWeight <= FLEX_EPSILON) break
        var moved = 0f
        for (item in 0 until openCount) {
            val index = open[item]
            val share = free * weights[item] / totalWeight
            val capacity = sizes[index] - mins[index]
            val delta = maxOf(share, -capacity)
            sizes[index] += delta
            moved += delta
        }
        if (kotlin.math.abs(moved) <= FLEX_EPSILON) break
        free -= moved
    }
    return sizes
}

// What: `flexCrossInfoAtPreferredMainWidth` asks a horizontal flexbox cell for its vertical budget at its own
// preferred main width, as Slint's `cells_v` entry does.
// Why: the cell's minimum height is the height its preferred line needs, not the taller wrapped height at its
// narrowest width, so a stretched cell can stay inside a shorter row.
//
// In TS you'd write (pseudocode):
// ```ts
// function flexCrossInfoAtPreferredMainWidth(cell: SlintBoxCell, horizontalInfo: LayoutInfo): LayoutInfo {
//   return applyOverrides(cell.infoV(horizontalInfo.preferred), false, cell);
// }
// ```
internal fun flexCrossInfoAtPreferredMainWidth(
    cell: SlintBoxCell,
    horizontalInfo: LayoutInfo,
): LayoutInfo = applyOverrides(cell.infoV(horizontalInfo.preferred), false, cell)

// What: `flexEffectiveBounds` resolves a flex item's percent bounds against a finite content basis.
// Why: a flex item's default maxPercent 100 is not a width cap when preferred is larger than the container;
// Slint 1.19.1 let a 200 wide basis shrink in a 150 wide row, so only a written percent binding caps it.
//
// In TS you'd write (pseudocode):
// ```ts
// function flexEffectiveBounds(info: LayoutInfo, basis: number): [number, number] {
//   let min = info.min; let max = info.max;
//   if (Number.isFinite(basis)) {
//     const percentWritten = info.minPercent > 0 || info.maxPercent < 100;
//     if (info.minPercent > 0) min = Math.max(min, info.minPercent / 100 * basis);
//     if (percentWritten && info.maxPercent >= 0 && Number.isFinite(info.maxPercent)) max = Math.min(max, info.maxPercent / 100 * basis);
//   }
//   return [min, Math.max(max, min)];
// }
// ```
internal fun flexEffectiveBounds(
    info: LayoutInfo,
    basis: Float,
): Pair<Float, Float> {
    var min = info.min
    var max = info.max
    if (basis.isFinite()) {
        val percentWritten = info.minPercent > 0f || info.maxPercent < 100f
        if (info.minPercent > 0f) {
            min = maxOf(min, info.minPercent / 100f * basis)
        }
        if (percentWritten && info.maxPercent >= 0f && info.maxPercent.isFinite()) {
            max = minOf(max, info.maxPercent / 100f * basis)
        }
    }
    if (max < min) max = min
    return min to max
}

// What: `FlexMainPlacement` is the starting offset and the gap between cells for one line's main alignment.
// Why: the six placement alignments and stretch differ in edge room and between-cell gap.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlexMainPlacement = { start: number; gap: number };
// ```
private data class FlexMainPlacement(
    val start: Float,
    val gap: Float,
)

// What: `placeFlexLineMain` computes a line's starting offset and gap for one main-axis alignment.
// Why: main gap is the minimum gap, and space-between, space-around and space-evenly add spare room on top of it.
//
// In TS you'd write (pseudocode):
// ```ts
// function placeLineMain(count, spare, mainGap, alignment): FlexMainPlacement { ... }
// ```
private fun placeFlexLineMain(
    count: Int,
    spare: Float,
    mainGap: Float,
    alignment: BoxAlignment,
): FlexMainPlacement {
    if (count <= 0) return FlexMainPlacement(0f, mainGap)
    return when (alignment) {
        BoxAlignment.Start,
        BoxAlignment.Stretch -> FlexMainPlacement(0f, mainGap)
        BoxAlignment.Center -> FlexMainPlacement(spare / 2f, mainGap)
        BoxAlignment.End -> FlexMainPlacement(spare, mainGap)
        BoxAlignment.SpaceBetween -> FlexMainPlacement(
            0f,
            if (count > 1) mainGap + spare / (count - 1) else mainGap,
        )
        BoxAlignment.SpaceAround -> FlexMainPlacement(
            spare / (2f * count),
            mainGap + spare / count,
        )
        BoxAlignment.SpaceEvenly -> FlexMainPlacement(
            spare / (count + 1f),
            mainGap + spare / (count + 1f),
        )
    }
}

// What: `FlexLineCrossPlacement` is one line's cross-axis start offset and the gap to the next line.
// Why: line alignment distributes cross room and stretch grows line sizes before placement.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlexLineCrossPlacement = { offsets: number[]; sizes: number[] };
// ```
private data class FlexLineCrossPlacement(
    val offsets: FloatArray,
    val sizes: FloatArray,
)

// What: `placeFlexLinesCross` solves wrapped line cross sizes and flow offsets.
// Why: wrap, no-wrap and every cross-axis-line-alignment value place lines differently.
//
// In TS you'd write (pseudocode):
// ```ts
// function placeLinesCross(lineBases, innerCross, crossGap, wrap, lineAlignment): FlexLineCrossPlacement { ... }
// ```
private fun placeFlexLinesCross(
    lineBases: FloatArray,
    innerCross: Float,
    crossGap: Float,
    wrap: FlexWrap,
    lineAlignment: FlexLineAlignment,
): FlexLineCrossPlacement {
    val count = lineBases.size
    val sizes = lineBases.copyOf()
    val offsets = FloatArray(count)
    if (count == 0) return FlexLineCrossPlacement(offsets, sizes)
    if (wrap == FlexWrap.NoWrap && count == 1) {
        if (innerCross.isFinite()) {
            sizes[0] = maxOf(sizes[0], innerCross)
        }
        return FlexLineCrossPlacement(offsets, sizes)
    }
    if (!innerCross.isFinite()) {
        var cursor = 0f
        for (index in 0 until count) {
            offsets[index] = cursor
            cursor += sizes[index] + crossGap
        }
        return FlexLineCrossPlacement(offsets, sizes)
    }
    var totalBase = 0f
    for (size in sizes) totalBase += size
    val totalGap = crossGap * (count - 1)
    val free = innerCross - totalBase - totalGap
    if (lineAlignment == FlexLineAlignment.Stretch && free > 0f) {
        val share = free / count
        for (index in 0 until count) sizes[index] += share
        var cursor = 0f
        for (index in 0 until count) {
            offsets[index] = cursor
            cursor += sizes[index] + crossGap
        }
        return FlexLineCrossPlacement(offsets, sizes)
    }
    val start: Float
    val gap: Float
    when (lineAlignment) {
        FlexLineAlignment.Start,
        FlexLineAlignment.Stretch -> {
            start = 0f
            gap = crossGap
        }
        FlexLineAlignment.Center -> {
            start = free / 2f
            gap = crossGap
        }
        FlexLineAlignment.End -> {
            start = free
            gap = crossGap
        }
        FlexLineAlignment.SpaceBetween -> {
            start = 0f
            gap = if (count > 1) crossGap + free / (count - 1) else crossGap
        }
        FlexLineAlignment.SpaceAround -> {
            start = free / (2f * count)
            gap = crossGap + free / count
        }
        FlexLineAlignment.SpaceEvenly -> {
            start = free / (count + 1f)
            gap = crossGap + free / (count + 1f)
        }
    }
    var cursor = start
    for (index in 0 until count) {
        offsets[index] = cursor
        cursor += sizes[index] + gap
    }
    return FlexLineCrossPlacement(offsets, sizes)
}

// What: `buildFlexLines` groups visual-order cells into lines by their hypothetical main sizes.
// Why: line breaking uses the preferred bounded size clamped by min and max, not raw preferred widths.
//
// In TS you'd write (pseudocode):
// ```ts
// function buildFlexLines(bases, visual, innerMain, mainGap, wrap): FlexLineRange[] { ... }
// ```
internal fun buildFlexLines(
    bases: FloatArray,
    visual: List<Int>,
    innerMain: Float,
    mainGap: Float,
    wrap: FlexWrap,
): List<FlexLineRange> {
    val lines = ArrayList<FlexLineRange>()
    if (visual.isEmpty()) return lines
    var lineStart = 0
    var used = 0f
    for (position in visual.indices) {
        val index = visual[position]
        val hypothetical = bases[index]
        if (
            wrap != FlexWrap.NoWrap &&
            position > lineStart &&
            innerMain.isFinite() &&
            used + mainGap + hypothetical > innerMain + FLEX_EPSILON
        ) {
            lines.add(FlexLineRange(lineStart, position))
            lineStart = position
            used = hypothetical
        } else {
            used = if (position == lineStart) hypothetical else used + mainGap + hypothetical
        }
    }
    lines.add(FlexLineRange(lineStart, visual.size))
    return lines
}

// What: `growWeightsFor` turns each cell's stretch into a flex-grow weight.
// Why: alignment stretch grows by stretch weight, with a container-wide fallback of equal shares when every cell's
// stretch is zero, and no growth at all for other alignments.
//
// In TS you'd write (pseudocode):
// ```ts
// function growWeights(rawStretch: number[], alignment: BoxAlignment): number[] { ... }
// ```
internal fun growWeightsFor(
    rawStretch: FloatArray,
    alignment: BoxAlignment,
): FloatArray {
    val weights = FloatArray(rawStretch.size)
    if (alignment != BoxAlignment.Stretch) return weights
    var anyStretch = false
    for (stretch in rawStretch) {
        if (stretch > FLEX_EPSILON) anyStretch = true
    }
    for (index in rawStretch.indices) {
        weights[index] = if (anyStretch) maxOf(0f, rawStretch[index]) else 1f
    }
    return weights
}

// What: `solveFlexbox` computes every flexbox cell's placement for a finite or unbounded container size.
// Why: the Compose layout reads these placements and measures each child exactly once at its solved size.
//
// In TS you'd write (pseudocode):
// ```ts
// function solveFlexbox(direction, wrap, paddingLeft, ..., spacingHorizontal, spacingVertical, alignment,
//   crossAxisAlignment, crossAxisLineAlignment, cells, width, height, rightToLeft): CellPlacement[] { ... }
// ```
internal fun solveFlexbox(
    direction: FlexDirection,
    wrap: FlexWrap,
    paddingLeft: Float,
    paddingRight: Float,
    paddingTop: Float,
    paddingBottom: Float,
    spacingHorizontal: Float,
    spacingVertical: Float,
    alignment: BoxAlignment,
    crossAxisAlignment: CrossAxisAlignment,
    crossAxisLineAlignment: FlexLineAlignment,
    cells: List<SlintBoxCell>,
    width: Float,
    height: Float,
    rightToLeft: Boolean,
): List<CellPlacement> {
    if (cells.isEmpty()) return emptyList()
    val count = cells.size
    val orders = IntArray(count) { cells[it].layoutOrder }
    // What: `visual` is the declaration indexes sorted stably by layout-order.
    // Why: layout-order changes visual placement and line order while semantics stay in declaration order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const visual = [...cells.keys()].sort((a, b) => orders[a] - orders[b]);
    // ```
    val visual = (0 until count).sortedBy { orders[it] }
    val innerWidth = if (width.isFinite()) width - paddingLeft - paddingRight else Float.NaN
    val innerHeight = if (height.isFinite()) height - paddingTop - paddingBottom else Float.NaN
    val mainGap = if (direction.isHorizontal) spacingHorizontal else spacingVertical
    val crossGap = if (direction.isHorizontal) spacingVertical else spacingHorizontal
    val containerCross = if (crossAxisAlignment == CrossAxisAlignment.Auto) {
        CrossAxisAlignment.Stretch
    } else {
        crossAxisAlignment
    }
    // What: `crossAligns` is each cell's resolved cross-axis alignment.
    // Why: a concrete cell self alignment overrides the container's setting.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const crossAligns = cells.map(cell => cell.crossAxisAlignment === CrossAxisAlignment.Auto ? containerCross : cell.crossAxisAlignment);
    // ```
    val crossAligns = Array(count) { index ->
        if (cells[index].crossAxisAlignment == CrossAxisAlignment.Auto) {
            containerCross
        } else {
            cells[index].crossAxisAlignment
        }
    }
    val placements = arrayOfNulls<CellPlacement>(count)
    if (direction.isHorizontal) {
        val ownHeight = if (height.isFinite()) height else Float.NaN
        val horizontalInfos = Array(count) { index ->
            applyOverrides(cells[index].infoH(ownHeight), true, cells[index])
        }
        val mins = FloatArray(count)
        val maxs = FloatArray(count)
        val bases = FloatArray(count)
        val rawStretch = FloatArray(count)
        val boundsBasis = if (innerWidth.isFinite()) innerWidth else Float.NaN
        for (index in 0 until count) {
            val info = horizontalInfos[index]
            val bounds = flexEffectiveBounds(info, boundsBasis)
            mins[index] = bounds.first
            maxs[index] = bounds.second
            bases[index] = info.preferred.coerceIn(bounds.first, bounds.second)
            rawStretch[index] = info.stretch
        }
        val grows = growWeightsFor(rawStretch, alignment)
        val lines = buildFlexLines(bases, visual, innerWidth, mainGap, wrap)
        val sizes = FloatArray(count)
        for (line in lines) {
            val lineCount = line.end - line.start
            val lineBases = FloatArray(lineCount)
            val lineMins = FloatArray(lineCount)
            val lineMaxs = FloatArray(lineCount)
            val lineGrows = FloatArray(lineCount)
            for (position in 0 until lineCount) {
                val index = visual[line.start + position]
                lineBases[position] = bases[index]
                lineMins[position] = mins[index]
                lineMaxs[position] = maxs[index]
                lineGrows[position] = grows[index]
            }
            val solved = resolveFlexLineSizes(lineBases, lineMins, lineMaxs, lineGrows, innerWidth, mainGap)
            for (position in 0 until lineCount) {
                sizes[visual[line.start + position]] = solved[position]
            }
        }
        val crossMins = FloatArray(count)
        val crossMaxs = FloatArray(count)
        val crossPrefs = FloatArray(count)
        val crossBasis = if (innerHeight.isFinite()) innerHeight else Float.NaN
        for (index in 0 until count) {
            // The cell's vertical limits come from its height at its preferred main width, as Slint's cells_v does.
            val preferredWidthInfo = flexCrossInfoAtPreferredMainWidth(cells[index], horizontalInfos[index])
            // Percent vertical limits resolve against the flex line's assigned height.
            val bounds = flexEffectiveBounds(preferredWidthInfo, crossBasis)
            crossMins[index] = bounds.first
            crossMaxs[index] = bounds.second
            // A height-for-width cell takes the preferred height at the main width the solver assigned it.
            val assignedInfo = applyOverrides(cells[index].infoV(sizes[index]), false, cells[index])
            crossPrefs[index] = assignedInfo.preferred.coerceIn(bounds.first, bounds.second)
        }
        val lineBases = FloatArray(lines.size)
        for (lineIndex in lines.indices) {
            val line = lines[lineIndex]
            var lineCross = 0f
            for (position in line.start until line.end) {
                val index = visual[position]
                lineCross = maxOf(lineCross, crossPrefs[index])
            }
            lineBases[lineIndex] = lineCross
        }
        val linePlacement = placeFlexLinesCross(lineBases, innerHeight, crossGap, wrap, crossAxisLineAlignment)
        val flowOffsets = FloatArray(lines.size)
        val physicalLineStarts = FloatArray(lines.size)
        for (lineIndex in lines.indices) {
            flowOffsets[lineIndex] = linePlacement.offsets[lineIndex]
            physicalLineStarts[lineIndex] = if (wrap == FlexWrap.WrapReverse) {
                if (innerHeight.isFinite()) {
                    innerHeight - (flowOffsets[lineIndex] + linePlacement.sizes[lineIndex])
                } else {
                    var total = 0f
                    for (size in linePlacement.sizes) total += size
                    total += crossGap * (linePlacement.sizes.size - 1).coerceAtLeast(0)
                    total - (flowOffsets[lineIndex] + linePlacement.sizes[lineIndex])
                }
            } else {
                flowOffsets[lineIndex]
            }
        }
        for (lineIndex in lines.indices) {
            val line = lines[lineIndex]
            val lineCount = line.end - line.start
            var lineMainSize = 0f
            for (position in line.start until line.end) {
                lineMainSize += sizes[visual[position]]
            }
            lineMainSize += mainGap * (lineCount - 1)
            val spare = if (innerWidth.isFinite()) innerWidth - lineMainSize else 0f
            val mainPlacement = placeFlexLineMain(lineCount, spare, mainGap, alignment)
            var cursor = mainPlacement.start
            for (position in line.start until line.end) {
                val index = visual[position]
                val crossAlign = crossAligns[index]
                val lineCross = linePlacement.sizes[lineIndex]
                val cellCross = if (crossAlign == CrossAxisAlignment.Stretch) {
                    lineCross.coerceIn(crossMins[index], crossMaxs[index])
                } else {
                    crossPrefs[index]
                }
                val crossOffset = when (crossAlign) {
                    CrossAxisAlignment.Center -> (lineCross - cellCross) / 2f
                    CrossAxisAlignment.End -> lineCross - cellCross
                    else -> 0f
                }
                var x = if (direction == FlexDirection.RowReverse) {
                    width - paddingRight - cursor - sizes[index]
                } else {
                    paddingLeft + cursor
                }
                if (rightToLeft && direction == FlexDirection.Row) {
                    x = width - (x + sizes[index])
                }
                val y = paddingTop + physicalLineStarts[lineIndex] + crossOffset
                placements[index] = CellPlacement(x, y, sizes[index], cellCross)
                cursor += sizes[index] + mainPlacement.gap
            }
        }
        return placements.map { it ?: CellPlacement(0f, 0f, 0f, 0f) }
    }
    // Vertical main axis: the cross axis is horizontal.
    val verticalInfos = Array(count) { index ->
        applyOverrides(cells[index].infoH(if (height.isFinite()) height else Float.NaN), true, cells[index])
    }
    val crossMins = FloatArray(count)
    val crossMaxs = FloatArray(count)
    val crossPrefs = FloatArray(count)
    val crossBasis = if (innerWidth.isFinite()) innerWidth else Float.NaN
    val mainInfos = Array(count) { index ->
        val hInfo = verticalInfos[index]
        val hBounds = flexEffectiveBounds(hInfo, crossBasis)
        val preferredWidth = hInfo.preferred.coerceIn(hBounds.first, hBounds.second)
        val widthForMain = if (
            crossAligns[index] == CrossAxisAlignment.Stretch &&
            innerWidth.isFinite() &&
            wrap == FlexWrap.NoWrap
        ) {
            innerWidth.coerceIn(hBounds.first, hBounds.second)
        } else {
            preferredWidth
        }
        crossMins[index] = hBounds.first
        crossMaxs[index] = hBounds.second
        crossPrefs[index] = preferredWidth
        applyOverrides(cells[index].infoV(widthForMain), false, cells[index])
    }
    val mins = FloatArray(count)
    val maxs = FloatArray(count)
    val bases = FloatArray(count)
    val rawStretch = FloatArray(count)
    val mainBasis = if (innerHeight.isFinite()) innerHeight else Float.NaN
    for (index in 0 until count) {
        val info = mainInfos[index]
        val bounds = flexEffectiveBounds(info, mainBasis)
        mins[index] = bounds.first
        maxs[index] = bounds.second
        bases[index] = info.preferred.coerceIn(bounds.first, bounds.second)
        rawStretch[index] = info.stretch
    }
    val grows = growWeightsFor(rawStretch, alignment)
    var effectiveWrap = wrap
    var allowColumnShrink = true
    if (wrap == FlexWrap.Wrap && innerWidth.isFinite()) {
        val wrappedLines = buildFlexLines(bases, visual, innerHeight, mainGap, wrap)
        if (wrappedLines.size > 1) {
            var columnsWidth = 0f
            for (wrappedLine in wrappedLines) {
                var columnWidth = 0f
                for (position in wrappedLine.start until wrappedLine.end) {
                    columnWidth = maxOf(columnWidth, crossPrefs[visual[position]])
                }
                columnsWidth += columnWidth
            }
            columnsWidth += crossGap * (wrappedLines.size - 1)
            if (columnsWidth > innerWidth + FLEX_EPSILON) {
                effectiveWrap = FlexWrap.NoWrap
                var unwrappedMain = 0f
                for (base in bases) unwrappedMain += base
                unwrappedMain += mainGap * (count - 1)
                if (count >= 2 && unwrappedMain > innerHeight + FLEX_EPSILON) {
                    allowColumnShrink = false
                }
            }
        }
    }
    val lines = buildFlexLines(bases, visual, innerHeight, mainGap, effectiveWrap)
    val sizes = FloatArray(count)
    for (line in lines) {
        val lineCount = line.end - line.start
        val lineBases = FloatArray(lineCount)
        val lineMins = FloatArray(lineCount)
        val lineMaxs = FloatArray(lineCount)
        val lineGrows = FloatArray(lineCount)
        for (position in 0 until lineCount) {
            val index = visual[line.start + position]
            lineBases[position] = bases[index]
            lineMins[position] = mins[index]
            lineMaxs[position] = maxs[index]
            lineGrows[position] = grows[index]
        }
        val solved = resolveFlexLineSizes(
            lineBases,
            lineMins,
            lineMaxs,
            lineGrows,
            innerHeight,
            mainGap,
            allowShrink = allowColumnShrink,
        )
        for (position in 0 until lineCount) {
            sizes[visual[line.start + position]] = solved[position]
        }
    }
    val lineBases = FloatArray(lines.size)
    for (lineIndex in lines.indices) {
        val line = lines[lineIndex]
        var lineCross = 0f
        for (position in line.start until line.end) {
            val index = visual[position]
            lineCross = maxOf(lineCross, crossPrefs[index])
        }
        lineBases[lineIndex] = lineCross
    }
    val linePlacement = placeFlexLinesCross(lineBases, innerWidth, crossGap, effectiveWrap, crossAxisLineAlignment)
    val mirrorLines = (effectiveWrap == FlexWrap.WrapReverse) != rightToLeft
    val physicalLineStarts = FloatArray(lines.size)
    for (lineIndex in lines.indices) {
        val flow = linePlacement.offsets[lineIndex]
        val lineSize = linePlacement.sizes[lineIndex]
        physicalLineStarts[lineIndex] = if (mirrorLines) {
            if (innerWidth.isFinite()) {
                innerWidth - (flow + lineSize)
            } else {
                var total = 0f
                for (size in linePlacement.sizes) total += size
                total += crossGap * (linePlacement.sizes.size - 1).coerceAtLeast(0)
                total - (flow + lineSize)
            }
        } else {
            flow
        }
    }
    for (lineIndex in lines.indices) {
        val line = lines[lineIndex]
        val lineCount = line.end - line.start
        var lineMainSize = 0f
        for (position in line.start until line.end) {
            lineMainSize += sizes[visual[position]]
        }
        lineMainSize += mainGap * (lineCount - 1)
        val spare = if (innerHeight.isFinite()) innerHeight - lineMainSize else 0f
        val mainPlacement = placeFlexLineMain(lineCount, spare, mainGap, alignment)
        var cursor = mainPlacement.start
        for (position in line.start until line.end) {
            val index = visual[position]
            val crossAlign = crossAligns[index]
            val lineCross = linePlacement.sizes[lineIndex]
            val cellCross = if (crossAlign == CrossAxisAlignment.Stretch) {
                lineCross.coerceIn(crossMins[index], crossMaxs[index])
            } else {
                crossPrefs[index]
            }
            val crossOffset = when (crossAlign) {
                CrossAxisAlignment.Center -> (lineCross - cellCross) / 2f
                CrossAxisAlignment.Start -> if (rightToLeft) lineCross - cellCross else 0f
                CrossAxisAlignment.End -> if (rightToLeft) 0f else lineCross - cellCross
                else -> 0f
            }
            val y = if (direction == FlexDirection.ColumnReverse) {
                height - paddingBottom - cursor - sizes[index]
            } else {
                paddingTop + cursor
            }
            val x = paddingLeft + physicalLineStarts[lineIndex] + crossOffset
            placements[index] = CellPlacement(x, y, cellCross, sizes[index])
            cursor += sizes[index] + mainPlacement.gap
        }
    }
    return placements.map { it ?: CellPlacement(0f, 0f, 0f, 0f) }
}

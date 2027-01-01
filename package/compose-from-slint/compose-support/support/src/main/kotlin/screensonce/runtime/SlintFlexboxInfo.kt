// What: the pure layout-info functions for Slint's FlexboxLayout as a cell of a box or another flexbox.
// Why: a parent solves this flexbox's size from these six fields before measuring it once, without Compose
// intrinsics.
package screensonce.runtime

// What: `squarePreferredMain` is Slint's roughly square preferred main size for a wrapping flexbox.
// Why: a wrapping flexbox with no assigned main size chooses a near-square line width from the sum of squared
// item widths.
//
// In TS you'd write (pseudocode):
// ```ts
// function squarePreferredMain(infos: LayoutInfo[], gap: number): number { ... }
// ```
private fun squarePreferredMain(
    infos: List<LayoutInfo>,
    gap: Float,
): Float {
    if (infos.isEmpty()) return 0f
    var squares = 0.0
    for (info in infos) {
        val boundedMax = maxOf(info.max, info.min)
        val preferred = info.preferred.coerceIn(info.min, boundedMax)
        val plusGap = preferred + gap
        squares += plusGap.toDouble() * plusGap.toDouble()
    }
    val target = kotlin.math.sqrt(squares)
    var accumulated = 0.0
    var used = 0
    var sum = 0f
    for (info in infos) {
        val boundedMax = maxOf(info.max, info.min)
        val preferred = info.preferred.coerceIn(info.min, boundedMax)
        accumulated += preferred + gap
        sum += preferred
        used += 1
        if (accumulated >= target) break
    }
    return sum + gap * (used - 1).coerceAtLeast(0)
}

// What: `mainInfoOf` merges cell main-axis infos into the flexbox's own main-axis budget.
// Why: wrapping reports the widest minimum and a square preferred size, while no-wrap sums its cells plus gaps.
//
// In TS you'd write (pseudocode):
// ```ts
// function mainInfoOf(infos: LayoutInfo[], wrap: FlexWrap, mainGap: number, padding: number): LayoutInfo { ... }
// ```
private fun mainInfoOf(
    infos: List<LayoutInfo>,
    wrap: FlexWrap,
    mainGap: Float,
    padding: Float,
): LayoutInfo {
    if (infos.isEmpty()) {
        return LayoutInfo(padding, padding, padding, 0f, 100f, 0f)
    }
    var stretchSum = 0f
    for (info in infos) stretchSum += info.stretch
    if (wrap != FlexWrap.NoWrap) {
        var widestMin = 0f
        for (info in infos) widestMin = maxOf(widestMin, info.min)
        val preferred = squarePreferredMain(infos, mainGap)
        return LayoutInfo(
            min = widestMin + padding,
            preferred = preferred + padding,
            max = Float.POSITIVE_INFINITY,
            minPercent = 0f,
            maxPercent = 100f,
            stretch = stretchSum,
        )
    }
    var minSum = 0f
    var preferredSum = 0f
    for (info in infos) {
        val boundedMax = maxOf(info.max, info.min)
        minSum += info.min
        preferredSum += info.preferred.coerceIn(info.min, boundedMax)
    }
    val gaps = mainGap * (infos.size - 1)
    return LayoutInfo(
        min = minSum + gaps + padding,
        preferred = preferredSum + gaps + padding,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = stretchSum,
    )
}

// What: `rowCrossExtent` computes one cross-axis extent (min or preferred) of a row flexbox at a main limit.
// Why: flexbox vertical info solves the cells' main sizes as the draw solver does, so wrapped text reports the
// height it needs at the width each line gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// function rowCrossExtent(cells, wrap, spacingHorizontal, spacingVertical, alignment, innerMain, paddingVertical, atMin): number { ... }
// ```
private fun rowCrossExtent(
    cells: List<SlintBoxCell>,
    wrap: FlexWrap,
    spacingHorizontal: Float,
    spacingVertical: Float,
    alignment: BoxAlignment,
    innerMain: Float,
    paddingVertical: Float,
    atMin: Boolean,
): Float {
    if (cells.isEmpty()) return paddingVertical
    val count = cells.size
    // The cells in visual order, where line breaking and main sizes are solved.
    val visual = (0 until count).sortedBy { index -> cells[index].layoutOrder }
    // Each cell's horizontal budget before main sizing.
    val horizontalInfos = Array(count) { index -> applyOverrides(cells[index].infoH(Float.NaN), true, cells[index]) }
    val mins = FloatArray(count)
    val maxs = FloatArray(count)
    val bases = FloatArray(count)
    val rawStretch = FloatArray(count)
    val boundsBasis = if (innerMain.isFinite()) innerMain else Float.NaN
    for (index in 0 until count) {
        val hInfo = horizontalInfos[index]
        val hBounds = flexEffectiveBounds(hInfo, boundsBasis)
        mins[index] = hBounds.first
        maxs[index] = hBounds.second
        bases[index] = hInfo.preferred.coerceIn(hBounds.first, hBounds.second)
        rawStretch[index] = hInfo.stretch
    }
    val grows = growWeightsFor(rawStretch, alignment)
    val lines = buildFlexLines(bases, visual, innerMain, spacingHorizontal, wrap)
    val mainSizes = FloatArray(count)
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
            innerMain,
            spacingHorizontal,
        )
        for (position in 0 until lineCount) {
            mainSizes[visual[line.start + position]] = solved[position]
        }
    }
    val crossSizes = FloatArray(count)
    for (index in 0 until count) {
        // The cell's minimum cross size comes from its height at its preferred main width, as Slint's cells_v does.
        val minInfo = flexCrossInfoAtPreferredMainWidth(cells[index], horizontalInfos[index])
        val crossMin = minInfo.min
        val crossMax = maxOf(minInfo.max, crossMin)
        if (atMin) {
            crossSizes[index] = crossMin
        } else {
            // A height-for-width cell takes the preferred height at the main width the solver assigned it.
            val assignedInfo = applyOverrides(cells[index].infoV(mainSizes[index]), false, cells[index])
            crossSizes[index] = assignedInfo.preferred.coerceIn(crossMin, crossMax)
        }
    }
    var total = 0f
    for (line in lines) {
        var lineCross = 0f
        for (position in line.start until line.end) {
            val index = visual[position]
            lineCross = maxOf(lineCross, crossSizes[index])
        }
        total += lineCross
    }
    total += spacingVertical * (lines.size - 1).coerceAtLeast(0)
    return total + paddingVertical
}

// What: `columnCrossExtent` computes one cross-axis width of a column flexbox at a main height limit.
// Why: a wrapping column counts the columns that fit its height, and an unknown height reports one column.
//
// In TS you'd write (pseudocode):
// ```ts
// function columnCrossExtent(cells, wrap, spacingHorizontal, spacingVertical, innerMain, paddingHorizontal, atMin): number { ... }
// ```
private fun columnCrossExtent(
    cells: List<SlintBoxCell>,
    wrap: FlexWrap,
    spacingHorizontal: Float,
    spacingVertical: Float,
    innerMain: Float,
    paddingHorizontal: Float,
    atMin: Boolean,
): Float {
    if (cells.isEmpty()) return paddingHorizontal
    val order = cells.indices.sortedBy { cells[it].layoutOrder }
    val mainSizes = FloatArray(cells.size)
    val crossSizes = FloatArray(cells.size)
    for (index in cells.indices) {
        val cell = cells[index]
        val hInfo = applyOverrides(cell.infoH(Float.NaN), true, cell)
        val hMax = maxOf(hInfo.max, hInfo.min)
        val preferredWidth = hInfo.preferred.coerceIn(hInfo.min, hMax)
        crossSizes[index] = if (atMin) hInfo.min else preferredWidth
        val vInfo = applyOverrides(cell.infoV(preferredWidth), false, cell)
        val vBounds = flexEffectiveBounds(vInfo, Float.NaN)
        mainSizes[index] = if (atMin) {
            vBounds.first
        } else {
            vInfo.preferred.coerceIn(vBounds.first, vBounds.second)
        }
    }
    var lineStart = 0
    var used = 0f
    var total = 0f
    var currentLineCross = 0f
    var lineCount = 0
    for (position in order.indices) {
        val index = order[position]
        val hypothetical = mainSizes[index]
        if (
            wrap != FlexWrap.NoWrap &&
            position > lineStart &&
            innerMain.isFinite() &&
            used + spacingVertical + hypothetical > innerMain + 1e-4f
        ) {
            total += currentLineCross
            lineCount += 1
            lineStart = position
            used = hypothetical
            currentLineCross = crossSizes[index]
        } else {
            used = if (position == lineStart) hypothetical else used + spacingVertical + hypothetical
            currentLineCross = maxOf(currentLineCross, crossSizes[index])
        }
    }
    total += currentLineCross
    lineCount += 1
    total += spacingHorizontal * (lineCount - 1).coerceAtLeast(0)
    return total + paddingHorizontal
}

// What: `flexboxInfoH` answers a flexbox's horizontal budget with the flexbox rules.
// Why: a parent box or flexbox solves this flexbox's width from these fields before measuring it.
//
// In TS you'd write (pseudocode):
// ```ts
// function flexboxInfoH(direction, wrap, paddingLeft, ..., cells, ownHeight): LayoutInfo { ... }
// ```
fun flexboxInfoH(
    direction: FlexDirection = FlexDirection.Row,
    wrap: FlexWrap = FlexWrap.Wrap,
    paddingLeft: Float = 0f,
    paddingRight: Float = 0f,
    paddingTop: Float = 0f,
    paddingBottom: Float = 0f,
    spacingHorizontal: Float = 0f,
    spacingVertical: Float = 0f,
    alignment: BoxAlignment = BoxAlignment.Start,
    crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
    crossAxisLineAlignment: FlexLineAlignment = FlexLineAlignment.Stretch,
    cells: List<SlintBoxCell>,
    ownHeight: Float = Float.NaN,
): LayoutInfo {
    if (direction.isHorizontal) {
        val infos = cells.map { applyOverrides(it.infoH(ownHeight), true, it) }
        return mainInfoOf(infos, wrap, spacingHorizontal, paddingLeft + paddingRight)
    }
    val horizontalPadding = paddingLeft + paddingRight
    if (cells.isEmpty()) {
        return LayoutInfo(
            horizontalPadding,
            horizontalPadding,
            horizontalPadding,
            0f,
            100f,
            0f,
        )
    }
    val innerMain: Float = if (ownHeight.isFinite()) {
        ownHeight - paddingTop - paddingBottom
    } else {
        Float.POSITIVE_INFINITY
    }
    val minWidth = columnCrossExtent(
        cells,
        wrap,
        spacingHorizontal,
        spacingVertical,
        innerMain,
        horizontalPadding,
        atMin = true,
    )
    val preferredWidth = columnCrossExtent(
        cells,
        wrap,
        spacingHorizontal,
        spacingVertical,
        innerMain,
        horizontalPadding,
        atMin = false,
    )
    var stretchSum = 0f
    for (cell in cells) {
        val hInfo = applyOverrides(cell.infoH(Float.NaN), true, cell)
        stretchSum += hInfo.stretch
    }
    return LayoutInfo(
        min = minWidth,
        preferred = preferredWidth,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = stretchSum,
    )
}

// What: `flexboxInfoV` answers a flexbox's vertical budget at an assigned width with the flexbox rules.
// Why: a parent column or row asks this for the height this flexbox takes at the width it assigned.
//
// In TS you'd write (pseudocode):
// ```ts
// function flexboxInfoV(direction, wrap, paddingLeft, ..., cells, assignedWidth): LayoutInfo { ... }
// ```
fun flexboxInfoV(
    direction: FlexDirection = FlexDirection.Row,
    wrap: FlexWrap = FlexWrap.Wrap,
    paddingLeft: Float = 0f,
    paddingRight: Float = 0f,
    paddingTop: Float = 0f,
    paddingBottom: Float = 0f,
    spacingHorizontal: Float = 0f,
    spacingVertical: Float = 0f,
    alignment: BoxAlignment = BoxAlignment.Start,
    crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
    crossAxisLineAlignment: FlexLineAlignment = FlexLineAlignment.Stretch,
    cells: List<SlintBoxCell>,
    assignedWidth: Float,
): LayoutInfo {
    val verticalPadding = paddingTop + paddingBottom
    if (!direction.isHorizontal) {
        if (cells.isEmpty()) {
            return LayoutInfo(
                verticalPadding,
                verticalPadding,
                verticalPadding,
                0f,
                100f,
                0f,
            )
        }
        val innerWidth = if (assignedWidth.isFinite()) assignedWidth - paddingLeft - paddingRight else Float.NaN
        val containerCross = if (crossAxisAlignment == CrossAxisAlignment.Auto) {
            CrossAxisAlignment.Stretch
        } else {
            crossAxisAlignment
        }
        val infos = cells.map { cell ->
            val hInfo = applyOverrides(cell.infoH(Float.NaN), true, cell)
            val hBounds = flexEffectiveBounds(hInfo, innerWidth)
            val preferredWidth = hInfo.preferred.coerceIn(hBounds.first, hBounds.second)
            val cellWidth = if (
                containerCross == CrossAxisAlignment.Stretch &&
                cell.crossAxisAlignment == CrossAxisAlignment.Auto &&
                innerWidth.isFinite() &&
                wrap == FlexWrap.NoWrap
            ) {
                innerWidth.coerceIn(hBounds.first, hBounds.second)
            } else if (
                containerCross == CrossAxisAlignment.Stretch &&
                cell.crossAxisAlignment == CrossAxisAlignment.Stretch &&
                innerWidth.isFinite() &&
                wrap == FlexWrap.NoWrap
            ) {
                innerWidth.coerceIn(hBounds.first, hBounds.second)
            } else {
                preferredWidth
            }
            applyOverrides(cell.infoV(cellWidth), false, cell)
        }
        return mainInfoOf(infos, wrap, spacingVertical, verticalPadding)
    }
    if (cells.isEmpty()) {
        return LayoutInfo(
            verticalPadding,
            verticalPadding,
            verticalPadding,
            0f,
            100f,
            0f,
        )
    }
    val innerWidth = if (assignedWidth.isFinite()) assignedWidth - paddingLeft - paddingRight else Float.NaN
    val wrapEnabled = wrap != FlexWrap.NoWrap
    val mainLimit: Float
    if (innerWidth.isFinite()) {
        mainLimit = innerWidth
    } else if (wrapEnabled) {
        val hInfos = cells.map { applyOverrides(it.infoH(Float.NaN), true, it) }
        mainLimit = squarePreferredMain(hInfos, spacingHorizontal)
    } else {
        mainLimit = Float.POSITIVE_INFINITY
    }
    val minHeight = rowCrossExtent(
        cells,
        wrap,
        spacingHorizontal,
        spacingVertical,
        alignment,
        mainLimit,
        verticalPadding,
        atMin = true,
    )
    val preferredHeight = rowCrossExtent(
        cells,
        wrap,
        spacingHorizontal,
        spacingVertical,
        alignment,
        mainLimit,
        verticalPadding,
        atMin = false,
    )
    var stretchSum = 0f
    for (cell in cells) {
        val hInfo = applyOverrides(cell.infoH(Float.NaN), true, cell)
        val hBounds = flexEffectiveBounds(hInfo, innerWidth)
        val main = hInfo.preferred.coerceIn(hBounds.first, hBounds.second)
        val vInfo = applyOverrides(cell.infoV(main), false, cell)
        stretchSum += vInfo.stretch
    }
    return LayoutInfo(
        min = minHeight,
        preferred = preferredHeight,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = stretchSum,
    )
}

// What: the Compose flexbox layout that gives every cell the place and size Slint's FlexboxLayout gives it, plus its
// pure layout-info source.
// Why: Compose FlexBox reads child intrinsics and can measure a child more than once, while Slint's solver needs one
// measure per child and the rules measured in the planning page's flexbox numeric tests.
package screensonce.runtime

// What: `androidx.compose.runtime.Composable` and `remember` declare and cache the flexbox layout scope.
// Why: the layout scope is remembered once and redraws only when its inputs change.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.Modifier` configures the layout node.
// Why: generated screens pass sizing and semantics modifiers to the flexbox.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.layout.Layout` is Compose's custom layout seam.
// Why: the layout solves every cell from pure info before measuring each child once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.Layout
// What: `androidx.compose.ui.layout.Placeable` is the measured child the layout places.
// Why: each child is measured once at its solved width and height and then placed at its solved offset.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Placeable } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.Placeable
// What: `androidx.compose.ui.unit.Constraints` and `dp` convert logical pixels to Compose measure constraints.
// Why: Slint sizes are logical pixels while Compose measures in device pixels and dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp

// What: `class SlintFlexbox` is one flexbox's pure layout-info source over its cells.
// Why: a flexbox nested in a box or another flexbox reports `infoH` and `infoV` without being drawn first.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFlexbox implements SlintLayoutInfoSource {
//   infoH(ownHeight) { return flexboxInfoH(...); }
//   infoV(assignedWidth) { return flexboxInfoV(...); }
// }
// ```
class SlintFlexbox(
    // The main-axis direction.
    private val direction: FlexDirection = FlexDirection.Row,
    // Whether and how items wrap.
    private val wrap: FlexWrap = FlexWrap.Wrap,
    // Padding on the four physical sides in logical pixels.
    private val paddingLeft: Float = 0f,
    private val paddingRight: Float = 0f,
    private val paddingTop: Float = 0f,
    private val paddingBottom: Float = 0f,
    // One spacing value applied to both gaps.
    private val spacing: Float = 0f,
    // Horizontal gap between items or columns, defaulting to spacing.
    private val spacingHorizontal: Float = spacing,
    // Vertical gap between items or rows, defaulting to spacing.
    private val spacingVertical: Float = spacing,
    // Main-axis alignment.
    private val alignment: BoxAlignment = BoxAlignment.Start,
    // Container cross-axis alignment.
    private val crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
    // Cross-axis line alignment.
    private val crossAxisLineAlignment: FlexLineAlignment = FlexLineAlignment.Stretch,
    // The cells in declaration order, read when info is asked.
    private val cells: () -> List<SlintBoxCell>,
) : SlintLayoutInfoSource {
    // What: `override fun infoH(ownHeight)` answers the flexbox's horizontal budget.
    // Why: a parent solves this flexbox's width from these fields before measuring it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight?: number): LayoutInfo { return flexboxInfoH(direction, wrap, ..., cells(), ownHeight); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo = flexboxInfoH(
        direction = direction,
        wrap = wrap,
        paddingLeft = paddingLeft,
        paddingRight = paddingRight,
        paddingTop = paddingTop,
        paddingBottom = paddingBottom,
        spacingHorizontal = spacingHorizontal,
        spacingVertical = spacingVertical,
        alignment = alignment,
        crossAxisAlignment = crossAxisAlignment,
        crossAxisLineAlignment = crossAxisLineAlignment,
        cells = cells(),
        ownHeight = ownHeight,
    )

    // What: `override fun infoV(assignedWidth)` answers the flexbox's vertical budget at the parent's width.
    // Why: a parent asks this flexbox for its wrapped height before measuring it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth: number): LayoutInfo { return flexboxInfoV(direction, wrap, ..., cells(), assignedWidth); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo = flexboxInfoV(
        direction = direction,
        wrap = wrap,
        paddingLeft = paddingLeft,
        paddingRight = paddingRight,
        paddingTop = paddingTop,
        paddingBottom = paddingBottom,
        spacingHorizontal = spacingHorizontal,
        spacingVertical = spacingVertical,
        alignment = alignment,
        crossAxisAlignment = crossAxisAlignment,
        crossAxisLineAlignment = crossAxisLineAlignment,
        cells = cells(),
        assignedWidth = assignedWidth,
    )
}

// What: `fun SlintFlexboxLayout` draws Slint's FlexboxLayout with Slint's measured rules.
// Why: generated screens call it for every FlexboxLayout element.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintFlexboxLayout(direction, wrap, paddingLeft, ..., rightToLeft, modifier, content) { Layout(...) }
// ```
@Composable
fun SlintFlexboxLayout(
    // The main-axis direction.
    direction: FlexDirection = FlexDirection.Row,
    // Whether and how items wrap.
    wrap: FlexWrap = FlexWrap.Wrap,
    // Padding on the four physical sides in logical pixels.
    paddingLeft: Float = 0f,
    paddingRight: Float = 0f,
    paddingTop: Float = 0f,
    paddingBottom: Float = 0f,
    // One spacing value applied to both gaps.
    spacing: Float = 0f,
    // Horizontal gap between items or columns, defaulting to spacing.
    spacingHorizontal: Float = spacing,
    // Vertical gap between items or rows, defaulting to spacing.
    spacingVertical: Float = spacing,
    // Main-axis alignment.
    alignment: BoxAlignment = BoxAlignment.Start,
    // Container cross-axis alignment.
    crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
    // Cross-axis line alignment.
    crossAxisLineAlignment: FlexLineAlignment = FlexLineAlignment.Stretch,
    // True when the device reads right to left; rows mirror once and columns move their cross-axis start.
    rightToLeft: Boolean = false,
    // Modifier applied to the flexbox layout node.
    modifier: Modifier = Modifier,
    // Cells in declaration order.
    content: @Composable SlintBoxScope.() -> Unit,
) {
    // The one receiver object of the content lambda.
    val scope = remember { SlintBoxScope() }
    Layout(
        modifier = modifier,
        content = {
            // Invoke the caller's content with the flex scope as receiver.
            scope.content()
        },
    ) { measurables, constraints ->
        // Collect each child's SlintBoxCell parent data before any child is measured.
        val cells = ArrayList<SlintBoxCell>(measurables.size)
        for (measurable in measurables) {
            val cell = measurable.parentData as? SlintBoxCell ?: SlintBoxCell()
            cells.add(cell)
        }
        val layoutDensity = this.density
        // The sizes are read before the children are measured, and once more after it when Compose moved on meanwhile.
        readSizesThenMeasure(
            read = {
                // Each cell takes the sizes its child has now.
                for (cell in cells) {
                    cell.readSizes?.invoke(cell)
                }
                // The width the parent assigned in logical pixels, or the flexbox's preferred width.
                val logicalWidth = if (constraints.hasBoundedWidth) {
                    constraints.maxWidth.toFloat() / layoutDensity
                } else {
                    val info = flexboxInfoH(
                        direction = direction,
                        wrap = wrap,
                        paddingLeft = paddingLeft,
                        paddingRight = paddingRight,
                        paddingTop = paddingTop,
                        paddingBottom = paddingBottom,
                        spacingHorizontal = spacingHorizontal,
                        spacingVertical = spacingVertical,
                        alignment = alignment,
                        crossAxisAlignment = crossAxisAlignment,
                        crossAxisLineAlignment = crossAxisLineAlignment,
                        cells = cells,
                        ownHeight = if (constraints.hasBoundedHeight) {
                            constraints.maxHeight.toFloat() / layoutDensity
                        } else {
                            Float.NaN
                        },
                    )
                    val max = maxOf(info.max, info.min)
                    info.preferred.coerceIn(info.min, max).coerceAtLeast(0f)
                }
                // The height the parent assigned in logical pixels, or the flexbox's preferred height at that width.
                val logicalHeight = if (constraints.hasBoundedHeight) {
                    constraints.maxHeight.toFloat() / layoutDensity
                } else {
                    val info = flexboxInfoV(
                        direction = direction,
                        wrap = wrap,
                        paddingLeft = paddingLeft,
                        paddingRight = paddingRight,
                        paddingTop = paddingTop,
                        paddingBottom = paddingBottom,
                        spacingHorizontal = spacingHorizontal,
                        spacingVertical = spacingVertical,
                        alignment = alignment,
                        crossAxisAlignment = crossAxisAlignment,
                        crossAxisLineAlignment = crossAxisLineAlignment,
                        cells = cells,
                        assignedWidth = logicalWidth,
                    )
                    val max = maxOf(info.max, info.min)
                    info.preferred.coerceIn(info.min, max).coerceAtLeast(0f)
                }
                val placements = solveFlexbox(
                    direction = direction,
                    wrap = wrap,
                    paddingLeft = paddingLeft,
                    paddingRight = paddingRight,
                    paddingTop = paddingTop,
                    paddingBottom = paddingBottom,
                    spacingHorizontal = spacingHorizontal,
                    spacingVertical = spacingVertical,
                    alignment = alignment,
                    crossAxisAlignment = crossAxisAlignment,
                    crossAxisLineAlignment = crossAxisLineAlignment,
                    cells = cells,
                    width = logicalWidth,
                    height = logicalHeight,
                    rightToLeft = rightToLeft,
                )
                SlintSolvedCells(width = logicalWidth, height = logicalHeight, placements = placements)
            },
            measure = { solved ->
                // What: `onPlaced` records each cell's solved logical place before any child is measured.
                // Why: a child binding that reads x or y sees the place the flexbox gave it while measuring and drawing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cells.forEach((cell, i) => { cell.onPlaced?.(placements[i].x, placements[i].y); });
                // ```
                for (index in cells.indices) {
                    val placement = solved.placements[index]
                    cells[index].onPlaced?.invoke(placement.x, placement.y)
                }
                val widthPx = solved.width.dp.roundToPx().coerceAtLeast(0)
                val heightPx = solved.height.dp.roundToPx().coerceAtLeast(0)
                // Measure each child once at its solved fixed size.
                val placeables = ArrayList<Placeable>(measurables.size)
                for (index in measurables.indices) {
                    val placement = solved.placements[index]
                    val cellWidthPx = placement.width.dp.roundToPx().coerceAtLeast(0)
                    val cellHeightPx = placement.height.dp.roundToPx().coerceAtLeast(0)
                    placeables.add(measurables[index].measure(Constraints.fixed(cellWidthPx, cellHeightPx)))
                }
                layout(widthPx, heightPx) {
                    for (index in placeables.indices) {
                        val placement = solved.placements[index]
                        placeables[index].place(
                            placement.x.dp.roundToPx(),
                            placement.y.dp.roundToPx(),
                        )
                    }
                }
            },
        )
    }
}

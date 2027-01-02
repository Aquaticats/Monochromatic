// What: the two Compose box layouts that give every cell the place and size Slint's non-wrapping HorizontalLayout and
// VerticalLayout give it, plus the Cell scope and the pure SlintBox info source.
// Why: Compose Row and Column distribute spare room and hidden cells differently from Slint, so these layouts solve
// Slint's rules themselves and measure each child once.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.Box` is Compose's plain box used for each cell slot.
// Why: a cell is one child of the custom layout and its content fills the solved rectangle.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.runtime.Composable`, `Stable` and `remember` declare and cache the layouts and scope.
// Why: the layout scope is remembered once and the composables redraw only when their inputs change.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, Stable, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.Modifier` configures each layout and cell.
// Why: parent data carries the cell's info to the parent measure policy.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.layout.Layout` and `ParentDataModifier` are Compose's custom layout and child-data seams.
// Why: the parent reads each child's `SlintBoxCell` during measure and places it itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Layout, ParentDataModifier } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.ParentDataModifier
// What: `androidx.compose.ui.layout.Placeable` is the measured child the layout places.
// Why: each child is measured once and then placed at its solved offset.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Placeable } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.Placeable
// What: `androidx.compose.ui.unit.Constraints`, `Density` and `dp` convert logical pixels to Compose pixels.
// Why: Slint sizes are logical pixels; Compose measures in device pixels and dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, Density, dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp

// What: `enum class BoxAlignment` is Slint's main-axis alignment of a box's cells.
// Why: `stretch` grows cells into spare room; the other five place cells and divide the remaining room.
//
// In TS you'd write (pseudocode):
// ```ts
// enum BoxAlignment { Start, Center, End, SpaceBetween, SpaceAround, SpaceEvenly, Stretch }
// ```
enum class BoxAlignment {
    // Cells at the start of the main axis.
    Start,
    // Cells centered in the spare room.
    Center,
    // Cells at the end of the main axis.
    End,
    // Spare room divided between the gaps.
    SpaceBetween,
    // Spare room divided around the cells.
    SpaceAround,
    // Spare room divided evenly before, between and after the cells.
    SpaceEvenly,
    // Cells grow into spare room by their stretch weights.
    Stretch,
}

// What: `typealias LayoutAlignment = BoxAlignment` is the alternative name for the same alignment enum.
// Why: generated state classes may name the property `alignment`; either name compiles.
//
// In TS you'd write (pseudocode):
// ```ts
// type LayoutAlignment = BoxAlignment;
// ```
typealias LayoutAlignment = BoxAlignment

// What: `enum class CrossAxisAlignment` is the cross-axis placement of a box's cells or one cell's self alignment.
// Why: `auto` inherits the container's setting, whose default resolves to stretch.
//
// In TS you'd write (pseudocode):
// ```ts
// enum CrossAxisAlignment { Auto, Start, Center, End, Stretch }
// ```
enum class CrossAxisAlignment {
    // Inherit the container setting (valid on a cell's self alignment).
    Auto,
    // Cross start edge.
    Start,
    // Cross center.
    Center,
    // Cross end edge.
    End,
    // Fill the container's inner cross size.
    Stretch,
}

// What: `class SlintBoxCell` carries one cell's pure info functions, visibility, visual order, self alignment and
// explicit size overrides.
// Why: the layout scope attaches it as Compose parent data so the measure policy can solve every cell before
// measuring any child.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintBoxCell {
//   constructor(infoH, infoV, visible, layoutOrder, crossAxisAlignment, minWidth, ..., heightPercent) {}
// }
// ```
class SlintBoxCell(
    // Pure horizontal budget of the cell's element.
    val infoH: (Float) -> LayoutInfo = { LayoutInfo() },
    // Pure vertical budget of the cell's element.
    val infoV: (Float) -> LayoutInfo = { LayoutInfo() },
    // Whether the cell is drawn, touched and spoken; a hidden cell still keeps its solved size.
    val visible: Boolean = true,
    // Visual order value; stable for equal values and never changes semantics order.
    val layoutOrder: Int = Int.MIN_VALUE,
    // The cell's own cross-axis alignment, or `Auto` to use the container's.
    var crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
    // Explicit minimum width override, or NaN when absent.
    var minWidth: Float = Float.NaN,
    // Explicit maximum width override, or NaN when absent.
    var maxWidth: Float = Float.NaN,
    // Explicit preferred width override, or NaN when absent.
    var preferredWidth: Float = Float.NaN,
    // Explicit minimum height override, or NaN when absent.
    var minHeight: Float = Float.NaN,
    // Explicit maximum height override, or NaN when absent.
    var maxHeight: Float = Float.NaN,
    // Explicit preferred height override, or NaN when absent.
    var preferredHeight: Float = Float.NaN,
    // Explicit horizontal stretch override, or NaN when absent.
    var horizontalStretch: Float = Float.NaN,
    // Explicit vertical stretch override, or NaN when absent.
    var verticalStretch: Float = Float.NaN,
    // Explicit fixed width override, or NaN when absent.
    var width: Float = Float.NaN,
    // Explicit fixed height override, or NaN when absent.
    var height: Float = Float.NaN,
    // Explicit percent width override, or NaN when absent.
    var widthPercent: Float = Float.NaN,
    // Explicit percent height override, or NaN when absent.
    var heightPercent: Float = Float.NaN,
    // What: `val onPlaced` receives the logical x and y the layout places this cell at, or null when no binding
    // reads the cell's place.
    // Why: a layout child's x and y read the place the layout gave it, and an unread place writes nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onPlaced: ((x: number, y: number) => void) | undefined = undefined;
    // ```
    val onPlaced: ((Float, Float) -> Unit)? = null,
) {
    // What: `constructor(source, ...)` builds cell data from any `SlintLayoutInfoSource`.
    // Why: a Cell can take a text, rectangle or nested box source without spelling out two lambdas.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // constructor(source: SlintLayoutInfoSource, visible, layoutOrder, ...) { super(h => source.infoH(h), w => source.infoV(w), ...); }
    // ```
    constructor(
        source: SlintLayoutInfoSource,
        visible: Boolean = true,
        layoutOrder: Int = Int.MIN_VALUE,
        crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
        minWidth: Float = Float.NaN,
        maxWidth: Float = Float.NaN,
        preferredWidth: Float = Float.NaN,
        minHeight: Float = Float.NaN,
        maxHeight: Float = Float.NaN,
        preferredHeight: Float = Float.NaN,
        horizontalStretch: Float = Float.NaN,
        verticalStretch: Float = Float.NaN,
        width: Float = Float.NaN,
        height: Float = Float.NaN,
        widthPercent: Float = Float.NaN,
        heightPercent: Float = Float.NaN,
        onPlaced: ((Float, Float) -> Unit)? = null,
    ) : this(
        infoH = { ownHeight -> source.infoH(ownHeight) },
        infoV = { assignedWidth -> source.infoV(assignedWidth) },
        visible = visible,
        layoutOrder = layoutOrder,
        crossAxisAlignment = crossAxisAlignment,
        minWidth = minWidth,
        maxWidth = maxWidth,
        preferredWidth = preferredWidth,
        minHeight = minHeight,
        maxHeight = maxHeight,
        preferredHeight = preferredHeight,
        horizontalStretch = horizontalStretch,
        verticalStretch = verticalStretch,
        width = width,
        height = height,
        widthPercent = widthPercent,
        heightPercent = heightPercent,
        onPlaced = onPlaced,
    )

    // What: `var readSizes` writes the child's own sizes, stretches and alignment into this cell, or is null when they
    // were given at once.
    // Why: the layout runs it at the start of each measurement, so the cell never holds a size of an older composition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readSizes?: (this: SlintBoxCell) => void;
    // ```
    internal var readSizes: (SlintBoxCell.() -> Unit)? = null
}

// What: `class SlintBoxScope` is the receiver of a box layout's content lambda, holding the Cell composable.
// Why: generated code writes `Cell { ... }` inside `SlintHorizontalLayout` or `SlintVerticalLayout`.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintBoxScope { @Composable Cell(...) { ... } }
// ```
@Stable
class SlintBoxScope internal constructor() {
    // What: `fun Cell(infoH, infoV, ...)` registers one child cell and draws its content when visible.
    // Why: the parent measure policy reads the cell data from Compose parent data before measuring each child.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // @Composable fun Cell(infoH = () => new LayoutInfo(), infoV = () => new LayoutInfo(), visible = true, ..., content) {
    //   Box(Modifier.parentData(new SlintBoxCell(...))) { if (visible) content(); }
    // }
    // ```
    @Composable
    fun Cell(
        infoH: (Float) -> LayoutInfo = { LayoutInfo() },
        infoV: (Float) -> LayoutInfo = { LayoutInfo() },
        visible: Boolean = true,
        layoutOrder: Int = Int.MIN_VALUE,
        crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
        minWidth: Float = Float.NaN,
        maxWidth: Float = Float.NaN,
        preferredWidth: Float = Float.NaN,
        minHeight: Float = Float.NaN,
        maxHeight: Float = Float.NaN,
        preferredHeight: Float = Float.NaN,
        horizontalStretch: Float = Float.NaN,
        verticalStretch: Float = Float.NaN,
        width: Float = Float.NaN,
        height: Float = Float.NaN,
        widthPercent: Float = Float.NaN,
        heightPercent: Float = Float.NaN,
        onPlaced: ((Float, Float) -> Unit)? = null,
        content: @Composable () -> Unit,
    ) {
        val cell = SlintBoxCell(
            infoH = infoH,
            infoV = infoV,
            visible = visible,
            layoutOrder = layoutOrder,
            crossAxisAlignment = crossAxisAlignment,
            minWidth = minWidth,
            maxWidth = maxWidth,
            preferredWidth = preferredWidth,
            minHeight = minHeight,
            maxHeight = maxHeight,
            preferredHeight = preferredHeight,
            horizontalStretch = horizontalStretch,
            verticalStretch = verticalStretch,
            width = width,
            height = height,
            widthPercent = widthPercent,
            heightPercent = heightPercent,
            onPlaced = onPlaced,
        )
        Box(modifier = Modifier.then(SlintCellParentData(cell))) {
            if (visible) content()
        }
    }

    // What: `fun Cell(source, ...)` is the shorthand for a Cell whose info comes from one source.
    // Why: a text, rectangle or nested box source already answers `infoH` and `infoV`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // @Composable fun Cell(source: SlintLayoutInfoSource, visible = true, ..., content) {
    //   Cell(h => source.infoH(h), w => source.infoV(w), visible, ..., content);
    // }
    // ```
    @Composable
    fun Cell(
        source: SlintLayoutInfoSource,
        visible: Boolean = true,
        layoutOrder: Int = Int.MIN_VALUE,
        crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Auto,
        minWidth: Float = Float.NaN,
        maxWidth: Float = Float.NaN,
        preferredWidth: Float = Float.NaN,
        minHeight: Float = Float.NaN,
        maxHeight: Float = Float.NaN,
        preferredHeight: Float = Float.NaN,
        horizontalStretch: Float = Float.NaN,
        verticalStretch: Float = Float.NaN,
        width: Float = Float.NaN,
        height: Float = Float.NaN,
        widthPercent: Float = Float.NaN,
        heightPercent: Float = Float.NaN,
        onPlaced: ((Float, Float) -> Unit)? = null,
        content: @Composable () -> Unit,
    ) {
        Cell(
            infoH = { ownHeight -> source.infoH(ownHeight) },
            infoV = { assignedWidth -> source.infoV(assignedWidth) },
            visible = visible,
            layoutOrder = layoutOrder,
            crossAxisAlignment = crossAxisAlignment,
            minWidth = minWidth,
            maxWidth = maxWidth,
            preferredWidth = preferredWidth,
            minHeight = minHeight,
            maxHeight = maxHeight,
            preferredHeight = preferredHeight,
            horizontalStretch = horizontalStretch,
            verticalStretch = verticalStretch,
            width = width,
            height = height,
            widthPercent = widthPercent,
            heightPercent = heightPercent,
            onPlaced = onPlaced,
            content = content,
        )
    }

    // What: `fun Cell(source, visible, layoutOrder, onPlaced, sizes, content)` is the form generated screens write.
    // Why: `sizes` runs while the layout measures and not while the screen is composed. Composing then reads about a dozen
    // values less for each child, and a changed size needs a new measurement only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // @Composable Cell(source: SlintLayoutInfoSource, visible: boolean, layoutOrder: number, onPlaced: ..., sizes: (this: SlintBoxCell) => void, content: () => void): void;
    // ```
    @Composable
    fun Cell(
        // The child's pure layout-info source.
        source: SlintLayoutInfoSource,
        // Whether the child takes room and is drawn.
        visible: Boolean = true,
        // Visual order override, or `Int.MIN_VALUE` for declaration order.
        layoutOrder: Int = Int.MIN_VALUE,
        // Receives the logical x and y the layout places this cell at.
        onPlaced: ((Float, Float) -> Unit)? = null,
        // Writes the sizes the child wrote into its cell.
        sizes: SlintBoxCell.() -> Unit,
        // The child's drawing.
        content: @Composable () -> Unit,
    ) {
        val cell = SlintBoxCell(source = source, visible = visible, layoutOrder = layoutOrder, onPlaced = onPlaced)
        cell.readSizes = sizes
        Box(modifier = Modifier.then(SlintCellParentData(cell))) {
            if (visible) content()
        }
    }
}

// What: `class SlintCellParentData` carries one cell's SlintBoxCell to the parent layout's measure policy.
// Why: Compose parent data is the way a custom layout reads data from each child it measures.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintCellParentData implements ParentDataModifier { constructor(private cell: SlintBoxCell) {}
//   modifyParentData(parentData) { return this.cell; } }
// ```
private class SlintCellParentData(
    // The cell data handed to the parent layout measure policy.
    private val cell: SlintBoxCell,
) : ParentDataModifier {
    // What: `override fun Density.modifyParentData` returns the cell data as the child's parent data.
    // Why: the parent reads this value as `measurable.parentData` during measure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // modifyParentData(parentData: unknown): SlintBoxCell { return this.cell; }
    // ```
    override fun Density.modifyParentData(parentData: Any?): Any? = cell
}

// What: `class SlintBox` is one box layout's pure layout-info source over its cells.
// Why: a nested box reports `infoH` and `infoV` to its parent box or cell without being drawn first.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintBox implements SlintLayoutInfoSource {
//   constructor(horizontal, paddingLeft, ..., spacing, alignment, crossAxisAlignment, rightToLeft, cells) {}
//   infoH(ownHeight) { return boxInfoH(...); }
//   infoV(assignedWidth) { return boxInfoV(...); }
// }
// ```
class SlintBox(
    // True for a horizontal box, false for a vertical one.
    private val horizontal: Boolean,
    // Padding on the four physical sides in logical pixels.
    private val paddingLeft: Float = 0f,
    private val paddingRight: Float = 0f,
    private val paddingTop: Float = 0f,
    private val paddingBottom: Float = 0f,
    // Spacing between consecutive cells in logical pixels.
    private val spacing: Float = 0f,
    // Main-axis alignment.
    private val alignment: BoxAlignment = BoxAlignment.Stretch,
    // Container cross-axis alignment.
    private val crossAxisAlignment: CrossAxisAlignment = CrossAxisAlignment.Stretch,
    // Whether the box mirrors horizontally on a right-to-left device.
    private val rightToLeft: Boolean = false,
    // The cells in declaration order, read when info is asked.
    private val cells: () -> List<SlintBoxCell>,
) : SlintLayoutInfoSource {
    // What: `override fun infoH(ownHeight)` answers the box's horizontal budget.
    // Why: a parent row solves this box's width from these fields before measuring it once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight?: number): LayoutInfo { return boxInfoH(horizontal, paddingLeft, ..., cells(), ownHeight); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo = boxInfoH(
        horizontal = horizontal,
        paddingLeft = paddingLeft,
        paddingRight = paddingRight,
        paddingTop = paddingTop,
        paddingBottom = paddingBottom,
        spacing = spacing,
        alignment = alignment,
        crossAxisAlignment = crossAxisAlignment,
        cells = cells(),
        ownHeight = ownHeight,
    )

    // What: `override fun infoV(assignedWidth)` answers the box's vertical budget at the parent's width.
    // Why: a nested box with wrapped text needs that width to report its height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth: number): LayoutInfo { return boxInfoV(horizontal, paddingLeft, ..., cells(), assignedWidth); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo = boxInfoV(
        horizontal = horizontal,
        paddingLeft = paddingLeft,
        paddingRight = paddingRight,
        paddingTop = paddingTop,
        paddingBottom = paddingBottom,
        spacing = spacing,
        alignment = alignment,
        crossAxisAlignment = crossAxisAlignment,
        cells = cells(),
        assignedWidth = assignedWidth,
    )
}

// What: `fun SlintBoxLayout` is the shared Compose measure policy behind both box composables.
// Why: horizontal and vertical boxes solve the same Slint rules with the axis swapped.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintBoxLayout(horizontal, paddingLeft, ..., rightToLeft, modifier, content) {
//   Layout(measurePolicy = { measurables, constraints => ... })
// }
// ```
@Composable
private fun SlintBoxLayout(
    horizontal: Boolean,
    paddingLeft: Float,
    paddingRight: Float,
    paddingTop: Float,
    paddingBottom: Float,
    spacing: Float,
    alignment: BoxAlignment,
    crossAxisAlignment: CrossAxisAlignment,
    rightToLeft: Boolean,
    modifier: Modifier,
    content: @Composable SlintBoxScope.() -> Unit,
) {
    // What: `scope` is the one receiver object of the content lambda.
    // Why: it carries no state and lets the content call `Cell`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scope = remember(() => new SlintBoxScope());
    // ```
    val scope = remember { SlintBoxScope() }
    Layout(
        modifier = modifier,
        content = {
            // Invoke the caller's content with the box scope as receiver.
            scope.content()
        },
    ) { measurables, constraints ->
        // What: `cells` collects each measurable's SlintBoxCell parent data.
        // Why: sizes are solved from these cells before any child is measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cells = measurables.map(m => m.parentData as SlintBoxCell);
        // ```
        val cells = ArrayList<SlintBoxCell>(measurables.size)
        for (measurable in measurables) {
            val cell = measurable.parentData as? SlintBoxCell ?: SlintBoxCell()
            cells.add(cell)
        }
        // What: `density` converts Compose pixels and dp to Slint logical pixels.
        // Why: the solver works in logical pixels and Compose measures in device pixels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const density = this.density;
        // ```
        val layoutDensity = this.density
        // The sizes are read before the children are measured, and once more after it when Compose moved on meanwhile.
        readSizesThenMeasure(
            read = {
                // Each cell takes the sizes its child has now.
                for (cell in cells) {
                    cell.readSizes?.invoke(cell)
                }
                // What: `logicalWidth` is the width the parent assigned in logical pixels.
                // Why: a fixed cell passes a fixed width; an unbounded parent asks the box's preferred width.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const logicalWidth = constraints.hasBoundedWidth ? constraints.maxWidth / density : preferredBoxWidth(cells);
                // ```
                val logicalWidth = if (constraints.hasBoundedWidth) {
                    constraints.maxWidth.toFloat() / layoutDensity
                } else {
                    val info = boxInfoH(
                        horizontal = horizontal,
                        paddingLeft = paddingLeft,
                        paddingRight = paddingRight,
                        paddingTop = paddingTop,
                        paddingBottom = paddingBottom,
                        spacing = spacing,
                        alignment = alignment,
                        crossAxisAlignment = crossAxisAlignment,
                        cells = cells,
                        ownHeight = if (constraints.hasBoundedHeight) constraints.maxHeight.toFloat() / layoutDensity else Float.NaN,
                    )
                    val max = maxOf(info.max, info.min)
                    info.preferred.coerceIn(info.min, max).coerceAtLeast(0f)
                }
                // What: `logicalHeight` is the height the parent assigned in logical pixels.
                // Why: a bounded height solves main-axis shares; an unbounded one uses the preferred height at this width.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const logicalHeight = constraints.hasBoundedHeight ? constraints.maxHeight / density : preferredBoxHeight(logicalWidth);
                // ```
                val logicalHeight = if (constraints.hasBoundedHeight) {
                    constraints.maxHeight.toFloat() / layoutDensity
                } else {
                    val info = boxInfoV(
                        horizontal = horizontal,
                        paddingLeft = paddingLeft,
                        paddingRight = paddingRight,
                        paddingTop = paddingTop,
                        paddingBottom = paddingBottom,
                        spacing = spacing,
                        alignment = alignment,
                        crossAxisAlignment = crossAxisAlignment,
                        cells = cells,
                        assignedWidth = logicalWidth,
                    )
                    val max = maxOf(info.max, info.min)
                    info.preferred.coerceIn(info.min, max).coerceAtLeast(0f)
                }
                // What: `placements` is every cell's solved logical rectangle.
                // Why: the child measure calls below read the final width and height from it once.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const placements = solveBox(horizontal, paddingLeft, ..., logicalWidth, logicalHeight, cells, rightToLeft);
                // ```
                val placements = solveBox(
                    horizontal = horizontal,
                    paddingLeft = paddingLeft,
                    paddingRight = paddingRight,
                    paddingTop = paddingTop,
                    paddingBottom = paddingBottom,
                    spacing = spacing,
                    alignment = alignment,
                    crossAxisAlignment = crossAxisAlignment,
                    cells = cells,
                    width = logicalWidth,
                    height = logicalHeight,
                    rightToLeft = rightToLeft,
                )
                SlintSolvedCells(width = logicalWidth, height = logicalHeight, placements = placements)
            },
            measure = { solved ->
                // What: `onPlaced` records each cell's solved logical place before any child is measured.
                // Why: a child binding that reads x or y sees the place the layout gave it while measuring and drawing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // cells.forEach((cell, i) => { cell.onPlaced?.(placements[i].x, placements[i].y); });
                // ```
                for (index in cells.indices) {
                    val placement = solved.placements[index]
                    cells[index].onPlaced?.invoke(placement.x, placement.y)
                }
                // The box's own pixel size.
                val widthPx = solved.width.dp.roundToPx().coerceAtLeast(0)
                val heightPx = solved.height.dp.roundToPx().coerceAtLeast(0)
                // What: `placeables` holds each child measured exactly once at its solved size.
                // Why: no Compose intrinsic or second pass asks a child for another size.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const placeables = measurables.map((m, i) => m.measure(Constraints.fixed(roundToPx(placements[i].width), roundToPx(placements[i].height))));
                // ```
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

// What: `fun SlintHorizontalLayout(...)` draws a row whose cells never wrap and follow Slint's box rules.
// Why: generated screens call it for every `HorizontalLayout` element.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintHorizontalLayout(paddingLeft, paddingRight, paddingTop, paddingBottom, spacing, alignment, crossAxisAlignment, rightToLeft, modifier, content) { ... }
// ```
@Composable
fun SlintHorizontalLayout(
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
    // True when the device reads right to left; the padded row mirrors as one unit.
    rightToLeft: Boolean = false,
    // Modifier applied to the row layout node.
    modifier: Modifier = Modifier,
    // Cells in declaration order.
    content: @Composable SlintBoxScope.() -> Unit,
) {
    SlintBoxLayout(
        horizontal = true,
        paddingLeft = paddingLeft,
        paddingRight = paddingRight,
        paddingTop = paddingTop,
        paddingBottom = paddingBottom,
        spacing = spacing,
        alignment = alignment,
        crossAxisAlignment = crossAxisAlignment,
        rightToLeft = rightToLeft,
        modifier = modifier,
        content = content,
    )
}

// What: `fun SlintVerticalLayout(...)` draws a column whose cells follow Slint's box rules.
// Why: generated screens call it for every `VerticalLayout` element.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable fun SlintVerticalLayout(paddingLeft, paddingRight, paddingTop, paddingBottom, spacing, alignment, crossAxisAlignment, rightToLeft, modifier, content) { ... }
// ```
@Composable
fun SlintVerticalLayout(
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
    // True when the device reads right to left; the cross-axis start moves to the right inner edge.
    rightToLeft: Boolean = false,
    // Modifier applied to the column layout node.
    modifier: Modifier = Modifier,
    // Cells in declaration order.
    content: @Composable SlintBoxScope.() -> Unit,
) {
    SlintBoxLayout(
        horizontal = false,
        paddingLeft = paddingLeft,
        paddingRight = paddingRight,
        paddingTop = paddingTop,
        paddingBottom = paddingBottom,
        spacing = spacing,
        alignment = alignment,
        crossAxisAlignment = crossAxisAlignment,
        rightToLeft = rightToLeft,
        modifier = modifier,
        content = content,
    )
}

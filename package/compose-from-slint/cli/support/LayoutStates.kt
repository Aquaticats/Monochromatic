package screensonce.runtime

// What: this file adds the generated-state wrappers around the real box layout support and its pure info functions.
// Why: generated screens keep their written layout properties and test tags on state objects while the real
// SlintHorizontalLayout and SlintVerticalLayout solve the cells from the box layout module.
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.positionInRoot
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp

// What: `open class SlintBoxLayoutState : ItemState()` holds one generated box layout element's written properties.
// Why: a box layout's padding, spacing and alignment can be bound from the `.slint` file and must feed both its pure
// layout info and the real SlintHorizontalLayout or SlintVerticalLayout call.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintBoxLayoutState extends ItemState { paddingLeft = new Prop(0); ...; cells = () => [] }
// ```
open class SlintBoxLayoutState : ItemState() {
    // What: `override val layoutInfoAppliesOwnConstraints` leaves this layout's written constraints out of its own
    // layout info.
    // Why: Slint's box layout info is its cells' sum or merge, and its written constraints apply when a parent
    // layout reads the element as a cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override get layoutInfoAppliesOwnConstraints(): boolean { return false; }
    // ```
    override val layoutInfoAppliesOwnConstraints: Boolean get() = false

    // What: `protected open val horizontal` says whether this box lays cells out in a row.
    // Why: the solver uses one horizontal flag to swap the main and cross axes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // protected horizontal = false;
    // ```
    protected open val horizontal: Boolean get() = false

    // Padding before the first cell along the main axis.
    val paddingLeft = Prop(0f)
    // Padding after the last cell along the main axis.
    val paddingRight = Prop(0f)
    // Padding before the first cell along the cross axis.
    val paddingTop = Prop(0f)
    // Padding after the last cell along the cross axis.
    val paddingBottom = Prop(0f)
    // Shorthand padding for all four sides, or NaN when the source writes no `padding`.
    val padding = Prop(Float.NaN)
    // Gap between consecutive cells.
    val spacing = Prop(0f)
    // Main-axis alignment of the cells.
    val alignment = Prop(BoxAlignment.Stretch)
    // Cross-axis alignment of the cells.
    val crossAxisAlignment = Prop(CrossAxisAlignment.Stretch)
    // What: `var cells: () -> List<SlintBoxCell>` returns the cells this layout will draw.
    // Why: the layout's pure info functions answer preferred height and width before Compose measures it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // var cells: () => SlintBoxCell[] = () => [];
    // ```
    var cells: () -> List<SlintBoxCell> = { emptyList() }

    // What: `internal fun paddingLeftValue()` resolves the physical left padding.
    // Why: the source may write either `padding` or `padding-left`, and Slint uses the specific side when written.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function paddingLeftValue(): number { return paddingLeft.value != 0 ? paddingLeft.value : (isNaN(padding.value) ? 0 : padding.value); }
    // ```
    internal fun paddingLeftValue(): Float =
        if (paddingLeft.value != 0f) paddingLeft.value else if (padding.value.isNaN()) 0f else padding.value

    // What: `internal fun paddingRightValue()` resolves the physical right padding.
    // Why: generated layouts may bind either the shorthand or the right side.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function paddingRightValue(): number { ... }
    // ```
    internal fun paddingRightValue(): Float =
        if (paddingRight.value != 0f) paddingRight.value else if (padding.value.isNaN()) 0f else padding.value

    // What: `internal fun paddingTopValue()` resolves the physical top padding.
    // Why: vertical and horizontal boxes use the same padding fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function paddingTopValue(): number { ... }
    // ```
    internal fun paddingTopValue(): Float =
        if (paddingTop.value != 0f) paddingTop.value else if (padding.value.isNaN()) 0f else padding.value

    // What: `internal fun paddingBottomValue()` resolves the physical bottom padding.
    // Why: vertical and horizontal boxes use the same padding fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function paddingBottomValue(): number { ... }
    // ```
    internal fun paddingBottomValue(): Float =
        if (paddingBottom.value != 0f) paddingBottom.value else if (padding.value.isNaN()) 0f else padding.value

    // What: `override fun infoH(ownHeight)` returns this box's horizontal layout budget.
    // Why: a parent layout or a `preferred-width` binding asks this before Compose measures the box.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight = NaN): LayoutInfo { return boxInfoH(horizontal, paddingLeftValue(), ..., cells(), ownHeight); }
    // ```
    override fun baseInfoH(ownHeight: Float): LayoutInfo = boxInfoH(
        horizontal = horizontal,
        paddingLeft = paddingLeftValue(),
        paddingRight = paddingRightValue(),
        paddingTop = paddingTopValue(),
        paddingBottom = paddingBottomValue(),
        spacing = spacing.value,
        alignment = alignment.value,
        crossAxisAlignment = crossAxisAlignment.value,
        cells = cells(),
        ownHeight = ownHeight,
    )

    // What: `override fun infoV(assignedWidth)` returns this box's vertical budget at an assigned width.
    // Why: a parent row asks this for a nested box's height and a `preferred-height` binding reads it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth): LayoutInfo { return boxInfoV(horizontal, paddingLeftValue(), ..., cells(), assignedWidth); }
    // ```
    override fun baseInfoV(assignedWidth: Float): LayoutInfo = boxInfoV(
        horizontal = horizontal,
        paddingLeft = paddingLeftValue(),
        paddingRight = paddingRightValue(),
        paddingTop = paddingTopValue(),
        paddingBottom = paddingBottomValue(),
        spacing = spacing.value,
        alignment = alignment.value,
        crossAxisAlignment = crossAxisAlignment.value,
        cells = cells(),
        assignedWidth = assignedWidth,
    )
}

// What: `class HorizontalLayoutState : SlintBoxLayoutState()` is a generated `HorizontalLayout` element's state.
// Why: the generator names this class for a written horizontal box.
open class HorizontalLayoutState : SlintBoxLayoutState() {
    // A horizontal box lays its cells out along the horizontal axis.
    override val horizontal: Boolean get() = true
}

// What: `class VerticalLayoutState : SlintBoxLayoutState()` is a generated `VerticalLayout` element's state.
// Why: the generator names this class for a written vertical box.
open class VerticalLayoutState : SlintBoxLayoutState()

// What: `open class FlexboxLayoutState : ItemState()` holds one generated `FlexboxLayout` element's properties.
// Why: a flexbox's direction, wrap, gaps, padding and alignments can be bound from the `.slint` file and feed
// both its pure layout info and the real SlintFlexboxLayout call.
open class FlexboxLayoutState : ItemState() {
    // What: `override val layoutInfoAppliesOwnConstraints` leaves this flexbox's written constraints out of its own
    // layout info.
    // Why: Slint's flexbox layout info is its items' flex result, and its written constraints apply when a parent
    // layout reads the element as a cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override get layoutInfoAppliesOwnConstraints(): boolean { return false; }
    // ```
    override val layoutInfoAppliesOwnConstraints: Boolean get() = false

    // Padding before the first item on the left.
    val paddingLeft = Prop(0f)
    // Padding before the first item on the right.
    val paddingRight = Prop(0f)
    // Padding above the first item.
    val paddingTop = Prop(0f)
    // Padding below the last item.
    val paddingBottom = Prop(0f)
    // Shorthand padding for all four sides, or NaN when the source writes no `padding`.
    val padding = Prop(Float.NaN)
    // Gap used when a direction-specific gap is not written.
    val spacing = Prop(0f)
    // Horizontal gap between items or columns, or NaN to use spacing.
    val spacingHorizontal = Prop(Float.NaN)
    // Vertical gap between items or rows, or NaN to use spacing.
    val spacingVertical = Prop(Float.NaN)
    // Main-axis alignment of the items.
    val alignment = Prop(BoxAlignment.Start)
    // Cross-axis alignment of the items.
    val crossAxisAlignment = Prop(CrossAxisAlignment.Auto)
    // Cross-axis alignment of the wrapped lines.
    val crossAxisLineAlignment = Prop(BoxAlignment.Stretch)
    // Main-axis direction.
    val flexDirection = Prop(FlexDirection.Row)
    // Whether and how items wrap.
    val flexWrap = Prop(FlexWrap.Wrap)
    // What: `var cells: () -> List<SlintBoxCell>` returns the cells this flexbox will draw.
    // Why: the flexbox's pure info functions answer its preferred size before Compose measures it.
    var cells: () -> List<SlintBoxCell> = { emptyList() }

    // Resolve the physical left padding from shorthand or side binding.
    internal fun paddingLeftValue(): Float =
        if (paddingLeft.value != 0f) paddingLeft.value else if (padding.value.isNaN()) 0f else padding.value

    // Resolve the physical right padding from shorthand or side binding.
    internal fun paddingRightValue(): Float =
        if (paddingRight.value != 0f) paddingRight.value else if (padding.value.isNaN()) 0f else padding.value

    // Resolve the physical top padding from shorthand or side binding.
    internal fun paddingTopValue(): Float =
        if (paddingTop.value != 0f) paddingTop.value else if (padding.value.isNaN()) 0f else padding.value

    // Resolve the physical bottom padding from shorthand or side binding.
    internal fun paddingBottomValue(): Float =
        if (paddingBottom.value != 0f) paddingBottom.value else if (padding.value.isNaN()) 0f else padding.value

    // Horizontal gap, falling back to the shared spacing.
    internal fun spacingHorizontalValue(): Float =
        if (spacingHorizontal.value.isNaN()) spacing.value else spacingHorizontal.value

    // Vertical gap, falling back to the shared spacing.
    internal fun spacingVerticalValue(): Float =
        if (spacingVertical.value.isNaN()) spacing.value else spacingVertical.value

    // Horizontal budget through the real flexbox info function.
    override fun baseInfoH(ownHeight: Float): LayoutInfo = flexboxInfoH(
        direction = flexDirection.value,
        wrap = flexWrap.value,
        paddingLeft = paddingLeftValue(),
        paddingRight = paddingRightValue(),
        paddingTop = paddingTopValue(),
        paddingBottom = paddingBottomValue(),
        spacingHorizontal = spacingHorizontalValue(),
        spacingVertical = spacingVerticalValue(),
        alignment = alignment.value,
        crossAxisAlignment = crossAxisAlignment.value,
        crossAxisLineAlignment = flexLineAlignmentOf(crossAxisLineAlignment.value),
        cells = cells(),
        ownHeight = ownHeight,
    )

    // Vertical budget at an assigned width through the real flexbox info function.
    override fun baseInfoV(assignedWidth: Float): LayoutInfo = flexboxInfoV(
        direction = flexDirection.value,
        wrap = flexWrap.value,
        paddingLeft = paddingLeftValue(),
        paddingRight = paddingRightValue(),
        paddingTop = paddingTopValue(),
        paddingBottom = paddingBottomValue(),
        spacingHorizontal = spacingHorizontalValue(),
        spacingVertical = spacingVerticalValue(),
        alignment = alignment.value,
        crossAxisAlignment = crossAxisAlignment.value,
        crossAxisLineAlignment = flexLineAlignmentOf(crossAxisLineAlignment.value),
        cells = cells(),
        assignedWidth = assignedWidth,
    )
}

// What: `@Composable private fun layoutModifier(modifier, state, placeSelf)` applies the layout element's written size and
//       test tag.
// Why: the layout's own width, height or percent binding sizes its Compose node, and an element id names it for tests;
//      a component's root layout leaves its written place to the parent that placed the component, so its y or x is
//      applied once.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function layoutModifier(modifier: Modifier, state: ItemState, placeSelf: boolean): Modifier { ... }
// ```
@Composable
private fun layoutModifier(
    modifier: Modifier,
    state: ItemState,
    placeSelf: Boolean,
): Modifier {
    // Density turns the window place in raw pixels into the logical pixels Slint's absolute-position carries.
    val density = LocalDensity.current
    var result = modifier
    val widthValue = state.width.value
    val heightValue = state.height.value
    val widthPercent = state.widthPercent.value
    val heightPercent = state.heightPercent.value
    if (!widthPercent.isNaN()) {
        result = result.then(Modifier.fillMaxWidth(widthPercent / 100f))
    } else if (state.widthFillsParent) {
        // A layout whose width follows its parent fills the parent's final box instead of pinning an old width.
        result = result.then(Modifier.fillMaxWidth())
    } else if (widthValue > 0f) {
        result = result.then(Modifier.width(widthValue.dp))
    }
    if (!heightPercent.isNaN()) {
        result = result.then(Modifier.fillMaxHeight(heightPercent / 100f))
    } else if (state.heightFillsParent) {
        // A layout whose height follows its parent fills the parent's final box instead of pinning an old height.
        result = result.then(Modifier.fillMaxHeight())
    } else if (heightValue > 0f) {
        result = result.then(Modifier.height(heightValue.dp))
    }
    // Apply the written physical place; Slint's x/y is relative to the parent and ignores reading direction.
    // What: `placedX` and `placedY` are the written coordinates, or zero when a coordinate is not a number.
    // Why: a layout place computed from an assigned width or height before the first measure is not a number, and
    // Compose rounds the offset for the placement.
    val rawX = state.x.value
    val rawY = state.y.value
    val placedX = if (rawX.isFinite()) rawX else 0f
    val placedY = if (rawY.isFinite()) rawY else 0f
    if (placeSelf) {
        if (placedX != 0f || placedY != 0f) {
            result = result.then(Modifier.absoluteOffset(placedX.dp, placedY.dp))
        }
    }
    // Apply the layout's opacity outside its drawn cells, then record its place only when its written code reads it.
    val drawn = result.slintOpacity(state).slintAssignedSize(state).slintTestTag(state)
    if (!state.tracksAbsolutePosition) {
        return drawn
    }
    return drawn.onGloballyPositioned { coordinates ->
        val place = coordinates.positionInRoot()
        val logicalX = place.x / density.density
        val logicalY = place.y / density.density
        state.absoluteX.set(logicalX)
        state.absoluteY.set(logicalY)
        state.absolutePosition.set(LogicalPosition(logicalX, logicalY))
    }
}

// What: `@Composable fun SlintHorizontalLayout(state, modifier, placeSelf, content)` calls the real row layout from one
//       state.
// Why: generated OpenPill and other screens call this form while keeping the written layout state and cell sources;
//      a component's root layout passes placeSelf false so the place around the component is applied once.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintHorizontalLayout(state: HorizontalLayoutState, modifier = Modifier, placeSelf = true, content) {
//   SlintHorizontalLayout(paddingLeft = state.paddingLeft.value, ..., rightToLeft = LocalLayoutDirection.current == Rtl, ...);
// }
// ```
@Composable
fun SlintHorizontalLayout(
    state: HorizontalLayoutState,
    modifier: Modifier = Modifier,
    placeSelf: Boolean = true,
    content: @Composable SlintBoxScope.() -> Unit,
) {
    // A hidden layout draws nothing and takes no presses, focus or screen-reader place.
    if (!state.visible.value) {
        return
    }
    SlintHorizontalLayout(
        paddingLeft = state.paddingLeftValue(),
        paddingRight = state.paddingRightValue(),
        paddingTop = state.paddingTopValue(),
        paddingBottom = state.paddingBottomValue(),
        spacing = state.spacing.value,
        alignment = state.alignment.value,
        crossAxisAlignment = state.crossAxisAlignment.value,
        rightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl,
        modifier = layoutModifier(modifier, state, placeSelf),
        content = content,
    )
}

// What: `@Composable fun SlintVerticalLayout(state, modifier, placeSelf, content)` calls the real column layout from one
//       state.
// Why: generated screens call this form for every written `VerticalLayout`; a component's root layout passes placeSelf
//      false so the place around the component is applied once.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintVerticalLayout(state: VerticalLayoutState, modifier = Modifier, placeSelf = true, content) { ... }
// ```
@Composable
fun SlintVerticalLayout(
    state: VerticalLayoutState,
    modifier: Modifier = Modifier,
    placeSelf: Boolean = true,
    content: @Composable SlintBoxScope.() -> Unit,
) {
    // A hidden layout draws nothing and takes no presses, focus or screen-reader place.
    if (!state.visible.value) {
        return
    }
    SlintVerticalLayout(
        paddingLeft = state.paddingLeftValue(),
        paddingRight = state.paddingRightValue(),
        paddingTop = state.paddingTopValue(),
        paddingBottom = state.paddingBottomValue(),
        spacing = state.spacing.value,
        alignment = state.alignment.value,
        crossAxisAlignment = state.crossAxisAlignment.value,
        rightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl,
        modifier = layoutModifier(modifier, state, placeSelf),
        content = content,
    )
}

// What: `private fun flexLineAlignmentOf(alignment)` maps the shared alignment enum to the flex line enum.
// Why: Slint types both `alignment` and `cross-axis-line-alignment` as LayoutAlignment while the support
// names them BoxAlignment and FlexLineAlignment.
private fun flexLineAlignmentOf(alignment: BoxAlignment): FlexLineAlignment = when (alignment) {
    BoxAlignment.Start -> FlexLineAlignment.Start
    BoxAlignment.Center -> FlexLineAlignment.Center
    BoxAlignment.End -> FlexLineAlignment.End
    BoxAlignment.SpaceBetween -> FlexLineAlignment.SpaceBetween
    BoxAlignment.SpaceAround -> FlexLineAlignment.SpaceAround
    BoxAlignment.SpaceEvenly -> FlexLineAlignment.SpaceEvenly
    BoxAlignment.Stretch -> FlexLineAlignment.Stretch
}

// What: `@Composable fun SlintFlexboxLayout(state, modifier, placeSelf, content)` calls the real flexbox layout from one
//       state.
// Why: generated screens call this form for every written `FlexboxLayout`; a component's root layout passes placeSelf
//      false so the place around the component is applied once.
@Composable
fun SlintFlexboxLayout(
    state: FlexboxLayoutState,
    modifier: Modifier = Modifier,
    placeSelf: Boolean = true,
    content: @Composable SlintBoxScope.() -> Unit,
) {
    // A hidden layout draws nothing and takes no presses, focus or screen-reader place.
    if (!state.visible.value) {
        return
    }
    SlintFlexboxLayout(
        direction = state.flexDirection.value,
        wrap = state.flexWrap.value,
        paddingLeft = state.paddingLeftValue(),
        paddingRight = state.paddingRightValue(),
        paddingTop = state.paddingTopValue(),
        paddingBottom = state.paddingBottomValue(),
        spacing = state.spacing.value,
        spacingHorizontal = state.spacingHorizontalValue(),
        spacingVertical = state.spacingVerticalValue(),
        alignment = state.alignment.value,
        crossAxisAlignment = state.crossAxisAlignment.value,
        crossAxisLineAlignment = flexLineAlignmentOf(state.crossAxisLineAlignment.value),
        rightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl,
        modifier = layoutModifier(modifier, state, placeSelf),
        content = content,
    )
}

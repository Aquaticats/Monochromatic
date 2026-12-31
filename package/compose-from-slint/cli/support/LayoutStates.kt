package screensonce.runtime

// What: this file adds the generated-state wrappers around the real box layout support and its pure info functions.
// Why: generated screens keep their written layout properties and test tags on state objects while the real
// SlintHorizontalLayout and SlintVerticalLayout solve the cells from the box layout module.
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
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
    override fun infoH(ownHeight: Float): LayoutInfo = boxInfoH(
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
    override fun infoV(assignedWidth: Float): LayoutInfo = boxInfoV(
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
class HorizontalLayoutState : SlintBoxLayoutState() {
    // A horizontal box lays its cells out along the horizontal axis.
    override val horizontal: Boolean get() = true
}

// What: `class VerticalLayoutState : SlintBoxLayoutState()` is a generated `VerticalLayout` element's state.
// Why: the generator names this class for a written vertical box.
class VerticalLayoutState : SlintBoxLayoutState()

// What: `private fun layoutModifier(modifier, state)` applies the layout element's written size and test tag.
// Why: the layout's own width or height binding sizes its Compose node, and an element id names it for tests.
//
// In TS you'd write (pseudocode):
// ```ts
// function layoutModifier(modifier: Modifier, state: ItemState): Modifier { ... }
// ```
private fun layoutModifier(
    modifier: Modifier,
    state: ItemState,
): Modifier {
    var result = modifier
    val widthValue = state.width.value
    val heightValue = state.height.value
    if (widthValue > 0f && heightValue > 0f) {
        result = result.then(Modifier.size(widthValue.dp, heightValue.dp))
    } else if (widthValue > 0f) {
        result = result.then(Modifier.width(widthValue.dp))
    } else if (heightValue > 0f) {
        result = result.then(Modifier.height(heightValue.dp))
    }
    return result.slintTestTag(state)
}

// What: `@Composable fun SlintHorizontalLayout(state, modifier, content)` calls the real row layout from one state.
// Why: generated OpenPill and other screens call this form while keeping the written layout state and cell sources.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintHorizontalLayout(state: HorizontalLayoutState, modifier = Modifier, content) {
//   SlintHorizontalLayout(paddingLeft = state.paddingLeft.value, ..., rightToLeft = LocalLayoutDirection.current == Rtl, ...);
// }
// ```
@Composable
fun SlintHorizontalLayout(
    state: HorizontalLayoutState,
    modifier: Modifier = Modifier,
    content: @Composable SlintBoxScope.() -> Unit,
) {
    SlintHorizontalLayout(
        paddingLeft = state.paddingLeftValue(),
        paddingRight = state.paddingRightValue(),
        paddingTop = state.paddingTopValue(),
        paddingBottom = state.paddingBottomValue(),
        spacing = state.spacing.value,
        alignment = state.alignment.value,
        crossAxisAlignment = state.crossAxisAlignment.value,
        rightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl,
        modifier = layoutModifier(modifier, state),
        content = content,
    )
}

// What: `@Composable fun SlintVerticalLayout(state, modifier, content)` calls the real column layout from one state.
// Why: generated screens call this form for every written `VerticalLayout`.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintVerticalLayout(state: VerticalLayoutState, modifier = Modifier, content) { ... }
// ```
@Composable
fun SlintVerticalLayout(
    state: VerticalLayoutState,
    modifier: Modifier = Modifier,
    content: @Composable SlintBoxScope.() -> Unit,
) {
    SlintVerticalLayout(
        paddingLeft = state.paddingLeftValue(),
        paddingRight = state.paddingRightValue(),
        paddingTop = state.paddingTopValue(),
        paddingBottom = state.paddingBottomValue(),
        spacing = state.spacing.value,
        alignment = state.alignment.value,
        crossAxisAlignment = state.crossAxisAlignment.value,
        rightToLeft = LocalLayoutDirection.current == LayoutDirection.Rtl,
        modifier = layoutModifier(modifier, state),
        content = content,
    )
}

package screensonce.runtime

// What: `import androidx.compose.foundation.background` fills a box with a brush.
// Why: rectangles and roots draw their background with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background

// What: `import androidx.compose.foundation.border` draws an outline around a box.
// Why: a rectangle's border width and colour draw through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { border } from '@compose/foundation';
// ```
import androidx.compose.foundation.border

// What: `import androidx.compose.foundation.layout.*` brings Box and the size and offset modifiers.
// Why: every element is placed in a Box at Slint's logical pixel bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, absoluteOffset, fillMaxSize, height, size, width } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.absoluteOffset
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.requiredHeight
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.layout.requiredWidth
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight
import androidx.compose.foundation.layout.wrapContentWidth

// What: `import androidx.compose.foundation.shape.AbsoluteRoundedCornerShape` builds a rounded shape with physical corners.
// Why: Slint's per-corner radii are physical, so they must not mirror in a right-to-left layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AbsoluteRoundedCornerShape } from '@compose/foundation';
// ```
import androidx.compose.foundation.shape.AbsoluteRoundedCornerShape

// What: `import androidx.compose.material3.LocalTextStyle` inherits the app's font and line settings.
// Why: generated text must draw in the same font the bench and app supply through the text style.
import androidx.compose.material3.LocalTextStyle

// What: `import androidx.compose.material3.MaterialTheme` provides Material 3's default surface colour.
// Why: a text with no colour named takes Material 3's on-surface colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `import androidx.compose.material3.LocalTextStyle` is the base text style the app provides.
// Why: generated text keeps the app's font family and replaces only its own size, weight and text flags.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle

// What: `import androidx.compose.material3.Text as MaterialText` draws text, renamed to avoid the generated Text call.
// Why: generated Kotlin calls its own `Text(state)` composable and this draws the characters.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text as MaterialText } from '@compose/material3';
// ```
import androidx.compose.material3.Text as MaterialText

// What: `import androidx.compose.runtime.Composable` marks a function that draws UI.
// Why: every support view is a composable called from the generated tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.ui.Modifier` is Compose's per-element configuration chain.
// Why: placement, drawing and semantics attach to one Box or Text through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.AbsoluteAlignment
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.semantics.SemanticsPropertyReceiver` names the receiver of a semantics block.
// Why: the text view takes optional extra semantics, such as the heading role, as a lambda on that receiver.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsPropertyReceiver } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsPropertyReceiver

// What: `import androidx.compose.ui.draw.alpha` applies opacity to content.
// Why: an element's `opacity` property dims it and its children.
//
// In TS you'd write (pseudocode):
// ```ts
// import { alpha } from '@compose/ui';
// ```
import androidx.compose.ui.draw.alpha

// What: `import androidx.compose.ui.draw.clip` clips drawing to a shape.
// Why: a rectangle with `clip: true` cuts its children at its rounded corners.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clip } from '@compose/ui';
// ```
import androidx.compose.ui.draw.clip

// What: `import androidx.compose.ui.draw.drawBehind` defers reading a fill until the draw phase.
// Why: an animated background must not recompose the element on every frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawBehind } from '@compose/ui';
// ```
import androidx.compose.ui.draw.drawBehind

// What: `import androidx.compose.ui.graphics.Brush` is a paint: a solid colour or a gradient.
// Why: rectangle backgrounds and text colours are brushes in Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.Color` is Compose's ARGB colour.
// Why: default colours and text drawing read it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.SolidColor` is a solid brush whose colour can be read.
// Why: text colour is stored as a brush and drawn as its single colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor

// What: `import androidx.compose.ui.graphics.graphicsLayer` applies opacity in the draw phase.
// Why: an animated opacity read there recomposes nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { graphicsLayer } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.graphicsLayer

// What: `import androidx.compose.ui.geometry.CornerRadius` draws a rounded fill.
// Why: a deferred background keeps the element's corner radius.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CornerRadius } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.CornerRadius

// What: `import androidx.compose.ui.geometry.RoundRect` describes one rounded rectangle with four corner radii.
// Why: a volume track's outer ends round while its inner end stays square.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RoundRect } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.RoundRect

// What: `import androidx.compose.ui.graphics.Path` holds a shape drawn with separate corner radii.
// Why: Compose's drawRoundRect takes one radius, so different corners draw through a path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Path } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Path

// What: `import androidx.compose.ui.graphics.drawscope.DrawScope` is the receiver of drawing calls.
// Why: the shared background painter reads the current draw size and density.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { DrawScope } from '@compose/ui/graphics/drawscope';
// ```
import androidx.compose.ui.graphics.drawscope.DrawScope

// What: `import androidx.compose.ui.layout.onGloballyPositioned` reports a node's place in the window.
// Why: Slint's `absolute-position` reads the root's place for a menu that opens at a control.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onGloballyPositioned } from '@compose/ui/layout';
// ```
// What: `import androidx.compose.ui.layout.Layout`, `Measurable`, `ParentDataModifier` and `Placeable` build the root box.
// Why: the root box measures its fill-parent children again at the final box height after the content children sized it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Layout, ParentDataModifier } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.ParentDataModifier
import androidx.compose.ui.layout.Placeable
import androidx.compose.ui.layout.onGloballyPositioned
// What: `import androidx.compose.ui.layout.positionInRoot` reads the node's offset inside the activity window.
// Why: Slint's `absolute-position` is measured from the window's top left corner.
//
// In TS you'd write (pseudocode):
// ```ts
// import { positionInRoot } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.positionInRoot

// What: `import androidx.compose.ui.layout.onSizeChanged` reports the size Compose assigned to a box.
// Why: generated bindings read the size's root was given as assignedWidth and assignedHeight.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onSizeChanged } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onSizeChanged

// What: `import androidx.compose.ui.platform.LocalDensity` converts device pixels to logical dp.
// Why: onSizeChanged reports integer device pixels and Slint lengths are logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // Density comes from the composition environment.
// ```
import androidx.compose.ui.platform.LocalDensity

// What: `import androidx.compose.ui.platform.testTag` names a drawn node for UI tests and the conformance bench.
// Why: the bench compares Compose places and sizes by the written `.slint` element id.
import androidx.compose.ui.platform.testTag
// What: `import androidx.compose.ui.text.font.FontWeight` types the weight of drawn text.
// Why: Slint's `font-weight` number becomes a Compose font weight.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontWeight } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontWeight

// What: `import androidx.compose.ui.text.font.FontStyle` names upright and italic faces.
// Why: Slint's `font-italic` property selects the italic face.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontStyle

// What: `import androidx.compose.ui.text.TextStyle` carries the font's line height and text motion.
// Why: Slint's natural line height and fractional advances need settings the Material theme does not provide.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

// What: `import androidx.compose.ui.text.style.TextMotion` selects linear subpixel text advances.
// Why: Slint lays out with fractional advances, which Android's default whole-pixel hinting does not match.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMotion } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextMotion

// What: `import androidx.compose.ui.text.style.TextAlign` aligns drawn text horizontally.
// Why: Slint's `horizontal-alignment` maps onto Compose's text alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextAlign

// What: `import androidx.compose.ui.text.style.TextOverflow` cuts overflow text.
// Why: Slint's `overflow` maps onto clipping or an ellipsis.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextOverflow as ComposeTextOverflow

// What: `import androidx.compose.ui.unit.dp`, `sp` and `TextUnit` convert logical numbers to Compose units.
// Why: geometry is in dp, font sizes are in sp so system text size applies, and an unspecified line height keeps the font's own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextUnit, dp, sp } from '@compose/ui/unit';
// ```
// What: `import androidx.compose.ui.unit.Constraints` and `Density` type the root box's child constraints and parent data.
// Why: the root box measures its children twice at most, once for their content size and once filled to the final box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, Density } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What: `import androidx.compose.foundation.focusGroup` makes a non-focusable focus group target around a screen.
// Why: the group saves which child had focus so a popup without a return element can restore it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusGroup } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusGroup

// What: `import androidx.compose.runtime.CompositionLocalProvider` provides the root focus requester to popups.
// Why: a popup reads the nearest screen root's focus group from LocalSlintRootFocus.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `import androidx.compose.runtime.remember` keeps one root focus requester across recompositions.
// Why: the requester must stay attached to the root focus group for the screen's life.
//
// In TS you'd write (pseudocode):
// ```ts
// import { remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.remember

// What: `import androidx.compose.ui.focus.FocusRequester` and `focusRequester` address the root focus group.
// Why: a popup asks the root group to save and restore its previously focused child.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRequester, focusRequester } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester

// What: `@Composable fun Modifier.slintAssignedSize(state)` records the size Compose assigned to an element.
// Why: a child binding that reads a parent's width or height needs the size the layout solved for that parent.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function slintAssignedSize(state: ItemState): Modifier {
//   const density = LocalDensity.current;
//   return onSizeChanged((w, h) => { state.assignedWidth = w / density.density; state.assignedHeight = h / density.density; });
// }
// ```
@Composable
fun Modifier.slintAssignedSize(state: ItemState): Modifier {
    // The device density turns measured pixels into Slint logical pixels.
    val density = LocalDensity.current
    // Record the assigned size whenever the element is measured.
    return onSizeChanged { measured ->
        state.assignedWidth = measured.width / density.density
        state.assignedHeight = measured.height / density.density
    }
}

// What: `fun Modifier.slintTestTag(state)` attaches the element's written id as a test tag when one is present.
// Why: the conformance bench and UI tests find each drawn element by the id written in the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintTestTag(state: ItemState): Modifier { const id = state.slintTestId.value; return id === '' ? this : this.testTag(id); }
// ```
fun Modifier.slintTestTag(state: ItemState): Modifier {
    // The written element id, or empty when the element has none.
    val id = state.slintTestId.value
    // Elements without a written id add no test tag.
    if (id.isEmpty()) return this
    // Attach the id as Compose's test tag.
    return this.testTag(id)
}


// What: `slintCornerShape(state)` builds the physical rounded shape from a rectangle's four corner radii.
// Why: Slint rounds each corner on its own, so a focused group row keeps its square joint and round outer end.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintCornerShape(state: RectangleState): AbsoluteRoundedCornerShape {
//   return AbsoluteRoundedCornerShape(state.borderTopLeftRadius.value.dp, state.borderTopRightRadius.value.dp,
//     state.borderBottomRightRadius.value.dp, state.borderBottomLeftRadius.value.dp);
// }
// ```
private fun slintCornerShape(state: RectangleState): AbsoluteRoundedCornerShape =
    AbsoluteRoundedCornerShape(
        state.borderTopLeftRadius.value.dp,
        state.borderTopRightRadius.value.dp,
        state.borderBottomRightRadius.value.dp,
        state.borderBottomLeftRadius.value.dp,
    )

// What: `drawSlintBackground(state, density)` paints a rectangle's fill with its four separate corner radii.
// Why: Compose's drawRoundRect takes one radius, so different corners need a rounded rectangle path.
//
// In TS you'd write (pseudocode):
// ```ts
// function DrawScope.drawSlintBackground(state: RectangleState, density: number): void { ... }
// ```
private fun DrawScope.drawSlintBackground(state: RectangleState, density: Float) {
    // The fill brush.
    val brush = state.background.value
    // The physical radius of the four corners in logical pixels.
    val topLeft = state.borderTopLeftRadius.value
    val topRight = state.borderTopRightRadius.value
    val bottomRight = state.borderBottomRightRadius.value
    val bottomLeft = state.borderBottomLeftRadius.value
    // A gradient fill keeps the plain rectangle draw.
    if (brush !is SolidColor) {
        drawRect(brush = brush, size = size)
        return
    }
    // One shared radius keeps Compose's faster rounded rectangle draw.
    if (topLeft == topRight && topRight == bottomRight && bottomRight == bottomLeft) {
        val radius = topLeft * density
        drawRoundRect(color = brush.value, cornerRadius = CornerRadius(radius, radius), size = size)
        return
    }
    // Different corners draw as one rounded rectangle path at the drawn pixel size.
    val path = Path()
    path.addRoundRect(
        RoundRect(
            left = 0f,
            top = 0f,
            right = size.width,
            bottom = size.height,
            topLeftCornerRadius = CornerRadius(topLeft * density, topLeft * density),
            topRightCornerRadius = CornerRadius(topRight * density, topRight * density),
            bottomRightCornerRadius = CornerRadius(bottomRight * density, bottomRight * density),
            bottomLeftCornerRadius = CornerRadius(bottomLeft * density, bottomLeft * density),
        ),
    )
    drawPath(path = path, brush = brush)
}

// What: `class SlintFillParentData(fillWidth, fillHeight)` marks a child whose written size follows its parent's box.
// Why: the parent box fills such a child to its final size without taking that child's old assigned size as its own.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFillParentData implements ParentDataModifier {
//   constructor(readonly fillWidth: boolean, readonly fillHeight: boolean) {}
//   modifyParentData() { return this; }
// }
// ```
private class SlintFillParentData(
    // True when the child's width fills its parent.
    val fillWidth: Boolean,
    // True when the child's height fills its parent.
    val fillHeight: Boolean,
) : ParentDataModifier {
    // What: `modifyParentData` hands this marker to the parent box's measure pass.
    // Why: Compose parent data is the way the box reads a child's fill request during measure.
    override fun Density.modifyParentData(parentData: Any?): Any? = this@SlintFillParentData
}

// What: `Modifier.slintFillParent(fillWidth, fillHeight)` attaches the fill marker to one placed child.
// Why: a child written `width: parent.width` or `height: parent.height` fills the parent's final box.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintFillParent(fillWidth: boolean, fillHeight: boolean): Modifier {
//   return fillWidth || fillHeight ? Modifier.then(new SlintFillParentData(fillWidth, fillHeight)) : Modifier;
// }
// ```
internal fun Modifier.slintFillParent(
    fillWidth: Boolean,
    fillHeight: Boolean,
): Modifier = if (!fillWidth && !fillHeight) {
    this
} else {
    this.then(SlintFillParentData(fillWidth, fillHeight))
}

// What: `@Composable fun SlintChildrenBox(modifier, content)` sizes a component root from its children's content.
// Why: a child that fills the root is measured from its own content first, then filled to the final box;
//      a root in a lazy list thereby grows with its lines instead of pinning its first assigned height.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintChildrenBox(modifier: Modifier, content: () => void) {
//   Layout(modifier, content, (measurables, constraints) => {
//     const child = constraints.copy(minWidth = 0, minHeight = 0);
//     const natural = measurables.map((m) => m.measure(child));
//     const boxWidth = max(constraints.minWidth, maxWidth(natural)).coerceAtMost(constraints.maxWidth);
//     const boxHeight = max(constraints.minHeight, maxHeight(natural)).coerceAtMost(constraints.maxHeight);
//     const placeables = measurables.map((m, i) => fillTo(m, natural[i], i.parentData, boxWidth, boxHeight, child));
//     return layout(boxWidth, boxHeight) { placeables.forEach((p) => p.place(0, 0)); };
//   });
// }
// ```
@Composable
internal fun SlintChildrenBox(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    Layout(modifier = modifier, content = content) { measurables, constraints ->
        // Children see at least zero on each axis, as Compose's Box measures its own children.
        val childConstraints = Constraints(
            minWidth = 0,
            maxWidth = constraints.maxWidth,
            minHeight = 0,
            maxHeight = constraints.maxHeight,
        )
        // What: `natural` is each child's first measure at its own content size.
        // Why: a content child gives the box its height, while an empty fill-parent overlay reports zero height.
        val natural: List<Placeable> = measurables.map { measurable -> measurable.measure(childConstraints) }
        // Widest child at its own content size, or zero for no children.
        var widest = 0
        // Tallest child at its own content size, or zero for no children.
        var tallest = 0
        for (placeable in natural) {
            widest = maxOf(widest, placeable.width)
            tallest = maxOf(tallest, placeable.height)
        }
        // Final box width, kept inside the parent's bounds.
        val boxWidth: Int = maxOf(constraints.minWidth, widest).coerceAtMost(constraints.maxWidth)
        // Final box height, kept inside the parent's bounds.
        val boxHeight: Int = maxOf(constraints.minHeight, tallest).coerceAtMost(constraints.maxHeight)
        // One placeable per child, with fill-parent children measured again at the final box size.
        val placeables: MutableList<Placeable> = ArrayList(measurables.size)
        for (index in measurables.indices) {
            // The child's own measurable.
            val measurable: Measurable = measurables[index]
            // The child's first measure at its content size.
            val first: Placeable = natural[index]
            // The fill request this child carries, or null for an ordinary child.
            val fill = measurable.parentData as? SlintFillParentData
            // A child already at the final box size on every filled axis keeps its first measure.
            val needsFill = fill != null && (
                (fill.fillWidth && first.width != boxWidth) ||
                    (fill.fillHeight && first.height != boxHeight)
                )
            if (!needsFill) {
                placeables.add(first)
                continue
            }
            // Width bounds of this child: filled to the final box width, or its content width bounds.
            val minWidth = if (fill != null && fill.fillWidth) boxWidth else 0
            // Widest width this child may take: the final box width when filled.
            val maxWidth = if (fill != null && fill.fillWidth) boxWidth else childConstraints.maxWidth
            // Height bounds of this child: filled to the final box height, or its content height bounds.
            val minHeight = if (fill != null && fill.fillHeight) boxHeight else 0
            // Tallest height this child may take: the final box height when filled.
            val maxHeight = if (fill != null && fill.fillHeight) boxHeight else childConstraints.maxHeight
            placeables.add(measurable.measure(Constraints(minWidth, maxWidth, minHeight, maxHeight)))
        }
        layout(boxWidth, boxHeight) {
            for (placeable in placeables) {
                placeable.place(0, 0)
            }
        }
    }
}

// What: `@Composable fun SlintComponent(state, modifier, content)` wraps a component's written children.
// Why: it draws the root's background and border, tracks its assigned size and applies root semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintComponent(state, modifier, content) {
//   Box(modifier.then(sizeOrFill(state)).then(draw(state)).slintSemantics(state)) { content() }
// }
// ```
@Composable
fun SlintComponent(
    state: ItemState,
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    // Subscribe to queued changed callbacks and run them after this composition completes.
    FlushSlintChanges()
    // Current density to convert the assigned pixel size to logical dp.
    val density = LocalDensity.current
    // What: `fillsWidth` and `fillsHeight` say whether this component's written size follows its parent's box.
    // Why: filling the parent keeps the component as tall as the final box instead of pinning its old assigned height.
    val fillsWidth: Boolean = state.widthFillsParent
    // True when this component's height follows its parent's box.
    val fillsHeight: Boolean = state.heightFillsParent
    // The box's size from its caller, shared by the hidden measuring box and the drawn root.
    val sizedModifier = modifier.then(
        if (fillsWidth || fillsHeight) {
            // Fill an axis that follows the parent, keep a written length, and fill any axis the source left open.
            var sized: Modifier = Modifier
            if (fillsWidth) {
                sized = sized.fillMaxWidth()
            } else if (state.width.value > 0f) {
                sized = sized.width(state.width.value.dp)
            } else {
                sized = sized.fillMaxWidth()
            }
            if (fillsHeight) {
                sized = sized.fillMaxHeight()
            } else if (state.height.value > 0f) {
                sized = sized.height(state.height.value.dp)
            } else {
                sized = sized.fillMaxHeight()
            }
            sized
        } else if (state.width.value > 0f && state.height.value > 0f) {
            Modifier.size(state.width.value.dp, state.height.value.dp)
        } else {
            Modifier.fillMaxSize()
        },
    )
    // A hidden root draws nothing, but still records the size its caller gave it.
    // Why: a scroll bar's visible binding reads its own height, which only layout reports after measuring.
    if (!state.visible.value) {
        Box(modifier = sizedModifier.slintAssignedSize(state))
        return
    }
    // Start from the caller's modifier and size modifier.
    var base = sizedModifier
    // A rectangle root draws its drop shadow, fill, border and rounded outline.
    if (state is RectangleState) {
        // Shape from the rectangle's four physical corner radii.
        val shape = slintCornerShape(state)
        // The drop shadow draws behind the fill and border.
        base = base.slintDropShadow(state)
        // Background fill read in the draw phase so an animated fill recomposes nothing.
        base = base.drawBehind {
            drawSlintBackground(state, this.density)
        }
        // Clip children when the source asks for it.
        if (state.clip.value) {
            base = base.clip(shape)
        }
    }
    // Apply opacity in the draw phase and the root's screen-reader semantics.
    base = base.graphicsLayer { alpha = state.opacity.value }.slintSemantics(state)
    // Record the size Compose gave this call so bindings can read it.
    base = base.onSizeChanged { measured ->
        state.assignedWidth = measured.width / density.density
        state.assignedHeight = measured.height / density.density
    }
    // Record the root's place in the window only when its written code reads that place.
    if (state.tracksAbsolutePosition) {
        base = base.onGloballyPositioned { coordinates ->
            val place = coordinates.positionInRoot()
            val logicalX = place.x / density.density
            val logicalY = place.y / density.density
            state.absoluteX.set(logicalX)
            state.absoluteY.set(logicalY)
            state.absolutePosition.set(LogicalPosition(logicalX, logicalY))
        }
    }
    // Attach the element's written id as a test tag outside the semantics clear.
    base = base.slintTestTag(state)
    // Hold one focus group around the outermost screen so a popup can restore the child that had focus.
    val inheritedFocus = LocalSlintRootFocus.current
    val createdFocus = remember { FocusRequester() }
    val rootFocus = inheritedFocus ?: createdFocus
    if (inheritedFocus == null) {
        base = base.focusRequester(rootFocus).focusGroup()
    }
    // Publish the window's default family and variations for every text below this root.
    val rootDefaults = state as? SlintRootState
    // The window's written default family, or empty to keep an enclosing default.
    val defaultFamily = rootDefaults?.defaultFontFamily?.value.orEmpty()
    // The window's written default variations, or empty to keep an enclosing default.
    val defaultVariations = rootDefaults?.defaultFontVariations?.value ?: emptyList()
    // The root's focus is in reach of every popup below it.
    CompositionLocalProvider(LocalSlintRootFocus provides rootFocus) {
        ProvideSlintFontDefaults(defaultFamily, defaultVariations) {
            // Draw the root and its written children at Slint's physical top left inside the screen's motion host.
            Box(modifier = base, contentAlignment = AbsoluteAlignment.TopLeft) {
                // Slint draws a rectangle's border before its children, so a child patch in the page colour hides the border.
                if (state is RectangleState && state.borderWidth.value > 0f) {
                    Box(modifier = Modifier.matchParentSize().border(state.borderWidth.value.dp, state.borderColor.value, slintCornerShape(state)))
                }
                SlintHostAnswersHost {
                    SlintMotionHost(reducedMotion = LocalSlintContext.current.host.reducedMotion) {
                        SlintChildrenBox(modifier = Modifier.fillMaxSize()) {
                            content()
                        }
                    }
                }
            }
        }
    }
}

// What: `@Composable fun Rectangle(state, content)` draws a rectangle element around its children.
// Why: every rectangle in the tree draws through this one view.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Rectangle(state: RectangleState, content) {
//   Box(Modifier.fillMaxSize().background(...).border(...).alpha(...).slintSemantics(state)) { content() }
// }
// ```
@Composable
fun Rectangle(
    state: RectangleState,
    content: @Composable () -> Unit = { },
) {
    // A hidden rectangle draws nothing.
    if (!state.visible.value) {
        return
    }
    // Shape from the rectangle's four physical corner radii.
    val shape = slintCornerShape(state)
    // Compose the rectangle's modifiers, with the drop shadow behind the draw-phase fill.
    var base = Modifier.fillMaxSize().slintDropShadow(state).drawBehind {
        drawSlintBackground(state, this.density)
    }
    // Clip children when the source asks for it.
    if (state.clip.value) {
        base = base.clip(shape)
    }
    // Draw opacity, semantics and children.
    Box(modifier = base.graphicsLayer { alpha = state.opacity.value }.slintAssignedSize(state).slintSemantics(state).slintTestTag(state), contentAlignment = AbsoluteAlignment.TopLeft) {
        // Slint draws a rectangle's border before its children, so a child patch in the page colour hides the border.
        if (state.borderWidth.value > 0f) {
            Box(modifier = Modifier.matchParentSize().border(state.borderWidth.value.dp, state.borderColor.value, shape))
        }
        content()
    }
}

// What: `fun verticalAlignmentOf(alignment)` maps Slint's vertical text alignment to Compose's vertical alignment.
// Why: a text in a box taller than itself stands at the box's top, middle or bottom as the `.slint` file wrote.
//
// In TS you'd write (pseudocode):
// ```ts
// function verticalAlignmentOf(alignment: VerticalAlignment): Alignment.Vertical {
//   switch (alignment) {
//     case VerticalAlignment.Top: return Alignment.Top;
//     case VerticalAlignment.Center: return Alignment.CenterVertically;
//     case VerticalAlignment.Bottom: return Alignment.Bottom;
//   }
// }
// ```
internal fun verticalAlignmentOf(alignment: VerticalAlignment): Alignment.Vertical = when (alignment) {
    // Aligned to the top edge of the containing box.
    VerticalAlignment.Top -> Alignment.Top
    // Vertically centered in the containing box.
    VerticalAlignment.Center -> Alignment.CenterVertically
    // Aligned to the bottom edge of the containing box.
    VerticalAlignment.Bottom -> Alignment.Bottom
}

// What: `@Composable fun Text(state, modifier, extraSemantics)` draws a text element with its font, colour, alignment and wrap.
// Why: a text's properties come from the `.slint` file; an explicit `accessible-role: none` speaks nothing, and extra semantics adds a role such as a heading.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Text(state: TextState, modifier?: Modifier, extraSemantics?: (receiver: SemanticsPropertyReceiver) => void) {
//   MaterialText(text = state.text.value, modifier = ..., fontSize = ..., ...)
// }
// ```
@Composable
fun Text(
    state: TextState,
    // The caller's placement and size configuration.
    modifier: Modifier = Modifier,
    // Extra semantics, such as the heading role, applied inside the text's semantics node.
    extraSemantics: (SemanticsPropertyReceiver.() -> Unit)? = null,
) {
    // A hidden text draws nothing.
    if (!state.visible.value) {
        return
    }
    // Text alignment from Slint's horizontal alignment.
    val alignment = when (state.horizontalAlignment.value) {
        HorizontalAlignment.Left -> TextAlign.Left
        HorizontalAlignment.Start -> TextAlign.Start
        HorizontalAlignment.End -> TextAlign.End
        HorizontalAlignment.Center -> TextAlign.Center
        HorizontalAlignment.Right -> TextAlign.Right
    }
    // An explicit none clears the text's own semantics; authored labels replace its drawn characters once.
    val semantics = Modifier.slintTextSemantics(state, extraSemantics)
    // Use the authored colour, or Material 3's on-surface colour when none is set.
    val color = (state.color.value as? SolidColor)?.value ?: MaterialTheme.colorScheme.onSurface
    // Wrapping follows Slint's wrap mode, whose default is no-wrap.
    val wraps = state.wrap.value != TextWrap.NoWrap
    // Resolve the host family and its variation axes for this text.
    val resolvedFontFamily = rememberSlintFontFamily(state.fontFamily.value, state.fontVariations.value)
    // Keep the resolved family for the pure measuring functions.
    state.resolvedFontFamily = resolvedFontFamily
    // The inherited text style carrying the app's font and line settings.
    val inheritedStyle = LocalTextStyle.current
    // What: `style` is the measured text style when the composable installed metrics, else the inherited one.
    // Why: measurement and drawing must use one style, so the layout's height matches the drawn lines.
    val style = state.metrics?.textStyle(
        fontSize = state.fontSize.value,
        fontWeight = state.fontWeight.value,
        letterSpacing = state.letterSpacing.value,
        fontItalic = state.fontItalic.value,
        fontFamily = resolvedFontFamily,
        lineHeightFactor = state.lineHeightFactor.value,
    ) ?: inheritedStyle.copy(
        fontFamily = resolvedFontFamily ?: inheritedStyle.fontFamily,
        fontSize = state.fontSize.value.sp,
        fontWeight = FontWeight(state.fontWeight.value),
        fontStyle = if (state.fontItalic.value) FontStyle.Italic else FontStyle.Normal,
        letterSpacing = state.letterSpacing.value.sp,
        lineHeight = TextUnit.Unspecified,
        textMotion = TextMotion.Animated,
    )
    // Slint's max-lines counts wrapped lines; zero or less leaves the line count open.
    val lineLimit = if (state.maxLines.value > 0) {
        state.maxLines.value
    } else if (wraps) {
        Int.MAX_VALUE
    } else {
        1
    }
    // A limited text with elision follows Slint's wrap-then-elide rule, not Compose's mid-word ellipsis.
    if (state.maxLines.value > 0 && state.overflow.value == TextOverflow.Elide) {
        // Draw the measured layout cut where Slint cuts it, speaking the whole text.
        MaxLinesText(
            state = state,
            text = state.text.value,
            style = style.copy(textAlign = alignment),
            color = color,
            softWrap = wraps,
            maxLines = state.maxLines.value,
            modifier = modifier,
            extraSemantics = extraSemantics,
        )
        return
    }
    // A centered or end-aligned text fills its cell so the alignment acts on the whole cell.
    val fillsCell = state.horizontalAlignment.value != HorizontalAlignment.Left &&
        state.horizontalAlignment.value != HorizontalAlignment.Start
    // Draw the characters.
    MaterialText(
        text = state.text.value,
        modifier = modifier.graphicsLayer { alpha = state.opacity.value }.then(semantics).slintAssignedSize(state).slintTestTag(state)
            // Fill the cell's width when its alignment needs the room, then its height for vertical alignment.
            .then(if (fillsCell) Modifier.fillMaxWidth() else Modifier)
            .fillMaxHeight()
            .wrapContentHeight(verticalAlignmentOf(state.verticalAlignment.value)),
        color = color,
        textAlign = alignment,
        softWrap = wraps,
        maxLines = lineLimit,
        overflow = if (state.overflow.value == TextOverflow.Elide) {
            ComposeTextOverflow.Ellipsis
        } else {
            ComposeTextOverflow.Clip
        },
        style = style,
    )
}

// What: `@Composable fun Image(state)` draws a picture from the host's loader, or an empty box.
// Why: a picture's source and fit come from the `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Image(state: ImageState) { Box(Modifier) }
// ```
@Composable
fun Image(state: ImageState) {
    // A hidden picture draws nothing; this subset draws an empty box when shown.
    if (!state.visible.value) {
        return
    }
    // Placeholder box fills the picture's solved cell so its drawn and spoken bounds are Slint's.
    Box(modifier = Modifier.fillMaxSize().slintAssignedSize(state).slintSemantics(state).slintTestTag(state))
}

// What: `@Composable fun Empty(state, content)` draws nothing and holds its children.
// Why: empty placeholders keep their children in the layout.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Empty(state: EmptyState, content) { Box { content() } }
// ```
@Composable
fun Empty(
    state: EmptyState,
    content: @Composable () -> Unit,
) {
    // A hidden empty element draws no child and takes no press, focus or screen-reader place.
    if (!state.visible.value) {
        return
    }
    // An empty element has no drawing of its own but keeps its authored semantics and written test tag.
    Box(modifier = Modifier.slintAssignedSize(state).slintSemantics(state).slintTestTag(state)) {
        content()
    }
}

// What: `@Composable fun SlintPlace(x, y, width, height, widthPercent, heightPercent, content)` places one element.
// Why: Slint's x, y, width and height are physical logical pixels relative to the parent, even in right to left, and 100% fills that parent.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintPlace(x, y, width, height, widthPercent = NaN, heightPercent = NaN, content) {
//   Box(Modifier.absoluteOffset(x.dp, y.dp).then(percentAndSize(width, height, widthPercent, heightPercent))) { content() }
// }
// ```
@Composable
fun SlintPlace(
    x: Float,
    y: Float,
    width: Float,
    height: Float,
    widthPercent: Float = Float.NaN,
    heightPercent: Float = Float.NaN,
    // True when the written width follows the parent's box, so this child fills the parent's final width.
    fillWidth: Boolean = false,
    // True when the written height follows the parent's box, so this child fills the parent's final height.
    fillHeight: Boolean = false,
    content: @Composable () -> Unit,
) {
    // A written width or height is finite, including zero; NaN means the source gave that axis no length.
    // A percent binding owns its axis, so its fixed-length Prop stays out of the size.
    val fixedWidth = !width.isNaN() && widthPercent.isNaN()
    val fixedHeight = !height.isNaN() && heightPercent.isNaN()
    val sized = when {
        fixedWidth && fixedHeight -> Modifier.requiredSize(width.dp, height.dp)
        fixedWidth -> Modifier.requiredWidth(width.dp)
        fixedHeight -> Modifier.requiredHeight(height.dp)
        else -> Modifier
    }
    // Percent and fill sizing read the parent's bounded width and height directly, without unbounded wrapping.
    val percentSized = Modifier
        .then(if (!widthPercent.isNaN()) Modifier.fillMaxWidth(widthPercent / 100f) else Modifier)
        .then(if (!heightPercent.isNaN()) Modifier.fillMaxHeight(heightPercent / 100f) else Modifier)
        .then(if (fillWidth) Modifier.fillMaxWidth() else Modifier)
        .then(if (fillHeight) Modifier.fillMaxHeight() else Modifier)
        .then(sized)
    // Offset the cell at its physical top-left even when it is larger than its parent.
    // An axis without a length of its own stays bounded by the parent, as Slint fills the parent there;
    // a scrolling child would otherwise be measured with an endless height, which Compose refuses.
    Box(
        modifier = Modifier
            .absoluteOffset(x.dp, y.dp)
            .wrapContentWidth(AbsoluteAlignment.Left, unbounded = fixedWidth)
            .wrapContentHeight(Alignment.Top, unbounded = fixedHeight)
            .then(percentSized)
            .slintFillParent(fillWidth, fillHeight),
    ) {
        content()
    }
}

// What: `fun textOf(value)` turns a value into text for a Slint string cast or concatenation.
// Why: Slint's casts and `+` with text print numbers without a trailing `.0`.
//
// In TS you'd write (pseudocode):
// ```ts
// function textOf(value: unknown): string { return typeof value === 'number' ? numberText(value) : String(value); }
// ```
fun textOf(value: Any?): String = when (value) {
    // A Float prints through the shared number formatter.
    is Float -> numberText(value)
    // An Int prints plainly.
    is Int -> value.toString()
    // Everything else uses Kotlin's string conversion.
    else -> value.toString()
}

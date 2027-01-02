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
// import { Box, fillMaxSize, height, size, width } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `BoxWithConstraints` gives its content the incoming constraints before the content composes.
// Why: a component root records the size its parent's bounded constraints already gave it before its first measure.
//
// In TS you'd write (pseudocode):
// ```ts
// import { BoxWithConstraints } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentHeight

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
import androidx.compose.ui.layout.onGloballyPositioned

// What: `import androidx.compose.ui.layout.layout` measures and places one element with code of our own.
// Why: a placed element reads its place and size while it is measured.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui';
// ```
import androidx.compose.ui.layout.layout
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

// What: `import androidx.compose.runtime.snapshots.Snapshot` is one consistent view of the observable values.
// Why: whether a component knows its size is asked once, and asking must not compose it again when the size changes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Snapshot } from '@compose/runtime';
// ```
import androidx.compose.runtime.snapshots.Snapshot
// What: `import androidx.compose.runtime.compositionLocalOf` makes the root BoxScope visible to placed overlays.
// Why: a full-parent overlay calls the scope's matchParentSize so it takes the root's final box size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from '@compose/runtime';
// ```
import androidx.compose.runtime.compositionLocalOf
// What: `import androidx.compose.foundation.layout.BoxScope` types the root box scope supplied to placed children.
// Why: matchParentSize is a member of BoxScope and fills the final box of the Compose Box around it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { BoxScope } from '@compose/foundation-layout';
// ```
import androidx.compose.foundation.layout.BoxScope

// What: `import androidx.compose.ui.focus.FocusRequester` and `focusRequester` address the root focus group.
// Why: a popup asks the root group to save and restore its previously focused child.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRequester, focusRequester } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester

// What: `import kotlin.math.roundToInt` rounds to the nearest whole number.
// Why: a share of the parent's room has to be whole device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.round(value);
// ```
import kotlin.math.roundToInt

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

// What: `LocalSlintBoxScope` carries the root BoxScope to placed children so a full-parent overlay can fill that box.
// Why: a component root without a written size sizes from its content children, and its overlays must take that box.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintBoxScope = createContext<BoxScope | null>(null);
// ```
val LocalSlintBoxScope = compositionLocalOf<BoxScope?> { null }

// What: `fun slintRectangleShows(state)` says whether a rectangle's own fill, border, shadow or opacity can paint.
// Why: a component whose whole drawing is one transparent rectangle composes nothing while it shows nothing, so a row's
// hover layer costs nothing at rest and still paints while its fade runs.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintRectangleShows(state: RectangleState): boolean {
//   if (state.opacity.value <= 0) return false;
//   const background = state.background.value;
//   if (!(background instanceof SolidColor) || background.value.alpha > 0) return true;
//   if (state.borderWidth.value > 0) {
//     const border = state.borderColor.value;
//     if (!(border instanceof SolidColor) || border.value.alpha > 0) return true;
//   }
//   return state.dropShadowColor.value.alpha > 0;
// }
// ```
fun slintRectangleShows(state: RectangleState): Boolean {
    // A fully transparent element paints nothing at all.
    if (state.opacity.value <= 0f) return false
    // A gradient brush or a fill with any alpha paints.
    val background = state.background.value
    if (background !is SolidColor || background.value.alpha > 0f) return true
    // A border paints only when it has a width and a visible colour.
    if (state.borderWidth.value > 0f) {
        val border = state.borderColor.value
        if (border !is SolidColor || border.value.alpha > 0f) return true
    }
    // A drop shadow with any alpha paints behind the fill.
    return state.dropShadowColor.value.alpha > 0f
}

// What: `@Composable fun SlintShownComponent(state, drawsItselfOnly, content)` calls a drawing-only component's view
// only while it shows something.
// Why: a ring without focus and a hover layer at rest draw nothing, so composing them for every row cost a composition
// each; the reads stay in this composable scope, so a fade recomposes only this guard and the layer it shows.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintShownComponent(state: ItemState, drawsItselfOnly: boolean, content: () => void) {
//   if (!state.visible.value) return;
//   if (drawsItselfOnly && state instanceof RectangleState && !slintRectangleShows(state)) return;
//   content();
// }
// ```
@Composable
fun SlintShownComponent(
    state: ItemState,
    // True when the component has no written child, so its own rectangle is all it draws.
    drawsItselfOnly: Boolean,
    content: @Composable () -> Unit,
) {
    // A hidden component draws nothing, takes no presses and has no screen-reader place.
    if (!state.visible.value) return
    // A transparent component with no children draws nothing either, while an animated fill keeps it composed until it fades out.
    if (drawsItselfOnly && state is RectangleState && !slintRectangleShows(state)) return
    content()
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
    // The written children, or null for a component that has none and only draws itself.
    content: (@Composable () -> Unit)? = null,
) {
    // Count this component's composition while a test measures a scroll step.
    SlintMeasurement.recordComposition(state)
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
    // What: `state.width.value` and `state.height.value` are the written lengths of a component root.
    // Why: a root whose source or caller wrote a length knows that size before Compose measures it,
    // so a binding that reads the root's size during composition gets a number instead of NaN.
    // The offer counts only until the size is measured, so it is read without observation: a component whose size comes
    // with its parent's, as a shade in a list row, would otherwise be composed a second time when that size is known.
    Snapshot.withoutReadObservation {
        if (state.width.value > 0f) state.offerWidth(state.width.value)
        if (state.height.value > 0f) state.offerHeight(state.height.value)
    }
    // A hidden root draws nothing, but still records the size its caller gave it.
    // Why: a scroll bar's visible binding reads its own height, which only layout reports after measuring.
    if (!state.visible.value) {
        Box(modifier = sizedModifier.slintAssignedSize(state))
        return
    }
    // Start from the caller's modifier, size modifier and draw-phase opacity layer.
    var base = sizedModifier.slintOpacity(state)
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
    // Apply the root's screen-reader semantics outside the drawn content.
    base = base.slintSemantics(state)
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
    // What: `sizeIsKnown` says whether both lengths were numbers when this component was first composed.
    // Why: only a component that does not know its size has to wait for its parent's bounds before its children compose,
    // and composing inside measuring costs a composition of its own. A row of a list holds several small components
    // whose lengths are written, and each of them paid for it every time a row came into view.
    // The answer is kept: changing the container later would build the children anew.
    // Without children nothing waits for the size: what the component draws itself reads it in the draw phase.
    val sizeIsKnown: Boolean = remember(state) {
        content == null || Snapshot.withoutReadObservation { state.width.value > 0f && state.height.value > 0f }
    }
    // The border and the written children, inside whichever container this component has.
    val inside: @Composable BoxScope.() -> Unit = {
        // Slint draws a rectangle's border before its children, so a child patch in the page colour hides the border.
        if (state is RectangleState && state.borderWidth.value > 0f) {
            Box(modifier = Modifier.matchParentSize().border(state.borderWidth.value.dp, state.borderColor.value, slintCornerShape(state)))
        }
        if (content != null) {
            // The BoxScope its content children see, so a full-parent overlay fills this Box's final size.
            val boxScope: BoxScope = this
            CompositionLocalProvider(LocalSlintBoxScope provides boxScope) {
                SlintHostAnswersHost {
                    SlintMotionHost(reducedMotion = LocalSlintContext.current.host.reducedMotion) {
                        content()
                    }
                }
            }
        }
    }
    // The root's drawn body, shared by a screen root and a nested component.
    val body: @Composable () -> Unit = {
        ProvideSlintFontDefaults(defaultFamily, defaultVariations) {
            // Draw the root and its written children at Slint's physical top left inside the screen's motion host.
            if (sizeIsKnown) {
                Box(modifier = base, contentAlignment = AbsoluteAlignment.TopLeft, content = inside)
            } else {
                BoxWithConstraints(modifier = base, contentAlignment = AbsoluteAlignment.TopLeft) {
                    // Count this composition inside measuring while a test measures a scroll step.
                    SlintMeasurement.recordCompositionInsideMeasuring()
                    // What: `constraints` are the bounds the parent offers this root before its children compose.
                    // Why: when the parent bounds the root, that offered box is the size the root takes,
                    // so its children see a number for the root's width and height on the first drawing.
                    if (constraints.hasBoundedWidth) state.offerWidth(constraints.maxWidth / density.density)
                    if (constraints.hasBoundedHeight) state.offerHeight(constraints.maxHeight / density.density)
                    inside()
                }
            }
        }
    }
    // The root's focus is in reach of every popup below it; a nested component reuses the outer one.
    if (inheritedFocus == null) {
        // Count the local this screen provides while an opening is measured.
        SlintMeasurement.recordCompositionLocals(1)
        CompositionLocalProvider(LocalSlintRootFocus provides rootFocus, content = body)
    } else {
        body()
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
    // Compose the rectangle's modifiers, with opacity outside the drop shadow, fill and border.
    var base = Modifier.fillMaxSize().slintOpacity(state).slintDropShadow(state).drawBehind {
        drawSlintBackground(state, this.density)
    }
    // Clip children when the source asks for it.
    if (state.clip.value) {
        base = base.clip(shape)
    }
    // Draw semantics and children.
    Box(modifier = base.slintAssignedSize(state).slintSemantics(state).slintTestTag(state), contentAlignment = AbsoluteAlignment.TopLeft) {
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

// What: `fun slintTextAlign(alignment)` maps Slint's horizontal text alignment to Compose's line alignment.
// Why: drawn text and a cached max-lines layout must place lines with the same alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintTextAlign(alignment: HorizontalAlignment): TextAlign { ... }
// ```
internal fun slintTextAlign(alignment: HorizontalAlignment): TextAlign = when (alignment) {
    // Aligned to the left edge.
    HorizontalAlignment.Left -> TextAlign.Left
    // Aligned to the reading direction's start edge.
    HorizontalAlignment.Start -> TextAlign.Start
    // Aligned to the reading direction's end edge.
    HorizontalAlignment.End -> TextAlign.End
    // Centered in the cell.
    HorizontalAlignment.Center -> TextAlign.Center
    // Aligned to the right edge.
    HorizontalAlignment.Right -> TextAlign.Right
}

// What: `@Composable fun rememberTextMetricsFor(state)` returns the measuring tool for a part and everything below it.
// Why: a window asks before its own default font holds for what is inside it. Asking with that font already gives it the
//      same tool as its pages, so no text changes tools when its page is composed.
//
// In TS you'd write (pseudocode):
// ```ts
// const rememberTextMetricsFor = (state: ItemState) => rememberSlintTextMetrics(undefined, state.defaultFontFamily, state.defaultFontVariations);
// ```
@Composable
fun rememberTextMetricsFor(state: ItemState): SlintTextMetrics {
    // The root of a component, which may be a window with a default font of its own.
    val root = state as? SlintRootState
    return rememberSlintTextMetrics(
        windowFamily = root?.defaultFontFamily?.value.orEmpty(),
        windowVariations = root?.defaultFontVariations?.value ?: emptyList(),
    )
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
    // Count this text's composition while a test measures a step, as the component roots do.
    SlintMeasurement.recordComposition(state)
    // A hidden text draws nothing.
    if (!state.visible.value) {
        return
    }
    // Text alignment from Slint's horizontal alignment.
    val alignment = slintTextAlign(state.horizontalAlignment.value)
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
        modifier = modifier.slintOpacity(state).then(semantics).slintAssignedSize(state).slintTestTag(state)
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
    Box(modifier = Modifier.fillMaxSize().slintOpacity(state).slintAssignedSize(state).slintSemantics(state).slintTestTag(state))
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
    // An empty element has no drawing of its own but keeps its authored opacity, semantics and written test tag.
    Box(modifier = Modifier.slintOpacity(state).slintAssignedSize(state).slintSemantics(state).slintTestTag(state)) {
        content()
    }
}

// What: `data class SlintPlaceBounds` takes the written place and size of one element, in logical pixels and percent. `data`
// makes two of them equal when every length is, which tells a layout that reads them twice whether anything changed.
// Why: the layout that places the element reads all of them in one go, and a block that fills this object needs no list of
// arguments. `NaN` stands for "the source gave this axis no length".
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintPlaceBounds { x = 0; y = 0; width = NaN; height = NaN; widthPercent = NaN; heightPercent = NaN; }
// ```
data class SlintPlaceBounds(
    // Distance from the parent's left edge.
    var x: Float = 0f,

    // Distance from the parent's top edge.
    var y: Float = 0f,

    // Written width.
    var width: Float = Float.NaN,

    // Written height.
    var height: Float = Float.NaN,

    // Written width as a share of the parent's.
    var widthPercent: Float = Float.NaN,

    // Written height as a share of the parent's.
    var heightPercent: Float = Float.NaN,
)

// What: `private class SlintAxisOffer(least, most)` is the range of one axis, in device pixels, that an element may take.
// Why: both axes follow the same rules, so one function answers for each.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintAxisOffer = { least: number; most: number };
// ```
private class SlintAxisOffer(
    // Smallest length allowed.
    val least: Int,
    // Largest length allowed, or `Constraints.Infinity`.
    val most: Int,
)

// What: `private fun Density.slintAxisOffer(length, percent, fills, room)` says how long an element may be on one axis.
// Why: a written length holds even when it is larger than the parent, a percentage and a filled axis take their part of the
// parent's room, and an axis without a length of its own stays inside the parent: a scrolling child would otherwise be
// measured with an endless length, which Compose refuses. A length read before the first measure is not a number.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintAxisOffer(length: number, percent: number, fills: boolean, room: number): SlintAxisOffer { ... }
// ```
private fun Density.slintAxisOffer(
    // Written length in logical pixels.
    length: Float,
    // Written share of the parent in percent.
    percent: Float,
    // Whether the axis follows the parent's box.
    fills: Boolean,
    // The parent's room in device pixels, or `Constraints.Infinity`.
    room: Int,
): SlintAxisOffer {
    if (length.isFinite() && percent.isNaN()) {
        val written = length.dp.roundToPx().coerceAtLeast(0)
        return SlintAxisOffer(least = written, most = written)
    }
    if (room == Constraints.Infinity) return SlintAxisOffer(least = 0, most = room)
    if (!percent.isNaN()) {
        val share = (room * (percent / FULL_PERCENT)).roundToInt().coerceIn(0, room)
        return SlintAxisOffer(least = share, most = share)
    }
    return SlintAxisOffer(least = if (fills) room else 0, most = room)
}

// The percentage that stands for the whole parent.
private const val FULL_PERCENT: Float = 100f

// What: `@Composable fun SlintPlace(bounds, fillWidth, fillHeight, matchParent, content)` places one element. `bounds` is a
// block with a `SlintPlaceBounds` as its `this`, and the layout runs it while it measures.
// Why: Slint's x, y, width and height are logical pixels from the parent's left and top edge, even in right-to-left reading.
// Read while composing, each of them walked the whole chain of properties it is bound to, and a changed size composed the
// element again. On a tablet that was most of the second it took to open Settings.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintPlace(bounds: (this: SlintPlaceBounds) => void, { fillWidth, fillHeight, matchParent }, content) {
//   Box(Modifier.layout((child, room) => { const b = readAll(bounds); return place(child.measure(offer(b, room)), b.x, b.y); })) { content() }
// }
// ```
@Composable
fun SlintPlace(
    // Writes the place and size of the element into its `this`.
    bounds: SlintPlaceBounds.() -> Unit,
    // True when the written width follows the parent's box, so this child fills the parent's final width.
    fillWidth: Boolean = false,
    // True when the written height follows the parent's box, so this child fills the parent's final height.
    fillHeight: Boolean = false,
    // True when this full-parent child has no content of its own, so it takes the parent Box's final size.
    matchParent: Boolean = false,
    content: @Composable () -> Unit,
) {
    // What: `parentScope` is the root BoxScope an overlay child can call matchParentSize on.
    // Why: a full-parent child without content takes the parent Box's final height after content children size it.
    val parentScope = if (matchParent) LocalSlintBoxScope.current else null
    // What: `matchParentSized` keeps an overlay at the parent Box's final size, or empty outside a component root.
    // Why: Compose's Box measures matchParentSize children after the content children give the box its height.
    val matchParentSized: Modifier = if (parentScope != null) {
        with(parentScope) { Modifier.matchParentSize() }
    } else {
        Modifier
    }
    Box(
        modifier = matchParentSized.layout { measurable, constraints ->
            // Read again when measuring changed something the place rests on.
            readSizesThenMeasure(read = { SlintPlaceBounds().apply(bounds) }) { read ->
                val across = slintAxisOffer(read.width, read.widthPercent, fillWidth, constraints.maxWidth)
                val down = slintAxisOffer(read.height, read.heightPercent, fillHeight, constraints.maxHeight)
                val placeable = measurable.measure(
                    Constraints(minWidth = across.least, maxWidth = across.most, minHeight = down.least, maxHeight = down.most),
                )
                // The parent sees no more than the room it gave, also when the element is larger.
                layout(
                    width = placeable.width.coerceIn(constraints.minWidth, constraints.maxWidth),
                    height = placeable.height.coerceIn(constraints.minHeight, constraints.maxHeight),
                ) {
                    // A place worked out from a size nobody has assigned yet is not a number.
                    placeable.place(
                        x = if (read.x.isFinite()) read.x.dp.roundToPx() else 0,
                        y = if (read.y.isFinite()) read.y.dp.roundToPx() else 0,
                    )
                }
            }
        },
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

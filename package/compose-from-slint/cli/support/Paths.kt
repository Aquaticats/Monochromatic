package screensonce.runtime

// What: Slint's Path state and view over the Compose path support.
// Why: generated screens keep width, height, fill, stroke, viewbox and path commands on the Path state and draw
// them through one support composable.
//
// In TS you'd write (pseudocode):
// ```ts
// class PathState extends ItemState { ... }
// @Composable function Path(state: PathState, modifier?: Modifier) { ... }
// ```

// What: `import androidx.compose.foundation.layout.Box`, `fillMaxSize` and `size` give the Path its Compose box.
// Why: the Box carries size, opacity, semantics and the assigned-size callback while the Canvas draws inside it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, size } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.size
// What: `import androidx.compose.runtime.Composable` marks the Path view composable.
// Why: generated screens call Path from their composables.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `import androidx.compose.runtime.Stable` marks PathState stable for Compose skipping.
// Why: a Path whose state did not change must skip recomposition when its parent recomposes for another child.
//
// In TS you'd write (pseudocode):
// ```ts
// // @Stable decorator on the state class
// ```
import androidx.compose.runtime.Stable
// What: `import androidx.compose.ui.Modifier` carries the caller's placement and size configuration.
// Why: a Path child sits inside a SlintPlace or layout cell configured by its parent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `import androidx.compose.ui.draw.alpha` applies the Path's opacity to its drawing.
// Why: Slint's opacity dims the path and its stroke as one content layer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { alpha } from '@compose/ui/draw';
// ```
import androidx.compose.ui.draw.alpha
// What: `import androidx.compose.ui.graphics.Brush`, `Color` and `SolidColor` type the fill and stroke properties.
// Why: the default fill and stroke are transparent brushes until a binding sets a colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Brush, Color, SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
// What: `import androidx.compose.ui.layout.onSizeChanged` reports the size Compose gave this Path.
// Why: generated bindings read assignedWidth and assignedHeight when a Path's own size is dynamic.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onSizeChanged } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.onSizeChanged
// What: `import androidx.compose.ui.platform.LocalDensity` converts the measured device pixels to logical pixels.
// Why: Slint's assigned widths and heights are logical pixels while onSizeChanged reports device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// // Density comes from the composition environment.
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `import androidx.compose.ui.unit.dp` turns the Path's logical width and height into Compose sizes.
// Why: a Path with a fixed width or height sizes its box in dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp

// What: `open class PathState : ItemState()` holds one Path element's written properties.
// Why: generated bindings write commands, elements, fill, stroke, viewbox and line settings onto this state.
//
// In TS you'd write (pseudocode):
// ```ts
// class PathState extends ItemState { commands = new Prop(''); elements = new Prop([]); ... }
// ```
@Stable
open class PathState : ItemState() {
    // The SVG commands string, or empty when child command elements are used.
    val commands = Prop("")
    // The MoveTo, LineTo, ArcTo, CubicTo and Close children.
    val elements = Prop<List<SlintPathCommand>>(emptyList())
    // The brush filling the path.
    val fill = Prop<Brush>(SolidColor(Color.Transparent))
    // The winding rule of the fill.
    val fillRule = Prop(FillRule.Nonzero)
    // The brush drawing the outline.
    val stroke = Prop<Brush>(SolidColor(Color.Transparent))
    // The outline width in logical pixels.
    val strokeWidth = Prop(0f)
    // The cap shape at the stroke's ends.
    val strokeLineCap = Prop(LineCap.Butt)
    // The join shape at the stroke's corners.
    val strokeLineJoin = Prop(LineJoin.Miter)
    // The viewbox's left coordinate in path units.
    val viewboxX = Prop(0f)
    // The viewbox's top coordinate in path units.
    val viewboxY = Prop(0f)
    // The viewbox's width in path units; zero uses the path bounds.
    val viewboxWidth = Prop(0f)
    // The viewbox's height in path units; zero uses the path bounds.
    val viewboxHeight = Prop(0f)
}

// What: `@Composable fun Path(state, modifier)` draws one Slint Path element with its box, opacity and semantics.
// Why: generated screens call Path(state) for every written Path, including a component that inherits Path.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function Path(state: PathState, modifier: Modifier = Modifier) {
//   if (!state.visible.value) return;
//   Box(modifier.then(sizeOrFill).alpha(opacity).slintSemantics(state).slintTestTag(state)) {
//     SlintPath(Modifier.fillMaxSize(), commands = state.commands.value, ...);
//   }
// }
// ```
@Composable
fun Path(
    // The Path element's state with its bindings.
    state: PathState,
    // The caller's placement and size configuration.
    modifier: Modifier = Modifier,
) {
    // A hidden Path draws nothing, takes no touch and speaks nothing.
    if (!state.visible.value) {
        return
    }
    // The current density converts the assigned device size to logical pixels.
    val density = LocalDensity.current
    // Start from the caller's modifier and give the box the written size or fill the parent.
    var base = modifier.then(
        if (state.width.value > 0f && state.height.value > 0f) {
            Modifier.size(state.width.value.dp, state.height.value.dp)
        } else {
            Modifier.fillMaxSize()
        },
    )
    // Apply opacity, screen-reader semantics, the written test tag and the assigned-size callback.
    base = base
        .alpha(state.opacity.value)
        .slintSemantics(state)
        .slintTestTag(state)
        .onSizeChanged { measured ->
            state.assignedWidth = measured.width / density.density
            state.assignedHeight = measured.height / density.density
        }
    // The Canvas draws the path inside the box that carries the semantics and size.
    Box(modifier = base) {
        SlintPath(
            modifier = Modifier.fillMaxSize(),
            commands = state.commands.value,
            elements = state.elements.value,
            fill = state.fill.value,
            fillRule = state.fillRule.value,
            stroke = state.stroke.value,
            strokeWidth = state.strokeWidth.value,
            strokeLineCap = state.strokeLineCap.value,
            strokeLineJoin = state.strokeLineJoin.value,
            viewboxX = state.viewboxX.value,
            viewboxY = state.viewboxY.value,
            viewboxWidth = state.viewboxWidth.value,
            viewboxHeight = state.viewboxHeight.value,
        )
    }
}

package screensonce.runtime

// What: Slint's Path element as one Compose Canvas: its command list, fill rule, stroke and viewbox scaling.
// Why: generated screens draw every icon and outline through this support view, and matching Slint needs its
// viewbox fit and its unscaled stroke width.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintPath(commands, elements, fill, fillRule, stroke, ...): void
// ```

// What: `import androidx.compose.foundation.Canvas` is the Compose node that draws one path in its own bounds.
// Why: a Path draws geometry, not a background box, so Canvas is the smallest node that draws it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Canvas } from '@compose/foundation';
// ```
import androidx.compose.foundation.Canvas
// What: `import androidx.compose.runtime.Composable` and `remember` keep one built path across redraws.
// Why: the native path must be built once per commands change, not at every frame or resize.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
// What: `import androidx.compose.ui.Modifier` configures the Canvas bounds and tag.
// Why: a Path sits in a cell, a place or as a component root through the caller's modifier.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `import androidx.compose.ui.geometry.Offset` and `Rect` carry path bounds and the scale pivot.
// Why: the bounds give the implicit viewbox, and scaling around the origin maps path coordinates to the element.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset, Rect } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
// What: `import androidx.compose.ui.graphics.Brush`, `Color`, `SolidColor`, `Path`, `PathFillType` type the path paint.
// Why: fill and stroke may be any brush and the fill rule selects nonzero or even-odd winding.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Brush, Color, SolidColor, Path, PathFillType } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathFillType
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.graphicsLayer
// What: `import androidx.compose.ui.graphics.StrokeCap` and `StrokeJoin` map Slint's line ends and joins.
// Why: a stroked path must use the authored cap and join, not Compose's default.
//
// In TS you'd write (pseudocode):
// ```ts
// import { StrokeCap, StrokeJoin } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
// What: `import androidx.compose.ui.graphics.drawscope.Fill`, `Stroke` and `withTransform` set paint style and viewbox fit.
// Why: the path is filled, stroked with an unscaled logical width, and placed through one canvas transform.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Fill, Stroke, withTransform } from '@compose/ui/graphics/drawscope';
// ```
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.withTransform
// What: `import androidx.compose.ui.unit.dp` converts Slint's logical stroke width to device pixels.
// Why: Slint lengths are logical pixels while the Canvas draws in device pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `import kotlin.math.max` and `min` clamp the viewbox fit box and pick the fitting scale.
// Why: a stroke wider than the element must not make the fit box negative, and contain picks the smaller scale.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.max, Math.min
// ```
import kotlin.math.max
import kotlin.math.min

// What: `enum class FillRule` is Slint's Path fill rule with its nonzero and even-odd variants.
// Why: generated paths bind `fill-rule` to this enum and Compose's PathFillType is chosen from it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum FillRule { Nonzero, Evenodd }
// ```
enum class FillRule {
    // The default nonzero winding rule.
    Nonzero,
    // The even-odd rule that leaves nested contours hollow.
    Evenodd,
}

// What: `enum class LineCap` is Slint's stroke-line-cap with butt, round and square ends.
// Why: generated paths bind `stroke-line-cap` to this enum and Compose's StrokeCap is chosen from it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum LineCap { Butt, Round, Square }
// ```
enum class LineCap {
    // A flat end at the path's endpoint.
    Butt,
    // A semicircular end beyond the endpoint.
    Round,
    // A square end beyond the endpoint.
    Square,
}

// What: `enum class LineJoin` is Slint's stroke-line-join with miter, round and bevel corners.
// Why: generated paths bind `stroke-line-join` to this enum and Compose's StrokeJoin is chosen from it.
//
// In TS you'd write (pseudocode):
// ```ts
// enum LineJoin { Miter, Round, Bevel }
// ```
enum class LineJoin {
    // A sharp corner clipped by the miter limit.
    Miter,
    // A rounded corner.
    Round,
    // A flattened corner.
    Bevel,
}

// What: `sealed interface SlintPathCommand` is one child command of a Path written as `.slint` markup.
// Why: generated Path elements collect their MoveTo, LineTo, ArcTo, CubicTo and Close children into one list.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintPathCommand = PathMoveTo | PathLineTo | PathArcTo | PathCubicTo | PathClose;
// ```
sealed interface SlintPathCommand

// What: `data class PathMoveTo` moves the current point to (x, y) and starts a new sub-path.
// Why: MoveTo is the first command of every authored path contour.
//
// In TS you'd write (pseudocode):
// ```ts
// type PathMoveTo = { kind: 'moveTo'; x: number; y: number };
// ```
data class PathMoveTo(
    // Target x in path coordinates.
    val x: Float = 0f,
    // Target y in path coordinates.
    val y: Float = 0f,
) : SlintPathCommand

// What: `data class PathLineTo` draws a straight line to (x, y).
// Why: LineTo is the straight segment command between corners.
//
// In TS you'd write (pseudocode):
// ```ts
// type PathLineTo = { kind: 'lineTo'; x: number; y: number };
// ```
data class PathLineTo(
    // Target x in path coordinates.
    val x: Float = 0f,
    // Target y in path coordinates.
    val y: Float = 0f,
) : SlintPathCommand

// What: `data class PathArcTo` draws an arc from the current point to (x, y) with ellipse radii and flags.
// Why: ArcTo draws the rounded segment corners of the player's deck outline.
//
// In TS you'd write (pseudocode):
// ```ts
// type PathArcTo = { kind: 'arcTo'; x: number; y: number; radiusX: number; radiusY: number; sweep: boolean; largeArc: boolean; xRotation: number };
// ```
data class PathArcTo(
    // Target x in path coordinates.
    val x: Float = 0f,
    // Target y in path coordinates.
    val y: Float = 0f,
    // Ellipse x radius.
    val radiusX: Float = 0f,
    // Ellipse y radius.
    val radiusY: Float = 0f,
    // Whether the arc turns clockwise in screen coordinates.
    val sweep: Boolean = false,
    // Whether the arc takes the longer way around the ellipse.
    val largeArc: Boolean = false,
    // Rotation of the ellipse in degrees.
    val xRotation: Float = 0f,
) : SlintPathCommand

// What: `data class PathCubicTo` draws a cubic Bézier from the current point through two control points.
// Why: CubicTo carries authored smooth curves such as the deck outline's corner curve.
//
// In TS you'd write (pseudocode):
// ```ts
// type PathCubicTo = { kind: 'cubicTo'; x: number; y: number; control1X: number; control1Y: number; control2X: number; control2Y: number };
// ```
data class PathCubicTo(
    // Target x in path coordinates.
    val x: Float = 0f,
    // Target y in path coordinates.
    val y: Float = 0f,
    // First control point x.
    val control1X: Float = 0f,
    // First control point y.
    val control1Y: Float = 0f,
    // Second control point x.
    val control2X: Float = 0f,
    // Second control point y.
    val control2Y: Float = 0f,
) : SlintPathCommand

// What: `class PathClose` closes the current sub-path with a line back to its start.
// Why: Close ends the deck outline and menu glyph contours; it has no coordinates.
//
// In TS you'd write (pseudocode):
// ```ts
// class PathClose { equals(_: unknown) { return _ instanceof PathClose; } }
// ```
class PathClose : SlintPathCommand {
    // What: `equals(other)` treats every PathClose as the same command.
    // Why: a remembered Path keys on the command list and must not rebuild for a fresh empty Close.
    override fun equals(other: Any?): Boolean = other is PathClose

    // What: `hashCode()` is one constant because PathClose has no fields.
    // Why: equality and hashing must agree for the remembered command list key.
    override fun hashCode(): Int = 1
}

// What: `internal data class SlintPathGeometry` holds the built path and its bounds.
// Why: both are built once from commands and reused while the element only redraws or scales.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintPathGeometry = { path: Path; bounds: Rect };
// ```
internal data class SlintPathGeometry(
    // The native path built from the commands or child elements.
    val path: Path,
    // The path's own bounding rectangle before the viewbox or element transform.
    val bounds: Rect,
)

// What: `isTransparentBrush` says whether a brush draws no pixels at all.
// Why: the default transparent fill and stroke should not pay for a draw call that paints nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// function isTransparentBrush(brush: Brush): boolean { return brush instanceof SolidColor && brush.value.alpha === 0; }
// ```
private fun isTransparentBrush(brush: Brush): Boolean {
    if (brush is SolidColor) {
        return brush.value.alpha <= 0f
    }
    return false
}

// What: `SlintPath` draws one path with Slint's viewbox contain fit, stroke width in logical pixels and brushes.
// Why: generated screens call this view for every Path and draw the same shape, strokes and fill rule as Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function SlintPath(modifier, commands, elements, fill, fillRule, stroke, strokeWidth, cap, join, viewboxX, ...)
// ```
@Composable
fun SlintPath(
    // The bounds and caller configuration of the Canvas.
    modifier: Modifier = Modifier,
    // The SVG command text written on the Path, or empty when child elements are used.
    commands: String = "",
    // The MoveTo, LineTo, ArcTo, CubicTo and Close children, or empty when commands text is used.
    elements: List<SlintPathCommand> = emptyList(),
    // The brush filling the shape.
    fill: Brush = SolidColor(Color.Transparent),
    // The winding rule deciding the inside of the shape.
    fillRule: FillRule = FillRule.Nonzero,
    // The brush drawing the outline.
    stroke: Brush = SolidColor(Color.Transparent),
    // The outline width in logical pixels, unscaled by the viewbox fit.
    strokeWidth: Float = 0f,
    // The shape of the stroke's two ends.
    strokeLineCap: LineCap = LineCap.Butt,
    // The shape of the stroke's joins.
    strokeLineJoin: LineJoin = LineJoin.Miter,
    // The viewbox's left coordinate in path coordinates.
    viewboxX: Float = 0f,
    // The viewbox's top coordinate in path coordinates.
    viewboxY: Float = 0f,
    // The viewbox's width; zero or less uses the path's own bounds.
    viewboxWidth: Float = 0f,
    // The viewbox's height; zero or less uses the path's own bounds.
    viewboxHeight: Float = 0f,
    // A test hook called each time the path geometry is built.
    onGeometryBuilt: (() -> Unit)? = null,
) {
    // What: `geometry` remembers one built path for one commands string or element list and viewbox.
    // Why: scaling, fill changes and redraws reuse it, so only geometry or viewbox changes pay for parsing.
    val geometry = remember(commands, elements, viewboxX, viewboxY, viewboxWidth, viewboxHeight) {
        onGeometryBuilt?.invoke()
        buildSlintPathGeometry(
            commands = commands,
            elements = elements,
            viewboxX = viewboxX,
            viewboxY = viewboxY,
            viewboxWidth = viewboxWidth,
            viewboxHeight = viewboxHeight,
        )
    }
    // What: `staysInside` says whether the whole drawing lies inside the element's box.
    // Why: only then may it be kept as a picture, because a picture of the box cuts off what reaches outside.
    // Without a viewbox the path's own bounds are fitted into the box, so nothing can reach outside.
    val staysInside: Boolean = viewboxWidth <= 0f || viewboxHeight <= 0f || (
        geometry.bounds.left >= viewboxX && geometry.bounds.top >= viewboxY &&
            geometry.bounds.right <= viewboxX + viewboxWidth && geometry.bounds.bottom <= viewboxY + viewboxHeight
        )
    // What: `CompositingStrategy.Offscreen` lets the graphics chip keep the drawn path as a picture until it changes.
    // Why: a free form is worked out pixel by pixel, and without this the chip did so again for every icon and every
    // outline in each frame in which anything in the window moved, such as a list that scrolls beside them.
    val kept: Modifier = if (staysInside) {
        Modifier.graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }
    } else {
        Modifier
    }
    Canvas(modifier.then(kept)) {
        // The path's own bounds are the fallback viewbox.
        val bounds = geometry.bounds
        // Whether the source gave both viewbox dimensions; a zero or negative one ignores the viewbox.
        val hasViewbox = viewboxWidth > 0f && viewboxHeight > 0f
        val viewX = if (hasViewbox) viewboxX else bounds.left
        val viewY = if (hasViewbox) viewboxY else bounds.top
        val viewWidth = if (hasViewbox) viewboxWidth else bounds.width
        val viewHeight = if (hasViewbox) viewboxHeight else bounds.height
        if (viewWidth <= 0f || viewHeight <= 0f || size.width <= 0f || size.height <= 0f) {
            return@Canvas
        }
        // Slint keeps the stroke inside the element by fitting the viewbox into the box minus the stroke width.
        val strokePixels = max(0f, strokeWidth.dp.toPx())
        val fitWidth = max(0f, size.width - strokePixels)
        val fitHeight = max(0f, size.height - strokePixels)
        if (fitWidth <= 0f || fitHeight <= 0f) {
            return@Canvas
        }
        // Contain scale keeps the path's aspect ratio and uses the smaller fitting factor.
        val scale = min(fitWidth / viewWidth, fitHeight / viewHeight)
        if (scale <= 0f) {
            return@Canvas
        }
        // Center the scaled viewbox inside the element after subtracting its path origin.
        val translateX = (size.width - viewWidth * scale) / 2f - viewX * scale
        val translateY = (size.height - viewHeight * scale) / 2f - viewY * scale
        // Set the winding rule on the same path rather than rebuilding its geometry.
        geometry.path.fillType = if (fillRule == FillRule.Evenodd) {
            PathFillType.EvenOdd
        } else {
            PathFillType.NonZero
        }
        withTransform({
            translate(left = translateX, top = translateY)
            scale(scaleX = scale, scaleY = scale, pivot = Offset.Zero)
        }) {
            if (!isTransparentBrush(fill)) {
                drawPath(path = geometry.path, brush = fill, style = Fill)
            }
            if (!isTransparentBrush(stroke)) {
                // Slint draws a zero-width stroke as a hairline, while the fit above reserved no margin for it.
                val drawnStrokePixels = if (strokePixels > 0f) strokePixels else 1f
                val cap = when (strokeLineCap) {
                    LineCap.Butt -> StrokeCap.Butt
                    LineCap.Round -> StrokeCap.Round
                    LineCap.Square -> StrokeCap.Square
                }
                val join = when (strokeLineJoin) {
                    LineJoin.Miter -> StrokeJoin.Miter
                    LineJoin.Round -> StrokeJoin.Round
                    LineJoin.Bevel -> StrokeJoin.Bevel
                }
                drawPath(
                    path = geometry.path,
                    brush = stroke,
                    style = Stroke(
                        width = drawnStrokePixels / scale,
                        cap = cap,
                        join = join,
                        miter = 4f,
                    ),
                )
            }
        }
    }
}

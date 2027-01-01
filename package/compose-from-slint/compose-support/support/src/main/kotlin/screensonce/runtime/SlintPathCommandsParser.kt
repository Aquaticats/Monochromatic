package screensonce.runtime

// What: parses one Slint Path `commands` string in the SVG path grammar into Compose's Path.
// Why: Slint accepts the SVG command letters for a Path string, and the generated screen must draw the same outline.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseSvgPath(commands: string, path: Path): void
// ```

// What: `import androidx.compose.ui.graphics.Path` is Compose's vector outline path.
// Why: the parser writes every command into one reusable Path that the Path view draws once per geometry change.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Path } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Path

// What: `import kotlin.math.abs` and the other math functions evaluate SVG arc geometry and ellipse points.
// Why: an SVG arc is given by its two endpoints and radii, and the renderer needs its centre and control points.
//
// In TS you'd write (pseudocode):
// ```ts
// // Math.abs, Math.cos, Math.sin, Math.tan, Math.atan2, Math.sqrt, Math.PI
// ```
import kotlin.math.abs
import kotlin.math.atan2
import kotlin.math.ceil
import kotlin.math.cos
import kotlin.math.max
import kotlin.math.min
import kotlin.math.sin
import kotlin.math.sqrt
import kotlin.math.tan

// What: `class SvgPathScanner` walks one commands string character by character and reads commands and numbers.
// Why: SVG path data has no required spaces between commands and negative numbers, so one small scanner is the
// whole tokenizer the parser needs.
//
// In TS you'd write (pseudocode):
// ```ts
// class SvgPathScanner {
//   constructor(private text: string, private index = 0) {}
//   peek(): string | undefined
//   skipSeparators(): void
//   nextFloat(): number | null
// }
// ```
private class SvgPathScanner(
    // The complete commands string being read.
    private val text: String,
    // Where the next unread character stands in that string.
    private var index: Int = 0,
) {
    // What: `atEnd()` says whether every character was read.
    // Why: the parser loop ends when the scanner reaches the end of the commands string.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // atEnd(): boolean { return this.index >= this.text.length; }
    // ```
    fun atEnd(): Boolean = index >= text.length

    // What: `peek()` returns the next character without consuming it, or a NUL when at the end.
    // Why: the parser looks ahead for a command letter or a number before choosing the next command.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // peek(): string { return this.text[this.index] ?? '\0'; }
    // ```
    fun peek(): Char = if (index < text.length) text[index] else '\u0000'

    // What: `advance()` consumes and returns the next character.
    // Why: consuming a command letter moves past it before reading its numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // advance(): string { return this.text[this.index++] ?? '\0'; }
    // ```
    fun advance(): Char {
        val character = peek()
        if (index < text.length) index += 1
        return character
    }

    // What: `skipSeparators()` skips whitespace and commas between tokens.
    // Why: SVG path data allows either whitespace, commas or nothing between commands and numbers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // skipSeparators(): void { while (/[\s,]/.test(this.peek())) this.index++; }
    // ```
    fun skipSeparators() {
        while (!atEnd()) {
            val character = peek()
            if (character == ',' || character.isWhitespace()) {
                index += 1
            } else {
                return
            }
        }
    }

    // What: `startsNumber()` says whether the next character begins a number.
    // Why: after a command letter a digit, sign or decimal point starts its first argument.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // startsNumber(): boolean { const c = this.peek(); return c >= '0' && c <= '9' || c === '+' || c === '-' || c === '.'; }
    // ```
    fun startsNumber(): Boolean {
        val character = peek()
        return character in '0'..'9' || character == '+' || character == '-' || character == '.'
    }

    // What: `nextFloat()` reads one signed decimal number, or returns null at the end or on a non-number.
    // Why: each SVG command argument is a float, including compact negative and decimal forms.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // nextFloat(): number | null { this.skipSeparators(); const match = /^[+-]?(?:\d+\.?\d*|\.\d+)(?:[eE][+-]?\d+)?/.exec(this.text.slice(this.index)); if (!match) return null; this.index += match[0].length; return Number(match[0]); }
    // ```
    fun nextFloat(): Float? {
        skipSeparators()
        if (!startsNumber()) return null
        val start = index
        if (peek() == '+' || peek() == '-') index += 1
        var digits = 0
        while (!atEnd() && peek() in '0'..'9') {
            index += 1
            digits += 1
        }
        if (!atEnd() && peek() == '.') {
            index += 1
            while (!atEnd() && peek() in '0'..'9') {
                index += 1
                digits += 1
            }
        }
        if (digits == 0) {
            index = start
            return null
        }
        if (!atEnd() && (peek() == 'e' || peek() == 'E')) {
            val exponentStart = index
            index += 1
            if (!atEnd() && (peek() == '+' || peek() == '-')) index += 1
            var exponentDigits = 0
            while (!atEnd() && peek() in '0'..'9') {
                index += 1
                exponentDigits += 1
            }
            if (exponentDigits == 0) index = exponentStart
        }
        return text.substring(start, index).toFloatOrNull()
    }
}

// What: `SlintContourSegment` is one drawing segment of a contour and keeps both its endpoints.
// Why: a contour whose winding settles opposite Slint's orientation must be emitted backwards, which needs each segment's from and to points.
private sealed interface SlintContourSegment {
    // Start point of the segment.
    val fromX: Float
    // Start point of the segment.
    val fromY: Float
    // End point of the segment.
    val toX: Float
    // End point of the segment.
    val toY: Float
}

// What: `SlintContourLine` is a straight segment between two points.
// Why: lines make up the straight sides of glyphs and rectangles.
private data class SlintContourLine(
    override val fromX: Float,
    override val fromY: Float,
    override val toX: Float,
    override val toY: Float,
) : SlintContourSegment

// What: `SlintContourQuadratic` is a quadratic Bézier segment with its one control point.
// Why: Slint's curved icon corners and arcs are built from Bézier curves.
private data class SlintContourQuadratic(
    override val fromX: Float,
    override val fromY: Float,
    // Control point of the quadratic curve.
    val controlX: Float,
    // Control point of the quadratic curve.
    val controlY: Float,
    override val toX: Float,
    override val toY: Float,
) : SlintContourSegment

// What: `SlintContourCubic` is a cubic Bézier segment with its two control points.
// Why: circular icon parts use cubic curves, and reversing a cubic swaps its two control points.
private data class SlintContourCubic(
    override val fromX: Float,
    override val fromY: Float,
    // First control point of the cubic curve.
    val control1X: Float,
    // First control point of the cubic curve.
    val control1Y: Float,
    // Second control point of the cubic curve.
    val control2X: Float,
    // Second control point of the cubic curve.
    val control2Y: Float,
    override val toX: Float,
    override val toY: Float,
) : SlintContourSegment

// What: `SlintContourBuilder` records one sub-path's segments and Slint's orientation area.
// Why: Slint's femtovg renderer chooses each contour's winding from the endpoint-only orientation sum, so Compose must do the same.
private class SlintContourBuilder(
    // First point of the sub-path.
    val startX: Float,
    // First point of the sub-path.
    val startY: Float,
) {
    // Current point of the sub-path.
    var currentX: Float = startX
    // Current point of the sub-path.
    var currentY: Float = startY
    // Last point added to Slint's orientation sum.
    var orientationPrevX: Float = startX
    // Last point added to Slint's orientation sum.
    private var orientationPrevY: Float = startY
    // Slint's endpoint-only orientation sum before the viewbox translation.
    var orientationArea: Float = 0f
    // Whether the sub-path ends with Close.
    var closed: Boolean = false
    // The sub-path's drawing segments in path order.
    val segments: MutableList<SlintContourSegment> = mutableListOf()

    // What: `addOrientationPoint(x, y)` adds one endpoint the way Slint's OrientationCalculator does.
    // Why: Slint's femtovg renderer computes the contour orientation from segment endpoints only and chooses Solid or Hole from it.
    fun addOrientationPoint(x: Float, y: Float) {
        orientationArea += (x - orientationPrevX) * (y + orientationPrevY)
        orientationPrevX = x
        orientationPrevY = y
    }

    // What: `lineTo(x, y)` adds a straight segment and its orientation endpoint.
    // Why: a line command is both drawn and counted by Slint's orientation sum.
    fun lineTo(x: Float, y: Float) {
        addOrientationPoint(x, y)
        segments.add(SlintContourLine(currentX, currentY, x, y))
        currentX = x
        currentY = y
    }

    // What: `quadraticTo(cx, cy, x, y)` adds a quadratic segment and its orientation endpoint.
    // Why: a quadratic command is drawn with its control point while Slint counts only its end point.
    fun quadraticTo(cx: Float, cy: Float, x: Float, y: Float) {
        addOrientationPoint(x, y)
        segments.add(SlintContourQuadratic(currentX, currentY, cx, cy, x, y))
        currentX = x
        currentY = y
    }

    // What: `cubicTo(c1x, c1y, c2x, c2y, x, y)` adds a cubic segment and its orientation endpoint.
    // Why: ordinary cubic commands count only their end point in Slint's orientation sum.
    fun cubicTo(c1x: Float, c1y: Float, c2x: Float, c2y: Float, x: Float, y: Float) {
        addOrientationPoint(x, y)
        segments.add(SlintContourCubic(currentX, currentY, c1x, c1y, c2x, c2y, x, y))
        currentX = x
        currentY = y
    }

    // What: `addCubicSegment(c1x, c1y, c2x, c2y, x, y)` adds a cubic segment without its own orientation point.
    // Why: an arc is drawn as cubics while Slint's orientation sum sees its quadratic arc endpoints instead.
    fun addCubicSegment(c1x: Float, c1y: Float, c2x: Float, c2y: Float, x: Float, y: Float) {
        segments.add(SlintContourCubic(currentX, currentY, c1x, c1y, c2x, c2y, x, y))
        currentX = x
        currentY = y
    }

    // What: `close()` marks the sub-path closed and returns the current point to its start.
    // Why: Close draws an implicit line to the start and leaves the current point there for later commands.
    fun close() {
        closed = true
        currentX = startX
        currentY = startY
    }
}

// What: `SlintContourCollector` collects all sub-paths of one parsed path.
// Why: the fitted viewbox translation is known per path, so all contours are collected before winding is decided.
private class SlintContourCollector {
    // All sub-paths in the order they were written.
    val contours: MutableList<SlintContourBuilder> = mutableListOf()
    // The sub-path currently receiving segments.
    private var current: SlintContourBuilder? = null
    // Current drawing point shared by relative commands.
    var currentX: Float = 0f
    // Current drawing point shared by relative commands.
    var currentY: Float = 0f
    // Start of the current sub-path, restored by Close.
    private var startX: Float = 0f
    // Start of the current sub-path, restored by Close.
    private var startY: Float = 0f

    // What: `moveTo(x, y)` starts a new sub-path at the given point.
    // Why: MoveTo implicitly ends the previous sub-path and begins a new contour for winding.
    fun moveTo(x: Float, y: Float) {
        val contour = SlintContourBuilder(x, y)
        contours.add(contour)
        current = contour
        currentX = x
        currentY = y
        startX = x
        startY = y
    }

    // What: `ensureContour()` returns the open sub-path or starts one at the current point.
    // Why: a drawing command without a preceding MoveTo still draws from the current point.
    private fun ensureContour(): SlintContourBuilder {
        val existing = current
        if (existing != null) {
            return existing
        }
        val contour = SlintContourBuilder(currentX, currentY)
        contours.add(contour)
        current = contour
        return contour
    }

    // What: `lineTo(x, y)` draws a straight line from the current point.
    // Why: line commands keep the current point and Slint's orientation sum in step.
    fun lineTo(x: Float, y: Float) {
        ensureContour().lineTo(x, y)
        currentX = x
        currentY = y
    }

    // What: `quadraticTo(cx, cy, x, y)` draws a quadratic curve from the current point.
    // Why: quadratic commands keep the current point and Slint's orientation sum in step.
    fun quadraticTo(cx: Float, cy: Float, x: Float, y: Float) {
        ensureContour().quadraticTo(cx, cy, x, y)
        currentX = x
        currentY = y
    }

    // What: `cubicTo(c1x, c1y, c2x, c2y, x, y)` draws a cubic curve from the current point.
    // Why: cubic commands keep the current point and Slint's orientation sum in step.
    fun cubicTo(c1x: Float, c1y: Float, c2x: Float, c2y: Float, x: Float, y: Float) {
        ensureContour().cubicTo(c1x, c1y, c2x, c2y, x, y)
        currentX = x
        currentY = y
    }

    // What: `arcTo(...)` draws an SVG endpoint arc from the current point.
    // Why: both string commands and ArcTo children use the same arc geometry and Slint orientation endpoints.
    fun arcTo(
        endX: Float,
        endY: Float,
        radiusX: Float,
        radiusY: Float,
        xRotation: Float,
        largeArc: Boolean,
        sweep: Boolean,
    ) {
        appendArc(
            contour = ensureContour(),
            startX = currentX,
            startY = currentY,
            endX = endX,
            endY = endY,
            radiusX = radiusX,
            radiusY = radiusY,
            xRotation = xRotation,
            largeArc = largeArc,
            sweep = sweep,
        )
        currentX = endX
        currentY = endY
    }

    // What: `close()` closes the current sub-path and returns the current point to its start.
    // Why: Slint's Close ends the contour; a later line without MoveTo starts a new contour from the start point.
    fun close() {
        val contour = current
        if (contour != null) {
            contour.close()
        }
        currentX = startX
        currentY = startY
        current = null
    }
}

// What: `parseSvgCommands` adds every command of one SVG path string to a contour collector.
// Why: one linear pass turns a Slint `commands` string into drawable geometry without any regular expression.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseSvgCommands(commands: string, collector: SlintContourCollector): void { ... }
// ```
internal fun parseSvgCommands(
    commands: String,
    collector: SlintContourCollector,
) {
    val scanner = SvgPathScanner(commands)
    var currentX = 0f
    var currentY = 0f
    var startX = 0f
    var startY = 0f
    var lastCubicControlX = 0f
    var lastCubicControlY = 0f
    var lastQuadraticControlX = 0f
    var lastQuadraticControlY = 0f
    var lastCommand = ' '
    var activeCommand: Char? = null
    var firstMove = true
    while (true) {
        scanner.skipSeparators()
        if (scanner.atEnd()) return
        val nextCharacter = scanner.peek()
        val command: Char
        if (nextCharacter.isLetter()) {
            command = scanner.advance()
            activeCommand = command
            firstMove = true
        } else {
            val current = activeCommand
            if (current == null) {
                scanner.advance()
                continue
            }
            command = current
        }
        when (command.uppercaseChar()) {
            'Z' -> {
                collector.close()
                currentX = startX
                currentY = startY
                lastCommand = command
                activeCommand = null
                continue
            }
            'M' -> {
                val relative = command.isLowerCase()
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val targetX = if (relative) currentX + x else x
                val targetY = if (relative) currentY + y else y
                if (firstMove) {
                    collector.moveTo(targetX, targetY)
                    startX = targetX
                    startY = targetY
                    firstMove = false
                    activeCommand = if (relative) 'l' else 'L'
                } else {
                    collector.lineTo(targetX, targetY)
                }
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'L' -> {
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val targetX = if (command.isLowerCase()) currentX + x else x
                val targetY = if (command.isLowerCase()) currentY + y else y
                collector.lineTo(targetX, targetY)
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'H' -> {
                val x = scanner.nextFloat() ?: return
                val targetX = if (command.isLowerCase()) currentX + x else x
                collector.lineTo(targetX, currentY)
                currentX = targetX
                lastCommand = command
            }
            'V' -> {
                val y = scanner.nextFloat() ?: return
                val targetY = if (command.isLowerCase()) currentY + y else y
                collector.lineTo(currentX, targetY)
                currentY = targetY
                lastCommand = command
            }
            'C' -> {
                val relative = command.isLowerCase()
                val x1 = scanner.nextFloat() ?: return
                val y1 = scanner.nextFloat() ?: return
                val x2 = scanner.nextFloat() ?: return
                val y2 = scanner.nextFloat() ?: return
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val offsetX = if (relative) currentX else 0f
                val offsetY = if (relative) currentY else 0f
                val control1X = offsetX + x1
                val control1Y = offsetY + y1
                val control2X = offsetX + x2
                val control2Y = offsetY + y2
                val targetX = offsetX + x
                val targetY = offsetY + y
                collector.cubicTo(control1X, control1Y, control2X, control2Y, targetX, targetY)
                lastCubicControlX = control2X
                lastCubicControlY = control2Y
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'S' -> {
                val relative = command.isLowerCase()
                val x2 = scanner.nextFloat() ?: return
                val y2 = scanner.nextFloat() ?: return
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val offsetX = if (relative) currentX else 0f
                val offsetY = if (relative) currentY else 0f
                val smooth = lastCommand.uppercaseChar() == 'C' || lastCommand.uppercaseChar() == 'S'
                val control1X = if (smooth) 2f * currentX - lastCubicControlX else currentX
                val control1Y = if (smooth) 2f * currentY - lastCubicControlY else currentY
                val control2X = offsetX + x2
                val control2Y = offsetY + y2
                val targetX = offsetX + x
                val targetY = offsetY + y
                collector.cubicTo(control1X, control1Y, control2X, control2Y, targetX, targetY)
                lastCubicControlX = control2X
                lastCubicControlY = control2Y
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'Q' -> {
                val relative = command.isLowerCase()
                val cx = scanner.nextFloat() ?: return
                val cy = scanner.nextFloat() ?: return
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val offsetX = if (relative) currentX else 0f
                val offsetY = if (relative) currentY else 0f
                val controlX = offsetX + cx
                val controlY = offsetY + cy
                val targetX = offsetX + x
                val targetY = offsetY + y
                collector.quadraticTo(controlX, controlY, targetX, targetY)
                lastQuadraticControlX = controlX
                lastQuadraticControlY = controlY
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'T' -> {
                val relative = command.isLowerCase()
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val smooth = lastCommand.uppercaseChar() == 'Q' || lastCommand.uppercaseChar() == 'T'
                val controlX = if (smooth) 2f * currentX - lastQuadraticControlX else currentX
                val controlY = if (smooth) 2f * currentY - lastQuadraticControlY else currentY
                val targetX = if (relative) currentX + x else x
                val targetY = if (relative) currentY + y else y
                collector.quadraticTo(controlX, controlY, targetX, targetY)
                lastQuadraticControlX = controlX
                lastQuadraticControlY = controlY
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'A' -> {
                val relative = command.isLowerCase()
                val radiusX = scanner.nextFloat() ?: return
                val radiusY = scanner.nextFloat() ?: return
                val xRotation = scanner.nextFloat() ?: return
                val largeArc = (scanner.nextFloat() ?: return) != 0f
                val sweep = (scanner.nextFloat() ?: return) != 0f
                val x = scanner.nextFloat() ?: return
                val y = scanner.nextFloat() ?: return
                val targetX = if (relative) currentX + x else x
                val targetY = if (relative) currentY + y else y
                collector.arcTo(
                    endX = targetX,
                    endY = targetY,
                    radiusX = radiusX,
                    radiusY = radiusY,
                    xRotation = xRotation,
                    largeArc = largeArc,
                    sweep = sweep,
                )
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            else -> return
        }
    }
}

// What: `appendElements` adds the child path command elements of one Path to a contour collector.
// Why: MoveTo, LineTo, ArcTo, CubicTo and Close carry the same geometry as the SVG command letters.
//
// In TS you'd write (pseudocode):
// ```ts
// function appendElements(elements: SlintPathCommand[], collector: SlintContourCollector): void { ... }
// ```
internal fun appendElements(
    elements: List<SlintPathCommand>,
    collector: SlintContourCollector,
) {
    for (element in elements) {
        when (element) {
            is PathMoveTo -> {
                collector.moveTo(element.x, element.y)
            }
            is PathLineTo -> {
                collector.lineTo(element.x, element.y)
            }
            is PathArcTo -> {
                collector.arcTo(
                    endX = element.x,
                    endY = element.y,
                    radiusX = element.radiusX,
                    radiusY = element.radiusY,
                    xRotation = element.xRotation,
                    largeArc = element.largeArc,
                    sweep = element.sweep,
                )
            }
            is PathCubicTo -> {
                collector.cubicTo(
                    element.control1X,
                    element.control1Y,
                    element.control2X,
                    element.control2Y,
                    element.x,
                    element.y,
                )
            }
            is PathClose -> {
                collector.close()
            }
        }
    }
}

// What: `appendArc` adds an SVG endpoint arc to one contour as cubic curves and its Slint orientation endpoints.
// Why: Compose's Path takes cubic curves while Slint's orientation sum sees the arc's quadratic segmentation, so both are recorded.
//
// In TS you'd write (pseudocode):
// ```ts
// function appendArc(contour, startX, startY, endX, endY, radiusX, radiusY, xRotation, largeArc, sweep): void { ... }
// ```
private fun appendArc(
    contour: SlintContourBuilder,
    startX: Float,
    startY: Float,
    endX: Float,
    endY: Float,
    radiusX: Float,
    radiusY: Float,
    xRotation: Float,
    largeArc: Boolean,
    sweep: Boolean,
) {
    if (startX == endX && startY == endY) return
    var rx = abs(radiusX)
    var ry = abs(radiusY)
    if (rx == 0f || ry == 0f) {
        contour.lineTo(endX, endY)
        return
    }
    val phi = xRotation * (kotlin.math.PI.toFloat() / 180f)
    val cosPhi = cos(phi)
    val sinPhi = sin(phi)
    val halfDeltaX = (startX - endX) / 2f
    val halfDeltaY = (startY - endY) / 2f
    val primeX = cosPhi * halfDeltaX + sinPhi * halfDeltaY
    val primeY = -sinPhi * halfDeltaX + cosPhi * halfDeltaY
    val primeXSquare = primeX * primeX
    val primeYSquare = primeY * primeY
    val radiusXSquare = rx * rx
    val radiusYSquare = ry * ry
    val radiiRatio = primeXSquare / radiusXSquare + primeYSquare / radiusYSquare
    if (radiiRatio > 1f) {
        val correction = sqrt(radiiRatio)
        rx *= correction
        ry *= correction
    }
    val rxSquare = rx * rx
    val rySquare = ry * ry
    val numerator = rxSquare * rySquare - rxSquare * primeYSquare - rySquare * primeXSquare
    val denominator = rxSquare * primeYSquare + rySquare * primeXSquare
    val coefficientMagnitude = if (denominator == 0f) 0f else sqrt(max(0f, numerator / denominator))
    val sign = if (largeArc == sweep) -1f else 1f
    val centerPrimeX = sign * coefficientMagnitude * rx * primeY / ry
    val centerPrimeY = sign * coefficientMagnitude * -ry * primeX / rx
    val centerX = cosPhi * centerPrimeX - sinPhi * centerPrimeY + (startX + endX) / 2f
    val centerY = sinPhi * centerPrimeX + cosPhi * centerPrimeY + (startY + endY) / 2f
    val startVectorX = (primeX - centerPrimeX) / rx
    val startVectorY = (primeY - centerPrimeY) / ry
    val endVectorX = (-primeX - centerPrimeX) / rx
    val endVectorY = (-primeY - centerPrimeY) / ry
    val startAngle = atan2(startVectorY, startVectorX)
    var sweepAngle = atan2(
        startVectorX * endVectorY - startVectorY * endVectorX,
        startVectorX * endVectorX + startVectorY * endVectorY,
    )
    if (!sweep && sweepAngle > 0f) sweepAngle -= 2f * kotlin.math.PI.toFloat()
    if (sweep && sweepAngle < 0f) sweepAngle += 2f * kotlin.math.PI.toFloat()
    // Slint's lyon arc reader turns the arc into quadratic Béziers every quarter turn and counts their endpoints.
    val orientationSegments = max(1, ceil(abs(sweepAngle) / (kotlin.math.PI.toFloat() / 4f)).toInt())
    val orientationStep = sweepAngle / orientationSegments.toFloat()
    for (segment in 1..orientationSegments) {
        val angle = startAngle + orientationStep * segment.toFloat()
        val localX = rx * cos(angle)
        val localY = ry * sin(angle)
        contour.addOrientationPoint(
            rotateX(localX, localY, cosPhi, sinPhi, centerX),
            rotateY(localX, localY, cosPhi, sinPhi, centerY),
        )
    }
    val segments = max(1, ceil(abs(sweepAngle) / (kotlin.math.PI.toFloat() / 2f)).toInt())
    val segmentAngle = sweepAngle / segments.toFloat()
    var angle1 = startAngle
    for (segment in 0 until segments) {
        val angle2 = angle1 + segmentAngle
        val alpha = 4f / 3f * tan(segmentAngle / 4f)
        val cos1 = cos(angle1)
        val sin1 = sin(angle1)
        val cos2 = cos(angle2)
        val sin2 = sin(angle2)
        val point1X = rx * cos1
        val point1Y = ry * sin1
        val point2X = rx * cos2
        val point2Y = ry * sin2
        val control1X = point1X - alpha * rx * sin1
        val control1Y = point1Y + alpha * ry * cos1
        val control2X = point2X + alpha * rx * sin2
        val control2Y = point2Y - alpha * ry * cos2
        contour.addCubicSegment(
            rotateX(control1X, control1Y, cosPhi, sinPhi, centerX),
            rotateY(control1X, control1Y, cosPhi, sinPhi, centerY),
            rotateX(control2X, control2Y, cosPhi, sinPhi, centerX),
            rotateY(control2X, control2Y, cosPhi, sinPhi, centerY),
            rotateX(point2X, point2Y, cosPhi, sinPhi, centerX),
            rotateY(point2X, point2Y, cosPhi, sinPhi, centerY),
        )
        angle1 = angle2
    }
}

// What: `rotateX` turns an ellipse-local x coordinate into path x and adds the centre.
// Why: a rotated arc's control points live in the ellipse's own axes before translation.
//
// In TS you'd write (pseudocode):
// ```ts
// function rotateX(x: number, y: number, cos: number, sin: number, centerX: number): number { return cos * x - sin * y + centerX; }
// ```
private fun rotateX(
    x: Float,
    y: Float,
    cosPhi: Float,
    sinPhi: Float,
    centerX: Float,
): Float = cosPhi * x - sinPhi * y + centerX

// What: `rotateY` turns an ellipse-local y coordinate into path y and adds the centre.
// Why: the same rotation matrix maps the ellipse's y axis into the path's coordinate space.
//
// In TS you'd write (pseudocode):
// ```ts
// function rotateY(x: number, y: number, cos: number, sin: number, centerY: number): number { return sin * x + cos * y + centerY; }
// ```
private fun rotateY(
    x: Float,
    y: Float,
    cosPhi: Float,
    sinPhi: Float,
    centerY: Float,
): Float = sinPhi * x + cosPhi * y + centerY

// What: `CONTOUR_FLATTEN_STEPS` is how many straight pieces approximate each curve for the contour area.
// Why: femtovg flattens curves before its signed area; sixteen pieces keep that area's sign reliable.
private const val CONTOUR_FLATTEN_STEPS: Int = 16

// What: `flattenContour(contour)` returns one contour's points as x and y pairs for the signed area.
// Why: femtovg's polygon_area sums the flattened contour including its closing pair, so Compose must measure the same shape.
private fun flattenContour(contour: SlintContourBuilder): FloatArray {
    val capacity = 2 * (1 + contour.segments.size * CONTOUR_FLATTEN_STEPS)
    val points = FloatArray(capacity)
    var count = 0
    points[count++] = contour.startX
    points[count++] = contour.startY
    for (segment in contour.segments) {
        when (segment) {
            is SlintContourLine -> {
                points[count++] = segment.toX
                points[count++] = segment.toY
            }
            is SlintContourQuadratic -> {
                val fromX = segment.fromX
                val fromY = segment.fromY
                for (step in 1..CONTOUR_FLATTEN_STEPS) {
                    val t = step.toFloat() / CONTOUR_FLATTEN_STEPS.toFloat()
                    val x: Float
                    val y: Float
                    if (step == CONTOUR_FLATTEN_STEPS) {
                        x = segment.toX
                        y = segment.toY
                    } else {
                        val oneMinus = 1f - t
                        x = oneMinus * oneMinus * fromX + 2f * oneMinus * t * segment.controlX + t * t * segment.toX
                        y = oneMinus * oneMinus * fromY + 2f * oneMinus * t * segment.controlY + t * t * segment.toY
                    }
                    points[count++] = x
                    points[count++] = y
                }
            }
            is SlintContourCubic -> {
                val fromX = segment.fromX
                val fromY = segment.fromY
                for (step in 1..CONTOUR_FLATTEN_STEPS) {
                    val t = step.toFloat() / CONTOUR_FLATTEN_STEPS.toFloat()
                    val x: Float
                    val y: Float
                    if (step == CONTOUR_FLATTEN_STEPS) {
                        x = segment.toX
                        y = segment.toY
                    } else {
                        val oneMinus = 1f - t
                        val oneMinusSquare = oneMinus * oneMinus
                        val tSquare = t * t
                        x = oneMinusSquare * oneMinus * fromX +
                            3f * oneMinusSquare * t * segment.control1X +
                            3f * oneMinus * tSquare * segment.control2X +
                            tSquare * t * segment.toX
                        y = oneMinusSquare * oneMinus * fromY +
                            3f * oneMinusSquare * t * segment.control1Y +
                            3f * oneMinus * tSquare * segment.control2Y +
                            tSquare * t * segment.toY
                    }
                    points[count++] = x
                    points[count++] = y
                }
            }
        }
    }
    return if (count == points.size) points else points.copyOf(count)
}

// What: `polygonArea(points)` computes femtovg's contour signed area including its last-to-first pair.
// Why: femtovg reverses a contour when this area's sign disagrees with Slint's orientation choice.
private fun polygonArea(points: FloatArray): Float {
    var area = 0f
    var previousX = points[points.size - 2]
    var previousY = points[points.size - 1]
    var index = 0
    while (index < points.size) {
        val x = points[index]
        val y = points[index + 1]
        area += (x - previousX) * (y + previousY)
        previousX = x
        previousY = y
        index += 2
    }
    return area * 0.5f
}

// What: `emitContour(path, contour, reversed)` writes one contour to the Compose Path.
// Why: a contour is a closed fill shape, and reversing its segments and cubic controls gives the opposite winding.
private fun emitContour(path: Path, contour: SlintContourBuilder, reversed: Boolean) {
    val segments = contour.segments
    if (!reversed) {
        path.moveTo(contour.startX, contour.startY)
        for (segment in segments) {
            when (segment) {
                is SlintContourLine -> path.lineTo(segment.toX, segment.toY)
                is SlintContourQuadratic -> path.quadraticTo(segment.controlX, segment.controlY, segment.toX, segment.toY)
                is SlintContourCubic -> path.cubicTo(
                    segment.control1X,
                    segment.control1Y,
                    segment.control2X,
                    segment.control2Y,
                    segment.toX,
                    segment.toY,
                )
            }
        }
        if (contour.closed) path.close()
        return
    }
    val last = segments.last()
    path.moveTo(last.toX, last.toY)
    for (index in segments.indices.reversed()) {
        when (val segment = segments[index]) {
            is SlintContourLine -> path.lineTo(segment.fromX, segment.fromY)
            is SlintContourQuadratic -> path.quadraticTo(segment.controlX, segment.controlY, segment.fromX, segment.fromY)
            is SlintContourCubic -> path.cubicTo(
                segment.control2X,
                segment.control2Y,
                segment.control1X,
                segment.control1Y,
                segment.fromX,
                segment.fromY,
            )
        }
    }
    if (contour.closed) path.close()
}

// What: `buildSlintPathGeometry` builds the native path once and reads its bounds once.
// Why: both are kept across redraws and resizes so only a commands change pays for parsing.
//
// In TS you'd write (pseudocode):
// ```ts
// function buildSlintPathGeometry(commands: string, elements: SlintPathCommand[], viewboxX, viewboxY, viewboxWidth, viewboxHeight): { path: Path; bounds: Rect }
// ```
internal fun buildSlintPathGeometry(
    commands: String,
    elements: List<SlintPathCommand>,
    viewboxX: Float = 0f,
    viewboxY: Float = 0f,
    viewboxWidth: Float = 0f,
    viewboxHeight: Float = 0f,
): SlintPathGeometry {
    val collector = SlintContourCollector()
    if (commands.isNotEmpty()) {
        parseSvgCommands(commands, collector)
    } else if (elements.isNotEmpty()) {
        appendElements(elements, collector)
    }
    val path = Path()
    val explicitViewbox = viewboxWidth > 0f && viewboxHeight > 0f
    val flattenedContours = collector.contours.map { contour -> flattenContour(contour) }
    var minY = Float.MAX_VALUE
    for (points in flattenedContours) {
        var index = 1
        while (index < points.size) {
            val y = points[index]
            if (y < minY) minY = y
            index += 2
        }
    }
    if (minY == Float.MAX_VALUE) minY = 0f
    // Slint fits the viewbox into the element before it computes orientation, and the fitted translation changes
    // the endpoint-only sum by twice the vertical translation times the x travel of the contour.
    val shiftY = if (explicitViewbox) -viewboxY else -minY
    for (index in collector.contours.indices) {
        val contour = collector.contours[index]
        if (contour.segments.isEmpty()) continue
        val flattened = flattenedContours[index]
        val actualArea = polygonArea(flattened)
        val slintArea = contour.orientationArea + 2f * shiftY * (contour.orientationPrevX - contour.startX)
        val reversed = if (slintArea >= 0f) actualArea < 0f else actualArea > 0f
        emitContour(path, contour, reversed)
    }
    return SlintPathGeometry(path = path, bounds = path.getBounds())
}

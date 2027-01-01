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

// What: `parseSvgCommands` adds every command of one SVG path string to a Compose Path.
// Why: one linear pass turns a Slint `commands` string into drawable geometry without any regular expression.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseSvgCommands(commands: string, path: Path): void { ... }
// ```
internal fun parseSvgCommands(
    commands: String,
    path: Path,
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
                path.close()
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
                    path.moveTo(targetX, targetY)
                    startX = targetX
                    startY = targetY
                    firstMove = false
                    activeCommand = if (relative) 'l' else 'L'
                } else {
                    path.lineTo(targetX, targetY)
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
                path.lineTo(targetX, targetY)
                currentX = targetX
                currentY = targetY
                lastCommand = command
            }
            'H' -> {
                val x = scanner.nextFloat() ?: return
                val targetX = if (command.isLowerCase()) currentX + x else x
                path.lineTo(targetX, currentY)
                currentX = targetX
                lastCommand = command
            }
            'V' -> {
                val y = scanner.nextFloat() ?: return
                val targetY = if (command.isLowerCase()) currentY + y else y
                path.lineTo(currentX, targetY)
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
                path.cubicTo(control1X, control1Y, control2X, control2Y, targetX, targetY)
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
                path.cubicTo(control1X, control1Y, control2X, control2Y, targetX, targetY)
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
                path.quadraticTo(controlX, controlY, targetX, targetY)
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
                path.quadraticTo(controlX, controlY, targetX, targetY)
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
                appendArc(
                    path = path,
                    startX = currentX,
                    startY = currentY,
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

// What: `appendElements` adds the child path command elements of one Path to a Compose Path.
// Why: MoveTo, LineTo, ArcTo, CubicTo and Close carry the same geometry as the SVG command letters.
//
// In TS you'd write (pseudocode):
// ```ts
// function appendElements(elements: SlintPathCommand[], path: Path): void { ... }
// ```
internal fun appendElements(
    elements: List<SlintPathCommand>,
    path: Path,
) {
    var currentX = 0f
    var currentY = 0f
    var startX = 0f
    var startY = 0f
    for (element in elements) {
        when (element) {
            is PathMoveTo -> {
                path.moveTo(element.x, element.y)
                currentX = element.x
                currentY = element.y
                startX = element.x
                startY = element.y
            }
            is PathLineTo -> {
                path.lineTo(element.x, element.y)
                currentX = element.x
                currentY = element.y
            }
            is PathArcTo -> {
                appendArc(
                    path = path,
                    startX = currentX,
                    startY = currentY,
                    endX = element.x,
                    endY = element.y,
                    radiusX = element.radiusX,
                    radiusY = element.radiusY,
                    xRotation = element.xRotation,
                    largeArc = element.largeArc,
                    sweep = element.sweep,
                )
                currentX = element.x
                currentY = element.y
            }
            is PathCubicTo -> {
                path.cubicTo(
                    element.control1X,
                    element.control1Y,
                    element.control2X,
                    element.control2Y,
                    element.x,
                    element.y,
                )
                currentX = element.x
                currentY = element.y
            }
            is PathClose -> {
                path.close()
                currentX = startX
                currentY = startY
            }
        }
    }
}

// What: `appendArc` draws an SVG endpoint arc as up to four cubic Bézier curves.
// Why: Compose's Path arc takes an axis-aligned oval, while Slint's ArcTo and SVG arc give endpoints and rotation.
//
// In TS you'd write (pseudocode):
// ```ts
// function appendArc(path, startX, startY, endX, endY, radiusX, radiusY, xRotation, largeArc, sweep): void { ... }
// ```
private fun appendArc(
    path: Path,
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
        path.lineTo(endX, endY)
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
        path.cubicTo(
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

// What: `buildSlintPathGeometry` builds the native path once and reads its bounds once.
// Why: both are kept across redraws and resizes so only a commands change pays for parsing.
//
// In TS you'd write (pseudocode):
// ```ts
// function buildSlintPathGeometry(commands: string, elements: SlintPathCommand[]): { path: Path; bounds: Rect }
// ```
internal fun buildSlintPathGeometry(
    commands: String,
    elements: List<SlintPathCommand>,
): SlintPathGeometry {
    val path = Path()
    if (commands.isNotEmpty()) {
        parseSvgCommands(commands, path)
    } else if (elements.isNotEmpty()) {
        appendElements(elements, path)
    }
    return SlintPathGeometry(path = path, bounds = path.getBounds())
}

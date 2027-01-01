package screensonce.runtime

// What: `import androidx.compose.ui.graphics.Brush` is Compose's paint for a filled area, a solid color
// or a gradient.
// Why: a Slint `background` is a brush; generated rectangles draw with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.Color` is Compose's 32-bit ARGB color.
// Why: generated colors and the color helpers below compute with it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.SolidColor` wraps one color as a brush.
// Why: a Slint `color` used where a `brush` is expected becomes a solid brush.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor

// What: `import kotlin.math.abs` is the absolute value of a floating point number.
// Why: `near` compares two lengths with a tolerance, as Slint's `==` on lengths does.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs
// ```
import kotlin.math.abs

// What: `import kotlin.math.pow` raises a number to a power.
// Why: the `Pow` extra function maps to it.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.pow
// ```
import kotlin.math.pow

// What: `import kotlin.math.sqrt` is the square root.
// Why: the `Sqrt` extra function maps to it.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.sqrt
// ```
import kotlin.math.sqrt

// What: `import kotlin.math.sin` and `cos` are the trigonometric functions.
// Why: the `Sin` and `Cos` extra functions map to them.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.sin; Math.cos;
// ```
import kotlin.math.cos
import kotlin.math.sin

// What: `val NO_BRUSH` is the "no fill" brush, kept as a value so properties can default to it.
// Why: a rectangle with no `background` draws nothing, as Slint's default transparent background does.
//
// In TS you'd write (pseudocode):
// ```ts
// const NO_BRUSH = SolidColor(Color.Transparent);
// ```
val NO_BRUSH: Brush = SolidColor(Color.Transparent)

// What: `fun near(a: Float, b: Float): Boolean` compares two lengths within a tiny tolerance.
// Why: Slint compares lengths and percentages with a tolerance rather than exactly.
//
// In TS you'd write (pseudocode):
// ```ts
// function near(a: number, b: number): boolean { return Math.abs(a - b) < 1e-4; }
// ```
fun near(a: Float, b: Float): Boolean = abs(a - b) < 1e-4f

// What: `fun numberText(value: Float): String` turns a number into text for a `string` property or cast.
// Why: Slint's `"x" + 3` and casts to string print numbers without a trailing `.0`.
//
// In TS you'd write (pseudocode):
// ```ts
// function numberText(value: number): string { return Number.isInteger(value) ? String(value) : String(value); }
// ```
fun numberText(value: Float): String =
    // A whole number prints without `.0`, as Slint prints integer-valued lengths.
    if (value == value.toInt().toFloat()) value.toInt().toString() else value.toString()

// What: `fun enumText(value: Enum<*>): String` names an enum constant as text.
// Why: a cast from an enum to `string` prints the constant's name.
//
// In TS you'd write (pseudocode):
// ```ts
// function enumText(value: { name: string }): string { return value.name; }
// ```
fun enumText(value: Enum<*>): String = value.name

// What: `fun colorWithAlpha(color: Color, alpha: Float): Color` returns the color with a new opacity.
// Why: Slint's `color.with-alpha(0.5)` becomes this helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorWithAlpha(color: Color, alpha: number): Color { return color.copy({ alpha }); }
// ```
fun colorWithAlpha(color: Color, alpha: Float): Color = color.copy(alpha = alpha)

// What: `fun colorWithAlpha(brush: Brush, alpha: Float): Brush` returns a solid brush at a new opacity.
// Why: Slint writes `tint.with-alpha(0.12)` on a brush expression, and the cast wraps the colour in a solid brush.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorWithAlpha(brush: Brush, alpha: number): Brush { return brush instanceof SolidColor ? new SolidColor({ ...brush.color, alpha }) : brush; }
// ```
fun colorWithAlpha(brush: Brush, alpha: Float): Brush =
    if (brush is SolidColor) SolidColor(brush.value.copy(alpha = alpha)) else brush

// What: `fun colorBrighter(color: Color, factor: Float): Color` lightens a color.
// Why: Slint's `color.brighter(1.2)` becomes this helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorBrighter(color: Color, factor: number): Color { ... }
// ```
fun colorBrighter(color: Color, factor: Float): Color {
    // Each channel moves toward 1.0 by the factor, clamped at 1.0.
    val r = (color.red * factor).coerceAtMost(1f)
    // The green channel moves the same way.
    val g = (color.green * factor).coerceAtMost(1f)
    // The blue channel moves the same way.
    val b = (color.blue * factor).coerceAtMost(1f)
    // The alpha channel moves the same way too.
    val a = (color.alpha * factor).coerceAtMost(1f)
    // `copy` builds the new color from the four channels.
    return Color(r, g, b, a)
}

// What: `fun colorDarker(color: Color, factor: Float): Color` darkens a color.
// Why: Slint's `color.darker(0.8)` becomes this helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorDarker(color: Color, factor: number): Color { ... }
// ```
fun colorDarker(color: Color, factor: Float): Color {
    // Each channel shrinks by the factor.
    val r = color.red * factor
    // The green channel shrinks by the factor.
    val g = color.green * factor
    // The blue channel shrinks by the factor.
    val b = color.blue * factor
    // Alpha stays as it was.
    val a = color.alpha
    // `copy` builds the new color from the channels.
    return Color(r, g, b, a)
}

// What: `fun colorTransparentize(color: Color, amount: Float): Color` lowers a color's opacity.
// Why: Slint's `color.transparentize(0.2)` becomes this helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorTransparentize(color: Color, amount: number): Color { return color.copy({ alpha: color.alpha - amount }); }
// ```
fun colorTransparentize(color: Color, amount: Float): Color =
    // The alpha channel is reduced by the amount, never below zero.
    color.copy(alpha = (color.alpha - amount).coerceAtLeast(0f))

// What: `fun colorMix(a: Color, b: Color, t: Float): Color` mixes two colors.
// Why: Slint's `mix(a, b, t)` (the `ColorMix` extra function) becomes this helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorMix(a: Color, b: Color, t: number): Color { return ...; }
// ```
fun colorMix(a: Color, b: Color, t: Float): Color {
    // Each channel is interpolated linearly from `a` to `b` by `t`.
    val r = a.red + (b.red - a.red) * t
    // The green channel interpolates the same way.
    val g = a.green + (b.green - a.green) * t
    // The blue channel interpolates the same way.
    val bChannel = a.blue + (b.blue - a.blue) * t
    // The alpha channel interpolates the same way.
    val alpha = a.alpha + (b.alpha - a.alpha) * t
    // `Color` builds the mixed color.
    return Color(r, g, bChannel, alpha)
}

// What: `fun absValue(value: Float): Float` is `Abs(x)` in a `.slint` file.
// Why: the string `Abs` cannot be called directly in Kotlin, so the generated code calls this helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function absValue(value: number): number { return Math.abs(value); }
// ```
fun absValue(value: Float): Float = abs(value)

// What: `fun ceilValue(value: Float): Int` is `ceil(x)` in a `.slint` file.
// Why: Slint's ceil returns an int; Kotlin's ceil returns a Double, so the helper converts to Int.
//
// In TS you'd write (pseudocode):
// ```ts
// function ceilValue(value: number): number { return Math.trunc(Math.ceil(value)); }
// ```
fun ceilValue(value: Float): Int =
    // `kotlin.math.ceil` works on a Double, and toInt truncates toward zero after rounding up.
    kotlin.math.ceil(value.toDouble()).toInt()

// What: `fun floorValue(value: Float): Int` is `floor(x)` in a `.slint` file.
// Why: Slint's floor returns an int; Kotlin's floor returns a Double, so the helper converts to Int.
//
// In TS you'd write (pseudocode):
// ```ts
// function floorValue(value: number): number { return Math.trunc(Math.floor(value)); }
// ```
fun floorValue(value: Float): Int =
    // `kotlin.math.floor` works on a Double, and toInt keeps the integer value floor produces.
    kotlin.math.floor(value.toDouble()).toInt()

// What: `fun roundValue(value: Float): Int` is `round(x)` in a `.slint` file.
// Why: Slint rounds halfway away from zero and returns an int; Kotlin's round rounds half to even.
//
// In TS you'd write (pseudocode):
// ```ts
// function roundValue(value: number): number { return value >= 0 ? Math.floor(value + 0.5) : Math.ceil(value - 0.5); }
// ```
fun roundValue(value: Float): Int =
    // Positive halves round up and negative halves round down, matching Slint's round away from zero.
    if (value >= 0f) {
        kotlin.math.floor(value + 0.5f).toInt()
    } else {
        kotlin.math.ceil(value - 0.5f).toInt()
    }

// What: `fun modValue(a: Float, b: Float): Float` is `mod(a, b)` in a `.slint` file.
// Why: Kotlin's `%` keeps the sign of the dividend, while Slint's `mod` keeps the sign of the divisor.
//
// In TS you'd write (pseudocode):
// ```ts
// function modValue(a: number, b: number): number { return ((a % b) + b) % b; }
// ```
fun modValue(a: Float, b: Float): Float =
    // The addition moves a negative remainder into the divisor's range.
    ((a % b) + b) % b

// What: `fun sqrtValue(value: Float): Float` is `sqrt(x)` in a `.slint` file.
// Why: Kotlin's `sqrt` takes a Double; the helper keeps Slint's float type.
//
// In TS you'd write (pseudocode):
// ```ts
// function sqrtValue(value: number): number { return Math.sqrt(value); }
// ```
fun sqrtValue(value: Float): Float =
    // `sqrt` returns a Double, so it converts back to Float.
    sqrt(value.toDouble()).toFloat()

// What: `fun sinValue(value: Float): Float` is `sin(x)` in a `.slint` file.
// Why: Slint's angle value is in degrees and Kotlin's `sin` takes radians, so the helper converts the unit and keeps Slint's float type.
//
// In TS you'd write (pseudocode):
// ```ts
// function sinValue(value: number): number { return Math.sin(value * Math.PI / 180); }
// ```
fun sinValue(value: Float): Float =
    // `sin` returns a Double, so it converts back to Float after the degree-to-radian conversion.
    sin(Math.toRadians(value.toDouble())).toFloat()

// What: `fun cosValue(value: Float): Float` is `cos(x)` in a `.slint` file.
// Why: Slint's angle value is in degrees and Kotlin's `cos` takes radians, so the helper converts the unit and keeps Slint's float type.
//
// In TS you'd write (pseudocode):
// ```ts
// function cosValue(value: number): number { return Math.cos(value * Math.PI / 180); }
// ```
fun cosValue(value: Float): Float =
    // `cos` returns a Double, so it converts back to Float after the degree-to-radian conversion.
    cos(Math.toRadians(value.toDouble())).toFloat()

// What: `fun powValue(base: Float, exponent: Float): Float` is `pow(a, b)` in a `.slint` file.
// Why: Kotlin's `pow` takes Doubles; the helper keeps Slint's float type.
//
// In TS you'd write (pseudocode):
// ```ts
// function powValue(base: number, exponent: number): number { return Math.pow(base, exponent); }
// ```
fun powValue(base: Float, exponent: Float): Float =
    // `pow` returns a Double, so it converts back to Float.
    base.pow(exponent)

// What: `fun stringCharacterCount(text: String): Int` counts characters as Slint does.
// Why: Slint's `text.length` counts Unicode code points, not UTF-16 units.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringCharacterCount(text: string): number { return [...text].length; }
// ```
fun stringCharacterCount(text: String): Int = text.codePointCount(0, text.length)

// What: `fun stringIsEmpty(text: String): Boolean` is `text.is-empty` in a `.slint` file.
// Why: the generated code calls a named helper instead of a Kotlin idiom.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringIsEmpty(text: string): boolean { return text.length === 0; }
// ```
fun stringIsEmpty(text: String): Boolean = text.isEmpty()

// What: `fun stringReplaceAll(text: String, from: String, to: String): String` is
// `text.replace(from, to)` in a `.slint` file.
// Why: Kotlin's `replace` treats its first argument as literal text by default, which matches Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringReplaceAll(text: string, from: string, to: string): string { return text.split(from).join(to); }
// ```
fun stringReplaceAll(text: String, from: String, to: String): String = text.replace(from, to)

// What: `fun stringToFloat(text: String): Float` parses text as a number, or gives `NaN`.
// Why: Slint's `to-float()` returns NaN when the text is not a number.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringToFloat(text: string): number { const n = Number(text); return Number.isNaN(n) ? NaN : n; }
// ```
fun stringToFloat(text: String): Float =
    // `toFloatOrNull` returns `null` for text that is not a number.
    text.toFloatOrNull() ?: Float.NaN

// What: `fun stringIsFloat(text: String): Boolean` is `text.is-float` in a `.slint` file.
// Why: the generated code calls a named helper instead of a Kotlin idiom.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringIsFloat(text: string): boolean { return !Number.isNaN(Number(text)); }
// ```
fun stringIsFloat(text: String): Boolean = text.toFloatOrNull() != null

// What: `fun cubic(a: Float, b: Float, c: Float, d: Float): Easing` builds a cubic-bezier easing curve.
// Why: a Slint `easing: cubic-bezier(...)` expression becomes this value.
//
// In TS you'd write (pseudocode):
// ```ts
// function cubic(a: number, b: number, c: number, d: number): Easing { return new Easing(a, b, c, d); }
// ```
fun cubic(a: Float, b: Float, c: Float, d: Float): Easing = Easing(a, b, c, d)

// What: `class Easing(val a: Float, val b: Float, val c: Float, val d: Float)` holds a cubic-bezier
// easing curve.
// Why: a Slint `easing` property has this type; animations use it later.
//
// In TS you'd write (pseudocode):
// ```ts
// class Easing { constructor(public a: number, public b: number, public c: number, public d: number) {} }
// ```
class Easing(
    // The first control point's x coordinate.
    val a: Float,
    // The first control point's y coordinate.
    val b: Float,
    // The second control point's x coordinate.
    val c: Float,
    // The second control point's y coordinate.
    val d: Float,
)

// What: `val LINEAR: Easing` is Slint's default linear easing curve.
// Why: an `easing` property defaults to `linear`.
//
// In TS you'd write (pseudocode):
// ```ts
// const LINEAR = new Easing(0, 0, 1, 1);
// ```
val LINEAR: Easing = Easing(0f, 0f, 1f, 1f)

// What: `data class LogicalPosition(val x: Float, val y: Float)` is Slint's `{x, y}` point.
// Why: a `point` or `LogicalPosition` value in a `.slint` file becomes this record.
//
// In TS you'd write (pseudocode):
// ```ts
// type LogicalPosition = { x: number; y: number };
// ```
data class LogicalPosition(
    // Distance from the left edge in logical pixels.
    val x: Float,
    // Distance from the top edge in logical pixels.
    val y: Float,
)

// What: `data class Padding(val left: Float, val top: Float, val right: Float, val bottom: Float)` holds
// Slint's four padding values.
// Why: a `.slint` file's `padding` property can be typed, and its `left`/`top`/`right`/`bottom` are read.
//
// In TS you'd write (pseudocode):
// ```ts
// type Padding = { left: number; top: number; right: number; bottom: number };
// ```
data class Padding(
    // Left inset in logical pixels.
    val left: Float,
    // Top inset in logical pixels.
    val top: Float,
    // Right inset in logical pixels.
    val right: Float,
    // Bottom inset in logical pixels.
    val bottom: Float,
)

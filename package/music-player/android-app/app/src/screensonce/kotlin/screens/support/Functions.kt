// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import androidx.compose.ui.graphics.*
import androidx.compose.ui.text.*
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import kotlin.math.*

/** Slint compares numbers with a small tolerance. */
fun near(a: Float, b: Float) = abs(a - b) <= 1.1920929e-7f * maxOf(1f, abs(a), abs(b))
/** A number as Slint writes it: no trailing zeros and no exponent. */
fun numberText(n: Number): String { val f = n.toFloat(); return if (f == floor(f) && abs(f) < 1e15f) f.toLong().toString() else java.math.BigDecimal(f.toString()).stripTrailingZeros().toPlainString() }
/** An enum value as it is spelt in a .slint file. */
fun enumText(e: Enum<*>) = e.name.replace(Regex("(?<=[a-z0-9])(?=[A-Z])"), "-").lowercase()

fun bf_Abs(a: Float) = abs(a)
fun bf_Ceil(a: Float) = ceil(a).toInt()
fun bf_Floor(a: Float) = floor(a).toInt()
fun bf_Round(a: Float) = if (a < 0) -floor(-a + 0.5f).toInt() else floor(a + 0.5f).toInt()
fun bf_Mod(a: Float, b: Float): Float { val r = a % b; return if (r < 0) r + abs(b) else r }
fun bf_Pow(a: Float, b: Float) = a.pow(b)
fun bf_Sqrt(a: Float) = sqrt(a)
fun bf_Sin(deg: Float) = sin(Math.toRadians(deg.toDouble())).toFloat()
fun bf_Cos(deg: Float) = cos(Math.toRadians(deg.toDouble())).toFloat()
fun bf_StringIsFloat(s: String) = s.trim().toFloatOrNull() != null
fun bf_StringToFloat(s: String) = s.trim().toFloatOrNull() ?: 0f
fun bf_StringCharacterCount(s: String): Int { val b = java.text.BreakIterator.getCharacterInstance(); b.setText(s); var n = 0; while (b.next() != java.text.BreakIterator.DONE) n++; return n }
fun bf_StringReplaceAll(s: String, a: String, b: String) = s.replace(a, b)
fun bf_Translate(text: String, context: String, domain: String, args: List<String>, n: Int = 0, plural: String = ""): String { var i = 0; return (if (n != 1 && plural != "") plural else text).replace(Regex("\\{(n|\\d*)\\}")) { m -> when (val k = m.groupValues[1]) { "n" -> n.toString(); "" -> args.getOrElse(i++) { "" }; else -> args.getOrElse(k.toInt()) { "" } } } }
fun bf_DetectOperatingSystem() = E_OperatingSystemType.Android
fun bf_ColorWithAlpha(b: Brush, a: Float): Brush = SolidColor(b.color().copy(alpha = a.coerceIn(0f, 1f)))
fun bf_ColorWithAlpha(c: Color, a: Float) = c.copy(alpha = a.coerceIn(0f, 1f))
/** `a.mix(b, factor)`: that much of a and the rest of b, the more opaque one weighing more (the rule Sass publishes for its mix). */
fun bf_ColorMix(a: Color, b: Color, factor: Float): Color {
    val f = factor.coerceIn(0f, 1f); val w = 2 * f - 1; val d = a.alpha - b.alpha
    val k = ((if (w * d == -1f) w else (w + d) / (1 + w * d)) + 1) / 2
    fun m(x: Float, y: Float) = (x * k + y * (1 - k)).coerceIn(0f, 1f)
    return Color(m(a.red, b.red), m(a.green, b.green), m(a.blue, b.blue), a.alpha * f + b.alpha * (1 - f))
}
fun bf_StringIsEmpty(s: String) = s.isEmpty()
fun bf_ColorRgbaStruct(c: Color) = ColorRgba(c.alpha, (c.blue * 255).roundToInt(), (c.green * 255).roundToInt(), (c.red * 255).roundToInt())
fun bf_ColorRgbaStruct(b: Brush) = bf_ColorRgbaStruct(b.color())
fun bf_ColorOklchStruct(c: Color): Oklch { val k = c.convert(androidx.compose.ui.graphics.colorspace.ColorSpaces.Oklab); val h = Math.toDegrees(atan2(k.blue, k.green).toDouble()).toFloat(); return Oklch(c.alpha, hypot(k.green, k.blue), if (h < 0) h + 360 else h, k.red) }
fun bf_Oklch(l: Float, c: Float, h: Float, a: Float): Color { val r = Math.toRadians(h.toDouble()); return Color(l, (c * cos(r)).toFloat(), (c * sin(r)).toFloat(), a.coerceIn(0f, 1f), androidx.compose.ui.graphics.colorspace.ColorSpaces.Oklab).convert(androidx.compose.ui.graphics.colorspace.ColorSpaces.Srgb) }

/** Slint's private-use characters mark where an argument goes in a styled text. */
private const val SLOT = '\ue541'
fun bf_StringToStyledText(s: String) = AnnotatedString(s)
/** The marks Slint's styled text knows: bold, italic, struck, underlined, code and links. */
fun bf_ParseMarkdown(format: String, args: List<AnnotatedString>): AnnotatedString = buildAnnotatedString {
    val open = ArrayList<Pair<String, Int>>(); var n = 0; var i = 0
    fun toggle(mark: String, style: SpanStyle, w: Int) { val at = open.indexOfLast { it.first == mark }; if (at >= 0) { addStyle(style, open.removeAt(at).second, length) } else open += mark to length; i += w }
    while (i < format.length) when {
        format[i] == SLOT -> { append(args.getOrElse(n++) { AnnotatedString("") }); i++ }
        format.startsWith("**", i) -> toggle("**", SpanStyle(fontWeight = FontWeight.Bold), 2)
        format.startsWith("~~", i) -> toggle("~~", SpanStyle(textDecoration = TextDecoration.LineThrough), 2)
        format[i] == '*' -> toggle("*", SpanStyle(fontStyle = FontStyle.Italic), 1)
        format.startsWith("<u>", i) -> { open += "u" to length; i += 3 }
        format.startsWith("</u>", i) -> toggle("u", SpanStyle(textDecoration = TextDecoration.Underline), 4)
        format[i] == '\\' && i + 1 < format.length -> { append(format[i + 1]); i += 2 }
        else -> append(format[i++])
    }
}

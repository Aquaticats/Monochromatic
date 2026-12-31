// slint-compose's generated support code keeps generator names and one-line layout; detekt has no per-file
// config, so this file is suppressed as recorded in doc/troubleshooting/detekt-rejects-slint-compose-generated-kotlin.md.
@file:Suppress("ALL")
package screens.support

import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Shadow
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.text.*
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.*
import kotlin.math.ceil

/** Measures and draws text with Compose, following the size rules of Slint's text elements (i-slint-core/items/text.rs). */
class TextEngine(private val ctx: SlintContext, private val measurer: TextMeasurer) {
    fun style(t: TextBase): TextStyle = with(ctx.density) {
        val size = (if (t.font_size.value > 0f) t.font_size.value else ctx.defaultFontSize) * ctx.textScale
        val plain = TextStyle(
            fontSize = size.dp.toSp(), fontWeight = if (t.font_weight.value > 0) FontWeight(t.font_weight.value.coerceIn(1, 1000)) else FontWeight.Normal, fontStyle = if (t.font_italic.value) FontStyle.Italic else FontStyle.Normal,
            fontFamily = ctx.fontFamily(t.font_family.value), letterSpacing = if (t.letter_spacing.value != 0f) t.letter_spacing.value.dp.toSp() else TextUnit.Unspecified,
            textMotion = androidx.compose.ui.text.style.TextMotion.Animated, lineHeightStyle = LineHeightStyle(LineHeightStyle.Alignment.Center, LineHeightStyle.Trim.None), platformStyle = PlatformTextStyle(includeFontPadding = false),
            textAlign = when (t.horizontal_alignment.value) { E_TextHorizontalAlignment.Left -> TextAlign.Left; E_TextHorizontalAlignment.Right -> TextAlign.Right; E_TextHorizontalAlignment.Center -> TextAlign.Center; E_TextHorizontalAlignment.End -> TextAlign.End; else -> TextAlign.Start },
        )
        // Slint's factor is of the font's own line height, not of the text size.
        val factor = t.line_height_factor.value
        if (factor <= 0f || factor == 1f) plain else plain.copy(lineHeight = (measure(DOTS, plain, false).size.height * factor).toSp())
    }
    private fun measure(text: AnnotatedString, s: TextStyle, wrap: Boolean, width: Int = Constraints.Infinity, lines: Int = Int.MAX_VALUE) = measurer.measure(text, s, softWrap = wrap, maxLines = lines, constraints = Constraints(maxWidth = width), density = ctx.density)

    fun layoutInfo(t: TextBase, horizontal: Boolean, constraint: Float): LayoutInfo {
        val s = style(t); val px = ctx.scaleFactor; val wrap = t.wrap.value != E_TextWrap.NoWrap
        if (horizontal) {
            val full = measure(t.content(), s, false).size.width / px
            val min = when {
                t.overflow.value == E_TextOverflow.Elide -> minOf(full, measure(DOTS, s, false).size.width / px)
                !wrap -> full
                t.wrap.value == E_TextWrap.WordWrap -> measurer.let { minOf(full, longestWord(t.content(), s) / px) }
                else -> 0f
            }
            return LayoutInfo(min = ceil(min), preferred = ceil(full))
        }
        val w = if (constraint >= 0f) constraint else t.width.value
        val h = ceil(measure(t.content(), s, wrap, if (wrap) (w * px).toInt().coerceAtLeast(0) else Constraints.Infinity, t.most).size.height / px)
        return LayoutInfo(min = h, preferred = h)
    }
    private fun longestWord(a: AnnotatedString, s: TextStyle) = a.text.split(' ', '\n').maxOf { measure(AnnotatedString(it), s, false).size.width }.toFloat()

    /** The text as it is drawn in a box of this many pixels, and where its first line starts. */
    fun lay(t: TextBase, width: Float, height: Float): Pair<TextLayoutResult, Offset> {
        val s = style(t); val wrap = t.wrap.value != E_TextWrap.NoWrap; val elide = t.overflow.value == E_TextOverflow.Elide; val text = t.content()
        val lines = if (!elide) t.most else if (!wrap) 1 else (height / measure(DOTS, s, false).size.height).toInt().coerceIn(1, t.most)
        val w = ceil(width).toInt().coerceAtLeast(0)
        val r = measurer.measure(text, s, if (elide) TextOverflow.Ellipsis else if (t.most < Int.MAX_VALUE) TextOverflow.Clip else TextOverflow.Visible, softWrap = wrap, maxLines = lines, constraints = if (wrap || elide) Constraints(minWidth = w, maxWidth = w) else Constraints(minWidth = w), density = ctx.density)
        val spare = height - r.size.height
        val x = if (r.size.width > w) when (t.horizontal_alignment.value) { E_TextHorizontalAlignment.Center -> (width - r.size.width) / 2; E_TextHorizontalAlignment.Right, E_TextHorizontalAlignment.End -> width - r.size.width; else -> 0f } else 0f
        return r to Offset(x, when (t.vertical_alignment.value) { E_TextVerticalAlignment.Center -> spare / 2; E_TextVerticalAlignment.Bottom -> spare; else -> 0f })
    }
    private companion object { val DOTS = AnnotatedString("…") }
}

// What: pure layout info for a text: its single-line width and longest-word minimum horizontally, and its height at
// an assigned width vertically, measured through Compose's text engine with the app's font and density.
// Why: a box layout must know how tall wrapped text is before it measures each child once.
package screensonce.runtime

// What: `android.graphics.Paint` reports the requested typeface's own metrics.
// Why: Slint takes every line's height ratio from the requested font even when fallback glyphs draw.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Paint } from 'android/graphics';
// ```
import android.graphics.Paint

// What: `androidx.compose.material3.LocalTextStyle` supplies the font family the app draws text with.
// Why: `rememberSlintTextMetrics` measures with the same style the Text composable later draws.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
// What: `androidx.compose.runtime.Composable` and `remember` cache one metrics object per composition.
// Why: the TextMeasurer is expensive and must be kept across frames.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.platform.LocalDensity` supplies the device density and font scale.
// Why: sp sizes scale by the system font scale as Android requires.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.platform.LocalFontFamilyResolver` resolves the style's font family to its typeface.
// Why: the font's own line height ratio must be read from the face Slint would request.
import androidx.compose.ui.platform.LocalFontFamilyResolver
// What: `androidx.compose.ui.text.TextMeasurer` and `rememberTextMeasurer` measure text without drawing it.
// Why: Slint's info functions need text width and height before Compose lays out the cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMeasurer, rememberTextMeasurer } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.rememberTextMeasurer
// What: `androidx.compose.ui.text.TextStyle` carries the font, weight, size and line height.
// Why: measurement must use the same style as the drawn text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.text.font.FontFamily` and `FontWeight` select the typeface and weight.
// Why: Slint's text properties map onto those Compose values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontFamily, FontWeight } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontSynthesis
import androidx.compose.ui.text.font.FontWeight
// What: `androidx.compose.ui.text.style.TextMotion` turns on Android's linear subpixel advances.
// Why: Slint lays text out with fractional advances, so measurement must use the same motion setting.
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.text.style.TextMotion
// What: `androidx.compose.ui.text.style.TextOverflow` chooses clipping for text too long for its width.
// Why: Slint's default overflow is clip.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextOverflow
// What: `androidx.compose.ui.unit.Constraints` and `sp` build the width limit and text size.
// Why: measure returns pixels for a width in pixels and a size in sp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import kotlin.math.roundToInt

// What: `class SlintTextMetrics` holds the Compose text measurer, density and base style one screen uses.
// Why: pure `infoH` and `infoV` need the same font and scale as the drawn Text, without reading composition locals
// inside a measure pass.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTextMetrics { constructor(measurer: TextMeasurer, density: Density, baseStyle: TextStyle) {} }
// ```
class SlintTextMetrics(
    // The Compose text measurer used for every text info query.
    internal val measurer: TextMeasurer,
    // The density and font scale whose pixels the measurements use.
    internal val density: Density,
    // The text style whose font family every measured text inherits.
    internal val baseStyle: TextStyle,
    // The requested font's natural line height ratio, or NaN when no face answered.
    internal val naturalLineHeightRatio: Float = Float.NaN,
) {
    // What: `fun textStyle(fontSize, fontWeight, letterSpacing, fontItalic, lineHeightFactor)` builds the style for one text.
    // Why: size is in sp so the system text scale changes it, letter spacing is zero unless written,
    // and the line height is the requested font's natural ratio times any written factor,
    // so fallback glyphs of another script share the line box Slint gives them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // textStyle(fontSize, fontWeight, letterSpacing, fontItalic = false, lineHeightFactor = 1) {
    //   const factor = Number.isFinite(lineHeightFactor) && lineHeightFactor >= 0 ? lineHeightFactor : 1;
    //   const lineHeight = Number.isNaN(this.naturalLineHeightRatio) ? undefined : `${this.naturalLineHeightRatio * factor}em`;
    //   return { ...this.baseStyle, fontSize: fontSize.sp, fontWeight: FontWeight(fontWeight), fontStyle: fontItalic ? 'italic' : 'normal', letterSpacing: letterSpacing.sp, lineHeight };
    // }
    // ```
    internal fun textStyle(
        fontSize: Float,
        fontWeight: Int,
        letterSpacing: Float,
        fontItalic: Boolean = false,
        lineHeightFactor: Float = 1f,
    ): TextStyle {
        // Negative and non-finite factors behave like the natural one, as Slint resolves them.
        val factor = if (lineHeightFactor.isFinite() && lineHeightFactor >= 0f) lineHeightFactor else 1f
        // The font's own ratio in em units, or unspecified when no ratio was read.
        val lineHeight = if (naturalLineHeightRatio.isNaN()) {
            TextUnit.Unspecified
        } else {
            (naturalLineHeightRatio * factor).em
        }
        return baseStyle.copy(
            fontSize = fontSize.sp,
            fontWeight = FontWeight(fontWeight),
            fontStyle = if (fontItalic) FontStyle.Italic else FontStyle.Normal,
            letterSpacing = letterSpacing.sp,
            lineHeight = lineHeight,
            lineHeightStyle = if (lineHeight == TextUnit.Unspecified) null else LineHeightStyle(
                alignment = LineHeightStyle.Alignment.Proportional,
                trim = LineHeightStyle.Trim.None,
                mode = LineHeightStyle.Mode.Fixed,
            ),
            textMotion = TextMotion.Animated,
        )
    }
}

// What: `naturalLineHeightRatio(typeface)` reads one typeface's ascent, descent and leading as a line-height ratio.
// Why: Slint stretches every run of a text to the requested font's ratio, not to each fallback face's own box.
//
// In TS you'd write (pseudocode):
// ```ts
// function naturalLineHeightRatio(typeface: unknown): number { ... }
// ```
private fun naturalLineHeightRatio(typeface: Any?): Float {
    // A missing or non-Android typeface leaves the line height unspecified as before.
    val androidTypeface = typeface as? android.graphics.Typeface ?: return Float.NaN
    // A large text size keeps the integer font metrics accurate before dividing by it.
    val paint = Paint()
    paint.typeface = androidTypeface
    val referenceSize = 1000f
    paint.textSize = referenceSize
    val metrics = paint.fontMetrics
    val ratio = (metrics.descent - metrics.ascent + metrics.leading) / referenceSize
    // A non-positive ratio cannot make a line box.
    if (ratio <= 0f) return Float.NaN
    return ratio
}

// What: `fun rememberSlintTextMetrics(fontFamily)` returns the one text metrics object for a composition.
// Why: the measurer caches text layouts and must stay across frames while following the current density and style.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function rememberSlintTextMetrics(fontFamily?: FontFamily): SlintTextMetrics {
//   const measurer = rememberTextMeasurer(); const density = LocalDensity.current; const style = LocalTextStyle.current;
//   return remember(measurer, density, style, fontFamily) { new SlintTextMetrics(measurer, density, style); };
// }
// ```
@Composable
fun rememberSlintTextMetrics(fontFamily: FontFamily? = null): SlintTextMetrics {
    // The cached Compose text measurer.
    val measurer = rememberTextMeasurer()
    // The local density and font scale.
    val density = LocalDensity.current
    // The local text style carrying the app's font and line settings.
    val inheritedStyle = LocalTextStyle.current
    // What: `style` is the inherited style with the requested font family, when one is given.
    // Why: a generated screen may pass its font explicitly without wrapping the tree in LocalTextStyle.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const style = fontFamily === null ? inheritedStyle : { ...inheritedStyle, fontFamily };
    // ```
    val style = remember(inheritedStyle, fontFamily) {
        if (fontFamily == null) inheritedStyle else inheritedStyle.copy(fontFamily = fontFamily)
    }
    // The font family resolver turns the style's family into the face Slint would request.
    val fontResolver = LocalFontFamilyResolver.current
    // The resolved family, or the default family when the style names none.
    val requestedFamily = style.fontFamily ?: FontFamily.Default
    // The resolved typeface value; Android answers with android.graphics.Typeface.
    val resolvedTypeface = fontResolver.resolve(
        requestedFamily,
        FontWeight.Normal,
        FontStyle.Normal,
        FontSynthesis.All,
    ).value
    // The requested face's natural line height ratio.
    val lineHeightRatio = remember(resolvedTypeface) { naturalLineHeightRatio(resolvedTypeface) }
    return remember(measurer, density, style, lineHeightRatio) {
        SlintTextMetrics(measurer, density, style, lineHeightRatio)
    }
}

// What: `fun textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap)` returns a text's horizontal budget.
// Why: a horizontal layout solves the width from the single-line width, or from the longest word when it wraps.
//
// In TS you'd write (pseudocode):
// ```ts
// function textInfoH(metrics, text, fontSize, fontWeight = 400, letterSpacing = 0, wrap = false): LayoutInfo
// ```
fun textInfoH(
    // The text measurer, density and style to measure with.
    metrics: SlintTextMetrics,
    // The characters drawn.
    text: String,
    // The font size in sp at the default text scale.
    fontSize: Float,
    // The font weight from 100 to 900.
    fontWeight: Int = 400,
    // Extra letter spacing in sp.
    letterSpacing: Float = 0f,
    // Whether the text wraps at word boundaries.
    wrap: Boolean = false,
    // Whether the text draws in the italic face.
    fontItalic: Boolean = false,
    // The written line height multiplier.
    lineHeightFactor: Float = 1f,
): LayoutInfo {
    if (text.isEmpty()) {
        // An empty text asks for no room in either direction.
        return LayoutInfo()
    }
    val style = metrics.textStyle(fontSize, fontWeight, letterSpacing, fontItalic, lineHeightFactor)
    // What: `singleLine` is the unconstrained single-line measurement of the whole text.
    // Why: its width is the preferred horizontal size on both wrapped and unwrapped text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const singleLine = metrics.measurer.measure(text, style, overflow = Clip, softWrap = false, maxLines = 1);
    // ```
    val singleLine = metrics.measurer.measure(
        text = text,
        style = style,
        overflow = TextOverflow.Clip,
        softWrap = false,
        maxLines = 1,
    )
    // The preferred width in logical pixels.
    val preferred = singleLine.size.width.toFloat() / metrics.density.density
    // What: `min` is the paragraph's minimum intrinsic width when the text wraps, otherwise its single-line width.
    // Why: a wrapped text may shrink to its longest unbreakable fragment, including one character of Chinese.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let min = preferred;
    // if (wrap) { min = singleLine.multiParagraph.minIntrinsicWidth / metrics.density.density; }
    // ```
    val min = if (wrap) {
        singleLine.multiParagraph.minIntrinsicWidth / metrics.density.density
    } else {
        preferred
    }
    return LayoutInfo(
        min = min,
        preferred = preferred,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 0f,
    )
}

// What: `fun textInfoV(metrics, text, fontSize, assignedWidth, fontWeight, letterSpacing, wrap)` returns a text's
// vertical budget at the width its parent assigned.
// Why: wrapped text's height changes with width, so the layout asks before measuring the cell once.
//
// In TS you'd write (pseudocode):
// ```ts
// function textInfoV(metrics, text, fontSize, assignedWidth, fontWeight = 400, letterSpacing = 0, wrap = false): LayoutInfo
// ```
fun textInfoV(
    // The text measurer, density and style to measure with.
    metrics: SlintTextMetrics,
    // The characters drawn.
    text: String,
    // The font size in sp at the default text scale.
    fontSize: Float,
    // The width assigned by the parent in logical pixels, or NaN when unknown.
    assignedWidth: Float,
    // The font weight from 100 to 900.
    fontWeight: Int = 400,
    // Extra letter spacing in sp.
    letterSpacing: Float = 0f,
    // Whether the text wraps at word boundaries.
    wrap: Boolean = false,
    // Whether the text draws in the italic face.
    fontItalic: Boolean = false,
    // Most lines the text may take; zero or less leaves the count open.
    maxLines: Int = 0,
    // The written line height multiplier.
    lineHeightFactor: Float = 1f,
): LayoutInfo {
    if (text.isEmpty()) {
        return LayoutInfo()
    }
    val style = metrics.textStyle(fontSize, fontWeight, letterSpacing, fontItalic, lineHeightFactor)
    // What: `constraints` limits the line width when the parent's width is finite.
    // Why: wrapped text computes its height at that width; unbounded text uses its single-line height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const constraints = Number.isFinite(assignedWidth)
    //   ? { maxWidth: Math.round(assignedWidth * density.density) }
    //   : { maxWidth: Infinity };
    // ```
    val constraints = if (assignedWidth.isFinite() && assignedWidth >= 0f) {
        Constraints(maxWidth = (assignedWidth * metrics.density.density).roundToInt())
    } else {
        Constraints()
    }
    // What: `measured` lays out the text at the assigned width.
    // Why: its height is the vertical minimum and preferred size of the cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measured = metrics.measurer.measure(text, style, overflow = Clip, softWrap = wrap, maxLines = wrap ? Infinity : 1, constraints);
    // ```
    // The line cap Compose lays out: the written limit when positive, else one line or every line.
    val lineLimit = when {
        maxLines > 0 -> maxLines
        wrap -> Int.MAX_VALUE
        else -> 1
    }
    val measured = metrics.measurer.measure(
        text = text,
        style = style,
        overflow = TextOverflow.Clip,
        softWrap = wrap,
        maxLines = lineLimit,
        constraints = constraints,
    )
    // The text's height in logical pixels.
    val height = measured.size.height.toFloat() / metrics.density.density
    return LayoutInfo(
        min = height,
        preferred = height,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 0f,
    )
}

// What: `class SlintText` is one text's pure layout-info source built from its characters and font settings.
// Why: a generated text state or a test screen passes it to a Cell without measuring anything in composition.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintText { constructor(metrics, text, fontSize, fontWeight = 400, letterSpacing = 0, wrap = false) {}
//   infoH(h) { return textInfoH(...); } infoV(w) { return textInfoV(...); } }
// ```
class SlintText(
    // The text measurer, density and style to measure with.
    private val metrics: SlintTextMetrics,
    // The characters drawn.
    private val text: String,
    // The font size in sp at the default text scale.
    private val fontSize: Float,
    // The font weight from 100 to 900.
    private val fontWeight: Int = 400,
    // Extra letter spacing in sp.
    private val letterSpacing: Float = 0f,
    // Whether the text wraps at word boundaries.
    private val wrap: Boolean = false,
    // Whether the text draws in the italic face.
    private val fontItalic: Boolean = false,
    // Most lines the text may take; zero or less leaves the count open.
    private val maxLines: Int = 0,
    // The written line height multiplier.
    private val lineHeightFactor: Float = 1f,
) : SlintLayoutInfoSource {
    // What: `override fun infoH(ownHeight)` answers the text's horizontal budget.
    // Why: a text's width does not depend on its height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight?: number): LayoutInfo { return textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, lineHeightFactor); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo =
        textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, lineHeightFactor)

    // What: `override fun infoV(assignedWidth)` answers the text's height at the width its parent solved.
    // Why: wrapped lines make height a function of width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth: number): LayoutInfo { return textInfoV(metrics, text, fontSize, assignedWidth, fontWeight, letterSpacing, wrap, fontItalic, maxLines, lineHeightFactor); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo =
        textInfoV(metrics, text, fontSize, assignedWidth, fontWeight, letterSpacing, wrap, fontItalic, maxLines, lineHeightFactor)
}

// What: pure layout info for a text: its single-line width and longest-word minimum horizontally, and its height at
// an assigned width vertically, measured through Compose's text engine with the app's font and density.
// Why: a box layout must know how tall wrapped text is before it measures each child once.
package screensonce.runtime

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
// What: `compositionLocalOf` creates a value inherited through a composition without a parameter.
// Why: a list of generated rows shares one text metrics object instead of making one per row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from '@compose/runtime';
// ```
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.remember
// What: `androidx.compose.ui.platform.LocalDensity` supplies the device density and font scale.
// Why: sp sizes scale by the system font scale as Android requires.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFontFamilyResolver
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.text.TextMeasurer` measures text without drawing it.
// Why: Slint's info functions need text width and height before Compose lays out the cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMeasurer } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextMeasurer
// What: `androidx.compose.ui.text.TextLayoutResult` holds a measured text's lines and sizes.
// Why: the height info and the drawing reuse one layout result, so the cached value needs its type.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult
// What: `androidx.compose.ui.text.TextStyle` carries the font, weight, size and line height.
// Why: measurement must use the same style as the drawn text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.text.style.TextAlign` places lines horizontally inside a measured width.
// Why: a centered or end-aligned max-lines text must draw its lines where its layout placed them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextAlign
// What: `androidx.compose.ui.text.font.FontFamily` and `FontWeight` select the typeface and weight.
// Why: Slint's text properties map onto those Compose values.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontFamily, FontWeight } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
// What: `androidx.compose.ui.text.style.TextMotion` turns on Android's linear subpixel advances.
// Why: Slint lays text out with fractional advances, so measurement must use the same motion setting.
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.LineHeightStyle
import androidx.compose.ui.text.style.TextMotion
// What: `androidx.compose.ui.text.style.TextOverflow` chooses clipping for text too long for its width.
// Why: the measurer's clip mode lays a text out whole, and drawing maps Slint's overflow through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextOverflow as ComposeTextOverflow
// What: `androidx.compose.ui.unit.Constraints` and `sp` build the width limit and text size.
// Why: measure returns pixels for a width in pixels and a size in sp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp
// What: `kotlin.math.ceil` rounds a fractional length up to the next whole number.
// Why: Slint ceilings a text's line height and an empty text's width to whole logical pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ceil } from 'kotlin/math';
// ```
import kotlin.math.ceil
import kotlin.math.roundToInt

// What: `enum class SlintTextOverflow` is Slint's text overflow, named apart from Compose's own `TextOverflow`.
// Why: a text's `overflow` property holds it, and the layout info reads it to shrink an elided text to its dots
// without the two enums colliding once the support files travel together; it stands here so the support module also
// compiles on its own.
//
// In TS you'd write (pseudocode):
// ```ts
// enum SlintTextOverflow { Clip, Elide }
// ```
enum class SlintTextOverflow {
    // Cut off at the edge.
    Clip,
    // Cut off with an ellipsis.
    Elide,
}

// What: `FLOAT_ROUNDING_SHARE` is the share of a length that counts as an error of 32-bit arithmetic.
// Why: a few multiplications of 32-bit numbers are off by less than a millionth of the value; this is ten times as much,
// and still below a thousandth of a pixel for a whole paragraph.
//
// In TS you'd write (pseudocode):
// ```ts
// const FLOAT_ROUNDING_SHARE = 1e-5;
// ```
private const val FLOAT_ROUNDING_SHARE = 1e-5f

// What: `internal fun wholePixelsUp(fractional)` rounds a length up to whole pixels and forgives an arithmetic error.
// Why: a 20 sp line at 130 percent comes out as 26.000002, and a plain `ceil` would make every such line 27 pixels high.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholePixelsUp(fractional: number): number { return Math.ceil(fractional - fractional * FLOAT_ROUNDING_SHARE); }
// ```
internal fun wholePixelsUp(fractional: Float): Float = ceil(fractional - fractional * FLOAT_ROUNDING_SHARE)

// What: `NATURAL_LINE_HEIGHT_PROBE_SIZE` is the text size whose measured line height gives a font's natural ratio.
// Why: measuring at a large size makes the whole-pixel rounding of the probe negligible when the ratio scales a
// smaller text, so a line-height factor lands on the same line height Slint computes.
private const val NATURAL_LINE_HEIGHT_PROBE_SIZE: Float = 1000f

// What: `NaturalLineHeightKey` identifies the font whose natural line height ratio is cached.
// Why: the ratio depends on the family, weight and italic face, not on the text size it is applied to.
private data class NaturalLineHeightKey(
    // The host-resolved family, or null for the metrics base style.
    val fontFamily: FontFamily?,
    // The font weight from 100 to 900.
    val fontWeight: Int,
    // Whether the italic face is used.
    val fontItalic: Boolean,
)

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
    // Resolves a written family name and variations to the host's family, or null to keep the base style's family.
    // Why: a layout measures a text before its composable installs a resolved family, and that measurement must
    // still use the font the text draws with instead of falling back to the base style's family.
    internal val fontFamilyResolver: (String, List<String>) -> FontFamily? = { _, _ -> null },
) {
    // What: `fun textStyle(fontSize, fontWeight, letterSpacing, fontItalic)` builds the style for one text.
    // Why: size is in sp so the system text scale changes it, letter spacing is zero unless written,
    // and the line height the app's theme sets is left out, as Slint uses the font's own height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // textStyle(fontSize, fontWeight, letterSpacing, fontItalic = false) {
    //   return { ...this.baseStyle, fontSize: fontSize.sp, fontWeight: FontWeight(fontWeight), fontStyle: fontItalic ? 'italic' : 'normal', letterSpacing: letterSpacing.sp, lineHeight: undefined };
    // }
    // ```
    // What: `naturalLineHeightRatios` caches each font's natural line height divided by its text size.
    // Why: measuring the ratio once per font keeps a line-height factor cheap while matching Slint's arithmetic.
    private val naturalLineHeightRatios = HashMap<NaturalLineHeightKey, Float>()

    // What: `naturalLineHeightRatio` returns one font's natural line height as a ratio of its text size.
    // Why: Slint's `line-height-factor` multiplies the font's natural line height, and Compose takes a line height
    // as a length in sp instead.
    private fun naturalLineHeightRatio(
        fontWeight: Int,
        fontItalic: Boolean,
        fontFamily: FontFamily?,
    ): Float {
        // The font whose ratio is cached or measured.
        val key = NaturalLineHeightKey(fontFamily = fontFamily, fontWeight = fontWeight, fontItalic = fontItalic)
        // Return the ratio already measured for this font.
        naturalLineHeightRatios[key]?.let { return it }
        // What: `probeDensity` keeps the device density while fixing the text scale at 100 percent.
        // Why: Android's non-linear text scaling changes how a huge probe size converts to pixels, so the probe
        // must measure at the neutral scale to give the font's true ratio at every system text size.
        val probeDensity = Density(density.density, 1f)
        // The style at the probe size with the font's own natural line height.
        val probeStyle = baseStyle.copy(
            fontFamily = fontFamily ?: baseStyle.fontFamily,
            fontSize = NATURAL_LINE_HEIGHT_PROBE_SIZE.sp,
            fontWeight = FontWeight(fontWeight),
            fontStyle = if (fontItalic) FontStyle.Italic else FontStyle.Normal,
            letterSpacing = 0.sp,
            lineHeight = TextUnit.Unspecified,
            textMotion = TextMotion.Animated,
        )
        // Measure one unbreakable line at the probe size.
        val measured = measurer.measure(
            text = "A",
            style = probeStyle,
            overflow = ComposeTextOverflow.Clip,
            softWrap = false,
            maxLines = 1,
            density = probeDensity,
        )
        // The measured line height in logical pixels at 100 percent text scale.
        val logicalHeight = measured.size.height.toFloat() / probeDensity.density
        // A font that could not be measured keeps the natural height Slint uses for a missing face.
        val ratio = if (logicalHeight > 0f) logicalHeight / NATURAL_LINE_HEIGHT_PROBE_SIZE else 1f
        // Cache the ratio for the next text of this font.
        naturalLineHeightRatios[key] = ratio
        return ratio
    }

    // What: `lineHeight` maps Slint's factor to Compose's line-height unit.
    // Why: a factor of one leaves Compose's own natural line height; a negative or non-finite factor behaves like
    // one, as Slint's `resolve_line_height_factor` does.
    private fun lineHeight(
        fontSize: Float,
        fontWeight: Int,
        fontItalic: Boolean,
        fontFamily: FontFamily?,
        lineHeightFactor: Float,
    ): TextUnit {
        // Slint treats negative and non-finite factors as the natural line height.
        if (!lineHeightFactor.isFinite() || lineHeightFactor < 0f || lineHeightFactor == 1f) {
            return TextUnit.Unspecified
        }
        // A zero factor collapses lines to nothing, as Slint's zero does.
        if (lineHeightFactor == 0f) {
            return 0.sp
        }
        // The natural line height is the ratio of the measured font times this text's size.
        val naturalHeight = fontSize * naturalLineHeightRatio(fontWeight, fontItalic, fontFamily)
        // Snap the product to a quarter unit so a factor that multiplies back to a whole line height does not round each drawn line up a pixel.
        val snapped = kotlin.math.round((naturalHeight * lineHeightFactor) * 4f) / 4f
        return snapped.sp
    }

    // What: `internal fun naturalLineHeight(fontSize, fontWeight, fontItalic, fontFamily, lineHeightFactor)` returns one line's fractional height in logical pixels before Slint's ceiling.
    // Why: Compose rounds a laid-out paragraph's height to whole pixels, so textInfoV needs the font's fractional line height to round up as Slint does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // naturalLineHeight(fontSize, fontWeight, fontItalic, fontFamily, lineHeightFactor) {
    //   if (!Number.isFinite(lineHeightFactor) || lineHeightFactor < 0) lineHeightFactor = 1;
    //   if (lineHeightFactor === 0) return 0;
    //   const logicalSize = with(this.density, () => fontSize.sp.toDp().value);
    //   return logicalSize * this.naturalLineHeightRatio(fontWeight, fontItalic, fontFamily) * lineHeightFactor;
    // }
    // ```
    internal fun naturalLineHeight(
        // The font size in sp at the default text scale.
        fontSize: Float,
        // The font weight from 100 to 900.
        fontWeight: Int,
        // Whether the italic face is used.
        fontItalic: Boolean,
        // The host-resolved family with its variation axes, or null to inherit the metrics base style.
        fontFamily: FontFamily?,
        // Slint's line-height-factor, one for the font's natural line height.
        lineHeightFactor: Float,
    ): Float {
        // Slint treats negative and non-finite factors as the natural line height, and zero collapses lines.
        val resolvedFactor = if (!lineHeightFactor.isFinite() || lineHeightFactor < 0f) 1f else lineHeightFactor
        if (resolvedFactor == 0f) {
            return 0f
        }
        // The text's logical size after the system text scale, which the natural ratio multiplies.
        val logicalFontSize = with(density) { fontSize.sp.toDp().value }
        return logicalFontSize * naturalLineHeightRatio(fontWeight, fontItalic, fontFamily) * resolvedFactor
    }

    internal fun textStyle(
        fontSize: Float,
        fontWeight: Int,
        letterSpacing: Float,
        fontItalic: Boolean = false,
        // The host-resolved family with its variation axes, or null to inherit the metrics base style.
        fontFamily: FontFamily? = null,
        // Slint's line-height-factor, one for the font's natural line height.
        lineHeightFactor: Float = 1f,
    ): TextStyle {
        // The line height Slint's factor asks for, or unspecified for the font's natural height.
        val line = lineHeight(fontSize, fontWeight, fontItalic, fontFamily, lineHeightFactor)
        return baseStyle.copy(
            fontFamily = fontFamily ?: baseStyle.fontFamily,
            fontSize = fontSize.sp,
            fontWeight = FontWeight(fontWeight),
            fontStyle = if (fontItalic) FontStyle.Italic else FontStyle.Normal,
            letterSpacing = letterSpacing.sp,
            lineHeight = line,
            // Slint wraps a word longer than the line at a letter, which Compose's paragraph line break matches.
            lineBreak = LineBreak(LineBreak.Strategy.Simple, LineBreak.Strictness.Normal, LineBreak.WordBreak.Phrase),
            // Slint gives every line, first and last included, the whole factor-scaled line height; Compose's
            // default trims both ends, so a fixed line height with no trim keeps each line whole.
            lineHeightStyle = if (line == TextUnit.Unspecified) {
                baseStyle.lineHeightStyle
            } else {
                LineHeightStyle(
                    LineHeightStyle.Alignment.Center,
                    LineHeightStyle.Trim.None,
                    LineHeightStyle.Mode.Fixed,
                )
            },
            textMotion = TextMotion.Animated,
        )
    }
}

// What: `LocalSlintTextMetrics` is the text metrics object a screen shares with every generated component below it.
// Why: a screen with many rows would otherwise create one text measurer and metrics object per row, though density and text
// style are the same for all of them. Null means the component makes its own.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintTextMetrics = createContext<SlintTextMetrics | null>(null);
// ```
val LocalSlintTextMetrics = compositionLocalOf<SlintTextMetrics?> { null }

// What: `fun rememberSlintTextMetrics(fontFamily, windowFamily, windowVariations)` returns the measuring tool that holds here:
//       the one a list shares with its rows, or the one the window's font cache keeps for these inputs.
// Why: a tool of its own for every part handed each text one after the other, and each made it be measured and composed
//      again: opening Settings composed every text of the page three times.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function rememberSlintTextMetrics(fontFamily?: FontFamily, windowFamily = '', windowVariations: string[] = []): SlintTextMetrics {
//   const shared = useContext(LocalSlintTextMetrics);
//   if (fontFamily === undefined && shared !== null) return shared;
//   const inputs = { fontResolver, direction, density, style, defaultFamily, defaultVariations };
//   return useMemo(() => familyCache?.metricsFor(inputs, make) ?? make(), Object.values(inputs));
// }
// ```
@Composable
fun rememberSlintTextMetrics(
    // A family that replaces the one of the text style, or null to keep that.
    fontFamily: FontFamily? = null,
    // The default family and variations of a window that asks before its own defaults hold; empty keeps the inherited ones.
    windowFamily: String = "",
    windowVariations: List<String> = emptyList(),
): SlintTextMetrics {
    // The host that answers family names and axes, or null when no app supplied one.
    val host: SlintFontHost? = LocalSlintFontHost.current
    // The default family and variations a text without its own request inherits.
    val defaultFamily: String = windowFamily.ifEmpty { LocalSlintDefaultFontFamily.current }
    // The default variation settings of the window.
    val defaultVariations: List<String> = windowVariations.ifEmpty { LocalSlintDefaultFontVariations.current }
    // The cache that keeps one family per name and axes.
    val familyCache: SlintFontFamilyCache? = rememberSlintFontFamilyCache()
    // The local density and font scale.
    val density = LocalDensity.current
    // What: `resolveFamily` answers the family of a text's written name and variations, or null for the base style.
    // Why: pure layout measurement runs before a text's composable installs a resolved family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolveFamily = (name: string, variations: string[]) => {
    //   const effectiveName = name === '' ? defaultFamily : name;
    //   const effectiveVariations = variations.length === 0 ? defaultVariations : variations;
    //   return resolveSlintFontFamily(effectiveName, effectiveVariations, density, host, familyCache);
    // };
    // ```
    val resolveFamily: (String, List<String>) -> FontFamily? = remember(
        host,
        familyCache,
        defaultFamily,
        defaultVariations,
        density,
    ) {
        val resolve: (String, List<String>) -> FontFamily? = { name, variations ->
            resolveSlintFontFamily(
                familyName = if (name.isEmpty()) defaultFamily else name,
                variations = if (variations.isEmpty()) defaultVariations else variations,
                density = density,
                host = host,
                cache = familyCache,
            )
        }
        resolve
    }
    // A screen's shared metrics object serves every component below it that asks for no font override.
    if (fontFamily == null) {
        val shared = LocalSlintTextMetrics.current
        if (shared != null) {
            return shared
        }
    }
    // What Compose's own text measurer is made of.
    val fontResolver = LocalFontFamilyResolver.current
    // The reading direction a text starts with.
    val direction = LocalLayoutDirection.current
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
    return remember(fontResolver, direction, style, resolveFamily) {
        val make = { SlintTextMetrics(TextMeasurer(fontResolver, density, direction), density, style, resolveFamily) }
        // Everything the tool depends on beside the host, whose cache keeps it.
        val inputs = SlintTextMetricsInputs(fontResolver, direction, density, style, defaultFamily, defaultVariations)
        familyCache?.metricsFor(inputs, make) ?: make()
    }
}

// What: `data class SlintTextMetricsInputs` is everything a measuring tool depends on beside its font host.
// Why: two parts of a window whose inputs are equal measure alike, so they share one tool.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintTextMetricsInputs = { fontResolver: FontResolver; direction: 'ltr' | 'rtl'; density: Density; style: TextStyle; defaultFamily: string; defaultVariations: string[] };
// ```
internal data class SlintTextMetricsInputs(
    // Turns a family into the typefaces of the device.
    val fontResolver: FontFamily.Resolver,
    // The reading direction a text starts with.
    val direction: LayoutDirection,
    // The pixel density and text scale.
    val density: Density,
    // The style whose font a text without a request of its own inherits.
    val style: TextStyle,
    // The window's default family.
    val defaultFamily: String,
    // The window's default variation settings.
    val defaultVariations: List<String>,
)

// What: `data class SlintNaturalText` holds a text's natural-width layout and its horizontal layout info.
// Why: a text row can reuse the same natural layout for its width, height and drawing when it fits on one line.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintNaturalText = { layout: TextLayoutResult; ellipsisLayout: TextLayoutResult | null; info: LayoutInfo };
// ```
internal data class SlintNaturalText(
    // The single-line layout of the whole text.
    val layout: TextLayoutResult,
    // The ellipsis layout when the text elides, or null otherwise.
    val ellipsisLayout: TextLayoutResult?,
    // The horizontal minimum and preferred sizes the layout solver reads.
    val info: LayoutInfo,
)

// What: `data class SlintWrappedText` holds a wrapped layout at one width and its vertical layout info.
// Why: the height asked by the layout and the drawing share this one measured result.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintWrappedText = { layout: TextLayoutResult; info: LayoutInfo };
// ```
internal data class SlintWrappedText(
    // The wrapped layout of the whole text at the width it was given.
    val layout: TextLayoutResult,
    // The vertical minimum and preferred sizes the layout solver reads.
    val info: LayoutInfo,
)

// What: `fun measureNaturalText(...)` measures one text at its unconstrained natural width.
// Why: the horizontal budget and one-line drawing need the same natural layout, measured once.
//
// In TS you'd write (pseudocode):
// ```ts
// function measureNaturalText(metrics, text, fontSize, fontWeight = 400, letterSpacing = 0, wrap = false, fontItalic = false, fontFamily = null, overflow = Clip, lineHeightFactor = 1, textAlign = null): SlintNaturalText
// ```
internal fun measureNaturalText(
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
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    fontFamily: FontFamily? = null,
    // How text too long for its box is cut; elision lets a cell shrink below the whole text.
    overflow: SlintTextOverflow = SlintTextOverflow.Clip,
    // Slint's line-height-factor, one for the font's natural line height.
    lineHeightFactor: Float = 1f,
    // Horizontal alignment inside a measured cell, or null to keep the style's default.
    textAlign: TextAlign? = null,
): SlintNaturalText {
    // Slint measures an empty Text as one space: its width is the space advance and its line keeps the font height.
    val measuringText = if (text.isEmpty()) " " else text
    var style = metrics.textStyle(fontSize, fontWeight, letterSpacing, fontItalic, fontFamily, lineHeightFactor)
    // Apply any alignment the max-lines drawing needs without changing the natural width.
    if (textAlign != null) {
        style = style.copy(textAlign = textAlign)
    }
    // What: `singleLine` is the unconstrained single-line measurement of the whole text.
    // Why: its width is the preferred horizontal size on both wrapped and unwrapped text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const singleLine = metrics.measurer.measure(measuringText, style, overflow = Clip, softWrap = false, maxLines = 1);
    // ```
    // Count this natural-width layout so a scroll test reports each text's layouts and widths.
    SlintMeasurement.recordTextLayout(text = text, width = Float.POSITIVE_INFINITY, origin = "natural")
    val singleLine = metrics.measurer.measure(
        text = measuringText,
        style = style,
        overflow = ComposeTextOverflow.Clip,
        softWrap = false,
        maxLines = 1,
        density = metrics.density,
    )
    // The preferred width in logical pixels, rounded up for empty text as Slint ceils every preferred width.
    val measuredWidth = singleLine.size.width.toFloat() / metrics.density.density
    val preferred = if (text.isEmpty()) ceil(measuredWidth) else measuredWidth
    // What: `min` is the paragraph's minimum intrinsic width when the text wraps, the ellipsis width when it elides,
    // otherwise its single-line width.
    // Why: a wrapped text may shrink to its longest unbreakable fragment, while an elided text may shrink until only
    // its dots remain; Slint gives an empty wrapped text a zero minimum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let min = preferred;
    // if (overflow === Elide) { min = Math.ceil(Math.min(preferred, measure('…'))); }
    // else if (wrap) { min = text === '' ? 0 : singleLine.multiParagraph.minIntrinsicWidth / metrics.density.density; }
    // ```
    var ellipsisLayout: TextLayoutResult? = null
    val min = if (overflow == SlintTextOverflow.Elide) {
        // What: `ellipsis` is the measured advance of the dots Slint keeps as the least width of an elided text.
        // Why: Slint's minimum for an elided text is the ellipsis width, so a row's other cells keep their room as it cuts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ellipsis = metrics.measurer.measure('…', style, overflow = Clip, softWrap = false, maxLines = 1);
        // ```
        val ellipsis = metrics.measurer.measure(
            text = "…",
            style = style,
            overflow = ComposeTextOverflow.Clip,
            softWrap = false,
            maxLines = 1,
            density = metrics.density,
        )
        ellipsisLayout = ellipsis
        val ellipsisWidth = ellipsis.size.width.toFloat() / metrics.density.density
        ceil(minOf(preferred, ellipsisWidth))
    } else if (wrap) {
        if (text.isEmpty()) 0f else singleLine.multiParagraph.minIntrinsicWidth / metrics.density.density
    } else {
        preferred
    }
    val info = LayoutInfo(
        min = min,
        preferred = preferred,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 0f,
    )
    return SlintNaturalText(layout = singleLine, ellipsisLayout = ellipsisLayout, info = info)
}

// What: `fun textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap, overflow)` returns a text's horizontal budget.
// Why: a horizontal layout solves the width from the single-line width, or from the longest word when it wraps, while an
// elided text may shrink to its ellipsis so the cell left for it can cut it with dots.
//
// In TS you'd write (pseudocode):
// ```ts
// function textInfoH(metrics, text, fontSize, fontWeight = 400, letterSpacing = 0, wrap = false, overflow = Clip): LayoutInfo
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
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    fontFamily: FontFamily? = null,
    // How text too long for its box is cut; elision lets a cell shrink below the whole text.
    overflow: SlintTextOverflow = SlintTextOverflow.Clip,
    // Slint's line-height-factor, one for the font's natural line height.
    lineHeightFactor: Float = 1f,
): LayoutInfo = measureNaturalText(
    metrics = metrics,
    text = text,
    fontSize = fontSize,
    fontWeight = fontWeight,
    letterSpacing = letterSpacing,
    wrap = wrap,
    fontItalic = fontItalic,
    fontFamily = fontFamily,
    overflow = overflow,
    lineHeightFactor = lineHeightFactor,
).info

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
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    fontFamily: FontFamily? = null,
    // Slint's line-height-factor, one for the font's natural line height.
    lineHeightFactor: Float = 1f,
): LayoutInfo {
    // Slint measures an empty Text as one space, so its line keeps the font's line height.
    val measuringText = if (text.isEmpty()) " " else text
    val style = metrics.textStyle(fontSize, fontWeight, letterSpacing, fontItalic, fontFamily, lineHeightFactor)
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
    // const measured = metrics.measurer.measure(text, style, overflow = Clip, softWrap = wrap, maxLines = lineLimit, constraints);
    // ```
    // The line cap Compose lays out: the written limit when positive, else one line or every line.
    val lineLimit = when {
        maxLines > 0 -> maxLines
        wrap -> Int.MAX_VALUE
        else -> 1
    }
    SlintMeasurement.recordTextLayout(text = text, width = assignedWidth, origin = "height")
    val measured = metrics.measurer.measure(
        text = measuringText,
        style = style,
        overflow = ComposeTextOverflow.Clip,
        softWrap = wrap,
        maxLines = lineLimit,
        constraints = constraints,
        density = metrics.density,
    )
    return textHeightInfo(
        metrics = metrics,
        layoutHeightPx = measured.size.height.toFloat(),
        lineCount = measured.lineCount,
        fontSize = fontSize,
        fontWeight = fontWeight,
        fontItalic = fontItalic,
        fontFamily = fontFamily,
        lineHeightFactor = lineHeightFactor,
    )
}

// What: `fun textHeightInfo(...)` turns one measured paragraph height and line count into a vertical budget.
// Why: the plain wrapped info and the capped max-lines info must round Slint's height the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// function textHeightInfo(metrics, layoutHeightPx, lineCount, fontSize, fontWeight, fontItalic, fontFamily, lineHeightFactor): LayoutInfo
// ```
internal fun textHeightInfo(
    // The text measurer, density and style that measured the layout.
    metrics: SlintTextMetrics,
    // Compose's whole-pixel height of the lines that are kept, in pixels.
    layoutHeightPx: Float,
    // The number of lines that take room.
    lineCount: Int,
    // The font size in sp at the default text scale.
    fontSize: Float,
    // The font weight from 100 to 900.
    fontWeight: Int,
    // Whether the text draws in the italic face.
    fontItalic: Boolean,
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    fontFamily: FontFamily?,
    // Slint's line-height-factor, one for the font's natural line height.
    lineHeightFactor: Float,
): LayoutInfo {
    // Compose's whole-pixel height of the laid-out lines in logical pixels.
    val measuredHeight = layoutHeightPx / metrics.density.density
    // What: `fractionalHeight` is Slint's unrounded height: the font's natural line height times the laid-out line count.
    // Why: Slint ceils the whole paragraph's fractional line height, while Compose rounds each drawn line to a whole pixel and can differ by one pixel per line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fractionalHeight = metrics.naturalLineHeight(fontSize, fontWeight, fontItalic, fontFamily, lineHeightFactor) * lineCount;
    // const height = lineHeightFactor === 0 ? 0 : (lineHeightFactor === 1 ? Math.max(measuredHeight, wholePixelsUp(fractionalHeight)) : wholePixelsUp(fractionalHeight));
    // ```
    val resolvedFactor = if (!lineHeightFactor.isFinite() || lineHeightFactor < 0f) 1f else lineHeightFactor
    val fractionalHeight = metrics.naturalLineHeight(
        fontSize,
        fontWeight,
        fontItalic,
        fontFamily,
        resolvedFactor,
    ) * lineCount
    // The text's height in logical pixels, ceiled as Slint ceils its whole paragraph line box;
    // natural text also keeps a taller fallback font line drawn by Compose.
    val height = if (resolvedFactor == 0f) {
        0f
    } else if (resolvedFactor == 1f) {
        maxOf(measuredHeight, wholePixelsUp(fractionalHeight))
    } else {
        wholePixelsUp(fractionalHeight)
    }
    return LayoutInfo(
        min = height,
        preferred = height,
        max = Float.POSITIVE_INFINITY,
        minPercent = 0f,
        maxPercent = 100f,
        stretch = 0f,
    )
}

// What: `fun maxLinesHeightInfo(...)` derives the vertical budget of a full layout capped at maxLines kept lines.
// Why: a max-lines text lays out every line once so the drawing can plan its cut, while its cell holds only kept lines.
//
// In TS you'd write (pseudocode):
// ```ts
// function maxLinesHeightInfo(metrics, layout, keptLineCount, fontSize, fontWeight, fontItalic, fontFamily, lineHeightFactor): LayoutInfo
// ```
internal fun maxLinesHeightInfo(
    // The text measurer, density and style that measured the layout.
    metrics: SlintTextMetrics,
    // The full layout of the text at its assigned width.
    layout: TextLayoutResult,
    // The number of lines the element keeps.
    keptLineCount: Int,
    // The font size in sp at the default text scale.
    fontSize: Float,
    // The font weight from 100 to 900.
    fontWeight: Int,
    // Whether the text draws in the italic face.
    fontItalic: Boolean,
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    fontFamily: FontFamily?,
    // Slint's line-height-factor, one for the font's natural line height.
    lineHeightFactor: Float,
): LayoutInfo {
    // The pixel height of the lines the element keeps.
    val keptHeightPx = if (keptLineCount >= layout.lineCount) {
        layout.size.height.toFloat()
    } else if (keptLineCount > 0) {
        layout.getLineBottom(keptLineCount - 1)
    } else {
        0f
    }
    return textHeightInfo(
        metrics = metrics,
        layoutHeightPx = keptHeightPx,
        lineCount = keptLineCount,
        fontSize = fontSize,
        fontWeight = fontWeight,
        fontItalic = fontItalic,
        fontFamily = fontFamily,
        lineHeightFactor = lineHeightFactor,
    )
}

// What: `fun measureMaxLinesText(...)` lays a max-lines text out once at its assigned width with every line open.
// Why: the layout's answer gives both the cell height and the drawing its cut plan from one layout.
//
// In TS you'd write (pseudocode):
// ```ts
// function measureMaxLinesText(metrics, text, fontSize, widthPx, fontWeight, letterSpacing, softWrap, fontItalic, maxLines, fontFamily, lineHeightFactor, style, origin): SlintWrappedText
// ```
internal fun measureMaxLinesText(
    // The text measurer, density and style to measure with.
    metrics: SlintTextMetrics,
    // The characters drawn.
    text: String,
    // The font size in sp at the default text scale.
    fontSize: Float,
    // The assigned cell width in pixels, or Constraints.Infinity when unbounded.
    widthPx: Int,
    // The font weight from 100 to 900.
    fontWeight: Int,
    // Extra letter spacing in sp.
    letterSpacing: Float,
    // Whether the text wraps at word boundaries.
    softWrap: Boolean,
    // Whether the text draws in the italic face.
    fontItalic: Boolean,
    // Most lines the element may keep.
    maxLines: Int,
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    fontFamily: FontFamily?,
    // Slint's line-height-factor, one for the font's natural line height.
    lineHeightFactor: Float,
    // The complete text style, including alignment.
    style: TextStyle,
    // The step that asked for this layout, such as a height or the drawing.
    origin: String,
    // The density and font scale this layout is converted with.
    density: Density = metrics.density,
): SlintWrappedText {
    // The width limit the measurer takes; unbounded uses Compose's default infilled constraints.
    val constraints = if (widthPx == Constraints.Infinity) {
        Constraints()
    } else {
        Constraints(maxWidth = widthPx)
    }
    // The logical width reported to a measurement table, or infinity when unbounded.
    val recordedWidth = if (widthPx == Constraints.Infinity) {
        Float.POSITIVE_INFINITY
    } else {
        widthPx.toFloat() / density.density
    }
    // Count this layout so a scroll test reports each text's layouts and widths.
    SlintMeasurement.recordTextLayout(text = text, width = recordedWidth, origin = origin)
    val measured = metrics.measurer.measure(
        text = text,
        style = style,
        overflow = ComposeTextOverflow.Clip,
        softWrap = softWrap,
        maxLines = Int.MAX_VALUE,
        constraints = constraints,
        density = density,
    )
    // The number of lines the element keeps; lines beyond max-lines take no room.
    val keptLineCount = if (maxLines > 0) minOf(maxLines, measured.lineCount) else measured.lineCount
    val info = maxLinesHeightInfo(
        metrics = metrics,
        layout = measured,
        keptLineCount = keptLineCount,
        fontSize = fontSize,
        fontWeight = fontWeight,
        fontItalic = fontItalic,
        fontFamily = fontFamily,
        lineHeightFactor = lineHeightFactor,
    )
    return SlintWrappedText(layout = measured, info = info)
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
    // The host-resolved family with its variation axes, or null to inherit the metrics base style.
    private val fontFamily: FontFamily? = null,
    // Slint's line-height-factor, one for the font's natural line height.
    private val lineHeightFactor: Float = 1f,
    // How text too long for its box is cut; elision lets a cell shrink below the whole text.
    private val overflow: SlintTextOverflow = SlintTextOverflow.Clip,
) : SlintLayoutInfoSource {
    // What: `override fun infoH(ownHeight)` answers the text's horizontal budget.
    // Why: a text's width does not depend on its height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoH(ownHeight?: number): LayoutInfo { return textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic); }
    // ```
    override fun infoH(ownHeight: Float): LayoutInfo =
        textInfoH(metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, fontFamily, overflow)

    // What: `override fun infoV(assignedWidth)` answers the text's height at the width its parent solved.
    // Why: wrapped lines make height a function of width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override infoV(assignedWidth: number): LayoutInfo { return textInfoV(metrics, text, fontSize, assignedWidth, fontWeight, letterSpacing, wrap, fontItalic, maxLines); }
    // ```
    override fun infoV(assignedWidth: Float): LayoutInfo =
        textInfoV(
            metrics,
            text,
            fontSize,
            assignedWidth,
            fontWeight,
            letterSpacing,
            wrap,
            fontItalic,
            maxLines,
            fontFamily,
            lineHeightFactor,
        )
}

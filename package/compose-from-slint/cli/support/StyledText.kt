package screensonce.runtime

// What: `import androidx.compose.material3.LocalTextStyle` is the base text style the app provides.
// Why: styled text keeps the app's font family and replaces only the text motion and line height.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle

// What: `import androidx.compose.foundation.layout.wrapContentHeight` aligns a styled text inside a taller cell.
// Why: Slint's vertical-alignment centers or bottom-aligns the text's own line inside its box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { wrapContentHeight } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.wrapContentHeight

// What: `import androidx.compose.material3.MaterialTheme` provides Material 3's default surface colour.
// Why: a styled text with no colour named takes Material 3's on-surface colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `import androidx.compose.material3.Text as MaterialText` draws styled characters.
// Why: generated Kotlin calls its own `StyledText` composable and this draws the AnnotatedString.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Text as MaterialText } from '@compose/material3';
// ```
import androidx.compose.material3.Text as MaterialText

// What: `import androidx.compose.runtime.Composable` marks a function that draws UI.
// Why: the StyledText support view is called from the generated tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `import androidx.compose.runtime.getValue` lets `by` read the value behind a property.
// Why: the measurer is kept in an observed state and read like a plain property.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a getter reads the value, so there is nothing to import.
// ```
import androidx.compose.runtime.getValue
// What: `import androidx.compose.runtime.mutableStateOf` makes a value whose readers Compose observes.
// Why: sizes that were worked out without the measurer are worked out again when it arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { signal } from '@preact/signals-core';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `import androidx.compose.runtime.setValue` lets `by` write the value behind a property.
// Why: the composable installs the measurer by plain assignment.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a setter writes the value, so there is nothing to import.
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.Modifier` is Compose's per-element configuration chain.
// Why: opacity and screen-reader semantics attach to the styled text through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.graphics.Brush` is a paint: a solid colour or a gradient.
// Why: a StyledText's `default-color` is a brush.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Brush } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Brush

// What: `import androidx.compose.ui.graphics.SolidColor` is a solid brush whose colour can be read.
// Why: the default colour is stored as a brush and drawn as its single colour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.SolidColor

// What: `import androidx.compose.ui.text.AnnotatedString` is Compose's text with styled spans.
// Why: Slint's `styled-text` type and `@markdown` map onto an AnnotatedString.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnnotatedString } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.AnnotatedString

// What: `import androidx.compose.ui.text.SpanStyle` styles one range of characters.
// Why: the written `<u>` tag becomes an underlined span.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SpanStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.SpanStyle

// What: `import androidx.compose.ui.text.buildAnnotatedString` builds styled text from pieces.
// Why: `@markdown` combines plain characters, placeholder arguments and underlined spans.
//
// In TS you'd write (pseudocode):
// ```ts
// import { buildAnnotatedString } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.buildAnnotatedString

// What: `import androidx.compose.ui.text.style.TextAlign` aligns drawn text horizontally.
// Why: Slint's `horizontal-alignment` maps onto Compose's text alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextAlign } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.style.TextAlign
// What: `import androidx.compose.ui.text.font.FontFamily` types the host-resolved font family.
// Why: a styled text draws and measures with the host family and its variation axes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FontFamily } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.font.FontFamily

// What: `import androidx.compose.ui.text.style.TextMotion` selects linear subpixel text advances.
// Why: Slint lays out with fractional advances, which Android's default whole-pixel hinting does not match.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMotion } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextMotion

// What: `import androidx.compose.ui.text.style.TextOverflow` cuts overflowing text.
// Why: styled text has no written overflow property and clips at its cell.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextOverflow as ComposeTextOverflow

// What: `import androidx.compose.ui.text.style.TextDecoration` names the underline decoration.
// Why: the written `<u>` tag underlines the access letter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextDecoration } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextDecoration

// What: `import androidx.compose.ui.unit.TextUnit` and `sp` convert logical numbers to Compose units.
// Why: font sizes are in sp so system text size applies, and an unspecified line height keeps the font's own.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextUnit, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp

// What: `const val MARKDOWN_PLACEHOLDER` is the private-use character Slint uses for `@markdown` interpolations.
// Why: the generator passes the compiler's format string, whose placeholder marks each argument in order.
//
// In TS you'd write (pseudocode):
// ```ts
// const MARKDOWN_PLACEHOLDER = '\uE541';
// ```
private const val MARKDOWN_PLACEHOLDER: Char = '\uE541'

// What: `open class StyledTextState : ItemState()` is a styled text element with its characters and defaults.
// Why: StyledText draws an AnnotatedString with a default colour, size and alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// class StyledTextState extends ItemState { text = new Prop(''); defaultColor = new Prop(null); ... }
// ```
open class StyledTextState : ItemState() {
    // What: `var metrics: SlintTextMetrics?` is the measurer the drawn styled text uses, installed by the composable.
    // Why: layout info must measure the same font, axes and density the styled text draws with.
    // It is observed: a layout keeps the sizes it worked out until something they read changes,
    // and a measurer that arrives late, or a new one after the text size changed, must make them be worked out again.
    var metrics: SlintTextMetrics? by mutableStateOf(null)

    // What: `override fun applyTextMetrics` installs the measurer on this styled text state.
    // Why: a styled text inside a conditional or repeated row measured before its composable still measures with real metrics.
    override fun applyTextMetrics(slintMetrics: SlintTextMetrics) {
        super.applyTextMetrics(slintMetrics)
        metrics = slintMetrics
    }
    // The styled characters drawn, with their spans.
    val text = Prop<AnnotatedString>(AnnotatedString(""))
    // Default text colour as a brush, or null for Material 3's on-surface colour.
    val defaultColor = Prop<Brush?>(null)
    // Default font size in logical pixels at the default text scale.
    val defaultFontSize = Prop(14f)
    // The written default font family name, empty to use the enclosing window default.
    val defaultFontFamily = Prop("")
    // The written default OpenType variation settings, empty to use the enclosing window default.
    val defaultFontVariations = Prop<List<String>>(emptyList())
    // The family the styled text composable installed, or null before it ran.
    private var installedFontFamily: FontFamily? by mutableStateOf(null)
    // The family the composable found when it is the one everybody measured with already. Nobody is told of it: telling
    // them made each text of an opening page be measured and composed a second time.
    private var confirmedFontFamily: FontFamily? = null
    // What: `var resolvedFontFamily` reads the family this text is drawn with.
    // Why: a parent layout measures this text before its composable runs, and that measurement must use the
    // drawn font instead of the metrics base style's family.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get resolvedFontFamily(): FontFamily | null {
    //   return this.installedFontFamily ?? this.metrics?.resolve(this.defaultFontFamily, this.defaultFontVariations) ?? null;
    // }
    // ```
    var resolvedFontFamily: FontFamily?
        get() = installedFontFamily ?: confirmedFontFamily ?: metrics?.fontFamilyResolver(defaultFontFamily.value, defaultFontVariations.value)
        set(value) {
            if (value == resolvedFontFamily) {
                if (installedFontFamily == null) confirmedFontFamily = value
            } else {
                installedFontFamily = value
            }
        }
    // Horizontal alignment inside the text's box.
    val horizontalAlignment = Prop(HorizontalAlignment.Left)
    // Vertical alignment inside the text's box.
    val verticalAlignment = Prop(VerticalAlignment.Top)

    // The sizes of this text, as they were measured last.
    private val plainSizes = PlainTextSizes()

    // Reads everything the size of this text depends on, which also tells Compose what the asking layout depends on.
    private fun plainTextKey(
        installed: SlintTextMetrics,
        offered: Float,
    ): PlainTextKey = PlainTextKey(
        metrics = installed,
        text = text.value.text,
        fontSize = defaultFontSize.value,
        fontFamily = resolvedFontFamily,
        offeredBits = offered.toRawBits(),
    )

    // What: `override fun baseInfoH(ownHeight)` measures the styled text's horizontal width with Compose's measurer.
    // Why: a parent layout solves the label's width without asking Compose to measure the Text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoH(ownHeight = NaN): LayoutInfo { return textInfoH(metrics, text.value.text, defaultFontSize.value, wrap = true); }
    // ```
    override fun baseInfoH(ownHeight: Float): LayoutInfo {
        // Slint gives an empty StyledText no width, unlike a plain Text that measures one space.
        if (text.value.text.isEmpty()) return LayoutInfo()
        // Fall back to one rough advance per plain character when no composable has installed metrics yet.
        val installed = metrics ?: return LayoutInfo(
            min = text.value.text.length * defaultFontSize.value * 0.6f,
            preferred = text.value.text.length * defaultFontSize.value * 0.6f,
        )
        // Slint's StyledText always word-wraps.
        val asked = plainTextKey(installed, Float.NaN)
        return plainSizes.width(asked) {
            textInfoH(
                metrics = installed,
                text = asked.text,
                fontSize = asked.fontSize,
                wrap = asked.wrap,
                fontFamily = asked.fontFamily,
            )
        }
    }

    // What: `override fun baseInfoV(assignedWidth)` measures the styled text's height at the width it assigned.
    // Why: a parent layout asks before measuring the label once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // baseInfoV(assignedWidth: number): LayoutInfo { return textInfoV(metrics, text.value.text, defaultFontSize.value, assignedWidth, wrap = true); }
    // ```
    override fun baseInfoV(assignedWidth: Float): LayoutInfo {
        // Slint gives an empty StyledText no height, unlike a plain Text that keeps one line.
        if (text.value.text.isEmpty()) return LayoutInfo()
        // Fall back to one line when no composable has installed metrics yet.
        val line = defaultFontSize.value
        val installed = metrics ?: return LayoutInfo(min = line, preferred = line)
        // Slint's StyledText word-wraps at the width its parent assigned.
        val asked = plainTextKey(installed, assignedWidth)
        return plainSizes.height(asked) {
            textInfoV(
                metrics = installed,
                text = asked.text,
                fontSize = asked.fontSize,
                assignedWidth = assignedWidth,
                wrap = asked.wrap,
                fontFamily = asked.fontFamily,
            )
        }
    }
}

// What: `fun stringToStyledText(text: String): AnnotatedString` keeps plain text plain.
// Why: an interpolated `@markdown` argument becomes a styled text with no spans.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringToStyledText(text: string): AnnotatedString { return new AnnotatedString(text); }
// ```
fun stringToStyledText(text: String): AnnotatedString = AnnotatedString(text)

// What: `fun parseMarkdown(format: String, arguments: List<AnnotatedString>): AnnotatedString` writes the markup subset.
// Why: Slint's `@markdown` format carries plain characters, `<u>` underline tags and one placeholder per argument.
//
// In TS you'd write (pseudocode):
// ```ts
// function parseMarkdown(format: string, args: AnnotatedString[]): AnnotatedString { ... }
// ```
fun parseMarkdown(
    format: String,
    arguments: List<AnnotatedString>,
): AnnotatedString {
    // The argument the next placeholder takes, in order of appearance.
    var nextArgument = 0
    // How many underline spans are open, so an unclosed tag cannot leave a style open.
    var underlineDepth = 0
    // Build the styled text in one pass over the format string.
    return buildAnnotatedString {
        // Walk each character or tag of the format string.
        var index = 0
        while (index < format.length) {
            when {
                // `<u>` opens an underline span.
                format.startsWith("<u>", index) -> {
                    pushStyle(SpanStyle(textDecoration = TextDecoration.Underline))
                    underlineDepth += 1
                    index += 3
                }
                // `</u>` closes the innermost underline span.
                format.startsWith("</u>", index) -> {
                    if (underlineDepth > 0) {
                        pop()
                        underlineDepth -= 1
                    }
                    index += 4
                }
                // A placeholder inserts the next argument with its own spans.
                format[index] == MARKDOWN_PLACEHOLDER -> {
                    if (nextArgument < arguments.size) {
                        append(arguments[nextArgument])
                        nextArgument += 1
                    }
                    index += 1
                }
                // Any other character is plain text.
                else -> {
                    append(format[index])
                    index += 1
                }
            }
        }
        // Close any underline left open by malformed markup.
        while (underlineDepth > 0) {
            pop()
            underlineDepth -= 1
        }
    }
}

// What: `@Composable fun StyledText(state)` draws styled text with its defaults and screen-reader semantics.
// Why: Slint's StyledText draws an AnnotatedString with default colour, size, alignment and markdown spans.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function StyledText(state: StyledTextState) { MaterialText(text = state.text.value, ...) }
// ```
@Composable
fun StyledText(state: StyledTextState) {
    // A hidden text draws nothing.
    if (!state.visible.value) {
        return
    }
    // Text alignment from Slint's horizontal alignment.
    val alignment = when (state.horizontalAlignment.value) {
        HorizontalAlignment.Left -> TextAlign.Left
        HorizontalAlignment.Start -> TextAlign.Start
        HorizontalAlignment.End -> TextAlign.End
        HorizontalAlignment.Center -> TextAlign.Center
        HorizontalAlignment.Right -> TextAlign.Right
    }
    // An explicit none clears the text's own semantics; authored labels replace its drawn characters once.
    val semantics = Modifier.slintTextSemantics(state)
    // Use the authored default colour, or Material 3's on-surface colour when none is set.
    val color = (state.defaultColor.value as? SolidColor)?.value ?: MaterialTheme.colorScheme.onSurface
    // Resolve the host family and its variation axes for this styled text.
    val resolvedFontFamily = rememberSlintFontFamily(state.defaultFontFamily.value, state.defaultFontVariations.value)
    // Keep the resolved family for the pure measuring functions.
    state.resolvedFontFamily = resolvedFontFamily
    // The inherited text style carrying the app's font and line settings.
    val inheritedStyle = LocalTextStyle.current
    // Slint lays text out at the requested font's natural line height with fractional advances.
    val style = state.metrics?.textStyle(state.defaultFontSize.value, 400, 0f, fontFamily = resolvedFontFamily) ?: inheritedStyle.copy(
        fontFamily = resolvedFontFamily ?: inheritedStyle.fontFamily,
        fontSize = state.defaultFontSize.value.sp,
        lineHeight = TextUnit.Unspecified,
        textMotion = TextMotion.Animated,
    )
    // Draw the styled characters.
    MaterialText(
        text = state.text.value,
        modifier = Modifier.slintOpacity(state).then(semantics)
            // Fill the layout cell's height, then place the styled text at Slint's vertical alignment inside it.
            .fillMaxHeight()
            .wrapContentHeight(verticalAlignmentOf(state.verticalAlignment.value)),
        color = color,
        fontSize = state.defaultFontSize.value.sp,
        textAlign = alignment,
        softWrap = true,
        maxLines = Int.MAX_VALUE,
        overflow = ComposeTextOverflow.Clip,
        style = style,
    )
}

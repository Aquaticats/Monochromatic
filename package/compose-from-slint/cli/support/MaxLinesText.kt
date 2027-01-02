package screensonce.runtime

// What: `import androidx.compose.foundation.Canvas` draws our measured text layout.
// Why: Slint's wrap-then-elide rule needs one measured layout drawn with the last line cut at a word boundary.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Canvas } from '@compose/foundation';
// ```
import androidx.compose.foundation.Canvas

// What: `import androidx.compose.foundation.layout.fillMaxHeight` makes the text node fill its layout cell's height.
// Why: the element's accessible bounds follow its cell's height, while the measured lines sit at the written vertical alignment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxHeight } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.fillMaxHeight

// What: `import androidx.compose.runtime.Composable` and `remember` cache the measured layout across frames.
// Why: the text is measured once and drawn from that result without measuring it again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable

// What: `import androidx.compose.runtime.mutableStateOf` creates a value Compose watches.
// Why: the drawing is asked for again when the measured layout is another one, also at the same size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember

// What: `import androidx.compose.ui.Modifier` is Compose's per-element configuration chain.
// Why: alpha and semantics come from the text element that calls this view.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `import androidx.compose.ui.layout.Layout` measures its child from a lambda that knows the cell's width and height.
// Why: a max-lines text lays itself out during measure, so no composition waits inside measuring for the cell's width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.Layout

// What: `import androidx.compose.ui.geometry.Offset` places the measured layout and its ellipsis.
// Why: Canvas drawing places text from its top-left corner.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset

// What: `import androidx.compose.ui.graphics.Color` is the text's drawn colour.
// Why: the measured layout is drawn with the element's authored colour or Material 3's default.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.drawscope.clipRect` clips drawing to one line or its visible prefix.
// Why: lines after max-lines stay undrawn and the last line stops at its elision letter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clipRect } from '@compose/ui/graphics/drawscope';
// ```
import androidx.compose.ui.graphics.drawscope.clipRect

// What: `import androidx.compose.ui.platform.LocalDensity` converts logical pixels and Compose units.
// Why: the measured size is in pixels while the canvas modifier takes dp.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What: `import androidx.compose.ui.semantics.SemanticsPropertyReceiver` names the receiver of a semantics block.
// Why: a limited text passes extra semantics, such as the heading role, through its measured semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsPropertyReceiver } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsPropertyReceiver

// What: `import androidx.compose.ui.text.AnnotatedString` is Compose's text with spans.
// Why: the text measurer takes an AnnotatedString and the state holds plain characters here.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AnnotatedString } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.AnnotatedString

// What: `import androidx.compose.ui.text.TextLayoutResult` holds the measured lines and character positions.
// Why: Slint's elision needs each line's range and each character's advance from one layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutResult } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextLayoutResult

// What: `import androidx.compose.ui.text.rememberTextMeasurer` measures text without drawing it.
// Why: a text without installed metrics still plans its elided lines from one measured layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { rememberTextMeasurer } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.rememberTextMeasurer

// What: `import androidx.compose.ui.text.TextStyle` carries the font, size, weight and line settings.
// Why: the measured and drawn text must use the same style Slint's properties set.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

// What: `import androidx.compose.ui.text.drawText` draws one measured layout result.
// Why: the text is drawn from the layout that was measured once, without a second measure.
//
// In TS you'd write (pseudocode):
// ```ts
// import { drawText } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.drawText

// What: `import androidx.compose.ui.text.style.TextOverflow` names Compose's clip and ellipsis modes.
// Why: the full layout is measured with clipping and Slint's elision is drawn from it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextOverflow } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextOverflow

// What: `import androidx.compose.ui.unit.Constraints` limits the measured width and height.
// Why: the text wraps at the width its parent assigned.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Constraints } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Constraints
// What: `import androidx.compose.ui.unit.LayoutDirection` tells left-to-right from right-to-left placement.
// Why: Slint's start edge is the right edge on a right-to-left device, and the drawn text must keep that place.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.LayoutDirection

// What: `import java.text.BreakIterator` finds character boundaries in the text.
// Why: Slint trims the last visible line at whole letters and never splits an emoji.
//
// In TS you'd write (pseudocode):
// ```ts
// // Intl.Segmenter in JS
// ```
import java.text.BreakIterator

// What: `data class ElisionPlan` names where a limited text ends and its ellipsis starts.
// Why: the draw pass cuts the last kept line at this letter and places the ellipsis right after it.
//
// In TS you'd write (pseudocode):
// ```ts
// type ElisionPlan = { elided: boolean; lastLine: number; cutOffset: number; cutX: Float };
// ```
private data class ElisionPlan(
    // Whether the text is cut at all.
    val elided: Boolean,
    // Index of the last line Slint keeps, or the last measured line when not cut.
    val lastLine: Int,
    // Character offset where the last kept line stops.
    val cutOffset: Int,
    // Horizontal pixel position where the ellipsis starts.
    val cutX: Float,
)

// What: `data class MaxLinesDrawn` holds the layout and cut plan one measure pass produced for drawing and semantics.
// Why: the measure pass knows the cell width, and the draw pass and screen reader reuse that same measured layout. It is
// one value that never changes, so a Compose state can hold it and tell the drawing when another one takes its place.
//
// In TS you'd write (pseudocode):
// ```ts
// type MaxLinesDrawn = Readonly<{ layoutResult: TextLayoutResult; plan: ElisionPlan; visibleText: string }>;
// ```
private data class MaxLinesDrawn(
    // The layout the measure pass obtained at the cell width.
    val layoutResult: TextLayoutResult,
    // The cut plan computed from that layout.
    val plan: ElisionPlan,
    // The visible characters the semantics action reports when the text is elided.
    val visibleText: String,
)

// What: `fun MaxLinesText(state, text, style, color, softWrap, maxLines, modifier, extraSemantics)` draws text cut the way Slint cuts it.
// Why: Slint wraps text normally, keeps max-lines lines and appends an ellipsis to the last kept line, trimming whole letters until it fits; Compose's ellipsis fills mid-word instead.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function MaxLinesText(state: TextState, text: string, style: TextStyle, color: Color, softWrap: boolean, maxLines: int, modifier?: Modifier, extraSemantics?: (receiver: SemanticsPropertyReceiver) => void) { ... }
// ```
@Composable
fun MaxLinesText(
    state: TextState,
    text: String,
    style: TextStyle,
    color: Color,
    softWrap: Boolean,
    maxLines: Int,
    // The caller's placement and size configuration.
    modifier: Modifier = Modifier,
    // Extra semantics, such as the heading role, applied inside the measured text's semantics node.
    extraSemantics: (SemanticsPropertyReceiver.() -> Unit)? = null,
) {
    // The current density converts pixels and Compose units.
    val density = LocalDensity.current
    // The fallback measurer when no composable installed the text's metrics yet.
    val fallbackMeasurer = rememberTextMeasurer()
    // The text's shared measurer, so its layout cache holds the text measured once by the layout info.
    val measurer = state.metrics?.measurer ?: fallbackMeasurer
    // The result drawing and semantics read after the measure pass fills it. It is a Compose state: words that change
    // without changing their size measure the canvas no second time, and only this state then asks for a new drawing.
    val drawing = remember { mutableStateOf<MaxLinesDrawn?>(null) }
    // Measure the ellipsis once per style and density so its advance is known.
    val ellipsisLayout = remember(measurer, style, density) {
        measurer.measure(
            text = "…",
            style = style,
            overflow = TextOverflow.Clip,
            softWrap = false,
            maxLines = 1,
            density = density,
        )
    }
    // The vertical alignment of the measured lines inside the cell.
    val vertical = state.verticalAlignment.value
    // The semantics node keeps the whole spoken text and answers the visible layout.
    val semantics = Modifier.slintMeasuredTextSemantics(
        state = state,
        spokenText = AnnotatedString(text),
        textLayout = {
            // The layout and the cut plan the measure pass stored.
            val drawn = drawing.value ?: error("max-lines text was spoken before it was measured")
            if (drawn.plan.elided) {
                measurer.measure(
                    text = AnnotatedString(drawn.visibleText),
                    style = style,
                    overflow = TextOverflow.Clip,
                    softWrap = false,
                    maxLines = Int.MAX_VALUE,
                )
            } else {
                drawn.layoutResult
            }
        },
        extraSemantics = extraSemantics,
    )
    // Measure the cell's width while drawing its one measured layout at the written alignment.
    Layout(
        modifier = modifier
            .slintOpacity(state)
            .fillMaxHeight()
            .then(semantics)
            .slintTestTag(state),
        content = {
            // Draw the measured layout, cutting only the last kept line when the text is elided.
            Canvas(modifier = Modifier) {
                // The layout and the cut plan the measure pass stored.
                val (layoutResult, plan) = drawing.value ?: return@Canvas
                if (!plan.elided) {
                    // The whole layout fits within max-lines and is drawn as measured.
                    drawText(layoutResult, color = color, topLeft = Offset.Zero)
                    return@Canvas
                }
                // The vertical position where the last kept line begins.
                val lastLineTop = layoutResult.getLineTop(plan.lastLine)
                // The vertical position where the last kept line ends.
                val lastLineBottom = layoutResult.getLineBottom(plan.lastLine)
                if (plan.lastLine > 0) {
                    // Draw every line above the last kept line in full.
                    clipRect(left = 0f, top = 0f, right = size.width, bottom = lastLineTop) {
                        drawText(layoutResult, color = color, topLeft = Offset.Zero)
                    }
                }
                // Draw the last kept line only up to the letter Slint keeps.
                clipRect(left = 0f, top = lastLineTop, right = plan.cutX + 0.5f, bottom = lastLineBottom) {
                    drawText(layoutResult, color = color, topLeft = Offset.Zero)
                }
                // Place the ellipsis right after the kept letter, aligned on the same baseline.
                val ellipsisTop = layoutResult.getLineBaseline(plan.lastLine) - ellipsisLayout.firstBaseline
                drawText(ellipsisLayout, color = color, topLeft = Offset(plan.cutX, ellipsisTop))
            }
        },
    ) { measurables, constraints ->
        // The largest pixel width this text may take.
        val measureWidthPx = if (constraints.hasBoundedWidth) constraints.maxWidth else Constraints.Infinity
        // The largest pixel height this text may take.
        val measureHeightPx = if (constraints.hasBoundedHeight) constraints.maxHeight else Constraints.Infinity
        // The installed metrics when a composable has supplied them.
        val installed = state.metrics
        // Measure the whole text once at its assigned width, sharing the height layout when installed metrics exist.
        val layoutResult = if (installed != null && text.isNotEmpty()) {
            state.maxLinesTextLayout(
                installed = installed,
                text = text,
                widthPx = measureWidthPx,
                softWrap = softWrap,
                origin = "draw",
                density = density,
            ).layout
        } else {
            // Count this layout at the logical width the drawing asks for, while a scroll test measures.
            SlintMeasurement.recordTextLayout(
                text = text,
                width = if (constraints.hasBoundedWidth) constraints.maxWidth / density.density else Float.POSITIVE_INFINITY,
                origin = "draw",
            )
            measurer.measure(
                text = AnnotatedString(text),
                style = style,
                overflow = TextOverflow.Clip,
                softWrap = softWrap,
                maxLines = Int.MAX_VALUE,
                constraints = Constraints(maxWidth = measureWidthPx, maxHeight = measureHeightPx),
                density = density,
            )
        }
        // Plan the last kept line's cut from the one measured layout.
        val plan = planElision(
            layoutResult = layoutResult,
            text = text,
            maxLines = maxLines,
            ellipsisWidth = ellipsisLayout.size.width.toFloat(),
            maxWidth = measureWidthPx.toFloat(),
        )
        // The measured width of the drawn lines in dp.
        val widthDp = with(density) { layoutResult.size.width.toDp() }
        // What: `cellWidthDp` is the bounded width of the parent's cell, or the measured width when unbounded.
        // Why: Slint's Text element fills a stretched layout cell, while its glyphs keep their measured width,
        // so a wrapped supporting line reports the row's width rather than the width of its characters.
        val cellWidthDp = if (constraints.hasBoundedWidth) {
            with(density) { constraints.maxWidth.toDp() }
        } else {
            widthDp
        }
        // The height of the kept lines; lines beyond max-lines take no room.
        val keptHeightPx = if (plan.elided) layoutResult.getLineBottom(plan.lastLine) else layoutResult.size.height.toFloat()
        // The measured height of the drawn lines in dp.
        val heightDp = with(density) { keptHeightPx.toDp() }
        // The visible characters: kept lines joined by newlines, with an ellipsis after the cut.
        val visibleText = if (!plan.elided) {
            text
        } else {
            val builder = StringBuilder()
            for (line in 0 until plan.lastLine) {
                val start = layoutResult.getLineStart(line)
                val end = layoutResult.getLineEnd(line, true)
                builder.append(text.substring(start, end))
                builder.append('\n')
            }
            val lastStart = layoutResult.getLineStart(plan.lastLine)
            builder.append(text.substring(lastStart, plan.cutOffset))
            builder.append('…')
            builder.toString()
        }
        // Keep the measured layout and cut plan for drawing and screen-reader queries.
        drawing.value = MaxLinesDrawn(layoutResult = layoutResult, plan = plan, visibleText = visibleText)
        // The pixel size of the drawn lines inside the cell.
        val canvasWidthPx = with(density) { widthDp.roundToPx() }
        val canvasHeightPx = with(density) { heightDp.roundToPx() }
        // The pixel size of the element's layout and semantics node.
        val cellWidthPx = if (constraints.hasBoundedWidth) constraints.maxWidth else canvasWidthPx
        val cellHeightPx = if (constraints.hasBoundedHeight) constraints.maxHeight else canvasHeightPx
        // Measure the drawing canvas at the size of the lines the text keeps.
        val canvas = measurables.first().measure(Constraints.fixed(canvasWidthPx, canvasHeightPx))
        layout(width = cellWidthPx, height = cellHeightPx) {
            // Keep the start edge physical like Slint, placing the lines on the right in a right-to-left layout.
            val x = if (layoutDirection == LayoutDirection.Rtl) cellWidthPx - canvasWidthPx else 0
            // Place the lines at Slint's written vertical alignment inside the cell.
            val y = when (vertical) {
                VerticalAlignment.Top -> 0
                VerticalAlignment.Center -> (cellHeightPx - canvasHeightPx) / 2
                VerticalAlignment.Bottom -> cellHeightPx - canvasHeightPx
            }
            canvas.place(x, y)
        }
    }
}

// What: `planElision(layoutResult, text, maxLines, ellipsisWidth, maxWidth)` finds where Slint ends the last kept line.
// Why: normal wrap gives the kept lines; the last kept line loses whole letters until the ellipsis fits in the width.
//
// In TS you'd write (pseudocode):
// ```ts
// function planElision(layoutResult: TextLayoutResult, text: string, maxLines: int, ellipsisWidth: number, maxWidth: number): ElisionPlan
// ```
private fun planElision(
    layoutResult: TextLayoutResult,
    text: String,
    maxLines: Int,
    ellipsisWidth: Float,
    maxWidth: Float,
): ElisionPlan {
    // The index of the last line Slint keeps.
    val lastLine = minOf(maxLines, layoutResult.lineCount) - 1
    // An empty text has nothing to cut.
    if (lastLine < 0) {
        return ElisionPlan(elided = false, lastLine = 0, cutOffset = 0, cutX = 0f)
    }
    // The character range start of the last kept line.
    val lineStart = layoutResult.getLineStart(lastLine)
    // The visible character range end of the last kept line, without its trailing spaces.
    val lineEnd = layoutResult.getLineEnd(lastLine, true)
    // The horizontal start of the last kept line in the paragraph.
    val lineLeft = layoutResult.multiParagraph.getLineLeft(lastLine)
    // The horizontal end of the last kept line in the paragraph.
    val lineRight = layoutResult.multiParagraph.getLineRight(lastLine)
    // The vertical width of the last kept line's text.
    val lineWidth = lineRight - lineLeft
    // Whether later lines or a too-wide single line cut the text.
    val textCut = layoutResult.lineCount > maxLines ||
        lineWidth > maxWidth + 0.01f
    if (!textCut) {
        // The text fits on its lines, so nothing is elided.
        return ElisionPlan(elided = false, lastLine = lastLine, cutOffset = lineEnd, cutX = lineRight)
    }
    // The character offset where the last kept line stops for the ellipsis.
    val cutOffset = graphemeCutOffset(
        layoutResult = layoutResult,
        text = text,
        lineStart = lineStart,
        lineEnd = lineEnd,
        lineLeft = lineLeft,
        lineWidth = lineWidth,
        ellipsisWidth = ellipsisWidth,
        maxWidth = maxWidth,
    )
    // The width of the kept prefix before the ellipsis.
    val cutWidth = if (cutOffset >= lineEnd) {
        lineWidth
    } else {
        layoutResult.getHorizontalPosition(cutOffset, true) - lineLeft
    }
    // The horizontal position where the ellipsis starts.
    val cutX = lineLeft + cutWidth
    return ElisionPlan(elided = true, lastLine = lastLine, cutOffset = cutOffset, cutX = cutX)
}

// What: `graphemeCutOffset(...)` chooses the longest whole-letter prefix of the last kept line whose width plus the ellipsis fits.
// Why: Slint never splits a letter or an emoji at the cut.
//
// In TS you'd write (pseudocode):
// ```ts
// function graphemeCutOffset(layoutResult, text, lineStart, lineEnd, lineLeft, lineWidth, ellipsisWidth, maxWidth): number
// ```
private fun graphemeCutOffset(
    layoutResult: TextLayoutResult,
    text: String,
    lineStart: Int,
    lineEnd: Int,
    lineLeft: Float,
    lineWidth: Float,
    ellipsisWidth: Float,
    maxWidth: Float,
): Int {
    // Character boundaries inside the last kept line.
    val boundaries = ArrayList<Int>()
    // A break iterator yields grapheme boundaries that keep an emoji whole.
    val iterator = BreakIterator.getCharacterInstance()
    iterator.setText(text)
    // Walk every boundary of the text and keep those of this line.
    var boundary = iterator.first()
    while (boundary != BreakIterator.DONE) {
        if (boundary in lineStart..lineEnd) {
            boundaries.add(boundary)
        }
        boundary = iterator.next()
    }
    // The line's start is always a candidate boundary.
    if (!boundaries.contains(lineStart)) {
        boundaries.add(lineStart)
    }
    // The line's end is always a candidate boundary.
    if (!boundaries.contains(lineEnd)) {
        boundaries.add(lineEnd)
    }
    boundaries.sort()
    // Try the whole line first, then drop one letter at a time until the ellipsis fits.
    for (index in boundaries.indices.reversed()) {
        // The candidate offset after the kept prefix.
        val offset = boundaries[index]
        if (offset < lineStart) {
            continue
        }
        // The candidate prefix width in pixels.
        val prefixWidth = if (offset >= lineEnd) {
            lineWidth
        } else {
            layoutResult.getHorizontalPosition(offset, true) - lineLeft
        }
        if (prefixWidth + ellipsisWidth <= maxWidth + 0.01f) {
            return offset
        }
    }
    // Even the line's start cannot fit the ellipsis; keep nothing on the line.
    return lineStart
}

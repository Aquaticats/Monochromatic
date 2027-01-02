// The Android answers to the deck's pure Slint callbacks: the measured heading plan and the balanced middle cut of the
// Shuffle folder label. The Compose measurer supplies the same font and sizes the generated screen draws with.

package dev.monochromatic.musicplayer

import android.icu.text.BreakIterator
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.LineBreak
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.sp
import dev.monochromatic.musicplayer.generated.DeckLabels
import dev.monochromatic.musicplayer.generated.S_HeadingColors
import dev.monochromatic.musicplayer.generated.S_HeadingPlan
import dev.monochromatic.musicplayer.generated.S_ShuffleSplit
import kotlin.math.abs
import kotlin.math.ceil
import kotlin.math.roundToInt

/** Answers the generated deck's heading and Shuffle-cut callbacks with Compose's text measurer. */
internal class DeckLabelsHost(
    private val measurer: TextMeasurer,
    private val density: Density,
    /** Width the heading is solved for while a layout has not yet given it one, in logical pixels. */
    private val widthBeforeLayout: Float,
) {
    /** Builds the style the generated screen draws text of [size] logical pixels at [weight] in. */
    private fun weightedStyle(size: Float, weight: Int): TextStyle {
        /** Optical size after the system text scale, matching rememberSlintFontFamily. */
        val opsz: Float = with(density) { size.sp.toDp().value }
        return TextStyle(
            fontFamily = robotoFlexFamily(listOf("opsz" to opsz, "GRAD" to 0f)),
            fontSize = size.sp,
            fontWeight = FontWeight(weight),
            letterSpacing = 0.sp,
            textMotion = TextMotion.Animated,
        )
    }

    /** Builds the style the generated screen draws text of [size] logical pixels at a medium weight in. */
    private fun mediumStyle(size: Float): TextStyle = weightedStyle(size, FontWeight.Medium.weight)

    /** Measures one unwrapped fragment in [style] and returns its width in logical pixels, ceiled. */
    private fun measure(fragment: String, style: TextStyle): Float {
        if (fragment.isEmpty()) return 0f
        return ceil(
            measurer.measure(
                text = fragment,
                style = style,
                overflow = TextOverflow.Clip,
                softWrap = false,
                maxLines = 1,
                density = density,
            ).size.width.toFloat() / density.density,
        )
    }

    /** Returns the starts of every grapheme cluster in [text], in UTF-16 indices. */
    private fun clusterStarts(text: String): List<Int> {
        /** Android's character cluster iterator follows Unicode grapheme boundaries. */
        val iterator = BreakIterator.getCharacterInstance()
        iterator.setText(text)
        /** Cluster starts found so far. */
        val starts = ArrayList<Int>()
        /** Current boundary index from the cluster iterator. */
        var at: Int = iterator.first()
        while (at != BreakIterator.DONE) {
            starts.add(at)
            at = iterator.next()
        }
        return starts
    }

    /** Solves the heading's two columns around the slash as the desktop's Slint window does. */
    fun heading(
        folder: String,
        title: String,
        width: Float,
        size: Float,
        gap: Float,
        colors: S_HeadingColors,
    ): S_HeadingPlan {
        /** Optical size and family the generated heading draws in. */
        val opsz: Float = with(density) { size.sp.toDp().value }
        /** Style of the title, with the folder and slash weights picked per face. */
        val style = TextStyle(
            fontFamily = robotoFlexFamily(listOf("opsz" to opsz, "GRAD" to 0f)),
            fontSize = size.sp,
            fontWeight = FontWeight.Bold,
            letterSpacing = 0.sp,
            textMotion = TextMotion.Animated,
        )
        /** Ink threshold at which the title's visible stroke begins. */
        val primary: Int = headingOpacity(colors.primary, colors.paper)
        /** Ink threshold at which the folder and slash strokes begin. */
        val secondary: Int = headingOpacity(colors.secondary, colors.paper)
        /** Measured heading in physical pixels. */
        val metrics = HeadingMetrics(
            measurer = measurer,
            style = style,
            emPx = with(density) { size.sp.toPx() },
            width = ((if (width.isNaN()) widthBeforeLayout else width) * density.density).roundToInt(),
            inkThreshold = primary,
            mutedThreshold = secondary,
        )
        metrics.fitWithGap(folder = folder, title = title, gap = (gap * density.density).roundToInt())
        return metrics.headingPlan(
            logicalPerPixel = 1f / density.density,
            spacingPerPixel = 1f / (density.density * density.fontScale),
        )
    }

    /** Breaks a headline into lines about equally long, as the hand-written first-start pane measures them (D150). */
    fun evenHeadline(
        text: String,
        room: Float,
        size: Float,
        weight: Int,
    ): String {
        // Before layout the room and size are not known yet, so the headline stands as written, as an unwired
        // preview leaves it; the binding runs again once the pane gives it a width.
        if (text.isEmpty() || room.isNaN() || room <= 0f || size.isNaN() || size <= 0f) {
            return text
        }
        /** Optical size of the headline after the system text scale, matching the drawn headline. */
        val opsz: Float = with(density) { size.sp.toDp().value }
        /** Style the headline is measured in: the drawn size and weight, with the even line break. */
        val style = TextStyle(
            fontFamily = robotoFlexFamily(listOf("opsz" to opsz, "GRAD" to 0f)),
            fontSize = size.sp,
            fontWeight = FontWeight(if (weight in 1..1000) weight else 400),
            letterSpacing = 0.sp,
            lineBreak = LineBreak.Heading,
            textMotion = TextMotion.Animated,
        )
        /** Width the headline may take, in physical pixels. */
        val roomPx: Int = (room * density.density).roundToInt()
        if (roomPx <= 0) {
            return text
        }
        /** Laid-out headline at the pane's width. */
        val laidOut = measurer.measure(
            text = text,
            style = style,
            overflow = TextOverflow.Clip,
            softWrap = true,
            maxLines = Int.MAX_VALUE,
            constraints = Constraints(maxWidth = roomPx),
            density = density,
        )
        if (laidOut.lineCount <= 1) {
            return text
        }
        /** The lines the balanced layout chose, without the spaces at their soft breaks. */
        val lines: List<String> = (0 until laidOut.lineCount).map { line ->
            text.substring(laidOut.getLineStart(line), laidOut.getLineEnd(line, visibleEnd = true)).trimEnd()
        }
        return lines.joinToString(separator = "\n")
    }

    /** Cuts a Shuffle folder name in the middle around an ellipsis, keeping its prefix whole and both ends balanced. */
    fun splitShuffleLabel(
        folder: String,
        prefix: String,
        labelWidth: Float,
        fontSize: Float,
    ): S_ShuffleSplit = splitMiddle(folder, prefix, labelWidth, mediumStyle(fontSize))

    /** Answers one name as drawn: whole when it fits its room, else head, middle ellipsis and tail (D226). */
    fun fitMiddle(
        name: String,
        width: Float,
        fontSize: Float,
        weight: Int,
    ): String {
        if (name.isEmpty()) return ""
        /** The balanced middle cut of the name with no prefix to keep whole. */
        val split: S_ShuffleSplit = splitMiddle(name, "", width, weightedStyle(fontSize, weight))
        return if (split.cut) split.head + "…" + split.tail else name
    }

    /** The shared middle-cut search: whole when `prefix + folder` fits, else balanced ends around an ellipsis. */
    private fun splitMiddle(
        folder: String,
        prefix: String,
        labelWidth: Float,
        style: TextStyle,
    ): S_ShuffleSplit {
        if (folder.isEmpty()) return S_ShuffleSplit(cut = false, head = "", tail = "")
        /** Whole label width; if it fits, the name stays whole. */
        val fullWidth: Float = measure(prefix + folder, style)
        if (labelWidth.isNaN() || fullWidth <= labelWidth) return S_ShuffleSplit(cut = false, head = folder, tail = "")
        /** Width of the drawn middle ellipsis. */
        val ellipsisWidth: Float = measure("…", style)
        /** Width of the fixed prefix alone. */
        val prefixWidth: Float = measure(prefix, style)
        /** Grapheme starts of the folder name, where a cut may fall. */
        val starts: List<Int> = clusterStarts(folder)
        /** Number of grapheme clusters in the folder name. */
        val count: Int = starts.size
        if (count == 0) return S_ShuffleSplit(cut = false, head = folder, tail = "")
        /** Drawn width of prefix plus the first k clusters. */
        val headCombined = FloatArray(count)
        /** Drawn width of the name's first k clusters alone. */
        val headName = FloatArray(count)
        for (headCount in 0 until count) {
            /** Label text for this head size. */
            val combined: String = prefix + folder.substring(0, starts[headCount])
            /** Drawn width of that label. */
            val combinedWidth: Float = measure(combined, style)
            headCombined[headCount] = combinedWidth
            headName[headCount] = maxOf(0f, combinedWidth - prefixWidth)
        }
        /** Drawn width of the last m clusters, from m = 0 through the whole name. */
        val tailWidths = FloatArray(count + 1)
        for (tailCount in 0..count) {
            /** Start of the suffix with this many clusters. */
            val tailStart: Int = if (tailCount == 0) folder.length else starts[count - tailCount]
            tailWidths[tailCount] = measure(folder.substring(tailStart), style)
        }
        /** Best cut pair found so far: head clusters, tail clusters, smaller end, difference, total. */
        var bestHead: Int = -1
        /** Tail cluster count of the best cut pair found so far. */
        var bestTail: Int = -1
        /** Width of the shorter end of the best cut pair found so far. */
        var bestSmaller: Float = -1f
        /** Difference between the two ends of the best cut pair found so far. */
        var bestDifference: Float = Float.MAX_VALUE
        /** Combined width of both ends of the best cut pair found so far. */
        var bestTotal: Float = -1f
        for (headCount in 0 until count) {
            /** Width of prefix plus this head. */
            val combinedWidth: Float = headCombined[headCount]
            if (combinedWidth + ellipsisWidth > labelWidth) continue
            /** Tail counts that leave at least one cluster cut between head and tail. */
            val maxTail: Int = count - headCount
            for (tailCount in 0 until maxTail) {
                /** Drawn width of this tail. */
                val tailWidth: Float = tailWidths[tailCount]
                if (combinedWidth + ellipsisWidth + tailWidth > labelWidth) continue
                /** Width of the folder's own head. */
                val headWidth: Float = headName[headCount]
                /** Width of the shorter end. */
                val smaller: Float = minOf(headWidth, tailWidth)
                /** Difference of the two ends' widths. */
                val difference: Float = abs(headWidth - tailWidth)
                /** Combined width of both ends. */
                val total: Float = headWidth + tailWidth
                /** Whether this pair beats the best one: more of the shorter end, then evener, then more total. */
                val better: Boolean = bestHead < 0 || smaller > bestSmaller ||
                    (smaller == bestSmaller && difference < bestDifference) ||
                    (smaller == bestSmaller && difference == bestDifference && total > bestTotal)
                if (better) {
                    bestHead = headCount
                    bestTail = tailCount
                    bestSmaller = smaller
                    bestDifference = difference
                    bestTotal = total
                }
            }
        }
        if (bestHead < 0) return S_ShuffleSplit(cut = true, head = "", tail = "")
        /** End of the head in the folder string. */
        val headEnd: Int = starts[bestHead]
        /** Start of the tail in the folder string. */
        val tailStart: Int = if (bestTail == 0) folder.length else starts[count - bestTail]
        return S_ShuffleSplit(cut = true, head = folder.substring(0, headEnd), tail = folder.substring(tailStart))
    }
}

/**
 * Code points that draw nothing although they are neither spaces nor control characters.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const INVISIBLE = new Set([0x200B, /* .. */ 0x200F, 0x2060, 0xFEFF]);
 * ```
 */
private val INVISIBLE: Set<Int> = (0x200B..0x200F).toSet() + setOf(0x2060, 0xFEFF)

/**
 * The first character of [text] that shows something, or an empty string. No case change.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function firstShownCharacter(text: string): string
 * ```
 */
internal fun firstShownCharacter(text: String): String {
    /** Cursor over the character borders of the text. */
    val borders: BreakIterator = BreakIterator.getCharacterInstance()
    borders.setText(text)
    /** Where the cluster being looked at begins. */
    var start: Int = borders.first()
    /** Where that cluster ends. */
    var end: Int = borders.next()
    // What:     `BreakIterator.DONE` is the value `next()` returns after the last border.
    while (end != BreakIterator.DONE) {
        /** One character as a reader sees it, which may be several code points. */
        val cluster: String = text.substring(start, end)
        // What:     `codePoints()` walks whole Unicode characters; `allMatch` is TS's `every`.
        /** True when the cluster shows nothing. */
        val blank: Boolean = cluster.codePoints().allMatch { point ->
            Character.isWhitespace(point) || Character.isSpaceChar(point) ||
                Character.isISOControl(point) || point in INVISIBLE
        }
        if (!blank) {
            return cluster
        }
        start = end
        end = borders.next()
    }
    return ""
}

// What:     `@Composable internal fun deckLabelAnswers(widthBeforeLayout)` answers the shared deck's text questions.
// Why:      the panel on its own page and the panel of the whole window ask the same ones, and a generated binding asks
//           while it is drawn, so the answers stand before the screen does.
//
// In TS you'd write (pseudocode):
// ```ts
// function useDeckLabelAnswers(widthBeforeLayout: number): void {
// const labels = useMemo(() => new DeckLabelsHost(measurer, density, widthBeforeLayout), [measurer, density,
// widthBeforeLayout]);
//   DeckLabels.heading = labels.heading;
// }
// ```
/** Gives the generated `DeckLabels` Android's measured answers, for a screen drawn after this call. */
@Composable
internal fun deckLabelAnswers(
    // Logical width to solve the heading for until its layout gives it one.
    widthBeforeLayout: Float,
) {
    /** Density the generated screen draws in, whose font scale is one. */
    val density: Density = LocalDensity.current
    /** Text measurer at the drawn text size. */
    val measurer: TextMeasurer = rememberTextMeasurer()
    /** Answers to the heading and the Shuffle cut. */
    val labels = remember(measurer, density, widthBeforeLayout) { DeckLabelsHost(measurer, density, widthBeforeLayout) }
    DeckLabels.firstCharacter.f = { name -> firstShownCharacter(name) }
    DeckLabels.heading.f = labels::heading
    DeckLabels.splitShuffleLabel.f = labels::splitShuffleLabel
    DeckLabels.evenHeadline.f = labels::evenHeadline
    DeckLabels.fitMiddle.f = labels::fitMiddle
}

// What: remembers the measured sizes of one text that has no line limit.
// Why: laying a text out is the dearest step of working out a size. Every layout around the text asks for it, and the song
// menu laid its six rows out a thousand times before this was remembered.
package screensonce.runtime

// What: `androidx.compose.ui.text.font.FontFamily` names a font with its variation axes.
// Why: the same words are wider in another font, so it belongs to what a size depends on.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontFamily } from '@compose/ui-text';
// ```
import androidx.compose.ui.text.font.FontFamily

// What: `data class PlainTextKey` names everything the size of a text without a line limit depends on. `data` makes two of
// them equal when every field is.
// Why: a pass over the sizes asks for it again and again, and only different inputs are worth laying the text out again.
//
// In TS you'd write (pseudocode):
// ```ts
// type PlainTextKey = { metrics, text, fontSize, fontWeight, letterSpacing, wrap, fontItalic, maxLines, fontFamily, overflow, lineHeightFactor, offeredBits };
// ```
internal data class PlainTextKey(
    // The shared text measurer, density and base style.
    val metrics: SlintTextMetrics,
    // The characters drawn.
    val text: String,
    // The font size in sp at the default text scale.
    val fontSize: Float,
    // The font weight from 100 to 900.
    val fontWeight: Int = 400,
    // Extra letter spacing in sp.
    val letterSpacing: Float = 0f,
    // Whether the text wraps at word boundaries.
    val wrap: Boolean = true,
    // Whether the text draws in the italic face.
    val fontItalic: Boolean = false,
    // Most lines to show; zero or less shows every line.
    val maxLines: Int = 0,
    // The host-resolved family with its variation axes, or null for the base style's family.
    val fontFamily: FontFamily?,
    // How text too long for its box is cut.
    val overflow: TextOverflow = TextOverflow.Clip,
    // Slint's line-height-factor.
    val lineHeightFactor: Float = 1f,
    // The width offered, as raw bits.
    val offeredBits: Int,
)

// What: `class MeasuredPlainText` holds one measured size beside everything it depends on.
// Why: the two belong together, and one field for both cannot get out of step.
//
// In TS you'd write (pseudocode):
// ```ts
// type MeasuredPlainText = { asked: PlainTextKey; info: LayoutInfo };
// ```
private class MeasuredPlainText(
    // What the size depends on.
    val asked: PlainTextKey,
    // The size.
    val info: LayoutInfo,
)

// What: `internal class PlainTextSizes` keeps the last width and the last few heights.
// Why: a text is asked for its height with several widths in turns while its row is worked out.
//
// In TS you'd write (pseudocode):
// ```ts
// class PlainTextSizes { width(asked: PlainTextKey, layOut: () => LayoutInfo): LayoutInfo; height(asked: PlainTextKey, layOut: () => LayoutInfo): LayoutInfo; }
// ```
internal class PlainTextSizes {
    // Width as it was measured last.
    private var width: MeasuredPlainText? = null

    // The heights measured last, for different widths offered.
    private val heights: Array<MeasuredPlainText?> = arrayOfNulls(HEIGHTS_KEPT)

    // Position of the height that is given up next.
    private var oldest: Int = 0

    // Answers the width for `asked`, and lays the text out only when something it depends on is different.
    fun width(
        asked: PlainTextKey,
        layOut: () -> LayoutInfo,
    ): LayoutInfo {
        width?.let { kept -> if (kept.asked == asked) return kept.info }
        val info = layOut()
        width = MeasuredPlainText(asked, info)
        return info
    }

    // Answers the height for `asked`, and lays the text out only when something it depends on is different.
    fun height(
        asked: PlainTextKey,
        layOut: () -> LayoutInfo,
    ): LayoutInfo {
        for (kept in heights) {
            if (kept != null && kept.asked == asked) return kept.info
        }
        val info = layOut()
        heights[oldest] = MeasuredPlainText(asked, info)
        oldest = (oldest + 1) % HEIGHTS_KEPT
        return info
    }

    private companion object {
        // A text in a row that wraps is asked without a width, with the whole room, with its share of it, and with the
        // width the row gives it in the end.
        const val HEIGHTS_KEPT: Int = 4
    }
}

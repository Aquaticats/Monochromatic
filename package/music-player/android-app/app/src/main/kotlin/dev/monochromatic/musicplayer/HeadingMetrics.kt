package dev.monochromatic.musicplayer

import android.graphics.Bitmap
import androidx.compose.ui.graphics.Canvas
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextMeasurer
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em
import kotlin.math.abs
import kotlin.math.roundToInt

/** Indices shared with the native bridge. The slash uses the title's size and the secondary color. */
internal enum class HeadingFace { Folder, Separator, Title }

/** A placed line. The origin draws the text. The ink edges locate the clickable area. */
internal data class HeadingLine(
    val value: AnnotatedString,
    val origin: Int,
    val left: Int,
    val right: Int,
    val baseline: Int,
)

/** The layout holds only strings and geometry, never a canvas or a native reference. */
internal data class HeadingLayout(
    val columns: List<List<HeadingLine>>,
    val pitch: Int,
    val baseline: Int,
)

/** Select exactly the face the visible Text uses, including fallback fonts. */
internal fun TextStyle.forHeading(face: HeadingFace): TextStyle =
    if (face == HeadingFace.Folder) copy(fontWeight = FontWeight.Medium) else this

/**
 * The native solver calls these methods synchronously while Compose remembers a new layout.
 * Reuse one scratch surface for the pass. A long file name never sets its dimensions.
 * No measurement, bridge call or allocation depends on the playback position.
 */
internal class HeadingMetrics(
    private val measurer: TextMeasurer,
    private val style: TextStyle,
    private val emPx: Float,
    private val width: Int,
) {
    /** Each role has its own list because a column may wrap independently. */
    private val lines = HeadingFace.entries.map { mutableListOf<HeadingLine>() }

    /** The slash provides the baseline and line pitch even when there is no folder. */
    private val reference = layout(HeadingFace.Separator, AnnotatedString("/"))

    /** A line of guard space at each end accommodates negative bearings. */
    private val guard = reference.size.height.coerceAtLeast(1)

    /** The widest useful run is the viewport, padded for overhang. Allocate lazily for idle decks. */
    private var surface: Bitmap? = null

    /** Pixel buffer used for all probes within this layout pass. */
    private var pixels = IntArray(0)

    /** A word space may absorb more spacing than a letter pair, as in the approved heading study. */
    private fun spaced(value: String, tracking: Float): AnnotatedString {
        if (tracking == 0f) return AnnotatedString(value)
        val step = tracking / emPx
        return buildAnnotatedString {
            append(value)
            addStyle(SpanStyle(letterSpacing = step.em), 0, value.length)
            value.forEachIndexed { index, char ->
                if (char == ' ') {
                    addStyle(SpanStyle(letterSpacing = (step * SPACE_WEIGHT).em), index, index + 1)
                }
            }
        }
    }

    /** Keep the native line break decision separate from the measuring paragraph. */
    private fun layout(face: HeadingFace, value: AnnotatedString): TextLayoutResult =
        measurer.measure(text = value, style = style.forHeading(face), softWrap = false, maxLines = 1)

    /** Cumulative widths are estimated by the solver from these logical UTF-16 advances. */
    fun advances(role: Int, value: String): FloatArray {
        val paragraph = layout(HeadingFace.entries[role], AnnotatedString(value)).multiParagraph
        val boxes = FloatArray(value.length * RECT_COORDINATES)
        paragraph.fillBoundingBoxes(TextRange(0, value.length), boxes, 0)
        return FloatArray(value.length) { index ->
            val offset = index * RECT_COORDINATES
            abs(boxes[offset + RIGHT] - boxes[offset])
        }
    }

    /**
     * Return the inclusive start and exclusive end in one JNI long.
     * The paragraph's advance contains blank bearings, especially around CJK punctuation.
     * Rasterizing a transparent mask measures coverage after font fallback and tracking.
     */
    fun ink(role: Int, value: String, tracking: Float): Long {
        val result = layout(HeadingFace.entries[role], spaced(value, tracking))
        val size = result.size
        if (size.width > width + guard || size.height <= 0) return pack(0, size.width)
        val bitmap = bitmap(size.height)
        bitmap.eraseColor(android.graphics.Color.TRANSPARENT)
        val canvas = android.graphics.Canvas(bitmap)
        canvas.translate(guard.toFloat(), 0f)
        result.multiParagraph.paint(Canvas(canvas), color = Color.White)
        val stride = size.width + guard * 2
        bitmap.getPixels(pixels, 0, stride, 0, 0, stride, size.height)
        var first = stride
        var last = -1
        for (y in 0 until size.height) {
            val offset = y * stride
            var x = 0
            while (x < first) {
                if (pixels[offset + x] ushr ALPHA_SHIFT >= HALF_OPACITY) {
                    first = x
                    break
                }
                x++
            }
            x = stride - 1
            while (x > last) {
                if (pixels[offset + x] ushr ALPHA_SHIFT >= HALF_OPACITY) {
                    last = x
                    break
                }
                x--
            }
        }
        if (last < first) return pack(0, size.width)
        return pack(first - guard, last - guard + 1)
    }

    /** Reuse the allocation across all probes, including a taller fallback face. */
    private fun bitmap(height: Int): Bitmap {
        val current = surface
        if (current != null && current.height >= height) return current
        current?.recycle()
        val created = Bitmap.createBitmap(width + guard * 3, height, Bitmap.Config.ARGB_8888)
        surface = created
        pixels = IntArray(created.width * created.height)
        return created
    }

    /** Return the final spelling to Compose. Baselines vary across fallback font runs. */
    fun place(role: Int, value: String, x: Int, bearing: Int, inkWidth: Int, tracking: Float) {
        val styled = spaced(value, tracking)
        val baseline = layout(HeadingFace.entries[role], styled).firstBaseline.roundToInt()
        lines[role].add(HeadingLine(styled, x, x + bearing, x + bearing + inkWidth, baseline))
    }

    /** One layout per pair of labels, size and width. No player data outlives this call. */
    fun fit(folder: String, title: String, padding: Int): HeadingLayout {
        try {
            val sep = ink(HeadingFace.Separator.ordinal, "/", 0f)
            val extent = sep.toInt() - (sep shr Int.SIZE_BITS).toInt()
            val gap = padding + (reference.size.width - extent).coerceAtLeast(0) / 2
            val success = NativeBridge.nativeHeading(this, folder, title, width, gap, emPx)
            check(success) { "The text renderer could not measure the deck heading." }
            return HeadingLayout(lines, reference.size.height, reference.firstBaseline.roundToInt())
        } finally {
            surface?.recycle()
            surface = null
        }
    }

    /** The same signed coordinate packing as heading_jni.rs. */
    private fun pack(left: Int, end: Int): Long =
        (left.toLong() shl Int.SIZE_BITS) or (end.toLong() and UInt.MAX_VALUE.toLong())

    /** Pixel format, rectangle layout and spacing weight used by the approved study. */
    private companion object {
        /** Compose returns left, top, right, bottom for each UTF-16 code unit. */
        const val RECT_COORDINATES = 4
        /** Index of the right edge in a Compose rectangle. */
        const val RIGHT = 2
        /** Alpha occupies the high byte in ARGB_8888. */
        const val ALPHA_SHIFT = Int.SIZE_BITS - Byte.SIZE_BITS
        /** Count a column as occupied at half pixel coverage. */
        const val HALF_OPACITY = 1 shl (Byte.SIZE_BITS - 1)
        /** Word spaces receive four times the letter adjustment in the approved study. */
        const val SPACE_WEIGHT = 4f
    }
}

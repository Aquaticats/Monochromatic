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
import dev.monochromatic.musicplayer.generated.S_HeadingColumn
import dev.monochromatic.musicplayer.generated.S_HeadingLine
import dev.monochromatic.musicplayer.generated.S_HeadingPlan
import kotlin.math.abs
import kotlin.math.roundToInt

/** Indices shared with the native bridge. The slash uses the title's size and the secondary color. */
internal enum class HeadingFace {
    /** Medium-weight directory name. */
    Folder,
    /** The shared baseline reference. */
    Separator,
    /** The selected track's name. */
    Title,
}

/** A placed line. The origin draws the text. The ink edges locate the clickable area. */
internal data class HeadingLine(
    val value: AnnotatedString,
    val origin: Int,
    val left: Int,
    val right: Int,
    val baseline: Int,
    val tracking: Float = 0f,
)

/** The layout holds only strings and geometry, never a canvas or a native reference. */
internal data class HeadingLayout(
    val columns: List<List<HeadingLine>>,
    val pitch: Int,
    val baseline: Int,
)

/** Select exactly the face the visible Text uses, including fallback fonts. */
internal fun TextStyle.forHeading(face: HeadingFace): TextStyle = when (face) {
    HeadingFace.Folder -> copy(fontWeight = FontWeight.Medium)
    HeadingFace.Separator -> copy(fontWeight = FontWeight.Normal)
    HeadingFace.Title -> copy(fontWeight = FontWeight.Bold)
}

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
    private val inkThreshold: Int,
    private val mutedThreshold: Int,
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
        /** Extra character spacing in em, matching the Text span that will be painted. */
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
        /** The shaped paragraph has the font's actual ligature and fallback advances. */
        val paragraph = layout(HeadingFace.entries[role], AnnotatedString(value)).multiParagraph
        /** Compose fills a rectangle per UTF-16 code unit in this flat buffer. */
        val boxes = FloatArray(value.length * RECT_COORDINATES)
        paragraph.fillBoundingBoxes(TextRange(0, value.length), boxes, 0)
        return FloatArray(value.length) { index ->
            /** Start of the current code unit's rectangle. */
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
        /** Candidate in its final weight and spacing. */
        val result = layout(HeadingFace.entries[role], spaced(value, tracking))
        /** The shaping engine's advance and line height. */
        val size = result.size
        if (size.width > width + guard || size.height <= 0) return pack(0, size.width)
        /** Reusable scratch surface with room for the negative bearings. */
        val bitmap = bitmap(size.height)
        bitmap.eraseColor(android.graphics.Color.TRANSPARENT)
        /** A software canvas shields the actual UI from intermediate drawings. */
        val canvas = android.graphics.Canvas(bitmap)
        canvas.translate(guard.toFloat(), 0f)
        result.multiParagraph.paint(Canvas(canvas), color = Color.White)
        /** Width copied out of the bitmap, including the overhang guard. */
        val stride = size.width + guard * 2
        /** The muted name needs more coverage than the title to reach the same visible tone. */
        val threshold = if (role == HeadingFace.Title.ordinal) inkThreshold else mutedThreshold
        bitmap.getPixels(pixels, 0, stride, 0, 0, stride, size.height)
        /** Smallest covered column so far, initially beyond the right edge. */
        var first = stride
        /** Largest covered column so far, initially before the left edge. */
        var last = -1
        for (y in 0 until size.height) {
            /** Start of this scanline in the pixel buffer. */
            val offset = y * stride
            /** Probe from each end only until reaching the known extent. */
            var x = 0
            while (x < first) {
                if (pixels[offset + x] ushr ALPHA_SHIFT >= threshold) {
                    first = x
                    break
                }
                x++
            }
            x = stride - 1
            while (x > last) {
                if (pixels[offset + x] ushr ALPHA_SHIFT >= threshold) {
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
        /** Surface allocated by an earlier measurement in this layout. */
        val current = surface
        if (current != null && current.height >= height) return current
        current?.recycle()
        /** A run may be wider than the viewport by one guard, plus an overhang on each side. */
        val created = Bitmap.createBitmap(width + guard * 3, height, Bitmap.Config.ARGB_8888)
        surface = created
        pixels = IntArray(created.width * created.height)
        return created
    }

    /** Return the final spelling to Compose. Baselines vary across fallback font runs. */
    fun place(role: Int, value: String, x: Int, bearing: Int, inkWidth: Int, tracking: Float) {
        /** Use identical spacing on the visible line and the measurement. */
        val styled = spaced(value, tracking)
        /** Align the baselines themselves even when fallback fonts change the ascent. */
        val baseline = layout(HeadingFace.entries[role], styled).firstBaseline.roundToInt()
        lines[role].add(HeadingLine(styled, x, x + bearing, x + bearing + inkWidth, baseline, tracking))
    }

    /** One layout per pair of labels, size and width. No player data outlives this call. */
    fun fit(folder: String, title: String, padding: Int): HeadingLayout {
        /** Visible span of the separator in the same pixel coordinates as both names. */
        val sep = ink(HeadingFace.Separator.ordinal, "/", 0f)
        /** The right coordinate is exclusive in the packed value. */
        val extent = sep.toInt() - (sep shr Int.SIZE_BITS).toInt()
        /** Distribute the slash's unused advance evenly across the two gaps. */
        val gap = padding + (reference.size.width - extent).coerceAtLeast(0) / 2
        return fitWithGap(folder = folder, title = title, gap = gap)
    }

    /** One layout per pair of labels with the gap from the slash ink to each column, in pixels. */
    fun fitWithGap(folder: String, title: String, gap: Int): HeadingLayout {
        try {
            /** The callback returns only after every visible line has been placed. */
            val success = NativeBridge.nativeHeading(this, folder, title, width, gap, emPx)
            check(success) { "The text renderer could not measure the deck heading." }
            return HeadingLayout(lines, reference.size.height, reference.firstBaseline.roundToInt())
        } finally {
            surface?.recycle()
            surface = null
        }
    }

    /** Returns the solved heading plan in logical pixels, with text spacing scaled as Android draws it. */
    fun headingPlan(logicalPerPixel: Float, spacingPerPixel: Float): S_HeadingPlan {
        /** Converts one placed line to Slint's logical coordinates. */
        fun lineView(line: HeadingLine): S_HeadingLine = S_HeadingLine(
            origin = line.origin * logicalPerPixel,
            spacing = line.tracking * spacingPerPixel,
            text = line.value.text,
        )
        /** Converts one column of at most two lines to Slint's plan record. */
        fun column(lines: List<HeadingLine>): S_HeadingColumn {
            if (lines.isEmpty()) return S_HeadingColumn()
            return S_HeadingColumn(
                edge = lines.first().left * logicalPerPixel,
                first = lineView(lines.first()),
                inkWidth = lines.maxOf { line -> line.right - line.left } * logicalPerPixel,
                last = lines.getOrNull(1)?.let { line -> lineView(line) } ?: S_HeadingLine(),
            )
        }
        return S_HeadingPlan(
            folder = column(lines[HeadingFace.Folder.ordinal]),
            ready = true,
            separator = lines[HeadingFace.Separator.ordinal].firstOrNull()?.let { line -> lineView(line) }
                ?: S_HeadingLine(),
            title = column(lines[HeadingFace.Title.ordinal]),
        )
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
        /** Word spaces receive four times the letter adjustment in the approved study. */
        const val SPACE_WEIGHT = 4f
    }
}

/** Middle of the normalized color channel range. */
private const val HALF_CHANNEL = 0.5f

/** The ink guide crosses mid-gray. Fall back to half coverage for palettes that do not cross it. */
internal fun headingOpacity(ink: Color, paper: Color): Int {
    /** The crossing point of the least contrasting channel matches the visible edge of the text. */
    val cutoff = maxOf(
        (HALF_CHANNEL - paper.red) / (ink.red - paper.red),
        (HALF_CHANNEL - paper.green) / (ink.green - paper.green),
        (HALF_CHANNEL - paper.blue) / (ink.blue - paper.blue),
    )
    return kotlin.math.ceil((if (cutoff in 0f..1f) cutoff else HALF_CHANNEL) * UByte.MAX_VALUE.toInt()).toInt()
}

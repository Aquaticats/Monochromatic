package dev.monochromatic.musicplayer

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.Typeface
import android.graphics.fonts.FontVariationAxis
import java.io.File
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Temporary measurement probe; prints font figures in a failing assertion so Beam streams them. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FontMeasurementScratchTest {
    private fun fontFile(): File {
        var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (dir != null) {
            val file = File(dir, "package/font/roboto-flex/android-res/font/roboto_flex.ttf")
            if (file.isFile) return file
            dir = dir.parentFile
        }
        error("font not found above ${System.getProperty("user.dir")}")
    }

    private fun flex(vararg axes: Pair<String, Float>): Typeface {
        val builder = Typeface.Builder(fontFile())
        if (axes.isNotEmpty()) {
            builder.setFontVariationSettings(
                axes.map { (name, value) -> FontVariationAxis(name, value) }.toTypedArray(),
            )
        }
        return builder.build()
    }

    private fun width(typeface: Typeface, text: String, sizePx: Float): Float {
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        paint.typeface = typeface
        paint.textSize = sizePx
        return paint.measureText(text)
    }

    private fun inkCount(typeface: Typeface, text: String, sizePx: Float): Pair<Int, Int> {
        val paint = Paint(Paint.ANTI_ALIAS_FLAG)
        paint.typeface = typeface
        paint.textSize = sizePx
        paint.color = Color.BLACK
        val width = paint.measureText(text).toInt().coerceAtLeast(1) + 16
        val height = (paint.fontMetrics.top - paint.fontMetrics.bottom).toInt().coerceAtLeast(1) + 16
        val bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888)
        bitmap.eraseColor(Color.WHITE)
        val canvas = Canvas(bitmap)
        canvas.translate(8f, 8f - paint.fontMetrics.top)
        canvas.drawText(text, 0f, 0f, paint)
        var dark = 0
        var minX = width
        var maxX = -1
        val pixels = IntArray(width * height)
        bitmap.getPixels(pixels, 0, width, 0, 0, width, height)
        for (y in 0 until height) {
            for (x in 0 until width) {
                val color = pixels[y * width + x]
                val r = (color shr 16) and 0xFF
                val g = (color shr 8) and 0xFF
                val b = color and 0xFF
                if (r < 200 || g < 200 || b < 200) {
                    dark += 1
                    if (x < minX) minX = x
                    if (x > maxX) maxX = x
                }
            }
        }
        bitmap.recycle()
        return dark to (maxX - minX + 1)
    }

    @Test
    fun measureRobotoFlex() {
        val lines = mutableListOf<String>()
        val sample = "Hamburgefonstiv 0123456789"
        val sizes = listOf(11f, 12f, 14f, 16f, 22f, 24f, 36f, 57f)
        val system = Typeface.create("sans-serif", Typeface.NORMAL)
        val systemBold = Typeface.create("sans-serif", Typeface.BOLD)
        val flexPlain = flex()
        val flex400 = flex("wght" to 400f)
        val flex400opsz14 = flex("wght" to 400f, "opsz" to 14f)
        val flex700 = flex("wght" to 700f)
        val flexGrade = flex("wght" to 400f, "GRAD" to 150f)
        val flexGradeOnly = flex("GRAD" to 150f)
        for (size in sizes) {
            lines += "size=$size system=${width(system, sample, size)} flexPlain=${width(flexPlain, sample, size)} " +
                "flex400=${width(flex400, sample, size)} flex400opsz14=${width(flex400opsz14, sample, size)} " +
                "flex700=${width(flex700, sample, size)} flexGrade=${width(flexGrade, sample, size)} " +
                "flexGradeOnly=${width(flexGradeOnly, sample, size)}"
        }
        for (size in sizes) {
            lines += "size=$size flex400opszSize=" + width(flex("wght" to 400f, "opsz" to size), sample, size)
        }
        lines += "systemBold=${width(systemBold, sample, 24f)} flex700=${width(flex700, sample, 24f)}"
        val clock = "0:08"
        val clock2 = "0:09"
        lines += "clock flex400 ${width(flex400, clock, 36f)} ${width(flex400, clock2, 36f)}"
        val clock3 = "1:11"
        lines += "clock flex400 1:11 ${width(flex400, clock3, 36f)}"
        for (d in '0'..'9') {
            lines += "digit $d flex400=${width(flex400, d.toString(), 36f)} flex700=${width(flex700, d.toString(), 36f)}"
        }
        val inkRegular = inkCount(flex400, "Hamburgefonstiv", 72f)
        val inkGrade = inkCount(flexGrade, "Hamburgefonstiv", 72f)
        val inkBold = inkCount(flex700, "Hamburgefonstiv", 72f)
        val inkGradeOnly = inkCount(flexGradeOnly, "Hamburgefonstiv", 72f)
        lines += "ink regular=$inkRegular grade=$inkGrade bold=$inkBold gradeOnly=$inkGradeOnly"
        val jp = "夜明けの向こう側にある長い名前の曲"
        val ar = "عنوان أغنية خيالي طويل جدا"
        for ((name, text) in listOf("jp" to jp, "ar" to ar)) {
            val plain = inkCount(flex400, text, 48f)
            val grade = inkCount(flexGrade, text, 48f)
            val bold = inkCount(flex700, text, 48f)
            val sys = inkCount(system, text, 48f)
            lines += "$name plain=$plain grade=$grade bold=$bold system=$sys widths " +
                "plain=${width(flex400, text, 48f)} grade=${width(flexGrade, text, 48f)} " +
                "bold=${width(flex700, text, 48f)} system=${width(system, text, 48f)}"
        }
        val mixed = "Hamburgefonstiv 夜明け"
        lines += "mixed flex400=${width(flex400, mixed, 48f)} jp=${width(flex400, jp, 48f)}"
        val paint = Paint(Paint.ANTI_ALIAS_FLAG).apply { typeface = flex400; textSize = 48f }
        lines += "metrics flex400 top=${paint.fontMetrics.top} bottom=${paint.fontMetrics.bottom} " +
            "ascent=${paint.fontMetrics.ascent} descent=${paint.fontMetrics.descent} " +
            "leading=${paint.fontMetrics.leading} spacing=${paint.fontMetrics.bottom - paint.fontMetrics.top}"
        val sysPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { typeface = system; textSize = 48f }
        lines += "metrics system top=${sysPaint.fontMetrics.top} bottom=${sysPaint.fontMetrics.bottom} " +
            "spacing=${sysPaint.fontMetrics.bottom - sysPaint.fontMetrics.top}"
        val jpPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply { typeface = flex400; textSize = 48f }
        lines += "hasGlyph flex400 jp=${jpPaint.hasGlyph(jp.take(1))} ar=${jpPaint.hasGlyph(ar.take(1))} " +
            "latin=${jpPaint.hasGlyph("H")}"
        var root: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
        while (root != null && !File(root, "pants.toml").isFile) {
            root = root.parentFile
        }
        File(requireNotNull(root), "font-measurement.txt").writeText(lines.joinToString("\n"))
        assertTrue(lines.isNotEmpty())
    }
}

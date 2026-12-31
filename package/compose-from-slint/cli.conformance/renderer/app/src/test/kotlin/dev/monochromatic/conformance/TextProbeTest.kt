// Temporary probe measuring Roboto Flex text widths under Android's Paint and Compose to attribute the
// Slint-versus-Compose width gap to its causes. Not part of the bench.
package dev.monochromatic.conformance

import android.graphics.Paint
import android.graphics.Typeface
import android.text.TextPaint
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontVariation
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private const val PROBE_LONG = "The quick brown fox jumps over the lazy dog"

private val PROBE_CASES: List<Pair<String, Float>> = listOf(
    "Hello world" to 20f,
    "Hello world" to 23.6f,
    "Hello world" to 34f,
    "42% done" to 14f,
    "42% done" to 18.8f,
    "42% done" to 26f,
    PROBE_LONG to 20f,
    PROBE_LONG to 23.6f,
    PROBE_LONG to 34f,
)

private fun probeFontFile(): File {
    val relative = "package/font/roboto-flex/android-res/font/roboto_flex.ttf"
    var dir: File? = File(System.getProperty("user.dir") ?: ".").absoluteFile
    while (dir != null) {
        val file = File(dir, relative)
        if (file.isFile) return file
        dir = dir.parentFile
    }
    error("$relative not found above ${System.getProperty("user.dir")}")
}

private fun ansis(text: String): String = text.replace("\n", " ")

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w2000dp-h4000dp-mdpi")
class TextProbeTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private fun layoutOf(node: androidx.compose.ui.semantics.SemanticsNode): TextLayoutResult {
        val results = mutableListOf<TextLayoutResult>()
        val action = node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action
            ?: error("no text layout action")
        require(action.invoke(results))
        return results.single()
    }

    @Test
    fun probeTextWidths() {
        val out = StringBuilder()
        val fontFile = probeFontFile()
        out.appendLine("font=${fontFile.absolutePath}")

        val defaultPaint = Paint()
        out.appendLine(
            "Paint defaults: flags=${defaultPaint.flags} subpixel=${defaultPaint.isSubpixelText} " +
                "linear=${defaultPaint.isLinearText} hinting=${defaultPaint.hinting} " +
                "letterSpacing=${defaultPaint.letterSpacing} textScaleX=${defaultPaint.textScaleX} " +
                "fontFeature=${defaultPaint.fontFeatureSettings}",
        )

        val typefaceDefault = Typeface.createFromFile(fontFile)

        // Raw Android Paint measurements for every case and flag/variation combination.
        for ((text, size) in PROBE_CASES) {
            val paint = TextPaint(Paint.ANTI_ALIAS_FLAG)
            paint.typeface = typefaceDefault
            paint.textSize = size
            out.appendLine("PAINT default $text size=$size: flags=${paint.flags} subpixel=${paint.isSubpixelText} linear=${paint.isLinearText} hinting=${paint.hinting} w=${paint.measureText(text)} letter=${paint.letterSpacing}")

            for ((label, subpixel, linear) in listOf(
                Triple("subF-linF", false, false),
                Triple("subT-linF", true, false),
                Triple("subT-linT", true, true),
                Triple("subF-linT", false, true),
            )) {
                val p2 = TextPaint(Paint.ANTI_ALIAS_FLAG)
                p2.typeface = typefaceDefault
                p2.textSize = size
                p2.isSubpixelText = subpixel
                p2.isLinearText = linear
                out.appendLine("PAINT $label $text size=$size: w=${p2.measureText(text)}")
            }

            for (hint in listOf(Paint.HINTING_OFF, Paint.HINTING_ON)) {
                val p3 = TextPaint(Paint.ANTI_ALIAS_FLAG)
                p3.typeface = typefaceDefault
                p3.textSize = size
                p3.hinting = hint
                out.appendLine("PAINT hint=$hint $text size=$size: w=${p3.measureText(text)}")
            }

            for (opsz in listOf(14f, 24f, size)) {
                val tf = Typeface.Builder(fontFile)
                    .setFontVariationSettings("'wght' 400, 'opsz' $opsz, 'GRAD' 0")
                    .build()
                val p4 = TextPaint(Paint.ANTI_ALIAS_FLAG)
                p4.typeface = tf
                p4.textSize = size
                out.appendLine("PAINT opsz=$opsz $text size=$size: w=${p4.measureText(text)}")
            }

            val tf700 = Typeface.Builder(fontFile)
                .setFontVariationSettings("'wght' 700, 'opsz' 14, 'GRAD' 0")
                .build()
            val p700 = TextPaint(Paint.ANTI_ALIAS_FLAG)
            p700.typeface = tf700
            p700.textSize = size
            out.appendLine("PAINT wght=700 opsz=14 $text size=$size: w=${p700.measureText(text)}")

            val tfGrad = Typeface.Builder(fontFile)
                .setFontVariationSettings("'wght' 400, 'opsz' 14, 'GRAD' 150")
                .build()
            val pGrad = TextPaint(Paint.ANTI_ALIAS_FLAG)
            pGrad.typeface = tfGrad
            pGrad.textSize = size
            out.appendLine("PAINT GRAD=150 $text size=$size: w=${pGrad.measureText(text)}")

            for (kern in listOf("kern 0", "kern 1")) {
                val pk = TextPaint(Paint.ANTI_ALIAS_FLAG)
                pk.typeface = typefaceDefault
                pk.textSize = size
                pk.fontFeatureSettings = kern
                out.appendLine("PAINT $kern $text size=$size: w=${pk.measureText(text)}")
            }
        }

        // Compose Text layout widths with the bench's setup and each variation.
        val rows = mutableListOf<Triple<String, String, TextStyle>>()
        val familyDefault = FontFamily(typefaceDefault)
        for ((text, size) in PROBE_CASES) {
            val unit = size.sp
            val base = TextStyle(fontFamily = familyDefault, fontSize = unit, letterSpacing = 0.sp)
            rows.add(Triple("default", text, base))
            rows.add(Triple("motion", text, base.copy(textMotion = TextMotion.Animated)))
            rows.add(Triple("ls0.5", text, base.copy(letterSpacing = 0.5.sp)))
            rows.add(Triple("ls0.25", text, base.copy(letterSpacing = 0.25.sp)))
            rows.add(Triple("kernOff", text, base.copy(fontFeatureSettings = "kern 0")))
            rows.add(Triple("kernOn", text, base.copy(fontFeatureSettings = "kern 1")))
            val opszFamily = FontFamily(
                Font(
                    fontFile,
                    FontWeight.Normal,
                    FontStyle.Normal,
                    FontVariation.Settings(
                        FontVariation.weight(400),
                        FontVariation.opticalSizing(unit),
                        FontVariation.grade(0),
                    ),
                ),
            )
            rows.add(Triple("opszSize", text, base.copy(fontFamily = opszFamily)))
            rows.add(Triple("motionOpszSize", text, base.copy(fontFamily = opszFamily, textMotion = TextMotion.Animated)))
            val opsz14Family = FontFamily(
                Font(
                    fontFile,
                    FontWeight.Normal,
                    FontStyle.Normal,
                    FontVariation.Settings(
                        FontVariation.weight(400),
                        FontVariation.opticalSizing(14.sp),
                        FontVariation.grade(0),
                    ),
                ),
            )
            rows.add(Triple("opsz14", text, base.copy(fontFamily = opsz14Family)))
            val boldFamily = FontFamily(
                Font(
                    fontFile,
                    FontWeight.Normal,
                    FontStyle.Normal,
                    FontVariation.Settings(
                        FontVariation.weight(700),
                        FontVariation.opticalSizing(14.sp),
                        FontVariation.grade(0),
                    ),
                ),
            )
            rows.add(Triple("wght700", text, base.copy(fontFamily = boldFamily)))
            val gradFamily = FontFamily(
                Font(
                    fontFile,
                    FontWeight.Normal,
                    FontStyle.Normal,
                    FontVariation.Settings(
                        FontVariation.weight(400),
                        FontVariation.opticalSizing(14.sp),
                        FontVariation.grade(150),
                    ),
                ),
            )
            rows.add(Triple("grad150", text, base.copy(fontFamily = gradFamily)))
        }

        val tagToRow = mutableListOf<Pair<String, Triple<String, String, TextStyle>>>()
        rows.forEachIndexed { index, row -> tagToRow.add("probe-$index" to row) }
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalDensity provides Density(1f, 1f),
                    LocalTextStyle provides TextStyle(fontFamily = familyDefault, letterSpacing = 0.sp, lineHeight = TextUnit.Unspecified),
                ) {
                    Box(Modifier.requiredSize(2000.dp, 3900.dp)) {
                        androidx.compose.foundation.layout.Column {
                            for ((tag, row) in tagToRow) {
                                Text(
                                    text = row.second,
                                    style = row.third,
                                    modifier = Modifier.testTag(tag),
                                )
                            }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        for ((tag, row) in tagToRow) {
            val node = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
            val layout = layoutOf(node)
            val (label, text, style) = row
            val bounds = node.boundsInRoot
            out.appendLine(
                "COMPOSE $label text=$text size=${style.fontSize} boundsW=${bounds.width} layoutW=${layout.size.width} " +
                    "maxIntrinsic=${layout.multiParagraph.maxIntrinsicWidth} lineRight=${layout.getLineRight(0)} " +
                    "height=${layout.size.height} lines=${layout.lineCount} family=${style.fontFamily}",
            )
        }

        val workDir = System.getProperty("conformance.workDir") ?: error("conformance.workDir unset")
        File(workDir).mkdirs()
        File(workDir, "probe-results.txt").writeText(out.toString())
    }
}

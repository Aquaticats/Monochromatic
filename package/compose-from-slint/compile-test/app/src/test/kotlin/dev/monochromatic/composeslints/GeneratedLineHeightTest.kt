// What: draws the generated line-height example with real Compose and holds each probe and text height against
// Slint's measured values.
// Why: a listener sees the spacing between wrapped lines and the room the text takes in its layout, so a text with
// `line-height-factor` must be measured and drawn at the height Slint draws it.
package dev.monochromatic.composeslints

// What: `android.graphics.Typeface` loads the shared Inter font file for Compose text.
// Why: Slint drew the fixture with Inter Variable, so Compose needs the same typeface to match its line heights.
import android.graphics.Typeface
// What: `androidx.compose.material3.MaterialTheme` and `LocalTextStyle` give the text the shared font and defaults.
// Why: the generated window inherits the app's text style and draws inside the app's Material theme.
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider` supplies the test's text style.
// Why: generated text inherits the font family from `LocalTextStyle`.
import androidx.compose.runtime.CompositionLocalProvider
// What: `LocalDensity` converts drawn pixels to Slint's logical pixels and sets the text scale.
// Why: Slint reports logical pixels and Compose bounds are in device pixels, and the 200 percent check doubles only the font scale.
import androidx.compose.ui.platform.LocalDensity
// What: `Density` builds the 200 percent text scale around the test display density.
// Why: only the font scale changes so places stay in the same logical pixel grid.
import androidx.compose.ui.unit.Density
// What: `SemanticsNode` and `boundsInRoot` give one node's drawn place and size.
// Why: the test reads the drawn probes and texts, not the state behind them.
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `TextStyle`, `FontFamily` set the test's font family.
// Why: the fixture imports Inter Variable, which Compose gets through `LocalTextStyle`.
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.TextUnit
// What: `sp` builds the zero letter spacing the shared style uses.
// Why: Material's default tracking would widen the wrapped words and change their breaks.
import androidx.compose.ui.unit.sp
// What: the generated window and state are imported from the package the generator writes.
// Why: the test draws the exact Kotlin the generator wrote from `line_height.slint`.
import dev.monochromatic.composeslints.screens.LineHeight
import dev.monochromatic.composeslints.screens.LineHeightState
// What: `org.json` reads Slint's measurement file, and `java.io.File` finds it in the checkout.
// Why: every expected number comes from drawing the same fixture with slint-viewer 1.19.1.
import org.json.JSONObject
import java.io.File
// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose.
// Why: the checks read the real drawn bounds and generated state values.
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `lineHeightCheckoutRoot()` finds the checkout root Gradle passes to the test process.
// Why: Slint's measurement file and the shared font live in the checkout.
private fun lineHeightCheckoutRoot(): File =
    File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))

// What: `lineHeightMeasurements()` reads Slint's measured bounds for the fixture.
// Why: the test compares with the numbers slint-viewer 1.19.1 drew, never with copies.
private fun lineHeightMeasurements(): JSONObject =
    JSONObject(
        File(
            lineHeightCheckoutRoot(),
            "package/compose-from-slint/compose-support/fixtures/slint_line_height_measurements.json",
        ).readText(),
    ).getJSONObject("line_height.slint").getJSONObject("elements")

// What: `sharedLineHeightInter()` loads the Inter family both sides draw with.
// Why: line breaks and heights match only when Slint and Compose use the same typeface.
private fun sharedLineHeightInter(): FontFamily = FontFamily(
    Typeface.createFromFile(
        File(lineHeightCheckoutRoot(), "package/ide/app/asset/font/InterVariable.ttf"),
    ),
)

// What: `GeneratedLineHeightTest` checks a text with `line-height-factor` against Slint's measured bounds.
// Why: wrapped text with a factor taller or tighter than the font's own must still fit its layout and its probe.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h400dp-mdpi")
class GeneratedLineHeightTest {
    // What: `rule` hosts the generated screen in an empty Compose activity.
    // Why: the checks read the drawn bounds of the text and the probes below them.
    @get:Rule
    val rule = createComposeRule()

    // What: `logicalBounds(node)` reads one node's logical bounds.
    // Why: Slint reports logical pixels and the test density converts Compose pixels to the same units.
    private fun logicalBounds(node: SemanticsNode): FloatArray {
        val density = rule.density.density
        val bounds = node.boundsInRoot
        return floatArrayOf(
            bounds.left / density,
            bounds.top / density,
            bounds.width / density,
            bounds.height / density,
        )
    }

    // What: `lineHeightFactorChangesTheHeightAndTheLayoutBelow` draws the three texts and compares each with Slint.
    // Why: a text's own line spacing and the height its layout counts must both follow the factor.
    @Test
    fun lineHeightFactorChangesTheHeightAndTheLayoutBelow() {
        // Slint's measured bounds of every named element in the fixture.
        val expected = lineHeightMeasurements()
        // The generated state the test draws.
        val state = LineHeightState()
        // The shared Inter family the fixture names.
        val inter = sharedLineHeightInter()
        // Draw the generated window with Slint's font and text flags.
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = inter,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    LineHeight(state)
                }
            }
        }
        rule.waitForIdle()
        // Every named element keeps Slint's place and height within whole-pixel rounding.
        /** Failures found over all elements. */
        val failures = mutableListOf<String>()
        for (tag in listOf(
            "natural-text",
            "natural-probe",
            "tall-text",
            "tall-probe",
            "middle-text",
            "middle-probe",
        )) {
            // Slint's bounds of this element.
            val slint = expected.getJSONObject(tag)
            // Compose's drawn logical bounds of the same element.
            val node = rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
            val bounds = logicalBounds(node)
            // The drawn text style, for a mismatch report.
            val results = mutableListOf<androidx.compose.ui.text.TextLayoutResult>()
            node.config.getOrNull(androidx.compose.ui.semantics.SemanticsActions.GetTextLayoutResult)
                ?.action?.invoke(results)
            val style = results.firstOrNull()?.layoutInput?.style
            val detail = "$tag style lineHeight=${style?.lineHeight} lineHeightStyle=${style?.lineHeightStyle}"
            // Whole-pixel rounding tolerance in logical pixels.
            val tolerance = 1.5f
            fun check(label: String, wanted: Double, got: Double) {
                if (kotlin.math.abs(wanted - got) > tolerance) {
                    failures.add("$label expected $wanted but was $got ($detail)")
                }
            }
            check("$tag x", slint.getDouble("x").toFloat().toDouble(), bounds[0].toDouble())
            check("$tag y", slint.getDouble("y").toFloat().toDouble(), bounds[1].toDouble())
            check("$tag width", slint.getDouble("width").toFloat().toDouble(), bounds[2].toDouble())
            check("$tag height", slint.getDouble("height").toFloat().toDouble(), bounds[3].toDouble())
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString("\n"))
        }
    }

    // What: `lineHeightFactorStillScalesAtTwoHundredPercentText` draws the fixture at 200 percent text scale.
    // Why: a factor taller than the font's natural line height must stay taller when the system text size doubles.
    @Test
    fun lineHeightFactorStillScalesAtTwoHundredPercentText() {
        // The generated state the test draws.
        val state = LineHeightState()
        // The shared Inter family the fixture names.
        val inter = sharedLineHeightInter()
        // Draw the generated window at double the system text scale.
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = inter,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                    LocalDensity provides Density(rule.density.density, 2f),
                ) {
                    LineHeight(state)
                }
            }
        }
        rule.waitForIdle()
        // The drawn heights of the natural and tall texts at 200 percent.
        val natural = logicalBounds(rule.onNodeWithTag("natural-text", useUnmergedTree = true).fetchSemanticsNode())[3]
        val middle = logicalBounds(rule.onNodeWithTag("middle-text", useUnmergedTree = true).fetchSemanticsNode())[3]
        val tall = logicalBounds(rule.onNodeWithTag("tall-text", useUnmergedTree = true).fetchSemanticsNode())[3]
        println("LINE_HEIGHT_200 natural=$natural middle=$middle tall=$tall")
        // A taller factor must draw a taller block than the natural line height.
        assertEquals("tall text $tall must be taller than natural text $natural", true, tall > natural)
        assertEquals("middle text $middle must be taller than natural text $natural", true, middle > natural)
    }
}

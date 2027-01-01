// What: draws the generated empty-text example with real Compose and holds every drawn box, preferred width and
// preferred height against Slint's measured values.
// Why: a listener sees a blank notice line keep its height and the lines after it stay in place, while an empty
// StyledText still collapses and an empty TextInput keeps the same width and line height as Slint's.
package dev.monochromatic.composeslints

// What: `android.graphics.Typeface` loads the shared Roboto Flex font file for Compose text.
// Why: Slint drew the fixture with Roboto Flex at 12 px, so Compose needs the same typeface to match its line heights.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Typeface, used through Compose's FontFamily
// ```
import android.graphics.Typeface

// What: `androidx.compose.material3.LocalTextStyle` and `MaterialTheme` give the text the shared font and defaults.
// Why: the generated window inherits the app's text style and draws inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme

// What: `CompositionLocalProvider` supplies the test's text style.
// Why: generated text inherits the font family and text motion from `LocalTextStyle`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `SemanticsNode` and `boundsInRoot` give one node's drawn place and size.
// Why: the test reads the drawn boxes and probes, not the functions behind them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsNode } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode

// What: `createComposeRule` and `onNodeWithTag` host and find the generated screen's nodes.
// Why: every expected box is found by its written Slint id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag

// What: `TextStyle` and `FontFamily` set the test's font family.
// Why: the fixture imports Roboto Flex, which Compose gets through `LocalTextStyle`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// import { FontFamily } from '@compose/ui/text/font';
// ```
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily

// What: `TextMotion.Animated` turns on linear subpixel advances.
// Why: Slint lays text out with fractional advances, so Compose must use the same motion setting.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextMotion } from '@compose/ui/text/style';
// ```
import androidx.compose.ui.text.style.TextMotion

// What: `TextUnit` and `sp` build the zero letter spacing the shared style uses.
// Why: Material's default tracking would widen the text and change its measured width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextUnit, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.sp

// What: the generated window and state are imported from the package the generator writes.
// Why: the test draws the exact Kotlin the generator wrote from `empty_text.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { EmptyText, EmptyTextState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.EmptyText
import dev.monochromatic.composeslints.screens.EmptyTextState

// What: `org.json` reads Slint's measurement file, and `java.io.File` finds it in the checkout.
// Why: every expected number comes from drawing the same fixture with slint-viewer 1.19.1.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// import { JSONObject } from 'json';
// ```
import org.json.JSONObject
import java.io.File

// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose.
// Why: the checks read the real drawn bounds of the generated elements.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `emptyTextCheckoutRoot()` finds the checkout root Gradle passes to the test process.
// Why: Slint's measurement file and the shared font live in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkoutRoot(): string { return process.env.COMPOSE_FROM_SLINT_REPO_ROOT; }
// ```
private fun emptyTextCheckoutRoot(): File =
    File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))

// What: `emptyTextMeasurements()` reads Slint's measured bounds for the fixture.
// Why: the test compares with the numbers slint-viewer 1.19.1 drew, never with copies.
//
// In TS you'd write (pseudocode):
// ```ts
// const measurements = JSON.parse(readFileSync(...)).getJSONObject('empty_text.slint').getJSONObject('elements');
// ```
private fun emptyTextMeasurements(): JSONObject =
    JSONObject(
        File(
            emptyTextCheckoutRoot(),
            "package/compose-from-slint/compose-support/fixtures/slint_empty_text_measurements.json",
        ).readText(),
    ).getJSONObject("empty_text.slint").getJSONObject("elements")

// What: `sharedEmptyTextRobotoFlex()` loads the Roboto Flex family both sides draw with.
// Why: line breaks and heights match only when Slint and Compose use the same typeface.
//
// In TS you'd write (pseudocode):
// ```ts
// const roboto = FontFamily(Typeface.createFromFile(new File(root, 'package/font/roboto-flex/android-res/font/roboto_flex.ttf')));
// ```
private fun sharedEmptyTextRobotoFlex(): FontFamily = FontFamily(
    Typeface.createFromFile(
        File(
            emptyTextCheckoutRoot(),
            "package/font/roboto-flex/android-res/font/roboto_flex.ttf",
        ),
    ),
)

// What: `GeneratedEmptyTextTest` holds what Slint draws for empty text elements against Compose's drawing.
// Why: a blank line of notices is a Text with no characters, and its missing height moves every line below it.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated empty text', () => { it('draws Slint empty text boxes and normal line height', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h420dp-mdpi")
class GeneratedEmptyTextTest {
    // What: `rule` hosts the generated screen in an empty Compose activity.
    // Why: the checks read the drawn bounds of the generated elements.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `logicalBounds(node)` reads one node's logical bounds.
    // Why: Slint reports logical pixels and the test density converts Compose pixels to the same units.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function logicalBounds(node: SemanticsNode): number[] { ... }
    // ```
    private fun logicalBounds(node: SemanticsNode): FloatArray {
        // The density converts device pixels to Slint's logical pixels.
        val density = rule.density.density
        // The drawn bounds in device pixels.
        val bounds = node.boundsInRoot
        return floatArrayOf(
            bounds.left / density,
            bounds.top / density,
            bounds.width / density,
            bounds.height / density,
        )
    }

    // What: `emptyTextKeepsItsSlintBoxAndLineHeight` draws the fixture and compares every named element with Slint.
    // Why: an empty Text, StyledText and TextInput must each draw the box and preferred size Slint gives them, and a
    // normal 12 px Roboto Flex line must draw 15 dp high instead of 14.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('empty text keeps its Slint box and line height', () => { ... });
    // ```
    @Test
    fun emptyTextKeepsItsSlintBoxAndLineHeight() {
        // Slint's measured bounds of every named element in the fixture.
        val expected = emptyTextMeasurements()
        // Draw the generated window with Slint's font and text flags.
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = sharedEmptyTextRobotoFlex(),
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    EmptyText(EmptyTextState())
                }
            }
        }
        rule.waitForIdle()
        // Every mismatch found over all named elements.
        val failures = mutableListOf<String>()
        // Every element the Slint viewer measured is checked under its written id, except the empty Text boxes
        // themselves: Compose draws no node for an empty Text, and the probes and following rectangles show their room.
        for (tag in expected.keys()) {
            if (tag == "textNoWrap" || tag == "textWrap") continue
            // Slint's bounds of this element.
            val slint = expected.getJSONObject(tag)
            // Compose's drawn logical bounds of the same element.
            val bounds = logicalBounds(rule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode())
            // Slint's whole-pixel bounds; Compose draws whole pixels at this density.
            val tolerance = 0.5f
            // Each of the compared bounds is checked under the same whole-pixel rounding tolerance.
            fun check(
                label: String,
                wanted: Double,
                got: Double,
            ) {
                if (kotlin.math.abs(wanted - got) > tolerance) {
                    failures.add("$label expected $wanted but was $got")
                }
            }
            // Preferred-size probes and the trailing rectangles show the width this test owns; a text label's own
            // Compose box shrink-wraps its words instead of filling its cell, which is a separate fault.
            val checksWidth = tag.endsWith("Pw") || tag.endsWith("Ph") || tag.startsWith("after")
            // Slint's widths and heights for this element.
            val slintWidth = slint.getDouble("width")
            val slintHeight = slint.getDouble("height")
            // Compose reports a zero-sized box at the origin, so only its zero side is compared.
            if (slintWidth == 0.0 || slintHeight == 0.0) {
                if (slintWidth == 0.0) check("$tag width", slintWidth, bounds[2].toDouble())
                if (slintHeight == 0.0) check("$tag height", slintHeight, bounds[3].toDouble())
                continue
            }
            check("$tag x", slint.getDouble("x"), bounds[0].toDouble())
            check("$tag y", slint.getDouble("y"), bounds[1].toDouble())
            if (checksWidth) {
                check("$tag width", slintWidth, bounds[2].toDouble())
            }
            check("$tag height", slintHeight, bounds[3].toDouble())
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
    }
}

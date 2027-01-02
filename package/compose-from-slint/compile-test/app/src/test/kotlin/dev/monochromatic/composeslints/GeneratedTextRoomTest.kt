package dev.monochromatic.composeslints

// What: `android.graphics.Typeface` loads the shared Inter font file for Compose text.
// Why: Slint drew the fixture with this font, so Compose must use the same one for comparable heights.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Typeface, used through Compose's FontFamily
// ```
import android.graphics.Typeface

// What: `androidx.compose.foundation.layout.Box`, `requiredSize` and `modifier` lay out the test window.
// Why: the test draws the generated window at Slint's logical pixel size and wraps text for the measure count.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize

// What: `androidx.compose.material3.LocalTextStyle` and `MaterialTheme` give the text its shared font and defaults.
// Why: the generated window inherits the app's text style and draws inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme

// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the test's text style and font scale.
// Why: the text scale changes through LocalDensity exactly as it does on a device.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `androidx.compose.ui.Modifier` configures the drawn test layout.
// Why: each counting wrapper is a real node inside the column.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier

// What: `androidx.compose.ui.layout.layout` counts how many times a text node is measured.
// Why: the brief asks that no text is laid out twice per frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout

// What: `androidx.compose.ui.platform.LocalDensity`, `Density`, `dp` and `sp` convert device text sizes.
// Why: the fixture is drawn at 100, 130 and 200 percent system text scale.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// import { Density, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp

// What: `dev.monochromatic.composeslints.screens.*` imports the generated text room window.
// Why: the test draws the exact Kotlin the generator wrote from the text-room fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextRoom, TextRoomState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.TextRoom
import dev.monochromatic.composeslints.screens.TextRoomState

// What: the generated support classes build the counting column with one text of each kind.
// Why: the same generated support composables draw the measured texts as the generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SlintVerticalLayout, StyledText, rememberSlintTextMetrics, Text as SlintText, BoxAlignment } from './screens/support';
// ```
import dev.monochromatic.composeslints.screens.support.BoxAlignment
import dev.monochromatic.composeslints.screens.support.SlintMeasurement
import dev.monochromatic.composeslints.screens.support.SlintVerticalLayout
import dev.monochromatic.composeslints.screens.support.StyledText
import dev.monochromatic.composeslints.screens.support.Text as SlintText
import dev.monochromatic.composeslints.screens.support.rememberSlintTextMetrics

// What: `java.io.File` reads Slint's measurement files and the shared font from the checkout.
// Why: every expected number and the font live on disk, never in the test source.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// ```
import java.io.File
import java.util.Locale
import kotlin.math.abs

// What: `org.json.JSONObject` parses Slint's measurement files.
// Why: the expected rectangle places and text heights come from Slint's drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// JSON.parse(text)
// ```
import org.json.JSONObject

// What: `org.junit.*` supplies assertions, the rule and annotations.
// Why: each Robolectric method draws real generated Compose UI and checks what a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `countingLayout` wraps content in a layout modifier that increments one index's measure counter.
// Why: every call is one measure of that text node.
//
// In TS you'd write (pseudocode):
// ```ts
// function Modifier.countingLayout(measures: number[], index: number): Modifier { return this.then(Modifier.layout((m, c) => { measures[index]++; ... })); }
// ```
private fun Modifier.countingLayout(
    measures: IntArray,
    index: Int,
): Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        measures[index] += 1
        val placeable = measurable.measure(constraints)
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    },
)

// What: `assertLogicalClose` compares one logical-pixel value with Slint's number.
// Why: a failure names the case, field and both numbers so a reader sees what moved.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertLogicalClose(label: string, expected: number, actual: number, tolerance: number): void { ... }
// ```
private fun assertLogicalClose(
    label: String,
    expected: Double,
    actual: Double,
    tolerance: Double,
) {
    val difference = abs(actual - expected)
    if (difference > tolerance) {
        throw AssertionError(
            String.format(
                Locale.ROOT,
                "%s: Slint says %.3f, Compose measured %.3f (difference %.3f)",
                label,
                expected,
                actual,
                difference,
            ),
        )
    }
}

// What: `GeneratedTextRoomTest` checks that every text kind gets its drawn height in generated layouts.
// Why: a column with a text between two rectangles shows a wrong height as the lower rectangle moving.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated text room', () => {
//   it('gives each text its touched height at every text scale', () => { ... });
//   it('measures each text once per frame', () => { ... });
// });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w920dp-h1120dp-mdpi")
class GeneratedTextRoomTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the Compose test rule draws the real generated tree and exposes every tagged node.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `checkoutRoot()` returns the checkout root passed by Gradle.
    // Why: Slint's measurement files and the shared font are reached by checkout-relative path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function checkoutRoot(): File { return new File(System.getProperty('composeSupport.repoRoot')); }
    // ```
    private fun checkoutRoot(): File =
        File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))

    // What: `sharedInter()` loads the Inter variable font both sides draw with.
    // Why: line breaks and heights agree only when Slint and Compose use the same typeface.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function sharedInter(): FontFamily { return FontFamily(Typeface.createFromFile(fontFile)); }
    // ```
    private fun sharedInter(): FontFamily = FontFamily(
        Typeface.createFromFile(
            File(checkoutRoot(), "package/ide/app/asset/font/InterVariable.ttf"),
        ),
    )

    // What: `layoutHeight` reads the drawn text's paragraph height in logical pixels from its semantics layout result.
    // Why: a text's drawn height and the height the column reserved must match to a pixel.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function layoutHeight(node): number { const results: TextLayoutResult[] = []; node.config[...].action(results); return results[0].multiParagraph.height / density; }
    // ```
    private fun layoutHeight(tag: String): Double {
        val node = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode()
        val results = ArrayList<TextLayoutResult>()
        composeTestRule.runOnIdle {
            node.config[SemanticsActions.GetTextLayoutResult].action?.invoke(results)
        }
        assertEquals("$tag layout results", 1, results.size)
        return results[0].multiParagraph.height.toDouble() / composeTestRule.density.density
    }

    // What: `rectangleBounds(tag)` reads one drawn rectangle's logical bounds inside the window root.
    // Why: the rectangles above and below each text show the height the layout gave the text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function rectangleBounds(tag): Bounds { const b = onNodeWithTag(tag).fetchSemanticsNode().boundsInRoot; return { x: b.left / density, ... }; }
    // ```
    private fun rectangleBounds(tag: String): FloatArray {
        val bounds = composeTestRule.onNodeWithTag(tag, useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val density = composeTestRule.density.density
        return floatArrayOf(
            bounds.left / density,
            bounds.top / density,
            bounds.width / density,
            bounds.height / density,
        )
    }

    // What: `columnsGetTheirDrawnHeightAtEveryTextScale` draws the text room at 100, 130 and 200 percent.
    // Why: Slint's server-drawn rectangle places show whether every text kind and italic text got the room it draws in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('columns get their drawn height at every text scale', () => { ... });
    // ```
    @Test
    fun columnsGetTheirDrawnHeightAtEveryTextScale() {
        // The checkout root holding Slint's measurement files.
        val root = checkoutRoot()
        // Slint's rectangle and text places for the three text scales.
        val fixture = JSONObject(
            File(
                root,
                "package/compose-from-slint/compose-support/fixtures/slint_text_room_measurements.json",
            ).readText(),
        ).getJSONObject("slint_text_room.slint").getJSONObject("scales")
        // Slint's preferred and least heights of limited texts at several widths.
        val heightFixture = JSONObject(
            File(
                root,
                "package/compose-from-slint/compose-support/fixtures/slint_text_limit_heights_measurements.json",
            ).readText(),
        ).getJSONObject("slint_text_limit_heights.slint").getJSONObject("elements")
        // The shared Inter font family.
        val inter = sharedInter()
        // The generated state of the text-room window.
        val state = TextRoomState()
        // The system text scale as 100, 130 or 200 percent.
        val scale = androidx.compose.runtime.mutableStateOf(100)
        // Draw the generated window with Slint's font, text flags and system text scale.
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = inter,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    val density = LocalDensity.current
                    val fontScale = when (scale.value) {
                        200 -> 2f
                        130 -> 1.3f
                        else -> 1f
                    }
                    CompositionLocalProvider(
                        LocalDensity provides Density(density.density, fontScale),
                    ) {
                        Box(Modifier.requiredSize(900.dp, 1100.dp)) {
                            TextRoom(state)
                        }
                    }
                }
            }
        }
        // Every geometry failure across the three scales, reported together.
        val failures = ArrayList<String>()
        for (percent in listOf(100, 130, 200)) {
            // Switch the device text scale, as a system setting change does.
            scale.value = percent
            composeTestRule.waitForIdle()
            // The expected element places at this scale.
            val elements = fixture.getJSONObject(percent.toString()).getJSONObject("elements")
            // Slint rounds a wrapped paragraph's line height differently from Android, which adds up over lines.
            val slintTolerance = 3.5 * percent / 100.0
            // Every column's two rectangles are compared locally with Slint's drawing.
            for (name in elements.keys()) {
                if (!name.endsWith("Top") && !name.endsWith("Bottom")) continue
                // The rectangle's expected place and size from Slint.
                val expected = elements.getJSONObject(name)
                // The rectangle's actual place and size from Compose.
                val actual = rectangleBounds(name)
                val label = "$percent $name"
                try {
                    assertLogicalClose("$label x", expected.getDouble("x"), actual[0].toDouble(), slintTolerance)
                    assertLogicalClose("$label width", expected.getDouble("width"), actual[2].toDouble(), 1.0)
                    assertLogicalClose("$label height", expected.getDouble("height"), actual[3].toDouble(), 1.0)
                    // Android adds fallback font line spacing for Chinese that Inter lacks, so those heights
                    // are checked only against Compose's own drawn height below.
                    if (name.endsWith("Bottom") && !name.contains("Chinese") && !name.contains("Mix")) {
                        val column = name.removeSuffix("Bottom")
                        val expectedTop = elements.getJSONObject("${column}Top")
                        val actualTop = rectangleBounds("${column}Top")
                        val expectedGap = expected.getDouble("y") - expectedTop.getDouble("y")
                        val actualGap = (actual[1] - actualTop[1]).toDouble()
                        assertLogicalClose("$percent $column column height", expectedGap, actualGap, slintTolerance)
                    }
                } catch (error: AssertionError) {
                    failures.add(error.message ?: "assertion failed")
                }
            }
            // Every text kind fits the height the column reserved for it; Slint ceils whole-paragraph line height while Compose rounds each drawn line, so drawn text can be shorter than the reserved room.
            for (name in elements.keys()) {
                if (!name.endsWith("Text")) continue
                // The column's text cell lies between the top and bottom rectangles.
                val column = name.removeSuffix("Text")
                val top = rectangleBounds("${column}Top")
                val bottom = rectangleBounds("${column}Bottom")
                val reserved = (bottom[1] - (top[1] + top[3])).toDouble()
                val drawn = layoutHeight(name)
                try {
                    assertTrue(
                        "$percent $name drawn height $drawn must fit reserved $reserved",
                        drawn <= reserved + 1.0,
                    )
                } catch (error: AssertionError) {
                    failures.add(error.message ?: "assertion failed")
                }
            }
        }
        if (failures.isNotEmpty()) {
            throw AssertionError(failures.joinToString(separator = "\n"))
        }
        // At 100 percent, Slint's preferred and least heights at several widths match the generated text's info.
        scale.value = 100
        composeTestRule.waitForIdle()
        for (width in listOf(60, 120, 240, 400)) {
            val id = "limitWidth$width"
            val expectedPreferred = heightFixture
                .getJSONObject("limitW${width}L2Preferred")
                .getDouble("width")
            val expectedLeast = heightFixture
                .getJSONObject("limitW${width}L2Least")
                .getDouble("width")
            val info = when (width) {
                60 -> state.limitWidth60Text.infoV(60f)
                120 -> state.limitWidth120Text.infoV(120f)
                240 -> state.limitWidth240Text.infoV(240f)
                else -> state.limitWidth400Text.infoV(400f)
            }
            assertLogicalClose("$id preferred-height", expectedPreferred, info.preferred.toDouble(), 2.5)
            assertLogicalClose("$id least-height", expectedLeast, info.min.toDouble(), 2.5)
        }
    }

    // What: `oneColumnMeasureEachTextKindOnce` counts the cell info and Compose measures of each text kind.
    // Why: nothing may be measured twice per frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one column measures each text kind once', () => { ... });
    // ```
    @Test
    fun oneColumnMeasureEachTextKindOnce() {
        // The shared Inter font family.
        val inter = sharedInter()
        // The generated state holding the three texts of the several-line cases.
        val room = TextRoomState()
        // The plain wrapping text state.
        val plain = room.plainLatinSeveralText
        // The two-line limited text state.
        val limited = room.limitLatinSeveralText
        // The styled wrapping text state.
        val styled = room.styledLatinSeveralText
        // How many times each cell's horizontal info was asked.
        val infoH = IntArray(3)
        // How many times each cell's vertical info was asked.
        val infoV = IntArray(3)
        // How many times each text content node was measured.
        val measures = IntArray(3)
        // Note each text layout that is really worked out from here on.
        SlintMeasurement.reset()
        // Draw one column with the three generated text kinds.
        composeTestRule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = inter,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                        textMotion = TextMotion.Animated,
                    ),
                ) {
                    val metrics = rememberSlintTextMetrics()
                    plain.metrics = metrics
                    limited.metrics = metrics
                    styled.metrics = metrics
                    Box(Modifier.requiredSize(300.dp, 500.dp).testTag("column")) {
                        SlintVerticalLayout(alignment = BoxAlignment.Start) {
                            Cell(
                                infoH = { height -> infoH[0] += 1; plain.infoH(height) },
                                infoV = { width -> infoV[0] += 1; plain.infoV(width) },
                            ) {
                                Box(Modifier.countingLayout(measures, 0)) {
                                    SlintText(plain)
                                }
                            }
                            Cell(
                                infoH = { height -> infoH[1] += 1; limited.infoH(height) },
                                infoV = { width -> infoV[1] += 1; limited.infoV(width) },
                            ) {
                                Box(Modifier.countingLayout(measures, 1)) {
                                    SlintText(limited)
                                }
                            }
                            Cell(
                                infoH = { height -> infoH[2] += 1; styled.infoH(height) },
                                infoV = { width -> infoV[2] += 1; styled.infoV(width) },
                            ) {
                                Box(Modifier.countingLayout(measures, 2)) {
                                    StyledText(styled)
                                }
                            }
                        }
                    }
                }
            }
        }
        composeTestRule.waitForIdle()
        println(
            String.format(
                Locale.ROOT,
                "MEASURE text-room infoH=%s infoV=%s measures=%s",
                infoH.contentToString(),
                infoV.contentToString(),
                measures.contentToString(),
            ),
        )
        SlintMeasurement.stop()
        // A layout asks once to place its cells, and once more when Compose moved on meanwhile
        // (`readSizesThenMeasure`). The second question is answered from the kept size.
        if (infoV.any { it !in 1..2 }) {
            throw AssertionError("each text's infoV must be asked once or twice; counts were ${infoV.contentToString()}")
        }
        // What: `repeated` holds the text layouts that were worked out more often than there are texts in the column.
        // Why: asking twice is cheap, working a text out twice is not. The three texts have the same words, so each of them
        // adds one equal record for each use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const repeated = [...countBy(textLayouts())].filter(([, count]) => count > measures.length);
        // ```
        val repeated = SlintMeasurement.textLayouts().groupingBy { it }.eachCount().filterValues { it > measures.size }
        if (repeated.isNotEmpty()) {
            throw AssertionError("each text may be laid out once for one width and use; more often: $repeated")
        }
        if (measures.any { it > 1 }) {
            throw AssertionError("no text may be measured more than once; counts were ${measures.contentToString()}")
        }
        assertTrue(infoH.all { it >= 1 })
    }
}

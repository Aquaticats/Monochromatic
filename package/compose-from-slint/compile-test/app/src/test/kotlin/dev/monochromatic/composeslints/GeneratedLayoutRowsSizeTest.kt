// What: draws the generated layout_rows_size example with real Compose and holds every size Slint computes for a
// layout holding a `for` or an `if` against Slint's measured values.
// Why: a layout's preferred and least heights must count every repeated row and present conditional cell, and
// changing the model or a condition while the screen is open must keep the drawn screen equal to Slint.
package dev.monochromatic.composeslints

// What: `android.graphics.Typeface` loads the shared Inter font file for Compose text.
// Why: Slint drew the wrapped rows with Inter Variable, so Compose needs the same typeface to match them.
//
// In TS you'd write (pseudocode):
// ```ts
// // Android Typeface, loaded through Compose FontFamily
// ```
import android.graphics.Typeface
// What: `androidx.compose.material3.LocalTextStyle` and `MaterialTheme` set the shared font and theme.
// Why: generated text inherits the test's font and Material defaults.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider`, `getValue`, `mutableStateOf` and `setValue` supply the changing text scale.
// Why: the 200 percent case changes the device font scale the generated screen draws with.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
// What: `LocalDensity`, `Density`, `TextUnit`, `dp`, `sp` and `TextStyle` build the device text settings.
// Why: the 200 percent case draws the same generated screen at twice the system text size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui/platform';
// import { Density, TextUnit, dp, sp } from '@compose/ui/unit';
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.style.TextMotion
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: the generated layout example and its state.
// Why: the test draws the exact Kotlin the generator wrote for the fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutRowsSize, LayoutRowsSizeState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.LayoutRowsSize
import dev.monochromatic.composeslints.screens.LayoutRowsSizeState
// What: `org.json` reads Slint's measurement file, and `java.io.File` finds it in the checkout.
// Why: every expected number comes from drawing the same fixture with slint-viewer 1.19.1.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// import { JSONObject } from 'json';
// ```
import org.json.JSONArray
import org.json.JSONObject
import java.io.File
// What: JUnit and Robolectric draw the generated screen on the host JVM with real Compose.
// Why: the checks read the real drawn bounds and generated state values.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `layoutRowsCheckoutRoot()` finds the checkout root Gradle passes to the test process.
// Why: Slint's measurement file lives in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkoutRoot(): string { return process.env.COMPOSE_FROM_SLINT_REPO_ROOT; }
// ```
private fun layoutRowsCheckoutRoot(): File =
    File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))

// What: `layoutRowsMeasurements()` reads Slint's measured cases for the fixture.
// Why: the test compares with the numbers slint-viewer 1.19.1 drew and computed, never with copies.
//
// In TS you'd write (pseudocode):
// ```ts
// function measurements(): Record<string, unknown> { return JSON.parse(readFileSync(...)); }
// ```
private fun layoutRowsMeasurements(): JSONObject =
    JSONObject(
        File(
            layoutRowsCheckoutRoot(),
            "package/compose-from-slint/compose-support/fixtures/slint_layout_rows_size_measurements.json",
        ).readText(),
    ).getJSONObject("layout_rows_size.slint").getJSONObject("cases")

// What: `sharedLayoutRowsInter()` loads the Inter family both sides draw with.
// Why: wrapped line breaks and heights match only when Slint and Compose use the same typeface.
//
// In TS you'd write (pseudocode):
// ```ts
// function sharedInter(): FontFamily { return FontFamily(Typeface.createFromFile(fontFile)); }
// ```
private fun sharedLayoutRowsInter(): FontFamily = FontFamily(
    Typeface.createFromFile(
        File(layoutRowsCheckoutRoot(), "package/music-player/desktop-app/ui/fonts/InterVariable.ttf"),
    ),
)

// What: `layoutRowsStringList(array)` turns a JSON string array into the Kotlin list the generated model holds.
// Why: the fixture's data overrides name a model value in JSON.
//
// In TS you'd write (pseudocode):
// ```ts
// function stringList(array: string[]): string[] { return [...array]; }
// ```
private fun layoutRowsStringList(array: JSONArray): List<String> {
    val out = ArrayList<String>(array.length())
    for (index in 0 until array.length()) out.add(array.getString(index))
    return out
}

// What: `applyLayoutRowsData(state, data)` writes one case's Slint data into the generated state.
// Why: each case's full data resets the earlier case's model and conditions so one open screen can run them all.
//
// In TS you'd write (pseudocode):
// ```ts
// function applyData(state: LayoutRowsSizeState, data: Record<string, unknown>): void { ... }
// ```
private fun applyLayoutRowsData(
    state: LayoutRowsSizeState,
    data: JSONObject,
) {
    // The generated property names follow the written Slint names without dashes.
    state.names.set(layoutRowsStringList(data.getJSONArray("names")))
    state.wrappedLines.set(layoutRowsStringList(data.getJSONArray("wrapped-lines")))
    state.singleCount.set(data.getInt("single-count"))
    state.emptyCount.set(data.getInt("empty-count"))
    state.showExtra.set(data.getBoolean("show-extra"))
    state.showHidden.set(data.getBoolean("show-hidden"))
    // The fixture's bench-text-scale names Slint's 200 percent size; Compose sets LocalDensity fontScale instead.
}

// What: `GeneratedLayoutRowsSizeTest` checks the generated layout size functions and drawn rows against Slint.
// Why: a listener sees the right rows with the right gaps when the model or an `if` changes while the screen is open.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedLayoutRowsSizeTest {
    // What: `rule` hosts the generated screen in an empty Compose activity.
    // Why: the checks read real drawn bounds and generated state values from the renderer the app uses.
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

    // What: `assertHeightClose(label, expected, actual, tolerance)` records one height mismatch.
    // Why: collecting failures reports every wrong layout height in one run.
    private fun assertHeightClose(
        label: String,
        expected: Float,
        actual: Float,
        failures: MutableList<String>,
        tolerance: Float = 2.5f,
    ) {
        if (kotlin.math.abs(expected - actual) > tolerance) {
            failures.add("$label: Slint says $expected, Compose says $actual")
        }
    }

    // What: `assertCase(state, caseName, expected, failures, verifyDrawn)` compares all generated heights and probes.
    // Why: each case checks the computed properties and the drawn probe and row bounds against Slint's capture.
    private fun assertCase(
        state: LayoutRowsSizeState,
        caseName: String,
        expected: JSONObject,
        failures: MutableList<String>,
        verifyDrawn: Boolean,
        tolerance: Float,
    ) {
        // Slint's testable property values for this case.
        val testable = expected.getJSONObject("testable")
        // Slint's element bounds for this case.
        val elements = expected.getJSONObject("elements")
        // Each generated property must equal Slint's computed layout size.
        val propertyChecks = listOf(
            "names-height" to state.namesHeight.value,
            "names-min-height" to state.namesMinHeight.value,
            "single-height" to state.singleHeight.value,
            "empty-height" to state.emptyHeight.value,
            "if-true-height" to state.ifTrueHeight.value,
            "if-false-height" to state.ifFalseHeight.value,
            "wrapped-height" to state.wrappedHeight.value,
        )
        for ((name, actual) in propertyChecks) {
            assertHeightClose(
                "$caseName $name",
                testable.getDouble(name).toFloat(),
                actual,
                failures,
                tolerance,
            )
        }
        if (!verifyDrawn) return
        // Each drawn probe's height equals the same layout size Slint drew.
        val probes = listOf(
            "names-probe" to "names-height",
            "single-probe" to "single-height",
            "empty-probe" to "empty-height",
            "if-true-probe" to "if-true-height",
            "if-false-probe" to "if-false-height",
            "wrapped-probe" to "wrapped-height",
        )
        for ((probeTag, propertyName) in probes) {
            val slintProbe = elements.getJSONArray(probeTag).getJSONObject(0)
            val bounds = logicalBounds(
                rule.onNodeWithTag(probeTag, useUnmergedTree = true).fetchSemanticsNode(),
            )
            assertHeightClose(
                "$caseName $probeTag height",
                slintProbe.getDouble("height").toFloat(),
                bounds[3],
                failures,
                1.5f,
            )
        }
        // Drawn repeated rows keep Slint's places and heights.
        if (elements.has("names-row")) {
            val rows = elements.getJSONArray("names-row")
            for (index in 0 until rows.length()) {
                val slintRow = rows.getJSONObject(index)
                val bounds = logicalBounds(
                    rule.onAllNodesWithContentDescription(
                        state.names.value[index],
                        useUnmergedTree = true,
                    )[0].fetchSemanticsNode(),
                )
                assertHeightClose(
                    "$caseName row $index y",
                    slintRow.getDouble("y").toFloat(),
                    bounds[1],
                    failures,
                    1.5f,
                )
                assertHeightClose(
                    "$caseName row $index height",
                    slintRow.getDouble("height").toFloat(),
                    bounds[3],
                    failures,
                    1.5f,
                )
            }
        }
    }

    // What: `layoutHeightsCountRepeatedRowsAndConditionsLikeSlint` runs the measured cases in one open screen.
    // Why: no row, one row, many rows, an added row and both `if` states must size as Slint does.
    @Test
    fun layoutHeightsCountRepeatedRowsAndConditionsLikeSlint() {
        val cases = layoutRowsMeasurements()
        val state = LayoutRowsSizeState()
        val inter = sharedLayoutRowsInter()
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
                    LayoutRowsSize(state)
                }
            }
        }
        val failures = ArrayList<String>()
        for (caseName in listOf("default", "empty_names", "one_name", "many_names", "four_names", "if_false", "if_shown")) {
            val expected = cases.getJSONObject(caseName)
            rule.runOnIdle {
                applyLayoutRowsData(state, expected.getJSONObject("data"))
            }
            rule.waitForIdle()
            assertCase(state, caseName, expected, failures, true, 2.5f)
        }
        // Grow the open screen's model to four rows without rebuilding its state object.
        val fourNames = cases.getJSONObject("four_names")
        rule.runOnIdle {
            state.names.set(layoutRowsStringList(fourNames.getJSONObject("data").getJSONArray("names")))
        }
        rule.waitForIdle()
        assertCase(state, "four_names grown", fourNames, failures, true, 2.5f)
        // Add a fifth row while the screen stays open; only the new row changes the height.
        val manyNames = cases.getJSONObject("many_names")
        rule.runOnIdle {
            state.names.set(layoutRowsStringList(manyNames.getJSONObject("data").getJSONArray("names")))
        }
        rule.waitForIdle()
        assertCase(state, "many_names grown", manyNames, failures, true, 2.5f)
        if (failures.isNotEmpty()) throw AssertionError(failures.joinToString("\n"))
    }

    // What: `wrappedRowsAtTwoHundredPercentCountTheirWrappedHeightLikeSlint` draws the wrapped rows at 200 percent.
    // Why: rows whose height depends on wrapped text must still sum the width-assigned heights Slint sums.
    @Test
    fun wrappedRowsAtTwoHundredPercentCountTheirWrappedHeightLikeSlint() {
        val cases = layoutRowsMeasurements()
        val expected = cases.getJSONObject("wrap_200")
        val state = LayoutRowsSizeState()
        // The device text scale is 2 while the written base size stays the fixture's 16 px.
        val fontScale = mutableStateOf(1f)
        val inter = sharedLayoutRowsInter()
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
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(inherited.density, fontScale.value),
                    ) {
                        LayoutRowsSize(state)
                    }
                }
            }
        }
        rule.runOnIdle {
            fontScale.value = 2f
        }
        rule.waitForIdle()
        val failures = ArrayList<String>()
        val debugRow = state.scope_LayoutRowsSize_wrappedRowRows.instances()[0]
        println("DEBUG density=${rule.density.density} bodySize=${state.bodySize.value} font=${debugRow.wrappedText.fontSize.value} text=${debugRow.wrappedText.text.value} metrics=${debugRow.wrappedText.metrics} infoH=${debugRow.wrappedText.infoH()} infoV=${debugRow.wrappedText.infoV(120f)} rowWidth=${debugRow.width.value} wrappedHeight=${state.wrappedHeight.value}")
        // Slint's fixture reached 28 px through bench-text-scale; Compose reaches it through fontScale 2.
        assertHeightClose(
            "wrap_200 wrapped-height",
            expected.getJSONObject("testable").getDouble("wrapped-height").toFloat(),
            state.wrappedHeight.value,
            failures,
            4f,
        )
        val probe = logicalBounds(
            rule.onNodeWithTag("wrapped-probe", useUnmergedTree = true).fetchSemanticsNode(),
        )
        assertHeightClose(
            "wrap_200 wrapped-probe height",
            expected.getJSONObject("elements").getJSONArray("wrapped-probe").getJSONObject(0)
                .getDouble("height").toFloat(),
            probe[3],
            failures,
            4f,
        )
        // Each wrapped row draws at the y and height Slint gave it at 200 percent.
        val wrappedRows = expected.getJSONObject("elements").getJSONArray("wrapped-row")
        for (index in 0 until wrappedRows.length()) {
            val slintRow = wrappedRows.getJSONObject(index)
            val bounds = logicalBounds(
                rule.onNodeWithContentDescription(
                    state.wrappedLines.value[index],
                    useUnmergedTree = true,
                ).fetchSemanticsNode(),
            )
            assertHeightClose(
                "wrap_200 row $index y",
                slintRow.getDouble("y").toFloat(),
                bounds[1],
                failures,
                4f,
            )
            assertHeightClose(
                "wrap_200 row $index height",
                slintRow.getDouble("height").toFloat(),
                bounds[3],
                failures,
                4f,
            )
        }
        if (failures.isNotEmpty()) throw AssertionError(failures.joinToString("\n"))
    }
}

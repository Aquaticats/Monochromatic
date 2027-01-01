// What: draws the generated layout_place_reads example and checks what x and y of layout children read against
// Slint's own measured numbers.
// Why: a binding that reads x or y of a layout child must get the place the layout gave it, in padding, nested
// layouts, hidden cells, flexbox rows, right-to-left placement and a sibling placed from that read.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's Material defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `CompositionLocalProvider` and `LocalLayoutDirection` give the drawn screen the device reading direction.
// Why: the right-to-left case mirrors a horizontal layout's placement through that device answer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// import { LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.LayoutDirection
// What: the generated layout_place_reads screen and its state.
// Why: the test draws the exact Kotlin the generator wrote from the example `.slint` file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutPlaceReads, LayoutPlaceReadsState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.LayoutPlaceReads
import dev.monochromatic.composeslints.screens.LayoutPlaceReadsState
// What: `org.json` reads Slint's measurement file and `java.io.File` finds it in the checkout.
// Why: every expected x and y comes from drawing the same example with slint-viewer 1.19.1.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from 'node:fs';
// import { JSONObject } from 'json';
// ```
import org.json.JSONObject
import java.io.File
// What: JUnit and Robolectric draw the generated window and run its real Compose renderer.
// Why: the checks read drawn bounds and generated state values a listener meets.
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

// What: `WINDOW_WIDTH` is the example window width in logical pixels.
// Why: a right-to-left horizontal layout mirrors its cells across the layout width.
private const val WINDOW_WIDTH: Float = 300f

// What: `COLUMN_PADDING_RIGHT` is the example vertical layout's right padding.
// Why: a right-to-left column puts a start-aligned cell against its inner end edge.
private const val COLUMN_PADDING_RIGHT: Float = 20f

// What: `COL_FIRST_WIDTH` and `COL_NESTED_WIDTH` are the example column cells' widths.
// Why: the mirrored place subtracts a cell's width from the column's inner end edge.
private const val COL_FIRST_WIDTH: Float = 40f
private const val COL_NESTED_WIDTH: Float = 100f

// What: `ROW_FIRST_WIDTH`, `ROW_SECOND_WIDTH`, `FLEX_FIRST_WIDTH` and `FLEX_SECOND_WIDTH` are cell widths.
// Why: a mirrored horizontal cell's place is the layout width minus its left-to-right place and its width.
private const val ROW_FIRST_WIDTH: Float = 40f
private const val ROW_SECOND_WIDTH: Float = 50f
private const val FLEX_FIRST_WIDTH: Float = 30f
private const val FLEX_SECOND_WIDTH: Float = 40f

// What: `NESTED_FIRST_WIDTH` and `NESTED_TALL_WIDTH` are the nested row's cell widths.
// Why: the nested row mirrors its two cells across its own 100 px width.
private const val NESTED_FIRST_WIDTH: Float = 20f
private const val NESTED_TALL_WIDTH: Float = 20f

// What: `placeReadsMeasurements()` reads Slint's measured x and y for the example's layout children.
// Why: the expected values come from Slint's capture, never from copies in the test.
//
// In TS you'd write (pseudocode):
// ```ts
// function placeReadsMeasurements(): JSONObject { return JSON.parse(readFileSync(...)); }
// ```
private fun placeReadsMeasurements(): JSONObject {
    // Checkout root Gradle passes to the test process.
    val root = System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset")
    return JSONObject(
        File(root, "package/compose-from-slint/compose-support/fixtures/slint_layout_place_reads_measurements.json").readText(),
    ).getJSONObject("layout_place_reads.slint").getJSONObject("reads")
}

// What: `class GeneratedLayoutPlaceReadsTest` checks layout place reads in the generated example.
// Why: a listener's scrollbar or marker placed from a layout child's y must stand where Slint draws it.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedLayoutPlaceReadsTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the rule draws the screen and exposes each tagged element's bounds.
    @get:Rule
    val rule = createComposeRule()

    // What: `assertReads` compares every generated out property with Slint's measured x and y.
    // Why: every layout kind and nesting case reports the place the layout gave it.
    private fun assertReads(state: LayoutPlaceReadsState) {
        val expected = placeReadsMeasurements()
        val actual = mapOf(
            "col-first-x" to state.colFirstX.value,
            "col-first-y" to state.colFirstY.value,
            "col-nested-x" to state.colNestedX.value,
            "col-nested-y" to state.colNestedY.value,
            "col-nested-first-x" to state.colNestedFirstX.value,
            "col-nested-first-y" to state.colNestedFirstY.value,
            "col-nested-tall-x" to state.colNestedTallX.value,
            "col-nested-tall-y" to state.colNestedTallY.value,
            "col-hidden-x" to state.colHiddenX.value,
            "col-hidden-y" to state.colHiddenY.value,
            "col-second-x" to state.colSecondX.value,
            "col-second-y" to state.colSecondY.value,
            "row-first-x" to state.rowFirstX.value,
            "row-first-y" to state.rowFirstY.value,
            "row-second-x" to state.rowSecondX.value,
            "row-second-y" to state.rowSecondY.value,
            "flex-first-x" to state.flexFirstX.value,
            "flex-first-y" to state.flexFirstY.value,
            "flex-second-x" to state.flexSecondX.value,
            "flex-second-y" to state.flexSecondY.value,
            "hidden-layout-child-x" to state.hiddenLayoutChildX.value,
            "hidden-layout-child-y" to state.hiddenLayoutChildY.value,
            "marker-x" to state.markerX.value,
            "marker-y" to state.markerY.value,
        )
        for ((name, value) in actual) {
            assertEquals(name, expected.getDouble(name).toFloat(), value, 0.05f)
        }
    }

    // What: `layoutChildrenReadTheirPlaceLeftToRight` checks the generated reads and the drawn marker.
    // Why: the marker is placed by a binding to a row child's x and a column child's y.
    @Test
    fun layoutChildrenReadTheirPlaceLeftToRight() {
        val state = LayoutPlaceReadsState()
        rule.setContent {
            MaterialTheme {
                LayoutPlaceReads(state)
            }
        }
        rule.waitForIdle()
        assertReads(state)
        val density = rule.density.density
        val marker = rule.onNodeWithTag("place-marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertEquals("marker x", 56f, marker.left / density, 1.5f)
        assertEquals("marker y", 100f, marker.top / density, 1.5f)
    }

    // What: `layoutChildrenReadTheirMirroredPlaceRightToLeft` checks the reads under a right-to-left device.
    // Why: Slint 1.19.1 draws every layout left to right, and Compose mirrors the place it gives cells from the
    // device answer, so the read follows the mirrored place.
    @Test
    fun layoutChildrenReadTheirMirroredPlaceRightToLeft() {
        val expected = placeReadsMeasurements()
        val state = LayoutPlaceReadsState()
        val layoutDirection = mutableStateOf(LayoutDirection.Rtl)
        rule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides layoutDirection.value) {
                MaterialTheme {
                    LayoutPlaceReads(state)
                }
            }
        }
        rule.waitForIdle()
        // Horizontal row cells mirror across the row width, leaving y unchanged.
        val rowFirstLtr = expected.getDouble("row-first-x").toFloat()
        val rowSecondLtr = expected.getDouble("row-second-x").toFloat()
        assertEquals("row-first x rtl", WINDOW_WIDTH - rowFirstLtr - ROW_FIRST_WIDTH, state.rowFirstX.value, 0.05f)
        assertEquals("row-second x rtl", WINDOW_WIDTH - rowSecondLtr - ROW_SECOND_WIDTH, state.rowSecondX.value, 0.05f)
        assertEquals("row-first y rtl", expected.getDouble("row-first-y").toFloat(), state.rowFirstY.value, 0.05f)
        // Flexbox row cells mirror the same way.
        val flexFirstLtr = expected.getDouble("flex-first-x").toFloat()
        val flexSecondLtr = expected.getDouble("flex-second-x").toFloat()
        assertEquals("flex-first x rtl", WINDOW_WIDTH - flexFirstLtr - FLEX_FIRST_WIDTH, state.flexFirstX.value, 0.05f)
        assertEquals("flex-second x rtl", WINDOW_WIDTH - flexSecondLtr - FLEX_SECOND_WIDTH, state.flexSecondX.value, 0.05f)
        // A vertical column moves its start-aligned cells to the inner end edge, leaving y unchanged.
        assertEquals(
            "col-first x rtl",
            WINDOW_WIDTH - COLUMN_PADDING_RIGHT - COL_FIRST_WIDTH,
            state.colFirstX.value,
            0.05f,
        )
        assertEquals(
            "col-nested x rtl",
            WINDOW_WIDTH - COLUMN_PADDING_RIGHT - COL_NESTED_WIDTH,
            state.colNestedX.value,
            0.05f,
        )
        assertEquals("col-second y rtl", expected.getDouble("col-second-y").toFloat(), state.colSecondY.value, 0.05f)
        // The nested row mirrors its own cells across its inner width.
        val nestedFirstLtr = expected.getDouble("col-nested-first-x").toFloat()
        val nestedTallLtr = expected.getDouble("col-nested-tall-x").toFloat()
        assertEquals(
            "nested-first x rtl",
            COL_NESTED_WIDTH - nestedFirstLtr - NESTED_FIRST_WIDTH,
            state.colNestedFirstX.value,
            0.05f,
        )
        assertEquals(
            "nested-tall x rtl",
            COL_NESTED_WIDTH - nestedTallLtr - NESTED_TALL_WIDTH,
            state.colNestedTallX.value,
            0.05f,
        )
        // The marker binding follows the mirrored places it reads.
        val density = rule.density.density
        val marker = rule.onNodeWithTag("place-marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertEquals("marker x rtl", WINDOW_WIDTH - rowSecondLtr - ROW_SECOND_WIDTH, marker.left / density, 1.5f)
        assertEquals("marker y rtl", expected.getDouble("col-second-y").toFloat(), marker.top / density, 1.5f)
    }
}

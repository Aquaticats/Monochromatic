// What: draws the generated list_in_conditional example with real Compose and holds each ListView's place,
// size and its neighbours' places against what slint-viewer 1.19.1 drew for the same Slint file.
// Why: a list in an `if` child of a layout takes Slint's style least size before drawing, so showing and hiding it
// must place and size it and move the rows after it as Slint does.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` gives generated screens their default colours.
// Why: the drawn example runs inside the same Material theme the other generated screens use.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.semantics.SemanticsNode` is one node whose drawn bounds a listener sees.
// Why: the place and size checks read bounds from the semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNode } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode
// What: the Compose test rule and content-description finder draw and locate each generated element.
// Why: the test draws the generated window, finds each named list or box and checks its bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
// What: the generated example and its state.
// Why: the test draws the exact Kotlin the generator wrote for the fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ListInConditional, ListInConditionalState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ListInConditional
import dev.monochromatic.composeslints.screens.ListInConditionalState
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
// Why: the checks read the real drawn bounds and the semantics tree a phone draws.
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

// What: `listCheckoutRoot()` finds the checkout root Gradle passes to the test process.
// Why: Slint's measurement file lives in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkoutRoot(): string { return process.env.COMPOSE_FROM_SLINT_REPO_ROOT; }
// ```
private fun listCheckoutRoot(): File =
    File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))

// What: `listMeasurements()` reads Slint's measured cases for the list example.
// Why: the test compares with the numbers slint-viewer 1.19.1 drew, never with copies.
//
// In TS you'd write (pseudocode):
// ```ts
// function measurements(): Record<string, unknown> { return JSON.parse(readFileSync(...)); }
// ```
private fun listMeasurements(): JSONObject =
    JSONObject(
        File(
            listCheckoutRoot(),
            "package/compose-from-slint/compose-support/fixtures/slint_list_in_conditional_measurements.json",
        ).readText(),
    ).getJSONObject("list_in_conditional.slint").getJSONObject("cases")

// What: `class GeneratedListInConditionalTest` holds the drawn ListView checks.
// Why: a listener sees each list keep its style least size and move its neighbours when the condition toggles.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated ListView in a conditional layout child', () => { it('draws and toggles', () => {}); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedListInConditionalTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws it and exposes every node's drawn bounds and test tag.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `assertPlace` checks one node's logical place and size against Slint's numbers.
    // Why: Slint's layout solver owns the expected cells, so a wrong list size shows up in logical pixels.
    private fun assertPlace(node: SemanticsNode, expected: JSONObject, name: String) {
        // Logical pixels per dp at the test density.
        val density = composeTestRule.density.density
        // The drawn bounds in device pixels.
        val bounds = node.boundsInRoot
        // Whole-pixel rounding tolerance in logical pixels.
        val tolerance = 1.5f
        assertEquals("$name x", expected.getDouble("x"), (bounds.left / density).toDouble(), tolerance.toDouble())
        assertEquals("$name y", expected.getDouble("y"), (bounds.top / density).toDouble(), tolerance.toDouble())
        assertEquals("$name width", expected.getDouble("width"), (bounds.width / density).toDouble(), tolerance.toDouble())
        assertEquals("$name height", expected.getDouble("height"), (bounds.height / density).toDouble(), tolerance.toDouble())
    }

    // What: `drawnListsAndTheirNeighboursFollowSlint` toggles the `if` children while the screen stays open.
    // Why: showing a list takes its least 50 px on both axes and moves the rows after it; hiding it removes both.
    @Test
    fun drawnListsAndTheirNeighboursFollowSlint() {
        // The generated state whose `show` property drives both conditional lists.
        val state = ListInConditionalState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                ListInConditional(state)
            }
        }
        composeTestRule.waitForIdle()
        // The shown case's Slint numbers.
        val shown = listMeasurements().getJSONObject("shown").getJSONObject("elements")
        // Each named box and list at the place and size Slint 1.19.1 drew them.
        val shownNodes = listOf(
            "top" to "top",
            "list" to "list",
            "below" to "below",
            "left" to "left",
            "row-list" to "row-list",
            "right" to "right",
        )
        for ((name, label) in shownNodes) {
            val expected = shown.getJSONArray(name).getJSONObject(0)
            assertPlace(
                composeTestRule.onNodeWithContentDescription(label, useUnmergedTree = true).fetchSemanticsNode(),
                expected,
                name,
            )
        }
        // Hide the lists.
        composeTestRule.runOnIdle {
            state.show.set(false)
        }
        composeTestRule.waitForIdle()
        // The hidden case's Slint numbers.
        val hidden = listMeasurements().getJSONObject("hidden").getJSONObject("elements")
        // The rows after the lists moved up and left into the space the lists left.
        for (name in listOf("top", "below", "left", "right")) {
            val expected = hidden.getJSONArray(name).getJSONObject(0)
            assertPlace(
                composeTestRule.onNodeWithContentDescription(name, useUnmergedTree = true).fetchSemanticsNode(),
                expected,
                name,
            )
        }
        // The lists are gone.
        composeTestRule.onNodeWithContentDescription("list", useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription("row-list", useUnmergedTree = true).assertDoesNotExist()
        // Show them again.
        composeTestRule.runOnIdle {
            state.show.set(true)
        }
        composeTestRule.waitForIdle()
        // The lists are back at their Slint places and sizes.
        assertPlace(
            composeTestRule.onNodeWithContentDescription("list", useUnmergedTree = true).fetchSemanticsNode(),
            shown.getJSONArray("list").getJSONObject(0),
            "list back",
        )
        assertPlace(
            composeTestRule.onNodeWithContentDescription("row-list", useUnmergedTree = true).fetchSemanticsNode(),
            shown.getJSONArray("row-list").getJSONObject(0),
            "row-list back",
        )
        // The row after the column list moved back down.
        assertPlace(
            composeTestRule.onNodeWithContentDescription("below", useUnmergedTree = true).fetchSemanticsNode(),
            shown.getJSONArray("below").getJSONObject(0),
            "below back",
        )
    }
}

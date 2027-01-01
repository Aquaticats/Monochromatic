// What: draws the generated picture_in_conditional example with real Compose and holds the picture's place,
// size and its neighbours' places against what slint-viewer 1.19.1 drew for the same Slint file.
// Why: a picture in an `if` child of a layout has a size before it is drawn, so showing and hiding it must
// place and size it and move the rows after it as Slint does.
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
// What: `there` brings the Compose test rule, finders and assertions.
// Why: the test draws the generated window, finds each named element and checks what a screen reader gets.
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
// import { PictureInConditional, PictureInConditionalState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.PictureInConditional
import dev.monochromatic.composeslints.screens.PictureInConditionalState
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

// What: `pictureCheckoutRoot()` finds the checkout root Gradle passes to the test process.
// Why: Slint's measurement file lives in the checkout.
//
// In TS you'd write (pseudocode):
// ```ts
// function checkoutRoot(): string { return process.env.COMPOSE_FROM_SLINT_REPO_ROOT; }
// ```
private fun pictureCheckoutRoot(): File =
    File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))

// What: `pictureMeasurements()` reads Slint's measured cases for the picture example.
// Why: the test compares with the numbers slint-viewer 1.19.1 drew, never with copies.
//
// In TS you'd write (pseudocode):
// ```ts
// function measurements(): Record<string, unknown> { return JSON.parse(readFileSync(...)); }
// ```
private fun pictureMeasurements(): JSONObject =
    JSONObject(
        File(
            pictureCheckoutRoot(),
            "package/compose-from-slint/compose-support/fixtures/slint_picture_in_conditional_measurements.json",
        ).readText(),
    ).getJSONObject("picture_in_conditional.slint").getJSONObject("cases")

// What: `class GeneratedPictureInConditionalTest` holds the drawn picture checks.
// Why: a listener sees the picture sized from its file and moving its neighbours when the condition toggles.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated picture in a conditional layout child', () => { it('draws and toggles', () => {}); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedPictureInConditionalTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws it and exposes every node's drawn bounds and screen-reader label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `assertPlace` checks one node's logical place and size against Slint's numbers.
    // Why: Slint's layout solver owns the expected cells, so a wrong picture size shows up in logical pixels.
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

    // What: `drawnPictureAndItsNeighboursFollowSlint` toggles the `if` child while the screen stays open.
    // Why: showing the picture must give it its source size and move the rows after it; hiding it must remove
    // both the picture and its space.
    @Test
    fun drawnPictureAndItsNeighboursFollowSlint() {
        // The generated state whose `show` property drives both conditional pictures.
        val state = PictureInConditionalState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                PictureInConditional(state)
            }
        }
        composeTestRule.waitForIdle()
        // The shown case's Slint numbers.
        val shown = pictureMeasurements().getJSONObject("shown").getJSONObject("elements")
        // Every named box and picture at the place and size Slint 1.19.1 drew them.
        val shownNodes = listOf(
            "top" to "top",
            "picture" to "logo",
            "below" to "below",
            "left" to "left",
            "row-picture" to "row-logo",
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
        // A screen reader hears the picture's name while it is shown.
        composeTestRule.onNodeWithContentDescription("logo", useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithContentDescription("row-logo", useUnmergedTree = true).assertExists()
        // Hide the pictures.
        composeTestRule.runOnIdle {
            state.show.set(false)
        }
        composeTestRule.waitForIdle()
        // The hidden case's Slint numbers.
        val hidden = pictureMeasurements().getJSONObject("hidden").getJSONObject("elements")
        // The rows after the pictures moved up and left into the space the pictures left.
        for (name in listOf("top", "below", "left", "right")) {
            val expected = hidden.getJSONArray(name).getJSONObject(0)
            assertPlace(
                composeTestRule.onNodeWithContentDescription(name, useUnmergedTree = true).fetchSemanticsNode(),
                expected,
                name,
            )
        }
        // The pictures and their screen-reader names are gone.
        composeTestRule.onNodeWithContentDescription("logo", useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription("row-logo", useUnmergedTree = true).assertDoesNotExist()
        // Show them again.
        composeTestRule.runOnIdle {
            state.show.set(true)
        }
        composeTestRule.waitForIdle()
        // The pictures are back at their Slint places and sizes.
        assertPlace(
            composeTestRule.onNodeWithContentDescription("logo", useUnmergedTree = true).fetchSemanticsNode(),
            shown.getJSONArray("picture").getJSONObject(0),
            "picture back",
        )
        assertPlace(
            composeTestRule.onNodeWithContentDescription("row-logo", useUnmergedTree = true).fetchSemanticsNode(),
            shown.getJSONArray("row-picture").getJSONObject(0),
            "row-picture back",
        )
        // The row after the column picture moved back down.
        assertPlace(
            composeTestRule.onNodeWithContentDescription("below", useUnmergedTree = true).fetchSemanticsNode(),
            shown.getJSONArray("below").getJSONObject(0),
            "below back",
        )
    }
}

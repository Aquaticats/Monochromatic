// What: draws the generated column whose header holds a Path-filled control and a stretching body.
// Why: a listener must see the header stay at its content height and the body take the page's free room.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` gives the generated window the app's theme.
// Why: generated screens draw inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.semantics.SemanticsNode` is one drawn node whose bounds the test reads.
// Why: Slint's drawn bounds are the expected numbers and the test compares the Compose drawn node against them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNode } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode
// What: `androidx.compose.ui.test.junit4.createComposeRule` draws the generated window in a Compose test activity.
// Why: the layout must be measured and drawn by the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
// What: `androidx.compose.ui.test.onNodeWithTag` finds one named drawn element.
// Why: every measured element carries the same test tag as its Slint id.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.onNodeWithTag
// What: `dev.monochromatic.composeslints.screens.NestedHeaderShare` imports the generated window.
// Why: the test draws the exact Kotlin the generator wrote from `nested_header_share.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { NestedHeaderShare, NestedHeaderShareState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.NestedHeaderShare
import dev.monochromatic.composeslints.screens.NestedHeaderShareState
// What: JUnit's `assertEquals`, `Rule`, `Test`, `RunWith` and Robolectric's annotations run the drawn test.
// Why: the test runs the Compose tree on the host JVM with real graphics and native density.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, describe, it, rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `GeneratedNestedHeaderShareTest` checks the drawn bounds of the generated header and body.
// Why: Slint 1.19.1 draws the header 72 dp high and the body at y 73 with height 227, while the missing
// child layout info lets the header take half the page.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w200dp-h300dp-mdpi")
class GeneratedNestedHeaderShareTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test reads the bounds the real renderer gives each named element.
    @get:Rule
    val rule = createComposeRule()

    // What: `assertPlace` compares one node's logical bounds with Slint's measured numbers.
    // Why: Slint's own drawing is the source of every expected bound, and a failure names the element.
    private fun assertPlace(node: SemanticsNode, x: Float, y: Float, width: Float, height: Float, name: String) {
        // Logical pixels per dp at the test density.
        val density = rule.density.density
        // The drawn bounds in device pixels.
        val bounds = node.boundsInRoot
        // Actual logical bounds shown with any failed expectation.
        val actual = "x=${bounds.left / density} y=${bounds.top / density} width=${bounds.width / density} height=${bounds.height / density}"
        // Whole-pixel rounding tolerance in logical pixels.
        val tolerance = 1.5
        assertEquals("$name x ($actual)", x.toDouble(), (bounds.left / density).toDouble(), tolerance)
        assertEquals("$name y ($actual)", y.toDouble(), (bounds.top / density).toDouble(), tolerance)
        assertEquals("$name width ($actual)", width.toDouble(), (bounds.width / density).toDouble(), tolerance)
        assertEquals("$name height ($actual)", height.toDouble(), (bounds.height / density).toDouble(), tolerance)
    }

    // What: `nestedHeaderKeepsItsHeightAndBodyTakesTheFreeRoom` draws the generated window at the default answers.
    // Why: the header's child puts a maximum on the header, so the body takes the page's free room as Slint draws it.
    @Test
    fun nestedHeaderKeepsItsHeightAndBodyTakesTheFreeRoom() {
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                NestedHeaderShare(NestedHeaderShareState())
            }
        }
        // Wait for the first layout and draw pass to finish.
        rule.waitForIdle()
        // Slint 1.19.1 element-tree numbers for the same example drawn in the nested session.
        assertPlace(rule.onNodeWithTag("page", useUnmergedTree = true).fetchSemanticsNode(), 0f, 0f, 200f, 300f, "page")
        assertPlace(rule.onNodeWithTag("header", useUnmergedTree = true).fetchSemanticsNode(), 0f, 0f, 200f, 72f, "header")
        assertPlace(rule.onNodeWithTag("row", useUnmergedTree = true).fetchSemanticsNode(), 0f, 0f, 200f, 72f, "row")
        assertPlace(rule.onNodeWithTag("back", useUnmergedTree = true).fetchSemanticsNode(), 12f, 12f, 48f, 48f, "back")
        assertPlace(rule.onNodeWithTag("back-content", useUnmergedTree = true).fetchSemanticsNode(), 12f, 12f, 48f, 48f, "back-content")
        assertPlace(rule.onNodeWithTag("glyph", useUnmergedTree = true).fetchSemanticsNode(), 24f, 24f, 24f, 24f, "glyph")
        assertPlace(rule.onNodeWithTag("field", useUnmergedTree = true).fetchSemanticsNode(), 60f, 12f, 128f, 48f, "field")
        assertPlace(rule.onNodeWithTag("divider", useUnmergedTree = true).fetchSemanticsNode(), 0f, 72f, 200f, 1f, "divider")
        assertPlace(rule.onNodeWithTag("body", useUnmergedTree = true).fetchSemanticsNode(), 0f, 73f, 200f, 227f, "body")
    }
}

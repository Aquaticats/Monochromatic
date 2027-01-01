package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` gives generated screens their default colours.
// Why: Material 3 roles like on-surface supply defaults inside the drawn layout example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the test density and reading direction.
// Why: the 200 percent and right-to-left cases change those two device answers around the same screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
// What: `androidx.compose.runtime.getValue` and `setValue` drive a `mutableStateOf` that switches the case.
// Why: one Compose rule draws the default, double-text and right-to-left cases in sequence.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin property delegation for Compose state
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` read the device density and direction.
// Why: the test sets double text and right-to-left in the same composition locals a phone supplies.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.semantics.SemanticsNode` is one node whose bounds a listener sees.
// Why: the place and size checks read bounds from the semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SemanticsNode } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.SemanticsNode
// What: `androidx.compose.ui.test.junit4.createComposeRule` starts a Compose test activity.
// Why: the example must be drawn by the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
// What: `onNodeWithContentDescription` and `onNodeWithTag` find a drawn element or its screen-reader name.
// Why: the test reads both the drawn bounds and what TalkBack receives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithContentDescription, onNodeWithTag, onNodeWithText } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
// What: `androidx.compose.ui.unit.Density` and `LayoutDirection` build the device answers for the variants.
// Why: the 200 percent case doubles font scale and the right-to-left case mirrors the rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
// What: `dev.monochromatic.composeslints.screens.LayoutConstraints` imports the generated window.
// Why: the test draws the exact Kotlin the generator wrote from the example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutConstraints, LayoutConstraintsState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.LayoutConstraints
import dev.monochromatic.composeslints.screens.LayoutConstraintsState
// What: JUnit's `assertEquals`, `Rule`, `Test`, `RunWith` and Robolectric's annotations run the drawn test.
// Why: each case runs the Compose tree on the host JVM with real graphics.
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

// What: `class GeneratedLayoutConstraintsTest` holds the drawn checks for sizes and stretch.
// Why: a listener sees the cells the window's constraints and the component's own limits give them.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated layout constraints', () => { it('places cells like Slint', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedLayoutConstraintsTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws it and exposes every node's drawn bounds and semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `assertPlace` compares one node's logical place and size with Slint's measured numbers.
    // Why: Slint's own drawing is the source of each expected number in the default case.
    private fun assertPlace(node: SemanticsNode, x: Float, y: Float, width: Float, height: Float, name: String) {
        // Logical pixels per dp at the test density.
        val density = composeTestRule.density.density
        // The drawn bounds in device pixels.
        val bounds = node.boundsInRoot
        // Actual logical bounds shown with any failed expectation.
        val actual = "x=${bounds.left / density} y=${bounds.top / density} width=${bounds.width / density} height=${bounds.height / density}"
        // Whole-pixel rounding tolerance in logical pixels.
        val tolerance = 1.5f
        assertEquals("$name x ($actual)", x.toDouble(), (bounds.left / density).toDouble(), tolerance.toDouble())
        assertEquals("$name y ($actual)", y.toDouble(), (bounds.top / density).toDouble(), tolerance.toDouble())
        assertEquals("$name width ($actual)", width.toDouble(), (bounds.width / density).toDouble(), tolerance.toDouble())
        assertEquals("$name height ($actual)", height.toDouble(), (bounds.height / density).toDouble(), tolerance.toDouble())
    }

    // What: `assertTopLeft` checks one text's logical top-left against Slint's place.
    // Why: a stretched text cell's own bounds stay the text's size while its place is the solved cell's.
    private fun assertTopLeft(node: SemanticsNode, x: Float, y: Float, name: String) {
        // Logical pixels per dp at the test density.
        val density = composeTestRule.density.density
        // The drawn bounds in device pixels.
        val bounds = node.boundsInRoot
        // Whole-pixel rounding tolerance in logical pixels.
        val tolerance = 1.5
        assertEquals("$name x", x.toDouble(), (bounds.left / density).toDouble(), tolerance)
        assertEquals("$name y", y.toDouble(), (bounds.top / density).toDouble(), tolerance)
    }

    // What: `layoutConstraintsPlaceCellsLikeSlint` draws the example at the default device answers.
    // Why: every direct limit, binding, inherited root constraint, 100 percent width and parent-sized child
    // reaches the drawn cells at the places Slint 1.19.1 drew them.
    @Test
    fun layoutConstraintsPlaceCellsLikeSlint() {
        // The generated state the test calls the composable with.
        val state = LayoutConstraintsState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                LayoutConstraints(state)
            }
        }
        composeTestRule.waitForIdle()
        // Slint 1.19.1 element-tree numbers from the same example drawn in the nested session.
        assertPlace(composeTestRule.onNodeWithTag("column", useUnmergedTree = true).fetchSemanticsNode(), 0f, 0f, 360f, 320f, "column")
        assertPlace(composeTestRule.onNodeWithTag("topRow", useUnmergedTree = true).fetchSemanticsNode(), 8f, 8f, 344f, 80f, "topRow")
        assertTopLeft(composeTestRule.onNodeWithText("Meadow lantern by the river", useUnmergedTree = true).fetchSemanticsNode(), 8f, 8f, "title")
        assertPlace(composeTestRule.onNodeWithTag("fixed", useUnmergedTree = true).fetchSemanticsNode(), 156f, 8f, 40f, 30f, "fixed")
        assertPlace(composeTestRule.onNodeWithTag("capped", useUnmergedTree = true).fetchSemanticsNode(), 204f, 8f, 30f, 30f, "capped")
        assertPlace(composeTestRule.onNodeWithTag("badge", useUnmergedTree = true).fetchSemanticsNode(), 242f, 8f, 50f, 24f, "badge")
        assertPlace(composeTestRule.onNodeWithTag("flexRow", useUnmergedTree = true).fetchSemanticsNode(), 8f, 96f, 344f, 120f, "flexRow")
        assertPlace(composeTestRule.onNodeWithTag("wordsColumn", useUnmergedTree = true).fetchSemanticsNode(), 16f, 111f, 328f, 24f, "wordsColumn")
        assertPlace(composeTestRule.onNodeWithTag("controls", useUnmergedTree = true).fetchSemanticsNode(), 16f, 153f, 120f, 48f, "controls")
        assertPlace(composeTestRule.onNodeWithTag("selfRow", useUnmergedTree = true).fetchSemanticsNode(), 8f, 224f, 344f, 60f, "selfRow")
        assertPlace(composeTestRule.onNodeWithTag("holder", useUnmergedTree = true).fetchSemanticsNode(), 8f, 224f, 100f, 50f, "holder")
        assertPlace(composeTestRule.onNodeWithTag("inner", useUnmergedTree = true).fetchSemanticsNode(), 8f, 244f, 100f, 10f, "inner")
        assertPlace(composeTestRule.onNodeWithTag("cover", useUnmergedTree = true).fetchSemanticsNode(), 8f, 244f, 100f, 5f, "cover")
        assertPlace(composeTestRule.onNodeWithTag("centered", useUnmergedTree = true).fetchSemanticsNode(), 116f, 244f, 40f, 20f, "centered")
        assertPlace(composeTestRule.onNodeWithTag("ended", useUnmergedTree = true).fetchSemanticsNode(), 164f, 268f, 30f, 16f, "ended")
        assertPlace(composeTestRule.onNodeWithTag("percentRow", useUnmergedTree = true).fetchSemanticsNode(), 8f, 292f, 344f, 30f, "percentRow")
        assertPlace(composeTestRule.onNodeWithTag("half", useUnmergedTree = true).fetchSemanticsNode(), 8f, 292f, 334f, 30f, "half")
        // A screen reader meets every labelled element.
        for (label in listOf("fixed", "capped", "badge", "controls", "holder", "inner", "cover", "centered", "ended", "half")) {
            composeTestRule.onNodeWithContentDescription(label).assertExists()
        }
    }

    // What: `constraintsHoldAtTwoHundredPercentTextAndRightToLeft` changes the device answers the same way a phone does.
    // Why: the size limits and pulled-together rows must still hold when text doubles and the device reads right to left.
    @Test
    fun constraintsHoldAtTwoHundredPercentTextAndRightToLeft() {
        // Selects the case drawn in the one Compose rule: 0 default, 1 double text, 2 right to left.
        val selected = mutableStateOf(0)
        // The generated state the test draws.
        val state = LayoutConstraintsState()
        // Draw the generated window with the selected device answers.
        composeTestRule.setContent {
            val inherited = LocalDensity.current
            val direction = if (selected.value == 2) LayoutDirection.Rtl else LayoutDirection.Ltr
            val fontScale = if (selected.value == 1) 2f else 1f
            CompositionLocalProvider(
                LocalDensity provides Density(inherited.density, fontScale),
                LocalLayoutDirection provides direction,
            ) {
                MaterialTheme {
                    LayoutConstraints(state)
                }
            }
        }
        // Double the text size: limits stay on the cells and the row still wraps its controls below the label column.
        selected.value = 1
        composeTestRule.waitForIdle()
        assertPlace(composeTestRule.onNodeWithTag("fixed", useUnmergedTree = true).fetchSemanticsNode(), 156f, 8f, 40f, 30f, "fixed double text")
        assertPlace(composeTestRule.onNodeWithTag("capped", useUnmergedTree = true).fetchSemanticsNode(), 204f, 8f, 30f, 30f, "capped double text")
        assertPlace(composeTestRule.onNodeWithTag("badge", useUnmergedTree = true).fetchSemanticsNode(), 242f, 8f, 50f, 24f, "badge double text")
        val densityDouble = composeTestRule.density.density
        val wordsColumnDouble = composeTestRule.onNodeWithTag("wordsColumn", useUnmergedTree = true).fetchSemanticsNode()
        val wordsColumnBounds = wordsColumnDouble.boundsInRoot
        assertEquals("wordsColumn double text x", 16.0, (wordsColumnBounds.left / densityDouble).toDouble(), 1.5)
        assertEquals("wordsColumn double text width", 328.0, (wordsColumnBounds.width / densityDouble).toDouble(), 1.5)
        assertEquals("wordsColumn double text min height", true, wordsColumnBounds.height / densityDouble >= 24f)
        val controlsDouble = composeTestRule.onNodeWithTag("controls", useUnmergedTree = true).fetchSemanticsNode()
        val controlsBounds = controlsDouble.boundsInRoot
        assertEquals("controls double text x", 16.0, (controlsBounds.left / densityDouble).toDouble(), 1.5)
        assertEquals("controls double text width", 120.0, (controlsBounds.width / densityDouble).toDouble(), 1.5)
        assertEquals("controls double text height", 48.0, (controlsBounds.height / densityDouble).toDouble(), 1.5)
        assertEquals("controls double text wraps below words", true, controlsBounds.top >= wordsColumnBounds.bottom)
        // Right to left: the rows mirror once around the window while the vertical axis stays top to bottom.
        selected.value = 2
        composeTestRule.waitForIdle()
        val density = composeTestRule.density.density
        // Mirrored left edge of an element at x with width w in the 360 wide window.
        fun mirroredX(x: Float, width: Float): Float = 360f - x - width
        assertPlace(composeTestRule.onNodeWithTag("topRow", useUnmergedTree = true).fetchSemanticsNode(), 8f, 8f, 344f, 80f, "topRow right to left")
        val fixedNode = composeTestRule.onNodeWithTag("fixed", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("fixed right to left x", mirroredX(156f, 40f).toDouble(), (fixedNode.boundsInRoot.left / density).toDouble(), 1.5)
        val cappedNode = composeTestRule.onNodeWithTag("capped", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("capped right to left x", mirroredX(204f, 30f).toDouble(), (cappedNode.boundsInRoot.left / density).toDouble(), 1.5)
        val badgeNode = composeTestRule.onNodeWithTag("badge", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("badge right to left x", mirroredX(242f, 50f).toDouble(), (badgeNode.boundsInRoot.left / density).toDouble(), 1.5)
        val controlsNode = composeTestRule.onNodeWithTag("controls", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("controls right to left x", mirroredX(16f, 120f).toDouble(), (controlsNode.boundsInRoot.left / density).toDouble(), 1.5)
        val holderNode = composeTestRule.onNodeWithTag("holder", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("holder right to left x", mirroredX(8f, 100f).toDouble(), (holderNode.boundsInRoot.left / density).toDouble(), 1.5)
        val centeredNode = composeTestRule.onNodeWithTag("centered", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("centered right to left x", mirroredX(116f, 40f).toDouble(), (centeredNode.boundsInRoot.left / density).toDouble(), 1.5)
        val endedNode = composeTestRule.onNodeWithTag("ended", useUnmergedTree = true).fetchSemanticsNode()
        assertEquals("ended right to left x", mirroredX(164f, 30f).toDouble(), (endedNode.boundsInRoot.left / density).toDouble(), 1.5)
        // Every labelled rectangle still reaches a screen reader in the mirrored tree.
        for (label in listOf("fixed", "capped", "badge", "controls", "holder", "inner", "cover", "centered", "ended", "half")) {
            composeTestRule.onNodeWithContentDescription(label).assertExists()
        }
    }
}

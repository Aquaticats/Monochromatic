// What: the drawn checks for a component the app draws itself.
// Why: a listener meets the app's plain colored box where the `.slint` window places it, with its size, visibility,
// two-way state, callback, public function and focus-scope order still working around it.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.background` fills the app's colored box.
// Why: the app's part must be a real drawn color, not only state the test reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.clickable` lets a real click reach the app's box.
// Why: a listener's tap reports the callback and moves the pane's two-way scroll state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { clickable } from '@compose/foundation';
// ```
import androidx.compose.foundation.clickable
// What: `androidx.compose.foundation.layout.Box` is the app's plain box.
// Why: the box takes the modifier the generated wrapper hands it for size and fill.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.material3.MaterialTheme` gives the generated window's Material defaults.
// Why: the generated window draws in the same theme the app gives it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.Composable` marks the app's function that draws the pane.
// Why: the generated wrapper calls it from composition.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` carries the wrapper's size, semantics and test tag into the app's box.
// Why: the app's plain box fills the place the layout solved for the component.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` draws the app's plain red or blue box.
// Why: the accent property must visibly change the painted color.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.graphics.asAndroidBitmap` reads a captured pixel.
// Why: the drawn box color is checked as a real pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `androidx.compose.ui.semantics.*` makes the box report what it was given.
// Why: a listener and a test read the caption, count, scroll and focus state from the app's node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { contentDescription, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.input.key.Key` names the Tab key the test presses.
// Why: Tab walks from the generated stop into the app-drawn focus scope and back out.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.test.*` drives real clicks, keys, bounds and captured pixels.
// Why: the checks are what a listener sees, presses and hears.
//
// In TS you'd write (pseudocode):
// ```ts
// import { captureToImage, createComposeRule, onNodeWithContentDescription, onRoot, performClick, performKeyInput, pressKey } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
// What: the generated window, its state and the app-drawn component's state and interface.
// Why: the test draws the exact Kotlin the generator wrote and implements the interface the app must provide.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AppDrawnSample, AppDrawnSampleState, DrawnPaneApp, DrawnPaneState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.AppDrawnSample
import dev.monochromatic.composeslints.screens.AppDrawnSampleState
import dev.monochromatic.composeslints.screens.DrawnPaneApp
import dev.monochromatic.composeslints.screens.DrawnPaneState
// What: JUnit and Robolectric draw the generated Compose window on the host JVM.
// Why: the checks run the real renderer, clicks, keys and semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `ReportingDrawnPane` is the app's own part: a plain colored box that reports what it was given.
// Why: one small implementation proves every feature around the app-drawn component reaches its state.
private class ReportingDrawnPane : DrawnPaneApp {
    // What: `drawCount` counts how many times the app's composable ran.
    // Why: a hidden pane must not be drawn while a shown one is.
    var drawCount: Int = 0

    // What: `DrawnPane(state, modifier)` draws the box and wires its click.
    // Why: the click writes the public count and scroll properties and invokes the written callback.
    @Composable
    override fun DrawnPane(
        state: DrawnPaneState,
        modifier: Modifier,
    ) {
        // Count this drawing.
        drawCount += 1
        // The words and values the box reports to a listener.
        val caption = state.caption.value
        val count = state.count.value
        val scroll = state.scrollY.value
        val focused = state.hasFocus.value
        // The accent property chooses the drawn color.
        val fill = if (state.accent.value) Color.Red else Color.Blue
        // The app's plain colored box receives the wrapper's fill modifier.
        Box(
            modifier = modifier
                .background(fill)
                .clickable {
                    // The new count is written to the public property.
                    val next = state.count.value + 1
                    state.count.set(next)
                    // The click moves the two-way scroll property by four logical pixels.
                    state.scrollY.set(state.scrollY.value + 4f)
                    // The written callback reports the new count to the window.
                    state.picked.f?.invoke(next)
                }
                .semantics {
                    // A screen reader hears the caption, count, scroll and focus state the pane was given.
                    contentDescription = "$caption:$count:${scroll.toInt()}:$focused"
                },
        )
    }

    // What: `bump(state, by)` is the component's public function as the app implements it.
    // Why: the window calls it during state initialization and its result follows the shared scroll property.
    override fun bump(
        state: DrawnPaneState,
        by: Int,
    ): Int {
        // The function sums the linked scroll offset and the argument.
        return state.scrollY.value.toInt() + by
    }
}

// What: `GeneratedAppDrawnTest` holds the drawn checks of the app-drawn example.
// Why: a listener sees the window place the app's box and drive its properties, callbacks and focus order.
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w400dp-h400dp-mdpi")
class GeneratedAppDrawnTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws the window and gives the test real clicks, keys and captured pixels.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `assertLogical` compares one drawn logical value with its expected value.
    // Why: the layout solver's expected positions and sizes are in logical pixels.
    private fun assertLogical(
        expected: Float,
        actual: Float,
        name: String,
    ) {
        // One logical pixel covers whole-pixel rounding.
        val tolerance = 1.5f
        assertEquals(name, expected.toDouble(), actual.toDouble(), tolerance.toDouble())
    }

    // What: `windowPlacesSizesAndDrivesTheAppDrawnPane` draws and drives the whole example.
    // Why: layout size, visibility, if/for, two-way links, callbacks, public functions and both places must work.
    @Test
    fun windowPlacesSizesAndDrivesTheAppDrawnPane() {
        // The app's own drawing implementation.
        val app = ReportingDrawnPane()
        // The generated window state takes the interface as a required constructor argument.
        val state = AppDrawnSampleState(app)
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                AppDrawnSample(state)
            }
        }
        composeTestRule.waitForIdle()
        // The public function ran during state initialization against the shared scroll of 24.
        assertEquals(27, state.answer.value)
        // The pane's preferred width wins in a row with room, and its least width wins in the narrow row.
        val density = composeTestRule.density.density
        val narrowBounds = composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertLogical(8f, narrowBounds.left / density, "narrow x")
        assertLogical(8f, narrowBounds.top / density, "narrow y")
        assertLogical(80f, narrowBounds.width / density, "narrow width")
        assertLogical(36f, narrowBounds.height / density, "narrow height")
        val tightBounds = composeTestRule.onNodeWithContentDescription("Tight pane", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertLogical(8f, tightBounds.left / density, "tight x")
        assertLogical(48f, tightBounds.top / density, "tight y")
        assertLogical(50f, tightBounds.width / density, "tight width")
        assertLogical(36f, tightBounds.height / density, "tight height")
        // The app's box reports the caption, count, scroll and focus it was given.
        composeTestRule.onNodeWithContentDescription("narrow:0:24:false", useUnmergedTree = true).assertExists()
        // Its box paints the non-accent color.
        var picture = composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true)
            .captureToImage().asAndroidBitmap()
        assertEquals(
            "plain box is blue",
            android.graphics.Color.rgb(0, 0, 255),
            picture.getPixel(picture.width / 2, picture.height / 2),
        )
        // A real click on the app's box moves its count, its two-way scroll property and its callback.
        composeTestRule.onNodeWithContentDescription("narrow:0:24:false", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertEquals(1, state.pickedValue.value)
        assertEquals(28f, state.sharedScroll.value)
        assertEquals(31, state.answer.value)
        composeTestRule.onNodeWithContentDescription("narrow:1:28:false", useUnmergedTree = true).assertExists()
        // The generated Scroll button writes the same two-way property from the window side.
        composeTestRule.onNodeWithContentDescription("Scroll pane").performClick()
        composeTestRule.waitForIdle()
        assertEquals(34f, state.sharedScroll.value)
        assertEquals(37, state.answer.value)
        composeTestRule.onNodeWithContentDescription("narrow:1:34:false", useUnmergedTree = true).assertExists()
        // The generated Accent button changes the property and the box's painted color.
        composeTestRule.onNodeWithContentDescription("Accent pane").performClick()
        composeTestRule.waitForIdle()
        picture = composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true)
            .captureToImage().asAndroidBitmap()
        assertEquals(
            "accent box is red",
            android.graphics.Color.rgb(255, 0, 0),
            picture.getPixel(picture.width / 2, picture.height / 2),
        )
        // visible false hides the app-drawn place without removing its window state.
        composeTestRule.runOnIdle { state.paneVisible.set(false) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.runOnIdle { state.paneVisible.set(true) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true).assertExists()
        // The generated Toggle button removes the if branch, and clicking it again brings the place back.
        composeTestRule.onNodeWithContentDescription("Toggle pane").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription("Toggle pane").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Narrow pane", useUnmergedTree = true).assertExists()
        // The wide form is a second place with the same component and the same app interface.
        composeTestRule.runOnIdle { state.wide.set(true) }
        composeTestRule.waitForIdle()
        val wideBounds = composeTestRule.onNodeWithContentDescription("Wide pane", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertLogical(8f, wideBounds.left / density, "wide x")
        assertLogical(136f, wideBounds.top / density, "wide y")
        assertLogical(160f, wideBounds.width / density, "wide width")
        assertLogical(36f, wideBounds.height / density, "wide height")
        composeTestRule.onNodeWithContentDescription("wide:0:34:false", useUnmergedTree = true).assertExists()
        // The wide place's written accent draws its box red.
        val widePicture = composeTestRule.onNodeWithContentDescription("Wide pane", useUnmergedTree = true)
            .captureToImage().asAndroidBitmap()
        assertEquals(
            "wide box is red",
            android.graphics.Color.rgb(255, 0, 0),
            widePicture.getPixel(widePicture.width / 2, widePicture.height / 2),
        )
    }

    // What: `tabWalksThroughTheAppDrawnFocusScopeInDeclaredOrder` presses Tab around the app-drawn component.
    // Why: the app's focus scope must keep its keyboard place next to the generated stops around it.
    @Test
    fun tabWalksThroughTheAppDrawnFocusScopeInDeclaredOrder() {
        // The app's drawing implementation.
        val app = ReportingDrawnPane()
        // The generated window state.
        val state = AppDrawnSampleState(app)
        // Draw the generated window, whose init focuses the stop before the app-drawn pane.
        composeTestRule.setContent {
            MaterialTheme {
                AppDrawnSample(state)
            }
        }
        composeTestRule.waitForIdle()
        assertEquals("before", state.focusOwner.value)
        // Tab enters the app-drawn component's focus scope.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        assertEquals("pane", state.focusOwner.value)
        composeTestRule.onNodeWithContentDescription("narrow:0:24:true", useUnmergedTree = true).assertExists()
        // Tab leaves it for the stop after the app-drawn pane.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        assertEquals("after", state.focusOwner.value)
    }
}

package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme, so their text and controls look as on a phone.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.geometry.Offset` names a pointer position in the window.
// Why: a press on a hidden layout's button must reach no callback at that point on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Offset } from '@compose/ui/geometry';
// ```
import androidx.compose.ui.geometry.Offset
// What: `androidx.compose.ui.input.key.Key` names the Tab key the test presses.
// Why: tabbing from the visible stop before a hidden layout must skip the hidden layout's focus stop.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.test.*` drives real presses, keys and assertions on the drawn screen.
// Why: the test acts as a listener and reads what is drawn and what TalkBack receives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { click, createComposeRule, onNodeWithContentDescription, onNodeWithTag, onNodeWithText, onRoot, performKeyInput, performTouchInput, pressKey } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.click
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
// What: `dev.monochromatic.composeslints.screens.HiddenLayoutSample` and its state are the generated example.
// Why: the test renders the exact Kotlin the generator wrote from `hidden_layout.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { HiddenLayoutSample, HiddenLayoutSampleState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.HiddenLayoutSample
import dev.monochromatic.composeslints.screens.HiddenLayoutSampleState
// What: `org.junit.*` brings assertions, the rule field and the Robolectric runner.
// Why: the generated window is drawn and driven on Robolectric's Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, Rule, Test, runWith } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedHiddenLayoutTest` checks what a person meets around hidden layouts.
// Why: a hidden layout at a window root draws nothing and takes no press, no Tab stop or screen-reader place,
// while a hidden layout inside a layout keeps its place and spacing as Slint does.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated hidden layouts', () => { it('hides and keeps place', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedHiddenLayoutTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the test reads real drawn bounds, presses, key focus and the semantics tree.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `hiddenLayoutsDrawAndAnswerNothing` drives the hidden layouts in `hidden_layout.slint`.
    // Why: an unfolded FlexboxLayout hidden at the window root must not draw its button or text, a hidden
    // VerticalLayout must not draw or take a press when the folded one hides, a hidden layout inside a row
    // must keep its place and spacing, and a hidden layout's focus stop must not be visited by Tab.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('hidden layouts draw and answer nothing', () => { ... });
    // ```
    @Test
    fun hiddenLayoutsDrawAndAnswerNothing() {
        // The generated state of the hidden-layout window.
        val state = HiddenLayoutSampleState()
        // Draw the generated window.
        rule.setContent {
            MaterialTheme {
                HiddenLayoutSample(state)
            }
        }
        // Wait for the first composition, focus and layout to settle.
        rule.waitForIdle()
        // The visible folded layout draws its word and its button.
        rule.onNodeWithText("Folded only").assertExists()
        rule.onNodeWithContentDescription("Folded action").assertExists()
        // The hidden unfolded layout draws neither its word nor its button and has no screen-reader node.
        rule.onNodeWithText("Unfolded only").assertDoesNotExist()
        rule.onNodeWithContentDescription("Unfolded action").assertDoesNotExist()
        // The hidden layout inside the placed row keeps its place and spacing, as Slint measured blue at x 70.
        val density = rule.density.density
        val blue = rule.onNodeWithTag("blue", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertEquals("blue x", 70f, blue.left / density, 1.5f)
        // The hidden layout inside the row draws no child and gives it no screen-reader node.
        rule.onNodeWithContentDescription("Hidden inner action").assertDoesNotExist()
        // A press where the hidden unfolded button sits reaches no hidden callback.
        rule.onRoot().performTouchInput { click(Offset(180f * density, 40f * density)) }
        rule.waitForIdle()
        assertEquals("unfolded clicks after hidden press", 0, state.unfoldedClicks.value)
        // A press on the visible folded button still reaches its callback.
        rule.onRoot().performTouchInput { click(Offset(60f * density, 50f * density)) }
        rule.waitForIdle()
        assertEquals("folded clicks after visible press", 1, state.foldedClicks.value)
        // A press where the hidden inner button sits reaches no callback.
        rule.onRoot().performTouchInput { click(Offset(45f * density, 110f * density)) }
        rule.waitForIdle()
        assertEquals("inner clicks after hidden press", 0, state.innerClicks.value)
        // Tab from the visible stop before the hidden focus layout skips its hidden stop and reaches the next stop.
        rule.onRoot().performKeyInput { pressKey(Key.Tab) }
        rule.waitForIdle()
        assertEquals("tab skips hidden focus layout", "after", state.focused.value)
        // Switching to the unfolded layout hides the folded VerticalLayout at the window root.
        rule.runOnIdle {
            state.folded.set(false)
            state.unfolded.set(true)
        }
        rule.waitForIdle()
        // The hidden folded layout draws nothing and keeps no screen-reader node.
        rule.onNodeWithText("Folded only").assertDoesNotExist()
        rule.onNodeWithContentDescription("Folded action").assertDoesNotExist()
        // The visible unfolded layout draws its button.
        rule.onNodeWithContentDescription("Unfolded action").assertExists()
        // A press where the hidden folded button sat reaches no callback.
        rule.onRoot().performTouchInput { click(Offset(60f * density, 50f * density)) }
        rule.waitForIdle()
        assertEquals("folded clicks after switching hidden", 1, state.foldedClicks.value)
    }
}

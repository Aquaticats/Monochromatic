package dev.monochromatic.composeslints

// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the device answers to the generated screens.
// Why: popups read the window size and insets, and tooltips read whether the pointer can hover.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `LocalDensity`, `Density`, `LocalLayoutDirection` and `LayoutDirection` set text scale and direction.
// Why: the combined screens are also used at 200 percent text and from right to left.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, Density, LocalLayoutDirection, LayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

// What: `androidx.compose.ui.test.*` brings the Compose rule, finders, assertions and input gestures.
// Why: every case clicks real buttons, types into the generated field, hovers a tip and reads semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, onNodeWithTag, onNodeWithText, performClick, performMouseInput, performTextInput } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performMouseInput
import androidx.compose.ui.test.performTextInput

// What: `dev.monochromatic.composeslints.screens.*` imports the generated combination screens and support answers.
// Why: the test draws the exact Kotlin the generator wrote from the five combination examples.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PopupContentsSlot, PopupAnimatedPlace, PopupInSuppliedContents, PopupTextInput, TooltipLayoutCell, ... } from './screens';
// ```
import dev.monochromatic.composeslints.screens.PopupAnimatedPlace
import dev.monochromatic.composeslints.screens.PopupAnimatedPlaceState
import dev.monochromatic.composeslints.screens.PopupContentsSlot
import dev.monochromatic.composeslints.screens.PopupContentsSlotState
import dev.monochromatic.composeslints.screens.PopupInSuppliedContents
import dev.monochromatic.composeslints.screens.PopupInSuppliedContentsState
import dev.monochromatic.composeslints.screens.PopupTextInput
import dev.monochromatic.composeslints.screens.PopupTextInputState
import dev.monochromatic.composeslints.screens.TooltipLayoutCell
import dev.monochromatic.composeslints.screens.TooltipLayoutCellState
import dev.monochromatic.composeslints.screens.support.HostAnswers
import dev.monochromatic.composeslints.screens.support.LocalSlintContext
import dev.monochromatic.composeslints.screens.support.SlintContext

// What: `org.junit.*` brings assertions, the rule field and the Robolectric runner.
// Why: the tests draw generated windows and check what a listener meets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, assertFalse, assertTrue, Rule, Test } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `combinationHost(...)` builds the device answers the generated combination screens read.
// Why: window size, insets and hover are host answers under test.
//
// In TS you'd write (pseudocode):
// ```ts
// function combinationHost(width = 400, height = 300, hover = false): HostAnswers { return { windowWidth: width, windowHeight: height, hasHover: hover }; }
// ```
private fun combinationHost(
    width: Float = 400f,
    height: Float = 300f,
    hover: Boolean = false,
): HostAnswers {
    return object : HostAnswers {
        override val windowWidth: Float = width
        override val windowHeight: Float = height
        override val hasHover: Boolean = hover
    }
}

// What: `GeneratedPopupCombinationsTest` holds the drawn checks for the combined popup and tooltip screens.
// Why: each combination is only proven when a listener opens it, clicks, types, hovers and sees the result.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated popup combinations', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedPopupCombinationsTest {
    // What: `composeTestRule` hosts one generated window per case in an empty activity.
    // Why: the rule draws the screen and drives real clicks, typing and pointer moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `componentWithContentsInAPopupShowsSuppliedChildrenAndCloses` checks the popup's component child.
    // Why: the frame takes the supplied text and button inside the popup and closes from that button.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('component with contents stands in a popup', () => { ... });
    // ```
    @Test
    fun componentWithContentsInAPopupShowsSuppliedChildrenAndCloses() {
        // The generated state of the popup contents example.
        val state = PopupContentsSlotState()
        // Draw the generated window with the device answers.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(combinationHost())) {
                PopupContentsSlot(state)
            }
        }
        composeTestRule.waitForIdle()
        // The closed popup draws none of its supplied children.
        composeTestRule.onNodeWithText("First folder").assertDoesNotExist()
        assertFalse(state.menuOpen.value)
        // Open from the handler; the supplied text and button appear inside the frame.
        composeTestRule.onNodeWithContentDescription("Open folder menu").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("First folder").assertExists()
        composeTestRule.onNodeWithContentDescription("Choose folder").assertExists()
        assertTrue(state.menuOpen.value)
        // Choose from the supplied child closes the popup.
        composeTestRule.onNodeWithContentDescription("Choose folder").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("First folder").assertDoesNotExist()
        assertFalse(state.menuOpen.value)
    }

    // What: `popupInsideSuppliedContentsOpensAndClosesFromItsOwnContent` checks the popup in a slot.
    // Why: the popup written in the supplied content belongs to the enclosing screen and opens from it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('popup inside supplied contents opens', () => { ... });
    // ```
    @Test
    fun popupInsideSuppliedContentsOpensAndClosesFromItsOwnContent() {
        // The generated state of the supplied-contents example.
        val state = PopupInSuppliedContentsState()
        // Draw the generated window.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(combinationHost(240f, 180f))) {
                PopupInSuppliedContents(state)
            }
        }
        composeTestRule.waitForIdle()
        // Open from the supplied button; the popup content shows the supplied note.
        composeTestRule.onNodeWithContentDescription("Show note").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("First note").assertExists()
        // Put it away from the popup's own button.
        composeTestRule.onNodeWithContentDescription("Put note away").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("First note").assertDoesNotExist()
    }

    // What: `textFieldInAPopupTakesTypingAndClosesFromItsRow` checks the generated field inside the popup.
    // Why: a listener opens the popup, types into its field, sees the screen property change and closes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('text field in a popup types and closes', () => { ... });
    // ```
    @Test
    fun textFieldInAPopupTakesTypingAndClosesFromItsRow() {
        // The generated state of the popup text field example.
        val state = PopupTextInputState()
        // Draw the generated window.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(combinationHost(320f, 240f))) {
                PopupTextInput(state)
            }
        }
        composeTestRule.waitForIdle()
        // Open the popup from the handler; the field is labelled for a screen reader.
        composeTestRule.onNodeWithContentDescription("Open draft field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Draft name").assertExists()
        // Focus the field and type one letter; the edited callback writes the window property.
        composeTestRule.onNodeWithTag("field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithTag("field").performTextInput("s")
        composeTestRule.waitForIdle()
        assertTrue(state.draft.value.contains("s"))
        assertTrue(state.editedCount.value > 0)
        // Keep the draft with the popup's own row.
        composeTestRule.onNodeWithContentDescription("Keep draft").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Draft name").assertDoesNotExist()
    }

    // What: `tooltipOnALayoutCellShowsAfterTheHoverDelay` checks the tip around a sized layout cell.
    // Why: the tooltip wrapper inside the cell must not hide the cell's semantics or its authored tip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('tooltip on a layout cell shows', () => { ... });
    // ```
    @Test
    fun tooltipOnALayoutCellShowsAfterTheHoverDelay() {
        // The generated state of the tooltip layout cell example.
        val state = TooltipLayoutCellState()
        // Draw the generated window with a hovering pointer.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(combinationHost(260f, 160f, hover = true)),
            ) {
                TooltipLayoutCell(state)
            }
        }
        composeTestRule.waitForIdle()
        // The cells keep their screen-reader names.
        composeTestRule.onNodeWithText("Shelf memory reserve").assertExists()
        composeTestRule.onNodeWithContentDescription("fixed cell").assertExists()
        // Hover the fixed cell and wait the tooltip delay; its tip appears.
        composeTestRule.onNodeWithContentDescription("fixed cell")
            .performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("The fixed cell").assertExists()
        // Hover the heading cell; its own tip appears too.
        composeTestRule.onNodeWithText("Shelf memory reserve")
            .performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("The heading is cut").assertExists()
    }

    // What: `animatedPopupPlaceMovesTheDrawnPopupWhileItAnimates` checks the popup's animated x binding.
    // Why: the authored animate block must move the drawn popup over its duration instead of jumping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('animated popup place moves the drawn popup', () => { ... });
    // ```
    @Test
    fun animatedPopupPlaceMovesTheDrawnPopupWhileItAnimates() {
        // The generated state of the animated place example.
        val state = PopupAnimatedPlaceState()
        // Manual frames let the test read a frame before the animation ends.
        composeTestRule.mainClock.autoAdvance = false
        // Draw the generated window.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(combinationHost(320f, 240f))) {
                PopupAnimatedPlace(state)
            }
        }
        composeTestRule.waitForIdle()
        // Open at the first place before the move starts; one frame builds the popup's content state.
        composeTestRule.runOnIdle { state.cardPopup.show() }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        assertEquals(20f, composeTestRule.runOnIdle { state.cardPopup.x.value }, 0.01f)
        // The close row's screen x gives the drawn popup origin to compare after the move.
        val density = composeTestRule.density.density
        val before = composeTestRule.onNodeWithContentDescription("Close moving menu")
            .fetchSemanticsNode().positionOnScreen.x
        // Trigger the move and read a frame halfway through the 100 ms linear animation.
        composeTestRule.runOnIdle { state.moved.set(true) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(50L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        val halfway = composeTestRule.runOnIdle { state.cardPopup.x.value }
        assertTrue("halfway x was $halfway", halfway > 20f && halfway < 160f)
        // Finish the animation; the popup rests at the second authored edge and drew there.
        composeTestRule.mainClock.advanceTimeBy(100L, ignoreFrameDuration = true)
        composeTestRule.waitForIdle()
        assertEquals(160f, composeTestRule.runOnIdle { state.cardPopup.x.value }, 0.01f)
        composeTestRule.onNodeWithText("Second place").assertExists()
        val after = composeTestRule.onNodeWithContentDescription("Close moving menu")
            .fetchSemanticsNode().positionOnScreen.x
        assertEquals(140.0, ((after - before) / density).toDouble(), 1.5)
    }

    // What: `combinedPopupScreensHoldAtTwoHundredPercentTextAndFromRightToLeft` checks the new combinations.
    // Why: a listener using a large text size and a right-to-left language still opens, types and closes them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('combined popup screens hold at 200 percent and RTL', () => { ... });
    // ```
    @Test
    fun combinedPopupScreensHoldAtTwoHundredPercentTextAndFromRightToLeft() {
        // The generated popup text field state.
        val state = PopupTextInputState()
        // Draw the popup field screen at twice the text size and right to left.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(combinationHost(320f, 240f)),
                LocalDensity provides Density(2f, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
            ) {
                PopupTextInput(state)
            }
        }
        composeTestRule.waitForIdle()
        // Open it and see the field and its row.
        composeTestRule.onNodeWithContentDescription("Open draft field").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Draft name").assertExists()
        composeTestRule.onNodeWithContentDescription("Keep draft").assertExists()
        composeTestRule.onNodeWithContentDescription("Keep draft").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Draft name").assertDoesNotExist()
    }
}

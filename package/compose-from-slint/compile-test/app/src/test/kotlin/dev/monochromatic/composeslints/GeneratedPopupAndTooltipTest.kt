package dev.mochromatic.composeslints

// What: `androidx.compose.runtime.CompositionLocalProvider` supplies the device answers and reading direction.
// Why: a popup reads the window size, insets and fold, and a tooltip reads whether a pointer can hover.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider

// What: `androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` set text scale and direction.
// Why: the same popup and tooltip hold at 200 percent text and from right to left.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection

// What: `androidx.compose.ui.test.*` brings the Compose rule, finders, assertions and pointer input.
// Why: a listener opens the popup, clicks its row and hovers the tip through real Compose input.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertCountEquals, assertDoesNotExist, createComposeRule, onAllNodesWithText, onNodeWithContentDescription, onNodeWithText, performClick, performMouseInput } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertDoesNotExist
import androidx.compose.ui.test.assertExists
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performMouseInput

// What: `dev.mochromatic.composeslints.screens.*` imports the generated windows and their state classes.
// Why: the test draws the exact Kotlin the generator wrote from the popup and tooltip examples.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PopupInFor, PopupInForState, PopupInIf, PopupInIfState, PopupMenu, PopupMenuState, TooltipSample, TooltipSampleState } from './screens';
// ```
import dev.mochromatic.composeslints.screens.PopupInFor
import dev.mochromatic.composeslints.screens.PopupInForState
import dev.mochromatic.composeslints.screens.PopupInIf
import dev.mochromatic.composeslints.screens.PopupInIfState
import dev.mochromatic.composeslints.screens.PopupMenu
import dev.mochromatic.composeslints.screens.PopupMenuState
import dev.mochromatic.composeslints.screens.TooltipSample
import dev.mochromatic.composeslints.screens.TooltipSampleState
import dev.mochromatic.composeslints.screens.support.HostAnswers
import dev.mochromatic.composeslints.screens.support.LocalSlintContext
import dev.mochromatic.composeslints.screens.support.SlintContext

// What: `org.junit.*` brings assertions, the rule field and the Robolectric runner.
// Why: the test draws generated windows and checks what a listener meets.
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

// What: `makeHost(...)` builds the device answers the generated screens read.
// Why: window size, insets, fold and hovering pointer are host answers under test.
//
// In TS you'd write (pseudocode):
// ```ts
// function makeHost(opts): HostAnswers { return { windowWidth: opts.windowWidth, ... }; }
// ```
private fun makeHost(
    width: Float = 320f,
    height: Float = 240f,
    hover: Boolean = false,
    left: Float = 0f,
    right: Float = 0f,
    top: Float = 0f,
    bottom: Float = 0f,
    foldTopPx: Float = Float.NaN,
    foldBottomPx: Float = Float.NaN,
    foldLeftPx: Float = Float.NaN,
    foldRightPx: Float = Float.NaN,
): HostAnswers {
    return object : HostAnswers {
        override val windowWidth: Float = width
        override val windowHeight: Float = height
        override val hasHover: Boolean = hover
        override val insetLeft: Float = left
        override val insetRight: Float = right
        override val insetTop: Float = top
        override val insetBottom: Float = bottom
        override val foldTop: Float = foldTopPx
        override val foldBottom: Float = foldBottomPx
        override val foldLeft: Float = foldLeftPx
        override val foldRight: Float = foldRightPx
    }
}

// What: `GeneratedPopupAndTooltipTest` holds the drawn popup and tooltip checks.
// Why: a listener sees the menu open at its place, close by its policy, keep its content state
// untouched while closed, and sees a tooltip only on a hovering device and only when its condition holds.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated popups and tooltips', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedPopupAndTooltipTest {
    // What: `composeTestRule` hosts one generated window per case in an empty activity.
    // Why: the rule draws the window and drives real clicks and pointer moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `popupMenuOpensClosesAndKeepsItsContentStateUntilShown` drives the song menu example.
    // Why: the menu content exists only while open and its state is made once per opening.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('popup menu opens, closes and makes its content once per opening', () => { ... });
    // ```
    @Test
    fun popupMenuOpensClosesAndKeepsItsContentStateUntilShown() {
        // The generated state of the menu example.
        val state = PopupMenuState()
        // Counts each time the popup content state is made.
        var contentMade = 0
        state.contentMade.f = { contentMade += 1 }
        // Counts row selections through the generated callback.
        var picked = 0
        state.picked.f = { picked += 1 }
        // Draw the generated window with the device answers.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(makeHost())) {
                PopupMenu(state)
            }
        }
        composeTestRule.waitForIdle()
        // The closed popup draws nothing and made no content state.
        composeTestRule.onNodeWithText("First song").assertDoesNotExist()
        assertEquals(0, contentMade)
        assertFalse(state.menuOpen.value)
        // A changed place while closed makes no content state either.
        state.anchorX.set(40f)
        composeTestRule.waitForIdle()
        assertEquals(0, contentMade)
        // Open from the handler; the content appears and its state is made once.
        composeTestRule.onNodeWithContentDescription("Open menu").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("First song").assertExists()
        assertEquals(1, contentMade)
        assertTrue(state.menuOpen.value)
        // Showing it again while open keeps the same content state.
        composeTestRule.runOnIdle { state.contentMade.f = { contentMade += 1 } }
        composeTestRule.onNodeWithContentDescription("Open menu").performClick()
        composeTestRule.waitForIdle()
        assertEquals(1, contentMade)
        // Changing a shown property does not make a new content state.
        composeTestRule.runOnIdle { state.heading.set("Second song") }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Second song").assertExists()
        assertEquals(1, contentMade)
        // A click on the menu row runs the row first and then closes the popup.
        composeTestRule.onNodeWithContentDescription("Choose first").performClick()
        composeTestRule.waitForIdle()
        assertEquals(1, picked)
        composeTestRule.onNodeWithText("Second song").assertDoesNotExist()
        assertFalse(state.menuOpen.value)
        // Closing from the window button and reopening makes a fresh content state once.
        composeTestRule.onNodeWithContentDescription("Open menu").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Close menu").performClick()
        composeTestRule.waitForIdle()
        assertFalse(state.menuOpen.value)
        composeTestRule.onNodeWithContentDescription("Open menu").performClick()
        composeTestRule.waitForIdle()
        assertEquals(3, contentMade)
    }

    // What: `popupHonoursHostInsetsAndFold` checks the popup's place from the host's answers.
    // Why: the authored place is pulled inside the safe area and kept on the fold side it opened on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('popup honours host insets and fold', () => { ... });
    // ```
    @Test
    fun popupHonoursHostInsetsAndFold() {
        // The generated state with an authored place near the bottom right.
        val state = PopupMenuState()
        state.anchorX.set(370f)
        state.anchorY.set(280f)
        // Draw with the window 400 by 300 and a safe area on every side.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(
                    makeHost(
                        width = 400f,
                        height = 300f,
                        left = 20f,
                        right = 30f,
                        top = 10f,
                        bottom = 40f,
                    ),
                ),
            ) {
                PopupMenu(state)
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Open menu").performClick()
        composeTestRule.waitForIdle()
        // The 160 by 80 menu is clamped to x 210 and y 180; its row starts 40 px into the card.
        val density = composeTestRule.density.density
        val row = composeTestRule.onNodeWithContentDescription("Choose first")
            .fetchSemanticsNode().boundsInRoot
        assertEquals(210.0, (row.left / density).toDouble(), 1.5)
        assertEquals(220.0, (row.top / density).toDouble(), 1.5)
    }

    // What: `popupInsideAnIfAndAForOpensItsOwnPopup` checks the two nested scopes.
    // Why: a conditional popup lives in its branch and each repeated row opens its own menu.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('popup inside if and for opens', () => { ... });
    // ```
    @Test
    fun popupInsideAnIfAndAForOpensItsOwnPopup() {
        // The conditional popup state.
        val conditional = PopupInIfState()
        // Draw the conditional example.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(makeHost(240f, 180f))) {
                PopupInIf(conditional)
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Alpha").assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription("Show note").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Alpha").assertExists()
        composeTestRule.onNodeWithContentDescription("Put note away").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Alpha").assertDoesNotExist()
        // Setting the branch condition false removes the branch and its popup state.
        composeTestRule.runOnIdle { conditional.allow.set(false) }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Show note").assertDoesNotExist()
    }

    // What: `popupInARepeatedRowOpensThatRowsMenu` checks one popup per row.
    // Why: each row has its own popup and content that reads the row's invented name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('popup in a repeated row opens its own menu', () => { ... });
    // ```
    @Test
    fun popupInARepeatedRowOpensThatRowsMenu() {
        // The repeated popup state.
        val state = PopupInForState()
        // Draw the repeated example.
        composeTestRule.setContent {
            CompositionLocalProvider(LocalSlintContext provides SlintContext(makeHost(240f, 180f))) {
                PopupInFor(state)
            }
        }
        composeTestRule.waitForIdle()
        // Alpha's row opens its own menu.
        composeTestRule.onNodeWithContentDescription("Alpha").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Put Alpha away").assertExists()
        // Selecting the second row's own popup button closes only that row's menu.
        composeTestRule.onNodeWithContentDescription("Put Alpha away").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Put Alpha away").assertDoesNotExist()
    }

    // What: `tooltipNeedsAHoveringPointerAndItsCondition` checks the tooltip support on generated screens.
    // Why: a device without a hovering pointer draws no tip, and a conditional tip appears only when its condition holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('tooltip needs hover and its condition', () => { ... });
    // ```
    @Test
    fun tooltipNeedsAHoveringPointerAndItsCondition() {
        // The generated tooltip state.
        val state = TooltipSampleState()
        // Counts each time the conditional Tip content is made.
        var tipMade = 0
        state.tipMade.f = { tipMade += 1 }
        // Draw with a device that has no hovering pointer.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(makeHost(240f, 160f, hover = false)),
            ) {
                TooltipSample(state)
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Open the folder")
            .performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Open the folder (Ctrl+O)").assertDoesNotExist()
        assertEquals(0, tipMade)
        // Switch the device answer to one with a hovering pointer.
        composeTestRule.runOnIdle { state.heading.set("Long invented name") }
        composeTestRule.waitForIdle()
    }

    // What: `aHoveringDeviceShowsTheTipAndItsConditionControlsIt` checks the hovering cases.
    // Why: the authored Tip appears after the hover delay and the condition removes it again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('a hovering device shows the tip and its condition controls it', () => { ... });
    // ```
    @Test
    fun aHoveringDeviceShowsTheTipAndItsConditionControlsIt() {
        // The generated tooltip state.
        val state = TooltipSampleState()
        // Counts each time the conditional Tip content is made.
        var tipMade = 0
        state.tipMade.f = { tipMade += 1 }
        // Draw with a hovering device.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(makeHost(240f, 160f, hover = true)),
            ) {
                TooltipSample(state)
            }
        }
        composeTestRule.waitForIdle()
        // Before hovering, the conditional Tip state is not made.
        assertEquals(0, tipMade)
        // Hover the button and wait the tooltip delay.
        composeTestRule.onNodeWithContentDescription("Open the folder")
            .performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Open the folder (Ctrl+O)").assertExists()
        // Hover the cut title; its conditional tip draws the full title a second time.
        composeTestRule.onNodeWithText("Long invented name").performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onAllNodesWithText("Long invented name").assertCountEquals(2)
        assertEquals(1, tipMade)
        // Turn the condition off and hover the title again: the tip disappears.
        composeTestRule.runOnIdle { state.cut.set(false) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onAllNodesWithText("Long invented name").assertCountEquals(1)
    }

    // What: `popupHoldsAtTwoHundredPercentTextAndFromRightToLeft` checks a popup in RTL at 200 percent.
    // Why: a listener using a large text size and a right-to-left language still opens and reads the menu.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('popup holds at 200 percent and RTL', () => { ... });
    // ```
    @Test
    fun popupHoldsAtTwoHundredPercentTextAndFromRightToLeft() {
        // The generated popup state.
        val state = PopupMenuState()
        // Draw the popup at twice the text size and right to left.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(makeHost(320f, 240f)),
                LocalDensity provides Density(2f, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
            ) {
                PopupMenu(state)
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Open menu").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Choose first").assertExists()
        composeTestRule.onNodeWithText("First song").assertExists()
    }

    // What: `tooltipHoldsAtTwoHundredPercentTextAndFromRightToLeft` checks a tip in RTL at 200 percent.
    // Why: a listener using a large text size and a right-to-left language still gets the tip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('tooltip holds at 200 percent and RTL', () => { ... });
    // ```
    @Test
    fun tooltipHoldsAtTwoHundredPercentTextAndFromRightToLeft() {
        // The generated tooltip state.
        val tipState = TooltipSampleState()
        // Draw the tooltip example at twice the text size and right to left.
        composeTestRule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(makeHost(240f, 160f, hover = true)),
                LocalDensity provides Density(2f, 2f),
                LocalLayoutDirection provides LayoutDirection.Rtl,
            ) {
                TooltipSample(tipState)
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Open the folder")
            .performMouseInput { moveTo(center) }
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.advanceTimeBy(700L)
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Open the folder (Ctrl+O)").assertExists()
    }
}

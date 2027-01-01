// What: draws the generated menu card from `menu_card_children.slint` and reads its size, its row and what a screen
// reader meets.
// Why: a listener sees the card as wide as its row asks for, the row on one line, and each menu word spoken once.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the app's text defaults around the generated window.
// Why: generated screens draw inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test.junit4.createComposeRule` starts a Compose test activity.
// Why: the example must be drawn by the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
// What: `androidx.compose.ui.test.onNodeWithContentDescription` and `onNodeWithTag` find drawn nodes by
// screen-reader name or written id.
// Why: the test checks what a listener presses and reads in the menu card.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithContentDescription, onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
// What: `dev.monochromatic.composeslints.screens.*` imports the generated window and its state.
// Why: the test draws the exact Kotlin the generator wrote from the example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MenuCardChildren, MenuCardChildrenState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.MenuCardChildren
import dev.monochromatic.composeslints.screens.MenuCardChildrenState
// What: JUnit's `Rule`, `Test`, `RunWith` and Robolectric's annotations run the drawn test.
// Why: the Compose tree runs on the host JVM with real graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
// What: `GraphicsMode` selects Robolectric's native graphics and real font metrics.
// Why: text widths and row heights need the real text measurer, not Robolectric's stub graphics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GraphicsMode } from 'robolectric/annotation';
// ```
import org.robolectric.annotation.GraphicsMode

// What: `class GeneratedMenuCardChildrenTest` holds the drawn check for a card sized by its children.
// Why: the card must be as wide as its row's one-line content and its row one line high.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated menu card children', () => { it('sizes the card from its row on one line', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-mdpi")
class GeneratedMenuCardChildrenTest {
    // What: `composeTestRule` hosts the generated window in an empty activity.
    // Why: the rule draws it and exposes every node's drawn bounds and semantics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `cardGrowsToItsRowOnOneLine` draws the card and checks its bounds and its button's spoken name.
    // Why: a listener meets a card as wide as the row asks for and a row one line high.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('sizes the card from its row on one line', () => { ... });
    // ```
    @Test
    fun cardGrowsToItsRowOnOneLine() {
        // The generated state whose card and row are measured.
        val screenState = MenuCardChildrenState()
        // Draw the generated window.
        composeTestRule.setContent {
            MaterialTheme {
                MenuCardChildren(screenState)
            }
        }
        // Wait for the layout and its size-dependent bindings to settle.
        composeTestRule.waitForIdle()
        // Logical pixels per dp at the test density.
        val density = composeTestRule.density.density
        // The drawn card bounds in logical pixels.
        val card = composeTestRule.onNodeWithTag("card", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The card is wider than the 280 dp least width because the row's label and shortcut ask for more.
        assertTrue("card width was ${card.width / density}, column ${screenState.column.intrinsicInfoH().preferred}, rowCard ${screenState.rowCard.infoH().preferred}, row ${screenState.row.infoH().preferred}, label ${screenState.rowLabel.infoH().preferred}, touch ${screenState.rowTouch.infoH().preferred}", card.width / density > 290f)
        // The card is still below its 360 dp widest width, so the row's one-line preferred width set it.
        assertTrue("card width was ${card.width / density}", card.width / density < 360f)
        // The row's height is the 48 dp touch target, not the several lines a zero-width label would wrap onto.
        val rowCard = composeTestRule.onNodeWithTag("row-card", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTrue("row height was ${rowCard.height / density}", rowCard.height / density < 50f)
        // The card's height is the one row's height.
        assertTrue("card height was ${card.height / density}", card.height / density < 50f)
        // The hidden copy of the unwrapped text measures its whole line, wider than a single word.
        val measureProbe = composeTestRule.onNodeWithTag("measure-probe", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTrue("label measure width was ${measureProbe.width / density}", measureProbe.width / density > 100f)
        // The hidden copy of the unwrapped value measures its whole line too.
        val valueProbe = composeTestRule.onNodeWithTag("value-probe", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertTrue("value measure width was ${valueProbe.width / density}", valueProbe.width / density > 70f)
        // The button is found by the words TalkBack reads for it.
        composeTestRule.onNodeWithContentDescription("Show in the song folder today", substring = true).assertExists()
    }
}

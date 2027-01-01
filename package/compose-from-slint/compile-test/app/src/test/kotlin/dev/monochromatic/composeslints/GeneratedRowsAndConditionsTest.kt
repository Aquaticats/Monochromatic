package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.test.*` brings the Compose test rule, finders, assertions and actions.
// Why: the tests draw the generated Kotlin, look for what a listener sees and clicks what a listener clicks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated windows and their struct types.
// Why: each case renders the exact Kotlin the generator wrote from its small `.slint` example.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as screens from './screens';
// ```
import dev.monochromatic.composeslints.screens.ConditionalRow
import dev.monochromatic.composeslints.screens.ConditionalRowState
import dev.monochromatic.composeslints.screens.ForInIf
import dev.monochromatic.composeslints.screens.ForInIfState
import dev.monochromatic.composeslints.screens.IfInFor
import dev.monochromatic.composeslints.screens.IfInForState
import dev.monochromatic.composeslints.screens.RepeatedRows
import dev.monochromatic.composeslints.screens.RepeatedRowsState
import dev.monochromatic.composeslints.screens.RepeatedSources
import dev.monochromatic.composeslints.screens.RepeatedSourcesState
import dev.monochromatic.composeslints.screens.S_LineItem
import dev.monochromatic.composeslints.screens.S_RowItem

// What: `import org.junit.*` brings assertions, the rule field and the Robolectric runner.
// Why: each case runs the generated Compose tree on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from 'test';
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `class GeneratedRowsAndConditionsTest` holds the drawn checks for `if` and `for` elements.
// Why: a listener sees neighbours move when an `if` row toggles, sees swapped rows keep their toggle and
// sees one changed row update without disturbing the others.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated if and for', () => { it('...', () => { ... }); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedRowsAndConditionsTest {
    // What: `composeTestRule` hosts one generated window per case in an empty activity.
    // Why: the Compose test rule draws it and exposes every node's place and screen-reader label.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `conditionalRowKeepsItsNeighboursPlacesWhenSwitchedOnAndOff` toggles the `if` row.
    // Why: Slint's absent cell contributes no place and no spacing, so the last text moves up and back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('keeps neighbours places', () => { ... });
    // ```
    @Test
    fun conditionalRowKeepsItsNeighboursPlacesWhenSwitchedOnAndOff() {
        // The generated state whose `show` property drives the conditional row.
        val state = ConditionalRowState()
        // Draw the generated window.
        composeTestRule.setContent {
            ConditionalRow(state)
        }
        composeTestRule.waitForIdle()
        // Bounds of the three texts while the middle row exists.
        val firstShown = composeTestRule.onNodeWithText("first").fetchSemanticsNode().boundsInRoot
        val middleShown = composeTestRule.onNodeWithText("middle").fetchSemanticsNode().boundsInRoot
        val lastShown = composeTestRule.onNodeWithText("last").fetchSemanticsNode().boundsInRoot
        // The middle row stands between the neighbours.
        assertTrue(middleShown.top >= firstShown.bottom - 1f)
        assertTrue(lastShown.top >= middleShown.bottom - 1f)
        // Switch the `if` row off.
        composeTestRule.runOnIdle {
            state.show.set(false)
        }
        composeTestRule.waitForIdle()
        // The middle text is gone and the last text moved into its place.
        composeTestRule.onNodeWithText("middle").assertDoesNotExist()
        val lastHidden = composeTestRule.onNodeWithText("last").fetchSemanticsNode().boundsInRoot
        assertTrue(lastHidden.top < lastShown.top - 1f)
        assertTrue(kotlin.math.abs(lastHidden.top - middleShown.top) <= 1f)
        // Switch the `if` row back on.
        composeTestRule.runOnIdle {
            state.show.set(true)
        }
        composeTestRule.waitForIdle()
        // The middle text is back at its own place and the last text moved down again.
        composeTestRule.onNodeWithText("middle").assertExists()
        val lastBack = composeTestRule.onNodeWithText("last").fetchSemanticsNode().boundsInRoot
        assertTrue(kotlin.math.abs(lastBack.top - lastShown.top) <= 1f)
    }

    // What: `repeatedRowsKeepStateAtTheirPlaceAndUpdateTheItemThere` drives clicks and list updates.
    // Why: Slint rows have no keys; a row's toggle belongs to its place in the model, a swapped item moves its
    // content to that place, and a changed item updates the state already at that place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('rows keep state at their place and update the item there', () => { ... });
    // ```
    @Test
    fun repeatedRowsKeepStateAtTheirPlaceAndUpdateTheItemThere() {
        // The generated state holding the five-row model.
        val state = RepeatedRowsState()
        // Counts each time a row state is made, which is one composition of a new row.
        var rowStatesMade = 0
        state.rowMade.f = { rowStatesMade += 1 }
        // Draw the generated window.
        composeTestRule.setContent {
            RepeatedRows(state)
        }
        composeTestRule.waitForIdle()
        // The first draw made exactly the five rows.
        assertEquals(5, rowStatesMade)
        // Every row drew its item and position.
        composeTestRule.onNodeWithText("Alpha 0").assertExists()
        composeTestRule.onNodeWithText("Beta 1").assertExists()
        composeTestRule.onNodeWithText("Gamma 2").assertExists()
        composeTestRule.onNodeWithText("Delta 3").assertExists()
        composeTestRule.onNodeWithText("Epsilon 4").assertExists()
        // Click Alpha's row to switch its own toggle on.
        composeTestRule.onNodeWithContentDescription("Alpha off").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Alpha on").assertExists()
        // Click Gamma's row too, so its toggle shows whether place two kept its state.
        composeTestRule.onNodeWithContentDescription("Gamma off").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Gamma on").assertExists()
        // Swap the first two rows: the items move to other places while each place keeps its own toggle.
        composeTestRule.runOnIdle {
            state.rows.set(
                listOf(
                    S_RowItem(id = 1, label = "Beta"),
                    S_RowItem(id = 0, label = "Alpha"),
                    S_RowItem(id = 2, label = "Gamma"),
                    S_RowItem(id = 3, label = "Delta"),
                    S_RowItem(id = 4, label = "Epsilon"),
                ),
            )
        }
        composeTestRule.waitForIdle()
        // Place zero keeps the on toggle the first row was switched on with, and place one keeps its off toggle.
        composeTestRule.onNodeWithContentDescription("Beta on").assertExists()
        composeTestRule.onNodeWithText("Beta 0").assertExists()
        composeTestRule.onNodeWithContentDescription("Alpha off").assertExists()
        composeTestRule.onNodeWithText("Alpha 1").assertExists()
        // The swapped rows moved their content without making a new row state.
        assertEquals(5, rowStatesMade)
        // Change only the third row's label: the item at place two changes while that place keeps its state.
        composeTestRule.runOnIdle {
            state.rows.set(
                listOf(
                    S_RowItem(id = 1, label = "Beta"),
                    S_RowItem(id = 0, label = "Alpha"),
                    S_RowItem(id = 2, label = "Gamma changed"),
                    S_RowItem(id = 3, label = "Delta"),
                    S_RowItem(id = 4, label = "Epsilon"),
                ),
            )
        }
        composeTestRule.waitForIdle()
        // No new row state was made; the existing state at place two shows the changed item and its on toggle.
        assertEquals(5, rowStatesMade)
        composeTestRule.onNodeWithText("Gamma changed 2").assertExists()
        composeTestRule.onNodeWithContentDescription("Gamma changed on").assertExists()
        composeTestRule.onNodeWithContentDescription("Beta on").assertExists()
        composeTestRule.onNodeWithContentDescription("Alpha off").assertExists()
    }

    // What: `ifInsideForShowsOnlyRowsWithANote` reads a note row under an `if` inside a `for`.
    // Why: each row's condition reads its own item, so an empty note removes that row's note cell only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('if inside for', () => { ... });
    // ```
    @Test
    fun ifInsideForShowsOnlyRowsWithANote() {
        // The generated state whose three lines drive the nested layout.
        val state = IfInForState()
        // Draw the generated window.
        composeTestRule.setContent {
            IfInFor(state)
        }
        composeTestRule.waitForIdle()
        // All three labels draw and only the two non-empty notes draw.
        composeTestRule.onNodeWithText("one").assertExists()
        composeTestRule.onNodeWithText("two").assertExists()
        composeTestRule.onNodeWithText("three").assertExists()
        composeTestRule.onNodeWithText("first note").assertExists()
        composeTestRule.onNodeWithText("third note").assertExists()
        // Give the second line a note; the item at its place updates and the note now draws.
        composeTestRule.runOnIdle {
            state.lines.set(
                listOf(
                    S_LineItem(label = "one", note = "first note"),
                    S_LineItem(label = "two", note = "second note"),
                    S_LineItem(label = "three", note = "third note"),
                ),
            )
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("second note").assertExists()
        composeTestRule.onNodeWithText("first note").assertExists()
        composeTestRule.onNodeWithText("third note").assertExists()
    }

    // What: `forInsideIfExistsOnlyWhileTheConditionIsTrue` switches off and on the enclosing `if`.
    // Why: when the condition is false the whole repeated column and its state are gone; when true it returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('for inside if', () => { ... });
    // ```
    @Test
    fun forInsideIfExistsOnlyWhileTheConditionIsTrue() {
        // The generated state whose `open` property guards the repeated column.
        val state = ForInIfState()
        // Draw the generated window.
        composeTestRule.setContent {
            ForInIf(state)
        }
        composeTestRule.waitForIdle()
        // The three repeated names draw while `open` is true.
        composeTestRule.onNodeWithText("red").assertExists()
        composeTestRule.onNodeWithText("green").assertExists()
        composeTestRule.onNodeWithText("blue").assertExists()
        // Close the condition.
        composeTestRule.runOnIdle {
            state.open.set(false)
        }
        composeTestRule.waitForIdle()
        // No repeated text remains.
        composeTestRule.onNodeWithText("red").assertDoesNotExist()
        composeTestRule.onNodeWithText("green").assertDoesNotExist()
        composeTestRule.onNodeWithText("blue").assertDoesNotExist()
        // Open it again.
        composeTestRule.runOnIdle {
            state.open.set(true)
        }
        composeTestRule.waitForIdle()
        // The repeated names draw again.
        composeTestRule.onNodeWithText("red").assertExists()
        composeTestRule.onNodeWithText("green").assertExists()
        composeTestRule.onNodeWithText("blue").assertExists()
    }

    // What: `repeatedSourcesDrawNumberArrayAndModelRows` checks loops driven by a number, literals and a model.
    // Why: Slint's `for` takes each of those sources and each must produce its rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('number, array and model sources', () => { ... });
    // ```
    @Test
    fun repeatedSourcesDrawNumberArrayAndModelRows() {
        // The generated state of the window with four loops.
        val state = RepeatedSourcesState()
        // Draw the generated window.
        composeTestRule.setContent {
            RepeatedSources(state)
        }
        composeTestRule.waitForIdle()
        // The number source drew two indexed rows.
        composeTestRule.onNodeWithText("n 0").assertExists()
        composeTestRule.onNodeWithText("n 1").assertExists()
        // The array literal drew its two words.
        composeTestRule.onNodeWithText("red").assertExists()
        composeTestRule.onNodeWithText("blue").assertExists()
        // The array property drew its two words.
        composeTestRule.onNodeWithText("one").assertExists()
        composeTestRule.onNodeWithText("two").assertExists()
        // Lowering the count removes the second numbered row.
        composeTestRule.runOnIdle {
            state.count.set(1)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("n 0").assertExists()
        composeTestRule.onNodeWithText("n 1").assertDoesNotExist()
    }
}

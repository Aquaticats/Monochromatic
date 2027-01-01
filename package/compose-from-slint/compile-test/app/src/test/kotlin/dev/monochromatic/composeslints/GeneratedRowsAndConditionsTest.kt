package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.test.*` brings the Compose test rule, finders, assertions and actions.
// Why: the tests draw the generated Kotlin, look for what a listener sees and clicks what a listener clicks.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithText, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.semantics.SemanticsNode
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
import dev.monochromatic.composeslints.screens.FlexRows
import dev.monochromatic.composeslints.screens.FlexRowsState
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

    // What: `assertPlace` checks one node's logical place and size against Slint's numbers.
    // Why: Slint's layout solver owns the expected cells, so a wrong cell shows up in logical pixels.
    private fun assertPlace(node: SemanticsNode, x: Float, y: Float, width: Float, height: Float, name: String) {
        val density = composeTestRule.density.density
        val bounds = node.boundsInRoot
        val tolerance = 0.75f
        assertEquals("$name x", x.toDouble(), (bounds.left / density).toDouble(), tolerance.toDouble())
        assertEquals("$name y", y.toDouble(), (bounds.top / density).toDouble(), tolerance.toDouble())
        assertEquals("$name width", width.toDouble(), (bounds.width / density).toDouble(), tolerance.toDouble())
        assertEquals("$name height", height.toDouble(), (bounds.height / density).toDouble(), tolerance.toDouble())
    }

    // What: `assertTopLeft` checks one node's logical top-left against Slint's place.
    // Why: a stretched text cell's own bounds stay the text's size while its place is the solved cell's.
    private fun assertTopLeft(node: SemanticsNode, x: Float, y: Float, name: String) {
        val density = composeTestRule.density.density
        val bounds = node.boundsInRoot
        val tolerance = 0.75
        assertEquals("$name x", x.toDouble(), (bounds.left / density).toDouble(), tolerance)
        assertEquals("$name y", y.toDouble(), (bounds.top / density).toDouble(), tolerance)
    }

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
        // Slint 1.19.1 element-tree numbers for three stretched 64 px cells at 200 by 200 with 4 px spacing.
        assertTopLeft(composeTestRule.onNodeWithText("first").fetchSemanticsNode(), 0f, 0f, "first")
        assertTopLeft(composeTestRule.onNodeWithText("middle").fetchSemanticsNode(), 0f, 68f, "middle")
        assertTopLeft(composeTestRule.onNodeWithText("last").fetchSemanticsNode(), 0f, 136f, "last")
        // Switch the `if` row off.
        composeTestRule.runOnIdle {
            state.show.set(false)
        }
        composeTestRule.waitForIdle()
        // The middle text is gone and no gap remains: Slint 1.19.1 stretches the remaining two texts to 98 px,
        // putting the last one at y 102 rather than leaving the middle cell's place or spacing.
        composeTestRule.onNodeWithText("middle").assertDoesNotExist()
        assertTopLeft(composeTestRule.onNodeWithText("first").fetchSemanticsNode(), 0f, 0f, "first hidden")
        assertTopLeft(composeTestRule.onNodeWithText("last").fetchSemanticsNode(), 0f, 102f, "last hidden")
        // Switch the `if` row back on.
        composeTestRule.runOnIdle {
            state.show.set(true)
        }
        composeTestRule.waitForIdle()
        // The middle text is back at its own place and the last text moved down again.
        composeTestRule.onNodeWithText("middle").assertExists()
        assertTopLeft(composeTestRule.onNodeWithText("last").fetchSemanticsNode(), 0f, 136f, "last back")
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
        // Slint 1.19.1 places the five fixed 24 px rows in a vertical layout with 2 px spacing.
        assertPlace(composeTestRule.onNodeWithContentDescription("Alpha off").fetchSemanticsNode(), 0f, 0f, 140f, 24f, "Alpha row")
        assertPlace(composeTestRule.onNodeWithContentDescription("Beta off").fetchSemanticsNode(), 0f, 26f, 140f, 24f, "Beta row")
        assertPlace(composeTestRule.onNodeWithContentDescription("Gamma off").fetchSemanticsNode(), 0f, 52f, 140f, 24f, "Gamma row")
        assertPlace(composeTestRule.onNodeWithContentDescription("Delta off").fetchSemanticsNode(), 0f, 78f, 140f, 24f, "Delta row")
        assertPlace(composeTestRule.onNodeWithContentDescription("Epsilon off").fetchSemanticsNode(), 0f, 104f, 140f, 24f, "Epsilon row")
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
        // The swapped rows are still the real layout's cells at their Slint places.
        assertPlace(composeTestRule.onNodeWithContentDescription("Beta on").fetchSemanticsNode(), 0f, 0f, 140f, 24f, "Beta swapped")
        assertPlace(composeTestRule.onNodeWithContentDescription("Alpha off").fetchSemanticsNode(), 0f, 26f, 140f, 24f, "Alpha swapped")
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

    // What: `flexRowsPlaceIfAndForCellsLikeSlint` checks an `if` cell and `for` rows in a real flexbox.
    // Why: a flexbox item is a solved cell, not a Compose flow row, and the `if` cell leaves no gap when absent.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('if and for cells in flexbox', () => { ... });
    // ```
    @Test
    fun flexRowsPlaceIfAndForCellsLikeSlint() {
        val state = FlexRowsState()
        composeTestRule.setContent {
            FlexRows(state)
        }
        composeTestRule.waitForIdle()
        // Slint 1.19.1 element-tree numbers for the wrapped row: 8 px padding, 10 px column gap, 6 px row gap.
        assertPlace(composeTestRule.onNodeWithContentDescription("first").fetchSemanticsNode(), 8f, 8f, 40f, 20f, "first")
        assertPlace(composeTestRule.onNodeWithContentDescription("middle").fetchSemanticsNode(), 58f, 8f, 40f, 20f, "middle")
        assertPlace(composeTestRule.onNodeWithContentDescription("red").fetchSemanticsNode(), 108f, 8f, 40f, 20f, "red")
        assertPlace(composeTestRule.onNodeWithContentDescription("green").fetchSemanticsNode(), 8f, 34f, 40f, 20f, "green")
        assertPlace(composeTestRule.onNodeWithContentDescription("blue").fetchSemanticsNode(), 58f, 34f, 40f, 20f, "blue")
        // Drop the `if` cell: Slint pulls every later cell one gap left and wraps as measured.
        composeTestRule.runOnIdle {
            state.showMiddle.set(false)
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("middle").assertDoesNotExist()
        assertPlace(composeTestRule.onNodeWithContentDescription("first").fetchSemanticsNode(), 8f, 8f, 40f, 20f, "first hidden")
        assertPlace(composeTestRule.onNodeWithContentDescription("red").fetchSemanticsNode(), 58f, 8f, 40f, 20f, "red hidden")
        assertPlace(composeTestRule.onNodeWithContentDescription("green").fetchSemanticsNode(), 108f, 8f, 40f, 20f, "green hidden")
        assertPlace(composeTestRule.onNodeWithContentDescription("blue").fetchSemanticsNode(), 8f, 34f, 40f, 20f, "blue hidden")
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

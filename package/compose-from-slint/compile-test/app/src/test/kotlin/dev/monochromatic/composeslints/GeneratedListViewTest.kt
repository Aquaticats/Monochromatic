package dev.monochromatic.composeslints

// What: `import androidx.compose.ui.test.*` brings the Compose test rule, finders and click action.
// Why: the test draws the generated ListView, reads its rows and taps one as a listener does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onAllNodesWithContentDescription, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick

// What: `import dev.monochromatic.composeslints.screens.*` imports the generated windows.
// Why: each case renders the exact Kotlin the generator wrote from its `.slint` example.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ListViewExample, ListViewExampleState, MillionRows, MillionRowsState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ListViewExample
import dev.monochromatic.composeslints.screens.ListViewExampleState
import dev.monochromatic.composeslints.screens.MillionRows
import dev.monochromatic.composeslints.screens.MillionRowsState
import dev.monochromatic.composeslints.screens.S_SongRow

// What: `import org.junit.*` brings assertions and the Robolectric runner.
// Why: the generated list is drawn under Robolectric's Compose renderer.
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

// What: `class GeneratedListViewTest` holds the drawn checks for a generated ListView.
// Why: a listener sees the song rows, taps one to play and can load a million-row list without a million objects.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('generated ListView', () => { it('draws and plays', () => {}); });
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedListViewTest {
    // What: `composeTestRule` hosts one generated window per case.
    // Why: the generated list composes inside a real Compose test rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `listViewDrawsRowsTapsToPlayAndReadsItsScrollState` drives the generated song list.
    // Why: the model rows, the tap callback, content-y and ensure-row-visible must all work from generated code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draws and plays', () => { ... });
    // ```
    @Test
    fun listViewDrawsRowsTapsToPlayAndReadsItsScrollState() {
        // The generated state of the song list.
        val state = ListViewExampleState()
        // The library index the played callback receives.
        var played = -1
        state.played.f = { index -> played = index }
        // Draw the generated window.
        composeTestRule.setContent {
            ListViewExample(state)
        }
        composeTestRule.waitForIdle()
        // The heading and both songs draw as rows.
        composeTestRule.onNodeWithText("Harbour Songs").assertExists()
        composeTestRule.onNodeWithContentDescription("Paper Harbour").assertExists()
        composeTestRule.onNodeWithContentDescription("Moss and Lantern").assertExists()
        // Tapping the playing song's touch area reports its library index.
        composeTestRule.onNodeWithContentDescription("Paper Harbour").performClick()
        composeTestRule.waitForIdle()
        assertEquals(4, played)
        // Writing viewport-y and revealing a row reach the attached list state.
        composeTestRule.onNodeWithContentDescription("Reveal second song").performClick()
        composeTestRule.waitForIdle()
        assertTrue(kotlin.math.abs(state.topOffset.value - 24f) < 0.01f)
        assertTrue(kotlin.math.abs(state.results.contentY.value + 24f) < 0.01f)
        // Changing one model row updates the place it occupies while the rows around it stay.
        val changedSongs = state.songs.value.toMutableList()
        changedSongs[1] = S_SongRow(kind = 0, title = "New Song", supporting = "1:00", current = false, index = 9)
        state.songs.set(changedSongs)
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("New Song").assertExists()
        composeTestRule.onNodeWithContentDescription("Paper Harbour").assertDoesNotExist()
        composeTestRule.onNodeWithContentDescription("Moss and Lantern").assertExists()
        // Tapping the updated row reaches the new item's index.
        composeTestRule.onNodeWithContentDescription("New Song").performClick()
        composeTestRule.waitForIdle()
        assertEquals(9, played)
    }

    // What: `equalRowsBothDrawInAGeneratedList` draws two rows with identical content.
    // Why: a music library holds equal rows (two headings or two songs), and both must appear instead of a duplicate-key crash.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('two equal rows both draw', () => { ... });
    // ```
    @Test
    fun equalRowsBothDrawInAGeneratedList() {
        // The generated state of the song list.
        val state = ListViewExampleState()
        // Two identical rows with the same kind, title, supporting line, current flag and index.
        val sameRow = S_SongRow(kind = 0, title = "Same Song", supporting = "2:10", current = false, index = 1)
        // Put the equal pair into the model before drawing.
        state.songs.set(listOf(sameRow, sameRow.copy()))
        // Draw the generated window.
        composeTestRule.setContent {
            ListViewExample(state)
        }
        composeTestRule.waitForIdle()
        // Both equal rows are drawn and each carries its own accessible row label.
        composeTestRule.onAllNodesWithContentDescription("Same Song").assertCountEquals(2)
    }

    // What: `differentRowsWithTheSameHashBothDrawInAGeneratedList` draws two different rows whose value hash is equal.
    // Why: generated rows must not vanish or crash when two different songs happen to hash alike.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('two different rows with the same hash both draw', () => { ... });
    // ```
    @Test
    fun differentRowsWithTheSameHashBothDrawInAGeneratedList() {
        // The generated state of the song list.
        val state = ListViewExampleState()
        // "Aa" and "BB" are different Strings with the same Java hash; all other fields match so only the title differs.
        val firstRow = S_SongRow(kind = 0, title = "Aa", supporting = "2:10", current = false, index = 1)
        val secondRow = S_SongRow(kind = 0, title = "BB", supporting = "2:10", current = false, index = 1)
        // Put the colliding pair into the model before drawing.
        state.songs.set(listOf(firstRow, secondRow))
        // Draw the generated window.
        composeTestRule.setContent {
            ListViewExample(state)
        }
        composeTestRule.waitForIdle()
        // Both different rows draw with their own labels.
        composeTestRule.onNodeWithContentDescription("Aa").assertExists()
        composeTestRule.onNodeWithContentDescription("BB").assertExists()
    }

    // What: `aMillionRowListViewDrawsFromACountWithNoSizedRowList` draws a million-row list from a number.
    // Why: a list of a million rows must stay one count in memory, not a million row objects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('million rows stay a count', () => { ... });
    // ```
    @Test
    fun aMillionRowListViewDrawsFromACountWithNoSizedRowList() {
        // The generated state of the million-row window.
        val state = MillionRowsState()
        // Draw the generated window.
        composeTestRule.setContent {
            MillionRows(state)
        }
        composeTestRule.waitForIdle()
        // The list drew from one count and only its visible rows exist.
        composeTestRule.onNodeWithText("Row 0").assertExists()
        composeTestRule.onNodeWithText("Row 1").assertExists()
        assertTrue(state.rows.contentHeight.value >= 1_000_000f)
    }
}

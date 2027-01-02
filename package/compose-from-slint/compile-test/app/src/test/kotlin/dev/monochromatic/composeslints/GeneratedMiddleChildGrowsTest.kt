// What: `GeneratedMiddleChildGrowsTest` checks a column whose middle row grows while the screen stays open.
// Why: a listener sees the last row move down when the row above it gets taller.
package dev.monochromatic.composeslints

// What: `MaterialTheme` gives the generated screen the theme it draws inside.
// Why: generated screens read Material defaults for colours and text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme

// What: `createComposeRule` and `onNodeWithTag` draw the screen and read a drawn row.
// Why: the check reads what a listener meets, the last row's drawn top edge.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag

// What: `assertEquals`, `Rule` and `Test` run the check under JUnit.
// Why: Robolectric draws the generated screen on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertEquals, Rule, Test } from '@junit';
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: the generated screen and its state class come from `middle_child_grows.slint`.
// Why: the test draws the exact Kotlin the generator wrote for that fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MiddleChildGrows, MiddleChildGrowsState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.MiddleChildGrows
import dev.monochromatic.composeslints.screens.MiddleChildGrowsState

/** Checks that the last row of a column moves down when its middle row grows after the first frame. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w300dp-h400dp-mdpi")
class GeneratedMiddleChildGrowsTest {
    /** Rule that hosts the generated screen in an empty Compose activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The last row stays under the middle row after the middle row grows. */
    @Test
    fun theLastRowMovesDownWhenTheMiddleRowGrows() {
        /** State of the generated screen. */
        val state = MiddleChildGrowsState()
        composeTestRule.setContent {
            MaterialTheme {
                MiddleChildGrows(state)
            }
        }
        composeTestRule.waitForIdle()
        /** Drawn bounds of the last row before the middle row grows. */
        val before = composeTestRule.onNodeWithTag("after", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertEquals("the last row starts under the 20 px rows", 40.0, before.top.toDouble(), 1.0)
        composeTestRule.runOnIdle {
            state.grown.set(true)
        }
        composeTestRule.waitForIdle()
        /** Drawn bounds of the last row after the middle row grows. */
        val after = composeTestRule.onNodeWithTag("after", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        assertEquals("the last row moves down by the middle row's growth", 100.0, after.top.toDouble(), 1.0)
    }
}

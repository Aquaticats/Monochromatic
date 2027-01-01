// What: `GeneratedFlickableParentHeightTest` checks a Flickable can draw its rows on the first frame when its height follows a parent that has no measured height yet.
// Why: the pane's init runs before Compose measures that parent, and a height read then is not a number, so rounding a scroll offset from it stopped the screen drawing.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the colours the generated window reads.
// Why: the generated window draws inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test` draws the generated window and finds the rows a listener hears.
// Why: the check reads what a listener meets on the first drawn frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
// What: `org.junit` runs the check under Robolectric.
// Why: Robolectric draws the generated Compose screen on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
// What: `dev.monochromatic.composeslints.screens` imports the generated window and its state.
// Why: the test draws the exact Kotlin the generator wrote from `flickable_parent_height.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FlickableParentHeight, FlickableParentHeightState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FlickableParentHeight
import dev.monochromatic.composeslints.screens.FlickableParentHeightState

// What: `class GeneratedFlickableParentHeightTest` holds the first-frame check for a Flickable sized by its parent.
// Why: the window must draw its scrolling rows without a rounding fault before that parent is measured.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class GeneratedFlickableParentHeightTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w200dp-h160dp-mdpi")
class GeneratedFlickableParentHeightTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the real Compose renderer composes and lays out the first frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `rowsDrawOnTheFirstFrame` draws the window once and checks the first scrolling row is on screen.
    // Why: before the fix the first frame failed while rounding a scroll offset computed from the unmeasured height.
    @Test
    fun rowsDrawOnTheFirstFrame() {
        // Never let the test clock rest on the screen, so a never-settling first frame cannot wait 60 seconds here;
        // the draw faults are already thrown while the first frame composes and lays out.
        rule.mainClock.autoAdvance = false
        // Draw the generated window with its first drawing state.
        rule.setContent {
            MaterialTheme {
                FlickableParentHeight(FlickableParentHeightState())
            }
        }
        // Advance the clock once so the first layout pass runs without waiting for the screen to come to rest.
        rule.mainClock.advanceTimeByFrame()
        // Wait for idle without advancing the clock, so a settling flickable cannot hold the first frame open.
        rule.mainClock.autoAdvance = true
        rule.waitForIdle()
        // The first invented row is drawn and speaks its label on that first frame.
        val firstRow = rule.onNodeWithContentDescription("First shelf row").fetchSemanticsNode().boundsInRoot
        assertTrue("first row height was ${firstRow.height}, expected more than zero", firstRow.height > 0f)
    }
}

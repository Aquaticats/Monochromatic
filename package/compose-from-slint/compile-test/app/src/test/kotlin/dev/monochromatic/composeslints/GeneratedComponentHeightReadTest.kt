// What: `GeneratedComponentHeightReadTest` checks a placed element can sit beside another component's written height.
// Why: a component instance's height was read from Compose's assigned size, which is NaN before its first measure, so
// a placed element that follows it crashed while rounding that NaN.
package dev.monochromatic.composeslints

// What: `androidx.compose.material3.MaterialTheme` supplies the colours the generated window reads.
// Why: the generated window draws inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.test` draws the generated window and reads a node's drawn bounds.
// Why: the check reads what a listener meets, the drawn place of the marker beside the tall row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `org.junit` runs the check under Robolectric.
// Why: Robolectric draws the generated Compose screen on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
// What: `dev.monochromatic.composeslints.screens` imports the generated window and its state.
// Why: the test draws the exact Kotlin the generator wrote from `component_height_read.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentHeightRead, ComponentHeightReadState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.ComponentHeightRead
import dev.monochromatic.composeslints.screens.ComponentHeightReadState

// What: `class GeneratedComponentHeightReadTest` holds the first-drawing check for a component height read.
// Why: the window must draw its marker beside the written height before any measure has assigned that height.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class GeneratedComponentHeightReadTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w300dp-h300dp-mdpi")
class GeneratedComponentHeightReadTest {
    // What: `rule` hosts the generated window in an empty Compose activity.
    // Why: the real Compose renderer lays out the first drawing and rounds the placed marker's coordinates.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `markerFollowsTheWrittenHeightOnFirstDrawing` draws the window once and reads the marker's left edge.
    // Why: before the fix the marker's x was NaN and rounding it threw; the written 64 px height keeps it finite.
    @Test
    fun markerFollowsTheWrittenHeightOnFirstDrawing() {
        // Draw the generated window with its first drawing state.
        rule.setContent {
            MaterialTheme {
                ComponentHeightRead(ComponentHeightReadState())
            }
        }
        // Wait for the first layout and draw pass to finish.
        rule.waitForIdle()
        // The marker's drawn bounds in the test window.
        val marker = rule.onNodeWithTag("height-marker", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The marker sits at the left edge equal to the tall row's written 64 px height, at mdpi.
        assertEquals("marker left edge", 64.0, marker.left.toDouble(), 0.5)
    }
}

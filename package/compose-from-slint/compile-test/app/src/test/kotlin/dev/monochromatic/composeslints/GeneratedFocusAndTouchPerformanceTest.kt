package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box` lets the test count one measure around the generated window.
// Why: a focus move or a touch press must not measure the generated window more than once.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.material3.MaterialTheme` supplies the Material defaults generated screens read.
// Why: the performance case draws the same themed generated windows as the functional tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.Composable` marks the small reader composables beside the screen.
// Why: a reader that reads one property shows whether an unrelated change recomposed it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
// What: `androidx.compose.ui.Modifier` carries the counting layout modifier.
// Why: the measure count comes from the same layout pass the generated window goes through.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.input.key.Key` names the keys the test presses.
// Why: Tab and Enter are real key events that move focus and activate a stop.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Key } from '@compose/ui/input/key';
// ```
import androidx.compose.ui.input.key.Key
// What: `androidx.compose.ui.layout.layout` wraps a node to count its measures.
// Why: an unchanged screen must be measured no more than once per user action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
// What: `androidx.compose.ui.test.*` drives keys, touch and gestures and hosts the Compose rule.
// Why: the counts follow from what a listener really does.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, down, onNodeWithTag, onRoot, performKeyInput, performTouchInput, pressKey, up } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.click
import androidx.compose.ui.test.down
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.up
// What: `dev.monochromatic.composeslints.screens.*` imports the generated windows and states.
// Why: the counts are taken on the exact Kotlin the generator wrote.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRow, FocusRowState, TouchEvents, TouchEventsState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.FocusRow
import dev.monochromatic.composeslints.screens.FocusRowState
import dev.monochromatic.composeslints.screens.TouchEvents
import dev.monochromatic.composeslints.screens.TouchEventsState
// What: JUnit and Robolectric run the Compose renderer on the host JVM.
// Why: the real renderer gives the composition and measure counts.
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

// What: `Modifier.countingLayout(measures)` counts every measure pass through the node it wraps.
// Why: one user action must not measure the generated window twice.
private fun Modifier.countingLayout(measures: IntArray): Modifier = this.layout { measurable, constraints ->
    // Count this measure pass.
    measures[0] += 1
    // Measure the child once and place it at the origin.
    val placeable = measurable.measure(constraints)
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

// What: `ChosenReader(state, onRead)` reads the chosen count in its own recomposition scope.
// Why: changing focus must not recompose a reader of an unrelated property.
@Composable
private fun ChosenReader(
    state: FocusRowState,
    onRead: () -> Unit,
) {
    // Count this composition.
    onRead()
    // Read the property so only a change to it invalidates this composable.
    state.chosenCount.value
}

// What: `ClicksReader(state, onRead)` reads the touch click count in its own recomposition scope.
// Why: a press that has not clicked yet must not recompose this reader.
@Composable
private fun ClicksReader(
    state: TouchEventsState,
    onRead: () -> Unit,
) {
    // Count this composition.
    onRead()
    // Read the property so only a click invalidates this composable.
    state.probeClicks.value
}

// What: `class GeneratedFocusAndTouchPerformanceTest` counts compositions and measures for one focus move and one touch press.
// Why: unchanged siblings and unrelated readers must stay still and the window must not be measured twice.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w400dp-h400dp-mdpi")
class GeneratedFocusAndTouchPerformanceTest {
    // What: `composeTestRule` hosts the generated screens.
    // Why: the rule draws them and drives the real key and touch input.
    @get:Rule
    val composeTestRule = createComposeRule()

    // What: `focusMoveAndActivationKeepUnchangedReadersStill` presses Tab and Return in the generated focus row.
    // Why: a focus move must not recompose or remeasure unrelated content, and activation composes only its reader.
    @Test
    fun focusMoveAndActivationKeepUnchangedReadersStill() {
        // The generated focus row state.
        val state = FocusRowState()
        // How many times the Content wrapper around the screen composed.
        var screenCompositions = 0
        // How many times the unrelated chosen-count reader composed.
        var chosenReads = 0
        // How many times the generated window was measured.
        val measures = intArrayOf(0)
        // Draw the generated window with its counting box and unrelated reader.
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.countingLayout(measures)) {
                    screenCompositions += 1
                    FocusRow(state)
                }
                ChosenReader(state) { chosenReads += 1 }
            }
        }
        composeTestRule.waitForIdle()
        // Clear the initial draw counts before the focus move.
        screenCompositions = 0
        chosenReads = 0
        measures[0] = 0
        // Move focus from Alpha to Beta with Tab.
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Tab)
        }
        composeTestRule.waitForIdle()
        println("PERF generated focus-move screenCompositions=$screenCompositions chosenReads=$chosenReads windowMeasures=${measures[0]}")
        // The unrelated chosen reader and the screen wrapper did not compose, and the window was not remeasured.
        assertEquals(0, chosenReads)
        assertEquals(0, screenCompositions)
        assertEquals(0, measures[0])
        // Focus Beta then activate it with Return, which changes chosen-count.
        composeTestRule.onNodeWithTag("beta-hit", useUnmergedTree = true).performTouchInput { click() }
        composeTestRule.waitForIdle()
        screenCompositions = 0
        chosenReads = 0
        measures[0] = 0
        composeTestRule.onRoot().performKeyInput {
            pressKey(Key.Enter)
        }
        composeTestRule.waitForIdle()
        println("PERF generated focus-activate screenCompositions=$screenCompositions chosenReads=$chosenReads windowMeasures=${measures[0]}")
        // Only the chosen-count reader composed for the activation, and the window was not remeasured.
        assertEquals(1, chosenReads)
        assertEquals(0, screenCompositions)
        assertEquals(0, measures[0])
    }

    // What: `touchPressKeepsUnchangedReadersStill` presses and releases one touch area.
    // Why: a press changes only its pressed state, and a click changes only the click count reader.
    @Test
    fun touchPressKeepsUnchangedReadersStill() {
        // The generated touch state.
        val state = TouchEventsState()
        // How many times the Content wrapper around the screen composed.
        var screenCompositions = 0
        // How many times the unrelated click-count reader composed.
        var clicksReads = 0
        // How many times the generated window was measured.
        val measures = intArrayOf(0)
        // Draw the generated window with its counting box and unrelated reader.
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.countingLayout(measures)) {
                    screenCompositions += 1
                    TouchEvents(state)
                }
                ClicksReader(state) { clicksReads += 1 }
            }
        }
        composeTestRule.waitForIdle()
        // Clear the initial draw counts before pressing.
        screenCompositions = 0
        clicksReads = 0
        measures[0] = 0
        // Press down on the probe without releasing yet.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performTouchInput {
            down(center)
        }
        composeTestRule.waitForIdle()
        println("PERF generated touch-press screenCompositions=$screenCompositions clicksReads=$clicksReads windowMeasures=${measures[0]}")
        // The unrelated click reader did not compose and the window was not measured again.
        assertEquals(0, clicksReads)
        assertEquals(0, screenCompositions)
        assertEquals(0, measures[0])
        // Release inside the probe: the click count changes and only its reader composes.
        composeTestRule.onNodeWithTag("probe-touch", useUnmergedTree = true).performTouchInput {
            up()
        }
        composeTestRule.waitForIdle()
        println("PERF generated touch-release screenCompositions=$screenCompositions clicksReads=$clicksReads windowMeasures=${measures[0]}")
        assertEquals(1, clicksReads)
        assertEquals(0, screenCompositions)
        assertEquals(0, measures[0])
    }
}

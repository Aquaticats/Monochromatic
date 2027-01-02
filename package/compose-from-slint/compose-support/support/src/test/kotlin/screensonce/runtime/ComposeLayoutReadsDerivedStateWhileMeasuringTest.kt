// What: checks with Compose alone that a layout reading a derived state keeps its old width after a child wrote a
// state while it measured.
// Why: Compose 1.13.1 forgets that reader, so the first case passes while the fault is there and fails once Compose
// mends it, when `readSizesThenMeasure` can go.
package screensonce.runtime

// What: `Layout` is Compose's custom measuring seam, `fillMaxSize` lets the child fill the cell and `testTag` names
// the measured layout.
// Why: the test needs a layout that reads a derived state while measuring a child that writes a state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { fillMaxSize, testTag } from '@compose/ui';
// import { Layout } from '@compose/ui/layout';
// ```
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.Layout
import androidx.compose.ui.platform.testTag
// What: `Composable` marks drawing code, `State` and `MutableState` are read-only and writable holders, and
// `derivedStateOf` and `mutableStateOf` make kept and plain values.
// Why: the layout reads one kept value and computing a second one notifies Compose of the child's write.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, State, MutableState, derivedStateOf, mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.mutableStateOf
// What: `assertWidthIsEqualTo`, `createComposeRule`, `onNodeWithTag` and `dp` check the drawn width in logical pixels.
// Why: the width is what a listener sees.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertWidthIsEqualTo, createComposeRule, onNodeWithTag } from '@compose/ui-test';
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.dp
// What: JUnit runs the cases and Robolectric gives them Android without a device.
// Why: a real measurement needs Compose's Android window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { test } from 'vitest';
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// Width of the words at first, in logical pixels.
private const val FIRST_WIDTH: Float = 40f

// Width of the longer words that come later.
private const val LATER_WIDTH: Float = 90f

// Height of the measured layout, in logical pixels.
private const val LAYOUT_HEIGHT: Float = 48f

// Checks a layout that reads a kept size while a child measures and writes a state.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w600dp-h400dp-mdpi")
class ComposeLayoutReadsDerivedStateWhileMeasuringTest {
    // Compose test rule that hosts the layout.
    @get:Rule
    val rule = createComposeRule()

    // What: draws the measured layout and returns the state that holds the words' width.
    // Why: each case changes that width after the first measurement and checks what the layout does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function showLayout(writeDuringMeasure: boolean): MutableState<number> { ... }
    // ```
    private fun showLayout(writeDuringMeasure: Boolean): MutableState<Float> {
        // Width the words ask for.
        val words = mutableStateOf(FIRST_WIDTH)
        // Count of child measurements that wrote a state.
        val written = mutableStateOf(0)
        // The kept size of the layout. It reads `written`, which never changes its answer.
        val kept = derivedStateOf { if (written.value >= 0) words.value else 0f }
        // A second kept value that reads `written`, so computing it after the write tells Compose about the write.
        val probe = derivedStateOf { written.value }
        // Draw the layout.
        rule.setContent {
            MeasuredLayout(kept = kept, probe = probe, written = written, writeDuringMeasure = writeDuringMeasure)
        }
        return words
    }

    // What: draws a layout that reads `kept` while measuring a child whose measuring writes `written` when asked, then
    // computes `probe` after that child is measured.
    // Why: computing `probe` is what tells Compose about the write while the layout is still being measured.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function MeasuredLayout(props: { kept: State<number>; probe: State<number>; written: MutableState<number>; writeDuringMeasure: boolean }) {
    //   return <Layout ...>...</Layout>;
    // }
    // ```
    @Composable
    private fun MeasuredLayout(
        kept: State<Float>,
        probe: State<Int>,
        written: MutableState<Int>,
        writeDuringMeasure: Boolean,
    ) {
        // Measure this layout at the width `kept` answers.
        Layout(
            content = {
                // A child whose measuring writes `written` when asked.
                Layout(content = {}, modifier = Modifier.fillMaxSize()) { _, constraints ->
                    if (writeDuringMeasure) {
                        written.value += 1
                    }
                    layout(constraints.maxWidth, constraints.maxHeight) {}
                }
            },
            modifier = Modifier.testTag("words"),
        ) { measurables, constraints ->
            val width = kept.value
            val placeables = measurables.map { it.measure(constraints) }
            check(probe.value >= 0)
            layout(width.dp.roundToPx(), LAYOUT_HEIGHT.dp.roundToPx()) {
                placeables.forEach { it.place(0, 0) }
            }
        }
    }

    // The layout keeps the width it measured first when a child wrote a state during that measurement.
    @Test
    fun aLayoutKeepsItsOldWidthWhenAChildWritesWhileItMeasures() {
        val words = showLayout(writeDuringMeasure = true)
        rule.onNodeWithTag("words").assertWidthIsEqualTo(FIRST_WIDTH.dp)
        rule.runOnIdle { words.value = LATER_WIDTH }
        // Check that the layout still has its first width, and explain the day it stops having it.
        try {
            rule.onNodeWithTag("words").assertWidthIsEqualTo(FIRST_WIDTH.dp)
        } catch (error: AssertionError) {
            throw AssertionError(
                "when this fails, Compose has mended it, and readSizesThenMeasure can go",
                error,
            )
        }
    }

    // The same layout gets the later width when no child writes while it measures.
    @Test
    fun aLayoutGetsItsLaterWidthWhenNothingIsWrittenWhileItMeasures() {
        val words = showLayout(writeDuringMeasure = false)
        rule.onNodeWithTag("words").assertWidthIsEqualTo(FIRST_WIDTH.dp)
        rule.runOnIdle { words.value = LATER_WIDTH }
        rule.onNodeWithTag("words").assertWidthIsEqualTo(LATER_WIDTH.dp)
    }
}

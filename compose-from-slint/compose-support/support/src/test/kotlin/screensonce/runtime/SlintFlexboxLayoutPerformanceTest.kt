// What: changes one number in a wrapping row of twelve flexbox cells and counts compositions, measures per cell and
// allocation bytes for one frame.
// Why: the support flexbox must measure each child at most once per frame and must not recompose the row when one
// cell's number changes.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills each test cell so it is a real drawn node.
// Why: the performance test draws a real row, not only the pure solver.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `fillMaxSize` draw content filling each solved cell.
// Why: the measured cell bounds are the layout's answer to the number change.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` provides the same defaults as the numeric test.
// Why: the performance row runs in the app's Material environment.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.mutableStateOf` holds the one number that changes.
// Why: reading it in the cell info during layout is what the test measures.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `androidx.compose.ui.Modifier` attaches the fill, tag, background and measure-counting layout.
// Why: each cell needs a real Compose node around its measured content.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` distinguishes the changed cell in the picture.
// Why: the changed cell is drawn red and the others blue.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.layout.layout` counts how many times each cell is measured.
// Why: the support must measure each child at most once per frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
// What: `androidx.compose.ui.platform.testTag` names the changed cell so its bounds are read back.
// Why: the test asserts the number change moved the cell and its neighbour.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test.junit4.v2.createComposeRule` and `onNodeWithTag` run and inspect the real Compose renderer.
// Why: the counts come from a rendered row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `androidx.compose.ui.unit.dp` sets the fixed test window and row height.
// Why: Slint logical pixels and mdpi dp are equal in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `com.sun.management.ThreadMXBean` reports bytes allocated by the test thread.
// Why: allocation count per frame is one of the numbers the brief asks to report.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ThreadMXBean } from 'com.sun.management';
// ```
import com.sun.management.ThreadMXBean
// What: `java.lang.management.ManagementFactory` gives the JVM's thread allocation bean.
// Why: the test measures allocations without a synthetic allocation counter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ManagementFactory } from 'node:management';
// ```
import java.lang.management.ManagementFactory
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: the counts come from the Compose renderer used on Android.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `countingLayout` wraps content in a layout modifier that increments one cell's measure counter and delegates.
// Why: every call is one measure of that child.
//
// In TS you'd write (pseudocode):
// ```ts
// function countingLayout(measures: number[], index: number): Modifier { return Modifier.layout((m, c) => { measures[index]++; ... }); }
// ```
private fun Modifier.countingLayout(
    measures: IntArray,
    index: Int,
): Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        measures[index] += 1
        val placeable = measurable.measure(constraints)
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    },
)

// What: `allocatedBytes()` reads the current thread's allocated byte count from the JVM bean.
// Why: the performance test reports the allocation cost of one changed number.
//
// In TS you'd write (pseudocode):
// ```ts
// function allocatedBytes(): number { return (ManagementFactory.getThreadMXBean() as ThreadMXBean).getThreadAllocatedBytes(Thread.currentThread().id); }
// ```
private fun allocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `SlintFlexboxLayoutPerformanceTest` changes one number in a twelve-cell wrapping row and reports the cost.
// Why: a listener sees the row update without the other cells being rebuilt or measured twice.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintFlexboxLayoutPerformanceTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintFlexboxLayoutPerformanceTest {
    // What: `rule` draws the twelve-cell row in a real Compose activity.
    // Why: the counts come from the renderer the app uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `changingOneNumberInTwelveCellsCountsCompositionsMeasuresAndAllocations` changes cell 0's width from 20
    // to 30 and counts compositions, measures and allocation bytes.
    // Why: the brief asks for these three numbers and one measure per child per frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one changed number costs', () => { ... });
    // ```
    @Test
    fun changingOneNumberInTwelveCellsCountsCompositionsMeasuresAndAllocations() {
        // The one number that changes: cell 0's width.
        val firstWidth = mutableStateOf(20f)
        // How many times each cell's content lambda ran.
        val compositions = IntArray(12)
        // How many times each cell's content was measured.
        val measures = IntArray(12)
        rule.setContent {
            MaterialTheme {
                Box(Modifier.requiredSize(120.dp, 80.dp)) {
                    SlintFlexboxLayout(
                        direction = FlexDirection.Row,
                        wrap = FlexWrap.Wrap,
                        alignment = BoxAlignment.Start,
                        crossAxisAlignment = CrossAxisAlignment.Start,
                        crossAxisLineAlignment = FlexLineAlignment.Start,
                        spacing = 0f,
                    ) {
                        for (index in 0 until 12) {
                            compositions[index] += 1
                            Cell(
                                infoH = { _ ->
                                    if (index == 0) {
                                        val width = firstWidth.value
                                        LayoutInfo(min = width, preferred = width, max = width)
                                    } else {
                                        LayoutInfo(min = 10f, preferred = 10f, max = 10f)
                                    }
                                },
                                infoV = { LayoutInfo(min = 10f, preferred = 10f, max = 10f) },
                            ) {
                                Box(
                                    Modifier
                                        .fillMaxSize()
                                        .background(if (index == 0) Color.Red else Color.Blue)
                                        .testTag("cell$index")
                                        .countingLayout(measures, index),
                                )
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        // Clear the initial draw's counts before the one change.
        compositions.fill(0)
        measures.fill(0)
        val allocatedBefore = allocatedBytes()
        firstWidth.value = 30f
        rule.waitForIdle()
        val allocatedAfter = allocatedBytes()
        val allocatedPerChange = allocatedAfter - allocatedBefore
        val composed = compositions.sum()
        val measured = measures.sum()
        println(
            "PERF flexbox-twelve-cells compositions=$composed measures=$measured allocationsBytes=$allocatedPerChange counts=${measures.contentToString()}",
        )
        if (measures.any { it > 1 }) {
            throw AssertionError("no child may be measured more than once; counts were ${measures.contentToString()}")
        }
        if (measures[0] != 1) {
            throw AssertionError("the changed cell must be measured once; counts were ${measures.contentToString()}")
        }
        val cell0 = rule.onNodeWithTag("cell0", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val cell1 = rule.onNodeWithTag("cell1", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        if (cell0.width != 30f) {
            throw AssertionError("cell0 width should be 30 after the change, was ${cell0.width}")
        }
        if (cell1.left != 30f) {
            throw AssertionError("cell1 should start at x 30 after cell0 grew, was ${cell1.left}")
        }
    }
}

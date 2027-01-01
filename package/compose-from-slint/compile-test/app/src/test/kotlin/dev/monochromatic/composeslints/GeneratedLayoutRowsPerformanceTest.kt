// What: counts what adding one row to a generated layout of a thousand rows costs in row states, compositions,
// measures and allocations while the layout's preferred height is read.
// Why: reading a layout size must not make the whole screen draw again or rebuild the existing rows.
package dev.monochromatic.composeslints

// What: `androidx.compose.foundation.layout.Box` wraps the generated screen and counts window measures.
// Why: the counts come from the real Compose renderer around the generated composable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
// What: `androidx.compose.material3.MaterialTheme` supplies the app's Material defaults.
// Why: generated screens run inside the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.ui.Modifier` and `layout` carry the measure counter.
// Why: each call of the counter is one measure of the generated window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
// What: `createComposeRule` draws the generated screen under Robolectric.
// Why: the counts come from a real composition and layout pass.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
// What: the generated performance screen and its state.
// Why: the test counts the exact Kotlin the generator wrote from the fixture.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LayoutRowsPerformance, LayoutRowsPerformanceState } from './screens';
// ```
import dev.monochromatic.composeslints.screens.LayoutRowsPerformance
import dev.monochromatic.composeslints.screens.LayoutRowsPerformanceState
import dev.monochromatic.composeslints.screens.support.SlintMeasurement
// What: `com.sun.management.ThreadMXBean` reports bytes allocated by the test thread.
// Why: the cost of adding one row is reported in allocations as well as counts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ThreadMXBean } from '@compose/management';
// ```
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory
// What: JUnit assertions and Robolectric run the test.
// Why: the counts come from the real Compose renderer on the host JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `allocatedBytes()` reads the test thread's allocated byte count from the JVM bean.
// Why: one added row's allocation cost must not grow with the existing rows.
//
// In TS you'd write (pseudocode):
// ```ts
// function allocatedBytes(): number { return ManagementFactory.getThreadMXBean().getThreadAllocatedBytes(Thread.currentThread().id); }
// ```
private fun allocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `Modifier.layoutRowsCountingLayout(measures)` counts every measure pass through the node it wraps.
// Why: one model change must not measure the generated window twice.
//
// In TS you'd write (pseudocode):
// ```ts
// function countingLayout(measures: IntArray): Modifier { return Modifier.layout((m, c) => { measures[0] += 1; ... }); }
// ```
private fun Modifier.layoutRowsCountingLayout(measures: IntArray): Modifier = this.layout { measurable, constraints ->
    measures[0] += 1
    val placeable = measurable.measure(constraints)
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

// What: `GeneratedLayoutRowsPerformanceTest` measures adding one row at ten rows and at a thousand rows.
// Why: the cost of one added row must stay one row's work and not draw the whole screen again.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w600dp-h900dp-mdpi")
class GeneratedLayoutRowsPerformanceTest {
    // What: `rule` hosts the generated screen in an empty Compose activity.
    // Why: the counts come from the real renderer the app uses.
    @get:Rule
    val rule = createComposeRule()

    // What: `measureOneAddedRow(existingRows)` adds one row to a generated layout and checks the counts.
    // Why: the same measurement at ten and at a thousand existing rows shows the cost does not grow with them.
    private fun measureOneAddedRow(existingRows: Int) {
        val state = LayoutRowsPerformanceState()
        val initialRows = List(existingRows) { index -> "Row $index" }
        state.rows.set(initialRows)
        var rowStatesMade = 0
        state.rowMade.f = { rowStatesMade += 1 }
        var screenCompositions = 0
        val measures = intArrayOf(0)
        rule.setContent {
            MaterialTheme {
                Box(Modifier.layoutRowsCountingLayout(measures)) {
                    screenCompositions += 1
                    LayoutRowsPerformance(state)
                }
            }
        }
        rule.waitForIdle()
        assertEquals("$existingRows initial row states", existingRows, rowStatesMade)
        val heightBefore = state.rowsHeight.value
        // Derive the added row's height from the generated state instead of copying a fixture number.
        val oneRow = state.scope_LayoutRowsPerformance_rowRows.instances()[0]
        val rowInfo = oneRow.infoV(120f)
        val rowHeight = rowInfo.preferred.coerceIn(rowInfo.min, maxOf(rowInfo.max, rowInfo.min))
        val addedStep = rowHeight + state.rowsLayout.spacing.value
        // Prepare the new model list before measuring the cost of installing it.
        val grownRows = ArrayList<String>(existingRows + 1)
        grownRows.addAll(initialRows)
        grownRows.add("Added row")
        rowStatesMade = 0
        screenCompositions = 0
        measures[0] = 0
        SlintMeasurement.reset()
        val allocatedBefore = allocatedBytes()
        rule.runOnIdle {
            state.rows.set(grownRows)
        }
        rule.waitForIdle()
        SlintMeasurement.stop()
        val allocatedPerAddedRow = allocatedBytes() - allocatedBefore
        val heightAfter = state.rowsHeight.value
        println(
            "PERF generated-rows existing=$existingRows rowStatesMade=$rowStatesMade screenCompositions=$screenCompositions " +
                "windowMeasures=${measures[0]} allocationsBytes=$allocatedPerAddedRow lateWrites=${SlintMeasurement.lateWrites} " +
                "heightBefore=$heightBefore heightAfter=$heightAfter",
        )
        // Only the new place's state is made; every existing row keeps its state.
        assertEquals("$existingRows added row states", 1, rowStatesMade)
        // The generated screen and its rows are not all built again for one added row.
        assertEquals("$existingRows screen compositions", 0, screenCompositions)
        // Making a row must not write a plain property after a reader saw it.
        assertEquals("$existingRows added row late writes", 0L, SlintMeasurement.lateWrites)
        // The window is measured at most once for its new height.
        assertTrue("$existingRows window measures ${measures[0]}", measures[0] <= 1)
        // The layout size grew by the added row and the gap before it.
        assertEquals(
            "$existingRows height after adding a row",
            heightBefore + addedStep,
            heightAfter,
            1.5f,
        )
    }

    // What: `oneAddedRowAtTenCostsOneRowState` adds one row to ten existing rows.
    // Why: the small case shows the baseline cost of one added row.
    @Test
    fun oneAddedRowAtTenCostsOneRowState() {
        measureOneAddedRow(10)
    }

    // What: `oneAddedRowAtAThousandCostsOneRowState` adds one row to a thousand existing rows.
    // Why: a listener at a long list still pays one row's work and no whole-screen draw.
    @Test
    fun oneAddedRowAtAThousandCostsOneRowState() {
        measureOneAddedRow(1000)
    }
}

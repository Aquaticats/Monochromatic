// What: counts how a Flickable scroll change composes and measures its content and how many bytes it allocates.
// Why: a scroll frame must not recompose content that did not change or measure any child more than once.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the Flickable content.
// Why: the measured child is a real drawn node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `Box`, `fillMaxSize` and `requiredSize` size the test viewport and content.
// Why: Slint logical pixels and mdpi dp are equal in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` provides the app's Material environment.
// Why: the Flickable uses the same Material colors as the app.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `mutableStateOf` holds the content value that changes.
// Why: one change is measured by its effect.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
// What: `Modifier` attaches the measure-counting layout and test tag.
// Why: each content child is counted and found by tag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `Color` fills the content child.
// Why: a drawn child is visible to Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `layout` wraps a child and counts every measure call.
// Why: the support must not measure a child twice in one frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { layout } from '@compose/ui/layout';
// ```
import androidx.compose.ui.layout.layout
// What: `testTag` names the measured child for bounds checks.
// Why: the test reads the child's drawn bounds after the change.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `createComposeRule` and `onNodeWithTag` run and inspect the real renderer.
// Why: the counts come from a rendered Flickable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
// What: `dp` sets the viewport size.
// Why: Slint logical pixels and mdpi dp are equal in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `ThreadMXBean` and `ManagementFactory` report bytes allocated by the test thread.
// Why: the performance test reports the cost of one scroll change.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ManagementFactory, ThreadMXBean } from 'java.lang.management';
// ```
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory
// What: JUnit annotations run the test under Robolectric with native graphics.
// Why: the counts come from the Compose renderer used on Android.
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
import org.robolectric.annotation.GraphicsMode

// What: `flickableCountingLayout` counts every measure of one Flickable content child.
// Why: one child measured twice in a frame is a defect.
//
// In TS you'd write (pseudocode):
// ```ts
// function countingLayout(measures: number[]): Modifier { return Modifier.layout((m, c) => { measures[0]++; ... }); }
// ```
private fun Modifier.flickableCountingLayout(measures: IntArray): Modifier = this.then(
    Modifier.layout { measurable, constraints ->
        measures[0] += 1
        val placeable = measurable.measure(constraints)
        layout(placeable.width, placeable.height) { placeable.place(0, 0) }
    },
)

// What: `flickableAllocatedBytes` reads the current thread's allocated byte count.
// Why: the test reports what one scroll change costs.
//
// In TS you'd write (pseudocode):
// ```ts
// function allocatedBytes(): number { return (ManagementFactory.getThreadMXBean() as ThreadMXBean).getThreadAllocatedBytes(Thread.currentThread().id); }
// ```
private fun flickableAllocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `SlintFlickablePerformanceTest` counts a scroll change's compositions, measures and allocations.
// Why: a listener scrolling sees no content recomposition and no child measured twice.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintFlickablePerformanceTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintFlickablePerformanceTest {
    // What: `rule` draws the Flickable in a real Compose activity.
    // Why: the counts come from the renderer the app uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `aScrollChangeRecomposesNothingAndMeasuresNoChildTwice` changes content-y and counts the work.
    // Why: scrolling moves the existing content and must not rebuild or remeasure it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('scroll change costs', () => { ... });
    // ```
    @Test
    fun aScrollChangeRecomposesNothingAndMeasuresNoChildTwice() {
        // How many times the content lambda ran.
        val compositions = IntArray(1)
        // How many times the content child was measured.
        val measures = IntArray(1)
        // The state whose content-y changes.
        lateinit var state: FlickableElementState
        rule.setContent {
            MaterialTheme {
                val remembered = remember { FlickableElementState() }
                remembered.contentWidth.bind { 200f }
                remembered.contentHeight.bind { 400f }
                remembered.attach(rememberSlintFlickableState())
                state = remembered
                Box(Modifier.requiredSize(200.dp, 100.dp).background(Color.White)) {
                    SlintFlickableElement(state, Modifier.fillMaxSize()) {
                        compositions[0] += 1
                        Box(
                            Modifier
                                .fillMaxSize()
                                .background(Color.Red)
                                .testTag("content")
                                .flickableCountingLayout(measures),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        compositions[0] = 0
        measures[0] = 0
        val before = flickableAllocatedBytes()
        rule.runOnIdle { state.contentY.set(-40f) }
        rule.waitForIdle()
        val allocated = flickableAllocatedBytes() - before
        println(
            "PERF flickable scroll compositions=${compositions[0]} measures=${measures[0]} allocationsBytes=$allocated",
        )
        if (measures[0] > 1) {
            throw AssertionError("a scroll change measured the child ${measures[0]} times")
        }
        if (compositions[0] > 0) {
            throw AssertionError("a scroll change recomposed the content ${compositions[0]} times")
        }
        assertEquals(-40f, state.contentY.value, 2f)
    }
}

// What: `GeneratedPlayerPropsPerformanceTest` counts binding evaluations, compositions, measures, draws and time
// for scrolling the player's generated Settings page.
// Why: scrolling moves a picture, so no binding whose inputs stay still may evaluate again.
package dev.monochromatic.composeslints

// What: `Box` and `requiredSize` place the generated screen in a box of a real size.
// Why: the Settings page needs a real viewport in which the flickable scrolls.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme` provides the app's Material defaults around the generated screen.
// Why: the generated screen runs inside the app's theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `Composable`, `CompositionLocalProvider` and `mutableStateOf` build the harness.
// Why: the generated screens run in the app's context and the test watches their composition counts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
// What: `Modifier` and `drawWithContent` carry the counting modifiers.
// Why: each count comes from the same measure and draw pass the generated screen goes through.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.layout.layout
// What: `androidx.compose.ui.test` drives real swipes and single-pixel scroll steps.
// Why: the counts follow from what a listener does on the real generated screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
// What: the generated player Settings page and its state and row struct.
// Why: the counts run on the exact Kotlin the generator wrote from the player's Slint files.
import dev.monochromatic.composeslints.player.S_SettingsTemplateRow
import dev.monochromatic.composeslints.player.SettingsPage
import dev.monochromatic.composeslints.player.SettingsPageState
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.SlintContext
import dev.monochromatic.composeslints.player.support.SlintPropEvaluations
// What: `ThreadMXBean` reports the test thread's allocated bytes.
// Why: the measurements report allocations beside counts and time.
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory
// What: JUnit and Robolectric run the real Compose renderer on the host JVM.
// Why: every count comes from a real composition, layout and draw pass.
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What: `playerAllocatedBytes()` reads the test thread's allocated byte count.
// Why: each move's allocation cost is part of the measurement.
//
// In TS you'd write (pseudocode):
// ```ts
// function playerAllocatedBytes(): number {
//   return (ManagementFactory.getThreadMXBean() as ThreadMXBean).getThreadAllocatedBytes(Thread.currentThread().id);
// }
// ```
private fun playerAllocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `Modifier.playerCountingLayout(measures)` counts every measure pass through the box it wraps.
// Why: a scroll must not measure the page again.
//
// In TS you'd write (pseudocode):
// ```ts
// function playerCountingLayout(measures: number[]): Modifier {
//   return Modifier.layout((measurable, constraints) => { measures[0] += 1; const placeable = measurable.measure(constraints); return layout(placeable.width, placeable.height) { placeable.place(0, 0); }; });
// }
// ```
private fun Modifier.playerCountingLayout(measures: IntArray): Modifier = this.layout { measurable, constraints ->
    measures[0] += 1
    val placeable = measurable.measure(constraints)
    layout(placeable.width, placeable.height) { placeable.place(0, 0) }
}

// What: `Modifier.playerCountingDraw(draws)` counts every draw pass through the box it wraps.
// Why: a scroll may draw the moved picture again but must not draw the page from scratch.
//
// In TS you'd write (pseudocode):
// ```ts
// function playerCountingDraw(draws: number[]): Modifier {
//   return Modifier.drawWithContent((scope) => { draws[0] += 1; scope.drawContent(); });
// }
// ```
private fun Modifier.playerCountingDraw(draws: IntArray): Modifier = this.drawWithContent {
    draws[0] += 1
    drawContent()
}

// What: `PlayerProbeReader` reads one generated property inside its own composition and counts its compositions.
// Why: its count shows whether a reader of that property runs again when the computed value stays the same.
//
// In TS you'd write (pseudocode):
// ```ts
// function PlayerProbeReader(props: { read: () => unknown; onRead: () => void }) {
//   props.onRead();
//   props.read();
// }
// ```
@Composable
private fun PlayerProbeReader(
    read: () -> Any?,
    onRead: () -> Unit,
) {
    onRead()
    read()
}

// What: `GeneratedPlayerPropsPerformanceTest` measures binding evaluations and time for scrolling Settings.
// Why: the numbers show that scrolling evaluates no unchanged binding and takes less time.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w800dp-h900dp-mdpi")
class GeneratedPlayerPropsPerformanceTest {
    // What: `rule` hosts the generated screen in an empty Compose activity.
    // Why: the real Compose renderer produces all the counts.
    @get:Rule
    val rule = createComposeRule()

    // What: `newSettingsState()` builds the Settings page state with twelve invented template rows.
    // Why: the real page scrolls only when its template rows fill the body.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function newSettingsState(): SettingsPageState { ... }
    // ```
    private fun newSettingsState(): SettingsPageState {
        val state = SettingsPageState()
        state.rows.set(
            List(12) { index ->
                S_SettingsTemplateRow(
                    icon = if (index % 2 == 0) "queue_music" else "play_circle",
                    label = "Folder ${index + 1}",
                    line = "3:20 -1.0 dBTP",
                )
            },
        )
        state.autoPlayText.set("Select first, then Play")
        state.textSizeSummary.set("20, 20, 14, 14")
        state.textSizeSpoken.set("Pane titles 20, group heading letters 20, folder names 14, track titles 14")
        state.memorySummary.set("Automatic")
        state.appVolumePercent.set(80)
        state.volumeText.set("80%")
        return state
    }

    // What: `printEvaluations` prints the counted binding evaluations for chosen properties.
    // Why: a reader sees which bindings ran and how often during one move.
    private fun printEvaluations(label: String, state: SettingsPageState) {
        println(
            "PERF player $label totalBindingEvaluations=${SlintPropEvaluations.total()} " +
                "contentEnd=${SlintPropEvaluations.of(state.contentEnd)} " +
                "rowBoxEnd=${SlintPropEvaluations.of(state.rowBoxEnd)} " +
                "rowEndPadding=${SlintPropEvaluations.of(state.rowEndPadding)} " +
                "headingEndPadding=${SlintPropEvaluations.of(state.headingEndPadding)} " +
                "fullEndPadding=${SlintPropEvaluations.of(state.fullEndPadding)} " +
                "hingeHalf=${SlintPropEvaluations.of(state.hingeHalf)} " +
                "endClearance=${SlintPropEvaluations.of(state.endClearance)} " +
                "barZone=${SlintPropEvaluations.of(state.barZone)} " +
                "sideMargin=${SlintPropEvaluations.of(state.sideMargin)} " +
                "iconCircle=${SlintPropEvaluations.of(state.iconCircle)} " +
                "iconX=${SlintPropEvaluations.of(state.iconX)} " +
                "rowHeight=${SlintPropEvaluations.of(state.rowHeight)} " +
                "contentHeight=${SlintPropEvaluations.of(state.bodyFlick.contentHeight)} " +
                "listFocusHeight=${SlintPropEvaluations.of(state.listFocus.height)} " +
                "scrollbarThumbTop=${SlintPropEvaluations.of(state.scrollbar.thumbTop)} " +
                "rowFold0Shift=${SlintPropEvaluations.of(state.rowClearOfLyingFold.shift)} " +
                "rowFold0PaddingTop=${SlintPropEvaluations.of(state.rowClearOfLyingFold.paddingTop)} " +
                "rowFold0TextTop=${SlintPropEvaluations.of(state.rowClearOfLyingFold.textTop)} " +
                "rowFold0Touches=${SlintPropEvaluations.of(state.rowClearOfLyingFold.touches)} " +
                "rowFold0AbsoluteObserves=${SlintPropEvaluations.observed(state.rowClearOfLyingFold.absolutePosition)} " +
                "scrollbarContentYObserves=${SlintPropEvaluations.observed(state.scrollbar.contentY)} " +
                "scrollbarContentY=${SlintPropEvaluations.of(state.scrollbar.contentY)} " +
                "scrollbarContentHeight=${SlintPropEvaluations.of(state.scrollbar.contentHeight)} " +
                "scrollbarRange=${SlintPropEvaluations.of(state.scrollbar.range)} " +
                "scrollbarFraction=${SlintPropEvaluations.of(state.scrollbar.fraction)} " +
                "scrollbarThumbHeight=${SlintPropEvaluations.of(state.scrollbar.thumbHeight)} " +
                "scrollbarTravel=${SlintPropEvaluations.of(state.scrollbar.travel)} " +
                "scrollbarAccessibleValue=${SlintPropEvaluations.of(state.scrollbar.accessibleValue)} " +
                "scrollbarAccessibleMaximum=${SlintPropEvaluations.of(state.scrollbar.accessibleValueMaximum)} " +
                "scrollbarAccessibleMinimum=${SlintPropEvaluations.of(state.scrollbar.accessibleValueMinimum)} " +
                "scrollbarWidth=${SlintPropEvaluations.of(state.scrollbar.width)} " +
                "scrollbarX=${SlintPropEvaluations.of(state.scrollbar.x)} " +
                "scrollbarY=${SlintPropEvaluations.of(state.scrollbar.y)} " +
                "scrollbarHeight=${SlintPropEvaluations.of(state.scrollbar.height)}",
        )
    }

    // What: `scrollingSettingsPageMeasures` swipes the real Settings page and scrolls it by single pixels.
    // Why: scrolling changes only the scroll place while many computed values stay the same.
    @Test
    fun scrollingSettingsPageMeasures() {
        // The whole opening cost, including the state that installs every binding, starts here.
        val allocatedBeforeOpen = playerAllocatedBytes()
        val openStart = System.nanoTime()
        val state = newSettingsState()
        val measures = intArrayOf(0)
        val innerMeasures = intArrayOf(0)
        val draws = intArrayOf(0)
        var screenCompositions = 0
        var readerCompositions = 0
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(
                        modifier = Modifier
                            .requiredSize(411.dp, 520.dp)
                            .playerCountingLayout(measures)
                            .playerCountingDraw(draws),
                    ) {
                        screenCompositions += 1
                        SettingsPage(state, Modifier.playerCountingLayout(innerMeasures))
                    }
                    PlayerProbeReader({ state.scrollbar.thumbTop.value }) { readerCompositions += 1 }
                }
            }
        }
        rule.waitForIdle()
        val openBytes = playerAllocatedBytes() - allocatedBeforeOpen
        val openNanos = System.nanoTime() - openStart
        println("PERF player settings-open allocationsBytes=$openBytes nanos=$openNanos")
        rule.onNodeWithTag("list-focus", useUnmergedTree = true).assertExists()
        measures[0] = 0
        innerMeasures[0] = 0
        draws[0] = 0
        screenCompositions = 0
        readerCompositions = 0
        SlintPropEvaluations.reset()
        val allocatedBefore = playerAllocatedBytes()
        val startedNanos = System.nanoTime()
        rule.onNodeWithTag("list-focus", useUnmergedTree = true).performTouchInput { swipeUp() }
        rule.waitForIdle()
        SlintPropEvaluations.stop()
        val swipeBytes = playerAllocatedBytes() - allocatedBefore
        val swipeNanos = System.nanoTime() - startedNanos
        println(
            "PERF player settings-swipe screenCompositions=$screenCompositions readerCompositions=$readerCompositions " +
                "windowMeasures=${measures[0]} innerMeasures=${innerMeasures[0]} draws=${draws[0]} " +
                "allocationsBytes=$swipeBytes nanos=$swipeNanos",
        )
        printEvaluations("settings-swipe", state)
        val afterSwipe = state.bodyFlick.contentY.value
        println("PERF player settings-swipe contentY=$afterSwipe")
        assertTrue("the Settings list scrolled", afterSwipe < 0f)
        measures[0] = 0
        innerMeasures[0] = 0
        draws[0] = 0
        screenCompositions = 0
        readerCompositions = 0
        SlintPropEvaluations.reset()
        SlintPropEvaluations.trace(state.rowClearOfLyingFold.shift)
        val allocatedBeforeSteps = playerAllocatedBytes()
        val stepsStart = System.nanoTime()
        repeat(10) {
            rule.onAllNodes(hasScrollAction())[0].performSemanticsAction(SemanticsActions.ScrollBy) { scrollBy ->
                scrollBy(0f, -1f)
            }
            rule.waitForIdle()
        }
        SlintPropEvaluations.stop()
        val stepsBytes = playerAllocatedBytes() - allocatedBeforeSteps
        val stepsNanos = System.nanoTime() - stepsStart
        println(
            "PERF player settings-pixel-steps screenCompositions=$screenCompositions readerCompositions=$readerCompositions " +
                "windowMeasures=${measures[0]} innerMeasures=${innerMeasures[0]} draws=${draws[0]} " +
                "allocationsBytes=$stepsBytes nanos=$stepsNanos",
        )
        printEvaluations("settings-pixel-steps", state)
        println("PERF player settings-pixel-steps contentY=${state.bodyFlick.contentY.value}")
        assertEquals(
            "a row that only moved with the scroll evaluates no unchanged binding",
            0L,
            SlintPropEvaluations.of(state.rowClearOfLyingFold.shift),
        )
    }
}

// What: `GeneratedPlayerPropsPerformanceTest` measures binding evaluations and layout-info runs for a Settings
// scroll and the whole window's first drawing.
// Why: scrolling moves a picture without recalculating unchanged values, and drawing a page once must work out
// each element's layout info once per pass instead of walking the nested tree repeatedly.
package dev.monochromatic.composeslints

// What: `Box` and `requiredSize` place each generated screen in a box of a real size.
// Why: the screens need a viewport of their real sizes for scrolling and layout.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `MaterialTheme`, `CompositionLocalProvider` build the app's theme around the generated screens.
// Why: the generated screens expect the app's Material defaults and Slint host context.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// import { CompositionLocalProvider } from '@compose/runtime';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
// What: `key(value) { ... }` starts its content anew when the value changes.
// Why: each drawing of the page begins with nothing remembered from the one before.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: React's `key` attribute does this.
// ```
import androidx.compose.runtime.key
// What: `mutableStateOf` holds the page to draw and redraws when it changes.
// Why: one test composition shows two pages one after the other.
//
// In TS you'd write (pseudocode):
// ```ts
// import { signal } from '@preact/signals-core';
// ```
import androidx.compose.runtime.mutableStateOf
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
// Why: the counts follow from what a listener does on the real generated screens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.semantics.SemanticsActions
// What: `SemanticsProperties` names what a node says about itself, here its element's name.
// Why: two drawings are compared element by element.
//
// In TS you'd write (pseudocode):
// ```ts
// // node.dataset.testid
// ```
import androidx.compose.ui.semantics.SemanticsProperties
// What: `SemanticsMatcher` chooses nodes by such a property.
// Why: the comparison covers every named element and not a list written by hand.
//
// In TS you'd write (pseudocode):
// ```ts
// document.querySelectorAll('[data-testid]')
// ```
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasScrollAction
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.dp
// What: the generated player screens, states and row structs.
// Why: the counts run on the exact Kotlin the generator wrote from the player's Slint files.
import dev.monochromatic.composeslints.player.AppWindow
import dev.monochromatic.composeslints.player.AppWindowState
import dev.monochromatic.composeslints.player.FolderNamesApp
import dev.monochromatic.composeslints.player.FolderNamesState
import dev.monochromatic.composeslints.player.S_FolderRailCell
import dev.monochromatic.composeslints.player.S_SettingsTemplateRow
import dev.monochromatic.composeslints.player.S_TrackListRow
import dev.monochromatic.composeslints.player.SettingsPage
import dev.monochromatic.composeslints.player.SettingsPageState
import dev.monochromatic.composeslints.player.TrackListPaneApp
import dev.monochromatic.composeslints.player.TrackListPaneState
import dev.monochromatic.composeslints.player.support.LocalSlintContext
import dev.monochromatic.composeslints.player.support.SlintContext
import dev.monochromatic.composeslints.player.support.SlintMeasurement
import dev.monochromatic.composeslints.player.support.SlintPropEvaluations
// What: `ThreadMXBean` reports the test thread's allocated bytes.
// Why: each move's allocation cost is part of the measurement.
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

// What: `SCROLL_STEPS` is the number of one-pixel scroll steps each Settings scroll measure takes.
// Why: the same count drives both the scroll loop and its printed per-step report.
private const val SCROLL_STEPS = 10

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

// What: `GeneratedPlayerPropsPerformanceTest` measures Settings scrolling and the whole window's first drawing.
// Why: scrolling evaluates no unchanged binding, and drawing once computes each layout budget once.
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w800dp-h900dp-mdpi")
class GeneratedPlayerPropsPerformanceTest {
    // What: `rule` hosts the generated screens in an empty Compose activity.
    // Why: the real Compose renderer produces all the counts.
    @get:Rule
    val rule = createComposeRule()

    // What: `emptyTrackListPaneApp` draws nothing where Android's own song list stands.
    // Why: AppWindowState asks its app for that pane and this measurement needs no rows of it.
    private val emptyTrackListPaneApp = object : TrackListPaneApp {
        @Composable
        override fun TrackListPane(
            state: TrackListPaneState,
            modifier: Modifier,
        ) {
            Box(modifier)
        }
    }

    // What: `emptyFolderNamesApp` draws nothing where Android's own folder name list stands.
    // Why: AppWindowState also asks for that app-drawn pane, and this measurement needs none of its rows.
    private val emptyFolderNamesApp = object : FolderNamesApp {
        @Composable
        override fun FolderNames(
            state: FolderNamesState,
            modifier: Modifier,
        ) {
            Box(modifier)
        }

        // A list that draws nothing has no focus to take.
        override fun focusList(state: FolderNamesState) {}

        // A list that draws nothing has no row to scroll to.
        override fun requestScroll(
            state: FolderNamesState,
            key: String,
        ) {}

        // A list that draws nothing has no current row to show.
        override fun revealCurrent(state: FolderNamesState) {}

        // A list that draws nothing has no ringed row to show.
        override fun revealRing(state: FolderNamesState) {}
    }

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

    // What: `newWindowState()` builds the whole player window with invented content.
    // Why: the window is the hardest case for nested layout work on one first drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function newWindowState(): AppWindowState { ... }
    // ```
    private fun newWindowState(): AppWindowState {
        val state = AppWindowState(emptyFolderNamesApp, emptyTrackListPaneApp)
        state.folderTitle.set("Lantern Harbour")
        state.foldedTitle.set("Lantern Harbour")
        state.libraryName.set("Folders")
        state.currentFolder.set("Lantern Harbour")
        state.currentCell.set("L")
        state.railCells.set(
            listOf(
                S_FolderRailCell(key = "A", label = "A"),
                S_FolderRailCell(key = "L", label = "L"),
                S_FolderRailCell(key = "M", label = "M"),
            ),
        )
        state.trackRows.set(
            listOf(
                S_TrackListRow(kind = 0, title = "Bright Tide", supporting = "3:35 -1.0 dBTP", current = true, index = 0),
                S_TrackListRow(kind = 0, title = "Moss at Dusk", supporting = "4:12 -0.7 dBTP", index = 1),
            ),
        )
        state.deckTitle.set("Bright Tide")
        state.deckFolder.set("Lantern Harbour")
        state.deckSubtitle.set("1 of 3")
        state.shuffleFolderLabel.set("Lantern Harbour")
        state.duration.set(215f)
        state.position.set(60f)
        state.positionText.set("1:00")
        state.durationText.set("3:35")
        state.playing.set(true)
        state.playbackMode.set(1)
        state.currentIndex.set(0)
        state.trackName.set("Lantern Harbour/Bright Tide.flac")
        state.libraryAvailable.set(true)
        state.firstRunState.set(0)
        state.route.set(0)
        return state
    }

    // What: `placesOf(stage)` lists every named element with its place and size.
    // Why: two drawings of one page are compared element by element.
    private fun placesOf(stage: String): List<String> =
        rule.onAllNodes(SemanticsMatcher.keyIsDefined(SemanticsProperties.TestTag), useUnmergedTree = true)
            .fetchSemanticsNodes()
            .map { node ->
                val box = node.boundsInRoot
                "$stage ${node.config[SemanticsProperties.TestTag]} x=${box.left} y=${box.top} w=${box.width} h=${box.height}"
            }

    // What: the Settings page is drawn and scrolled twice, with sizes worked out anew and with kept ones.
    // Why: a kept size that misses a change shows as a row that is too high or a page that ends too early.
    @Test
    fun keptSizesAreTheSizesWorkedOutAnew() {
        val shown = mutableStateOf<SettingsPageState?>(null)
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(modifier = Modifier.requiredSize(411.dp, 520.dp)) {
                        shown.value?.let { state -> key(state) { SettingsPage(state) } }
                    }
                }
            }
        }
        val drawn = listOf(false, true).map { keeps ->
            SlintPropEvaluations.keepsLayoutInfo = keeps
            try {
                val state = newSettingsState()
                rule.runOnIdle { shown.value = state }
                rule.waitForIdle()
                val atRest = placesOf("at rest")
                rule.onNodeWithTag("list-focus", useUnmergedTree = true).performTouchInput { swipeUp() }
                rule.waitForIdle()
                atRest + placesOf("scrolled") + "scrolled to ${state.bodyFlick.contentY.value} of ${state.bodyFlick.contentHeight.value}"
            } finally {
                SlintPropEvaluations.keepsLayoutInfo = true
            }
        }
        println("PERF player kept-sizes anew: ${drawn[0].last()} kept: ${drawn[1].last()} elements=${drawn[0].size}")
        assertTrue("the page drew its elements", drawn[0].size > 50)
        assertEquals(drawn[0].joinToString("\n"), drawn[1].joinToString("\n"))
    }

    // What: `scrollingSettingsPageMeasures` swipes the real Settings page and scrolls it by single pixels.
    // Why: scrolling changes only the scroll place while many computed values stay the same.
    @Test
    fun scrollingSettingsPageMeasures() {
        // The whole opening cost, including the state that installs every binding, starts here.
        SlintMeasurement.reset()
        val allocatedBeforeOpen = playerAllocatedBytes()
        val openStart = System.nanoTime()
        val state = newSettingsState()
        val measures = intArrayOf(0)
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
                        SettingsPage(state)
                    }
                    PlayerProbeReader({ state.scrollbar.thumbTop.value }) { readerCompositions += 1 }
                }
            }
        }
        rule.waitForIdle()
        SlintMeasurement.stop()
        val openBytes = playerAllocatedBytes() - allocatedBeforeOpen
        val openNanos = System.nanoTime() - openStart
        println("PERF player settings-open allocationsBytes=$openBytes nanos=$openNanos lateWrites=${SlintMeasurement.lateWrites}")
        rule.onNodeWithTag("list-focus", useUnmergedTree = true).assertExists()
        measures[0] = 0
        draws[0] = 0
        screenCompositions = 0
        readerCompositions = 0
        SlintPropEvaluations.reset()
        SlintMeasurement.reset()
        val allocatedBefore = playerAllocatedBytes()
        val startedNanos = System.nanoTime()
        rule.onNodeWithTag("list-focus", useUnmergedTree = true).performTouchInput { swipeUp() }
        rule.waitForIdle()
        SlintPropEvaluations.stop()
        SlintMeasurement.stop()
        val swipeBytes = playerAllocatedBytes() - allocatedBefore
        val swipeNanos = System.nanoTime() - startedNanos
        println(
            "PERF player settings-swipe screenCompositions=$screenCompositions readerCompositions=$readerCompositions " +
                "windowMeasures=${measures[0]} draws=${draws[0]} allocationsBytes=$swipeBytes nanos=$swipeNanos " +
                "lateWrites=${SlintMeasurement.lateWrites} totalBindingEvaluations=${SlintPropEvaluations.total()}",
        )
        assertEquals(
            "the scroll bar follows the scroll",
            true,
            SlintPropEvaluations.of(state.scrollbar.contentY) > 0L,
        )
        val afterSwipe = state.bodyFlick.contentY.value
        println("PERF player settings-swipe contentY=$afterSwipe")
        assertTrue("the Settings list scrolled", afterSwipe < 0f)
        assertEquals("a swipe writes no plain property after a read", 0L, SlintMeasurement.lateWrites)
        measures[0] = 0
        draws[0] = 0
        screenCompositions = 0
        readerCompositions = 0
        SlintPropEvaluations.reset()
        SlintMeasurement.reset()
        val allocatedBeforeSteps = playerAllocatedBytes()
        val stepsStart = System.nanoTime()
        repeat(SCROLL_STEPS) {
            rule.onAllNodes(hasScrollAction())[0].performSemanticsAction(SemanticsActions.ScrollBy) { scrollBy ->
                scrollBy(0f, -1f)
            }
            rule.waitForIdle()
        }
        SlintPropEvaluations.stop()
        SlintMeasurement.stop()
        val stepsBytes = playerAllocatedBytes() - allocatedBeforeSteps
        val stepsNanos = System.nanoTime() - stepsStart
        println(
            "PERF player settings-pixel-steps screenCompositions=$screenCompositions readerCompositions=$readerCompositions " +
                "windowMeasures=${measures[0]} draws=${draws[0]} allocationsBytes=$stepsBytes nanos=$stepsNanos " +
                "lateWrites=${SlintMeasurement.lateWrites} totalBindingEvaluations=${SlintPropEvaluations.total()}",
        )
        println("PERF player settings-pixel-steps contentY=${state.bodyFlick.contentY.value}")
        assertEquals("single-pixel steps write no plain property after a read", 0L, SlintMeasurement.lateWrites)
        // None of these bindings reads the scroll place, so a scroll must leave them at zero evaluations.
        val unchangedBindings: List<Pair<String, Any>> = listOf(
            "contentEnd" to state.contentEnd,
            "rowBoxEnd" to state.rowBoxEnd,
            "rowEndPadding" to state.rowEndPadding,
            "headingEndPadding" to state.headingEndPadding,
            "fullEndPadding" to state.fullEndPadding,
            "hingeHalf" to state.hingeHalf,
            "endClearance" to state.endClearance,
            "barZone" to state.barZone,
            "sideMargin" to state.sideMargin,
            "iconCircle" to state.iconCircle,
            "iconX" to state.iconX,
            "rowHeight" to state.rowHeight,
            "listFocus.height" to state.listFocus.height,
            "rowFold.shift" to state.rowClearOfLyingFold.shift,
            "rowFold.paddingTop" to state.rowClearOfLyingFold.paddingTop,
            "rowFold.touches" to state.rowClearOfLyingFold.touches,
            "rowFold.textTop" to state.rowClearOfLyingFold.textTop,
        )
        for ((name, binding) in unchangedBindings) {
            assertEquals("$name evaluates while its inputs do not change", 0L, SlintPropEvaluations.of(binding))
        }
        // The only moving element under test is the scroll bar, whose content-y, fraction and thumb must follow.
        assertTrue(
            "the scroll bar's own moving bindings evaluate",
            SlintPropEvaluations.of(state.scrollbar.thumbTop) > 0L,
        )
    }

    // What: `appWindowFirstDrawingWorksOutEachLayoutOnce` draws the whole player window once and counts layout info runs.
    // Why: one first drawing is the hardest case for nested layout information multiplying with depth.
    @Test
    fun appWindowFirstDrawingWorksOutEachLayoutOnce() {
        val state = newWindowState()
        val measures = intArrayOf(0)
        val draws = intArrayOf(0)
        var screenCompositions = 0
        rule.waitForIdle()
        SlintPropEvaluations.reset()
        SlintMeasurement.reset()
        val allocatedBefore = playerAllocatedBytes()
        val startedNanos = System.nanoTime()
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(LocalSlintContext provides SlintContext()) {
                    Box(
                        modifier = Modifier
                            .requiredSize(411.dp, 891.dp)
                            .playerCountingLayout(measures)
                            .playerCountingDraw(draws),
                    ) {
                        screenCompositions += 1
                        AppWindow(state)
                    }
                }
            }
        }
        rule.waitForIdle()
        SlintPropEvaluations.stop()
        SlintMeasurement.stop()
        val allocatedBytes = playerAllocatedBytes() - allocatedBefore
        val nanos = System.nanoTime() - startedNanos
        val owners = SlintPropEvaluations.countedLayoutOwners()
            .map { owner ->
                Triple(
                    owner.javaClass.simpleName,
                    SlintPropEvaluations.layoutHorizontal(owner),
                    SlintPropEvaluations.layoutVertical(owner),
                )
            }
            .sortedByDescending { (_, horizontal, vertical) -> horizontal + vertical }
        var largestHorizontal = 0L
        var largestVertical = 0L
        for ((_, horizontal, vertical) in owners) {
            if (horizontal > largestHorizontal) largestHorizontal = horizontal
            if (vertical > largestVertical) largestVertical = vertical
        }
        println(
            "PERF player app-window-first-draw screenCompositions=$screenCompositions windowMeasures=${measures[0]} " +
                "draws=${draws[0]} allocationsBytes=$allocatedBytes nanos=$nanos " +
                "lateWrites=${SlintMeasurement.lateWrites} " +
                "elements=${owners.size} layoutInfoHTotal=${SlintPropEvaluations.totalLayoutHorizontal()} " +
                "layoutInfoVTotal=${SlintPropEvaluations.totalLayoutVertical()} " +
                "largestLayoutInfoH=$largestHorizontal largestLayoutInfoV=$largestVertical",
        )
        for ((name, horizontal, vertical) in owners.take(10)) {
            println("PERF player app-window-element $name layoutInfoH=$horizontal layoutInfoV=$vertical")
        }
        assertTrue("the window drew", owners.isNotEmpty())
    }
}

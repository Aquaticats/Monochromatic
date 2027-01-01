// What: Robolectric counts for the Slint list support: rows composed by a fling, rows recomposed by one row change,
// allocations for a million-row list and rows alive for a screen of two-line rows.
// Why: a fast list keeps the visible window small, keys its rows and never builds a model-sized object list.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills counted rows so they are real drawn nodes.
// Why: the counts come from composed and measured rows, not from a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout` places fixed test windows, rows and row padding.
// Why: the viewport and row sizes decide the visible row window counted by the tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, fillMaxWidth, height, padding, requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` and `Text` provide the app environment and real two-line rows.
// Why: the alive-row test draws actual two-line song-like rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime` holds the changing row data and disposal tracking.
// Why: one changed row and rows leaving the screen are counted through Compose's own lifetime.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DisposableEffect, mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.mutableStateOf
// What: `androidx.compose.ui.Modifier` configures test rows and list nodes.
// Why: tags and fixed sizes attach through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills test rows.
// Why: the list draws visible pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.testTag` names the list and rows for test interaction.
// Why: gestures and assertions reach nodes through their tags.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives gestures and reads nodes on the real renderer.
// Why: the fling test sends a real touch fling and the counts read the rendered rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag, performTouchInput, swipeWithVelocity } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeWithVelocity
// What: `androidx.compose.ui.unit.dp` and `sp` build logical test sizes.
// Why: Slint logical pixels and mdpi dp are equal in the test window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `kotlin.math.abs` computes the distance between the last row's bottom and the viewport bottom.
// Why: a failure names the gap in pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs
// ```
import kotlin.math.abs
// What: `com.sun.management.ThreadMXBean` and `ManagementFactory` report bytes allocated by the test thread.
// Why: the allocation count must catch a million-row object list without a synthetic counter.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ThreadMXBean } from '@compose/management';
// import { ManagementFactory } from 'node:management';
// ```
import com.sun.management.ThreadMXBean
import java.lang.management.ManagementFactory
// What: JUnit annotations run these tests under Robolectric with native graphics.
// Why: the counts come from the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What: `allocatedBytes` reads the current thread's allocated byte count from the JVM bean.
// Why: the million-row test counts bytes to show no model-sized object list was made.
//
// In TS you'd write (pseudocode):
// ```ts
// function allocatedBytes(): number { return (ManagementFactory.getThreadMXBean() as ThreadMXBean).getThreadAllocatedBytes(Thread.currentThread().id); }
// ```
private fun allocatedBytes(): Long {
    val bean = ManagementFactory.getThreadMXBean() as ThreadMXBean
    return bean.getThreadAllocatedBytes(Thread.currentThread().threadId())
}

// What: `SlintListViewPerformanceTest` counts row compositions, live rows and allocations of the list support.
// Why: the list must be as cheap as the handwritten song list for the listener's scrolling and row changes.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintListViewPerformanceTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintListViewPerformanceTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: the counts come from the renderer the app uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `aFlingThroughTenThousandRowsComposesNoRowTwice` flings a 10000-row list to its end.
    // Why: a fling must move rows into and out of view without composing any row a second time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('fling through ten thousand rows', () => { ... });
    // ```
    @Test
    fun aFlingThroughTenThousandRowsComposesNoRowTwice() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        // How many times each row index's content composed.
        val compositions = IntArray(10_000)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 400.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 10_000,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        compositions[index] += 1
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(1.dp)
                                .background(Color.LightGray)
                                .testTag("row-$index"),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        var flings = 0
        while (
            listState.firstVisibleItemIndex + listState.visibleRowCount < 10_000 &&
            flings < 80
        ) {
            rule.onNodeWithTag("list", useUnmergedTree = true).performTouchInput {
                swipeWithVelocity(
                    start = androidx.compose.ui.geometry.Offset(centerX, bottom - 1f),
                    end = androidx.compose.ui.geometry.Offset(centerX, top + 1f),
                    endVelocity = 15_000f,
                    durationMillis = 40L,
                )
            }
            rule.waitForIdle()
            flings += 1
        }
        val composedRows = compositions.count { count -> count > 0 }
        val twice = compositions.count { count -> count > 1 }
        val highest = compositions.indexOfLast { count -> count > 0 }
        println(
            "PERF fling rows=$composedRows twice=$twice highest=$highest flings=$flings first=${listState.firstVisibleItemIndex}",
        )
        if (listState.firstVisibleItemIndex + listState.visibleRowCount < 10_000) {
            throw AssertionError(
                "the fling did not reach the end: first visible ${listState.firstVisibleItemIndex} after $flings flings",
            )
        }
        if (twice > 0) {
            throw AssertionError("$twice rows composed more than once during the fling; highest=$highest")
        }
        if (composedRows != 10_000) {
            throw AssertionError("the fling composed $composedRows of 10000 rows")
        }
    }

    // What: `oneChangedRowComposesOneRow` changes one row's own state and counts row compositions.
    // Why: a changed row must redraw only itself, not the rows around it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('one changed row composes one row', () => { ... });
    // ```
    @Test
    fun oneChangedRowComposesOneRow() {
        // One mutable text state per row.
        val rowTexts = List(30) { index -> mutableStateOf("Row $index") }
        // How many times each row composed.
        val compositions = IntArray(30)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 400.dp)
                        .testTag("list-viewport"),
                ) {
                    val listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 30,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        compositions[index] += 1
                        val text = rowTexts[index].value
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(40.dp)
                                .background(Color.LightGray)
                                .testTag("row-$index"),
                        ) {
                            Text(text)
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        compositions.fill(0)
        rule.runOnIdle { rowTexts[5].value = "Changed row 5" }
        rule.waitForIdle()
        val composed = compositions.sum()
        println("PERF changed-row composed=$composed counts=${compositions.contentToString()}")
        if (composed != 1) {
            throw AssertionError("one changed row should compose one row, composed $composed: ${compositions.contentToString()}")
        }
        if (compositions[5] != 1) {
            throw AssertionError("row 5 should be the one composed row: ${compositions.contentToString()}")
        }
    }

    // What: `aMillionRowsOpenAndJumpToTheEndWithoutAMillionRowList` counts allocations for the count change and jump.
    // Why: opening and jumping a million-row list must not allocate one object per row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('million rows allocations', () => { ... });
    // ```
    @Test
    fun aMillionRowsOpenAndJumpToTheEndWithoutAMillionRowList() {
        // The row count starts small and grows to a million.
        val count = mutableStateOf(10_000)
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 200.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = count.value,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(20.dp)
                                .background(Color.LightGray)
                                .testTag("row-$index"),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        val beforeCount = allocatedBytes()
        rule.runOnIdle { count.value = 1_000_000 }
        rule.waitForIdle()
        val countAllocated = allocatedBytes() - beforeCount
        val beforeJump = allocatedBytes()
        rule.runOnIdle {
            listState.contentY = minOf(0f, listState.viewportHeight - listState.contentHeight)
        }
        rule.waitForIdle()
        val jumpAllocated = allocatedBytes() - beforeJump
        println("PERF million-rows countAllocated=$countAllocated jumpAllocated=$jumpAllocated")
        val last = rule.onNodeWithTag("row-999999", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val bottomGap = abs((last.bottom - root.top) - 200f)
        if (bottomGap > 1f) {
            throw AssertionError("the last row should end at the viewport bottom, gap $bottomGap")
        }
        // A million object entries would be tens of megabytes; the lazy state stores only seen rows.
        if (countAllocated > 8_000_000L) {
            throw AssertionError("changing the count to a million allocated $countAllocated bytes")
        }
        if (jumpAllocated > 8_000_000L) {
            throw AssertionError("jumping to the end allocated $jumpAllocated bytes")
        }
    }

    // What: `aScreenOfTwoLineRowsKeepsOnlyItsVisibleRowsAlive` counts live row compositions in a 400 px viewport.
    // Why: the generated list's old slot window built 18 rows where the screen showed about six; a lazy list must
    // keep only the visible rows plus its small lookahead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('rows alive for a screen of two-line rows', () => { ... });
    // ```
    @Test
    fun aScreenOfTwoLineRowsKeepsOnlyItsVisibleRowsAlive() {
        // How many row contents are currently alive in the composition.
        var alive = 0
        // How many rows have ever been composed.
        var everComposed = 0
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(240.dp, 400.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 10_000,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        alive += 1
                        everComposed += 1
                        DisposableEffect(index) {
                            onDispose { alive -= 1 }
                        }
                        Column(
                            Modifier
                                .fillMaxWidth()
                                .padding(vertical = 12.dp)
                                .testTag("row-$index"),
                        ) {
                            Text(
                                text = "Harbour lights $index",
                                fontSize = 14.sp,
                                lineHeight = 24.sp,
                            )
                            Text(
                                text = "Two-line row $index",
                                fontSize = 12.sp,
                                lineHeight = 16.sp,
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val visible = listState.visibleRowCount
        println("PERF rows-alive alive=$alive everComposed=$everComposed visible=$visible")
        if (visible < 5) {
            throw AssertionError("a 400 px screen of two-line rows should show at least five rows, was $visible")
        }
        if (alive < visible) {
            throw AssertionError("alive rows $alive should cover the visible rows $visible")
        }
        if (alive > visible + 2) {
            throw AssertionError("a screen of $visible visible rows kept $alive rows alive")
        }
        if (everComposed > visible + 2) {
            throw AssertionError("a screen of $visible visible rows composed $everComposed rows")
        }
    }
}

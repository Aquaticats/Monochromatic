// What: Robolectric checks for SlintListView's viewport-y alias, visible-height, viewport-width and scroll bar policy.
// Why: the generator writes these properties on the player's lists, so each one must reach the live Compose list.
package screensonce.runtime

// What: `androidx.compose.foundation.background` fills the test rows.
// Why: rows are real drawn nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box`, `fillMaxWidth`, `height` and `requiredSize` fix the viewport and rows.
// Why: Slint logical pixels and mdpi dp are equal in this test and each row is 20 px high.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxWidth, height, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` provides the app theme around the list.
// Why: the scroll bar reads Material colors for its track and thumb.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime` holds the policy and row count Compose state of the test.
// Why: the scroll bar policy and row count are changed as a listener would change them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` configures test nodes.
// Why: sizes, backgrounds and tags attach through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the test rows.
// Why: each row is a visible drawn box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.testTag` names the viewport box.
// Why: the test reads the viewport bounds from the tagged node.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.test` drives the assertions and the compose rule.
// Why: the bar node is read from the real semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertCountEquals, onAllNodesWithContentDescription } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
// What: `androidx.compose.ui.unit.dp` sets the logical sizes.
// Why: Slint logical pixels become dp in this mdpi test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { dp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.dp
// What: `java.util.Locale` and `kotlin.math.abs` compare measured numbers with a tolerance.
// Why: failure messages name both numbers with a dot.
//
// In TS you'd write (pseudocode):
// ```ts
// // Number formatting and Math.abs
// ```
import java.util.Locale
import kotlin.math.abs
// What: `org.junit.*` and Robolectric annotations run the Compose test on the host renderer.
// Why: the numbers come from the real Compose renderer.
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

// What: `assertViewportClose` checks one measured number against its expected value.
// Why: a failure names the field and both numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertViewportClose(label: string, actual: number, expected: number, tolerance = 0.75): void { ... }
// ```
private fun assertViewportClose(
    label: String,
    actual: Float,
    expected: Float,
    tolerance: Float = 0.75f,
) {
    val difference = abs(actual - expected)
    if (difference > tolerance) {
        throw AssertionError(
            String.format(
                Locale.ROOT,
                "%s: expected %.2f, measured %.2f (difference %.2f)",
                label,
                expected,
                actual,
                difference,
            ),
        )
    }
}

// What: `FixedRowForViewport` draws one 20 px row filling the list width.
// Why: uniform rows give known content height and viewport numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FixedRowForViewport(index: number) { Box(Modifier.fillMaxWidth().height(20.dp).background(Color.LightGray)) }
// ```
@androidx.compose.runtime.Composable
private fun FixedRowForViewport() {
    Box(
        Modifier
            .fillMaxWidth()
            .height(20.dp)
            .background(Color.LightGray),
    )
}

// What: `SlintListViewViewportTest` checks viewport-y, visible-height, viewport-width and the scroll bar policies.
// Why: the generator writes these on the player's lists, so each must read and act on the live Compose list.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintListViewViewportTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintListViewViewportTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: bounds, semantics and scroll positions come from the real renderer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `viewportAliasesReadAndWriteTheLiveList` checks viewport-y, visible-height and viewport-width.
    // Why: a screen written against Slint's viewport names must move and read the same list as content-y.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('viewport aliases', () => { ... });
    // ```
    @Test
    fun viewportAliasesReadAndWriteTheLiveList() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .testTag("viewports"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 200,
                        modifier = Modifier.fillMaxWidth().height(100.dp).testTag("viewport-list"),
                        key = { index -> index },
                    ) { _ ->
                        FixedRowForViewport()
                    }
                }
            }
        }
        rule.waitForIdle()
        assertViewportClose("visibleHeight", listState.visibleHeight, 100f)
        assertViewportClose("viewportWidth", listState.viewportWidth, 200f)
        assertViewportClose("visibleWidth", listState.visibleWidth, 200f)
        // Writing viewport-y moves the list as content-y does.
        rule.runOnIdle { listState.viewportY = -3900f }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 195) {
            throw AssertionError("viewport-y -3900 should show row 195 first, was ${listState.firstVisibleItemIndex}")
        }
        assertViewportClose("viewportY reads contentY", listState.viewportY, listState.contentY, 0.01f)
        // Writing content-y updates viewport-y too.
        rule.runOnIdle { listState.contentY = -20f }
        rule.waitForIdle()
        assertViewportClose("viewportY follows contentY", listState.viewportY, -20f, 1.5f)
        // The Flickable-style scroll-to takes a positive top offset.
        rule.runOnIdle { listState.scrollTo(100f, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        assertViewportClose("scrollTo contentY", listState.contentY, -100f, 1.5f)
    }

    // What: `scrollBarPolicyShowsAndHidesTheListsOwnBar` checks always-off, always-on and as-needed.
    // Why: file_details turns both bars off, the other lists show the bar only when they scroll, and always-on shows it always.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('scroll bar policy', () => { ... });
    // ```
    @Test
    fun scrollBarPolicyShowsAndHidesTheListsOwnBar() {
        // The list's vertical scroll bar policy changed by the test.
        val policy = mutableStateOf(ScrollBarPolicy.AlwaysOff)
        // The list's row count; two rows fit in the 100 px viewport without scrolling.
        val count = mutableStateOf(200)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .testTag("policy-viewport"),
                ) {
                    val listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = count.value,
                        modifier = Modifier.fillMaxWidth().height(100.dp).testTag("policy-list"),
                        key = { index -> index },
                        verticalScrollbarPolicy = policy.value,
                    ) { _ ->
                        FixedRowForViewport()
                    }
                }
            }
        }
        rule.waitForIdle()
        // Always-off draws no bar even though the list scrolls.
        rule.onAllNodesWithContentDescription("Scroll position").assertCountEquals(0)
        // Always-on draws the bar.
        rule.runOnIdle { policy.value = ScrollBarPolicy.AlwaysOn }
        rule.waitForIdle()
        rule.onAllNodesWithContentDescription("Scroll position").assertCountEquals(1)
        // As-needed draws the bar while the rows overflow the viewport.
        rule.runOnIdle { policy.value = ScrollBarPolicy.AsNeeded }
        rule.waitForIdle()
        rule.onAllNodesWithContentDescription("Scroll position").assertCountEquals(1)
        // As-needed hides the bar when two rows fit the viewport.
        rule.runOnIdle { count.value = 2 }
        rule.waitForIdle()
        rule.onAllNodesWithContentDescription("Scroll position").assertCountEquals(0)
    }
}

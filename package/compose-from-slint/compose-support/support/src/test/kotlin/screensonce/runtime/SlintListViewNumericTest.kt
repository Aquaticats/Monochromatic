// What: Robolectric screens that draw the Slint list support and check the numbers a listener sees:
// scroll positions, row heights, scroll bar fraction and screen-reader order.
// Why: the design's list rules are numeric contracts, so each case draws real Compose rows and reads bounds.
package screensonce.runtime

// What: `androidx.compose.foundation.background` gives test rows a visible fill.
// Why: the screens draw real nodes, not only the pure state projections.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and its size modifiers place the list at fixed logical sizes.
// Why: Slint logical pixels and mdpi dp are equal in these tests.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, fillMaxSize, fillMaxWidth, height, heightIn, requiredSize } from '@compose/foundation';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.MaterialTheme` and `Text` provide the app's Material environment and real text.
// Why: wrapped row heights come from Compose's real text engine, not from a stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
// What: `androidx.compose.runtime` holds Compose state, locals and effects used by the test screens.
// Why: the tests change text scale, data and focus and let Compose redraw the list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Composable, CompositionLocalProvider, mutableStateListOf, mutableStateOf, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` configures test nodes and list rows.
// Why: tags, sizes, background and semantics attach through modifiers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.focus.FocusRequester` and `focusRequester` place focus on a drawn row.
// Why: the screen-reader test checks the row in focus is the authored row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FocusRequester, focusRequester } from '@compose/ui/focus';
// ```
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
// What: `androidx.compose.foundation.focusable` makes a row a focus stop.
// Why: the row in focus must exist as a user focus target.
//
// In TS you'd write (pseudocode):
// ```ts
// import { focusable } from '@compose/foundation';
// ```
import androidx.compose.foundation.focusable
// What: `androidx.compose.ui.graphics.Color` fills test rows.
// Why: rows are visible rectangles in the rendered frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.LocalDensity` reads and overrides the screen density and font scale.
// Why: the text-size test changes font scale through the same local the device uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
// What: `androidx.compose.ui.platform.testTag` names rendered nodes for bounds and semantics reads.
// Why: every asserted element is found by the tag the user's tree carries.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics` carries roles, collection info, content descriptions and clear semantics.
// Why: the accessibility test reads what TalkBack receives and removes the duplicate drawn text semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { collectionItemInfo, collectionInfo, contentDescription, Role, SemanticsNode, SemanticsProperties, clearAndSetSemantics, getOrNull, role, semantics } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
// What: `androidx.compose.ui.test` drives clicks, gestures, focus and assertions on the real renderer.
// Why: the tests act through the nodes and gestures a person uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertCountEquals, assertIsFocused, captureToImage, onAllNodesWithContentDescription, onNodeWithTag, performTouchInput, swipeUp } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
// What: `androidx.compose.ui.graphics.asAndroidBitmap` reads a captured Compose image's pixels.
// Why: the drawn-picture test inspects actual rendered pixels, not only node bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { asAndroidBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.asAndroidBitmap
// What: `androidx.compose.ui.text.TextStyle` sets the wrapped row's font size and line height.
// Why: wrapped row heights must come from real text measured at the assigned width.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.unit.dp` and `sp` build the test sizes.
// Why: Slint logical pixels and mdpi dp are equal in the test window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `java.util.Locale` formats failure numbers with a dot.
// Why: failure messages read the same in every locale.
//
// In TS you'd write (pseudocode):
// ```ts
// // Number formatting
// ```
import java.util.Locale
// What: `kotlin.math.abs` compares measured and expected numbers with a tolerance.
// Why: Compose measures in whole pixels while expected offsets can be fractional.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.abs
// ```
import kotlin.math.abs
// What: JUnit annotations run these tests under Robolectric with native graphics.
// Why: the numbers come from the real Compose renderer used on Android.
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

// What: `assertClose` checks one measured number against its expected value.
// Why: a failure names the field and both numbers so a reader sees what moved.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertClose(label: string, actual: number, expected: number, tolerance: number): void { ... }
// ```
private fun assertClose(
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
                "%s: expected %.3f, measured %.3f (difference %.3f)",
                label,
                expected,
                actual,
                difference,
            ),
        )
    }
}

// What: `collectTags` walks a semantics tree in traversal order and collects test tags.
// Why: TalkBack order is the child traversal order of the list node.
//
// In TS you'd write (pseudocode):
// ```ts
// function collectTags(node: SemanticsNode, out: string[]) { const tag = node.config.getOrNull(TestTag); if (tag) out.push(tag); node.children.forEach(c => collectTags(c, out)); }
// ```
private fun collectTags(
    node: SemanticsNode,
    out: MutableList<String>,
) {
    val tag = node.config.getOrNull(SemanticsProperties.TestTag)
    if (tag != null) out.add(tag)
    for (child in node.children) {
        collectTags(child, out)
    }
}

// What: `FixedRow` draws one test row that fills the list width at a fixed logical height.
// Why: uniform-row list numbers come from rows whose height is exactly known.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function FixedRow(index: number, heightDp: number) { Box(Modifier.fillMaxWidth().height(heightDp.dp).background(Color.LightGray).testTag("row-$index")) }
// ```
@Composable
private fun FixedRow(
    index: Int,
    heightDp: Int,
) {
    Box(
        Modifier
            .fillMaxWidth()
            .height(heightDp.dp)
            .background(Color.LightGray)
            .testTag("row-$index"),
    )
}

// What: `SlintListViewNumericTest` draws the design's list numeric cases through the real Compose renderer.
// Why: the list support must give the same numbers a listener sees when scrolling, resizing and reading.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintListViewNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintListViewNumericTest {
    // What: `rule` starts the Compose test activity that draws each case.
    // Why: bounds, semantics and gestures come from the real renderer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `uniformListReportsSlintsNumbers` checks content height, a -3900 content-y jump and its visible rows.
    // Why: the page's uniform-list numeric test fixes all four numbers for a 200-row list of 20 px rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('uniform list', () => { ... });
    // ```
    @Test
    fun uniformListReportsSlintsNumbers() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 200,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        FixedRow(index, 20)
                    }
                }
            }
        }
        rule.waitForIdle()
        assertClose("uniform contentHeight", listState.contentHeight, 4000f)
        rule.runOnIdle { listState.contentY = -3900f }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 195) {
            throw AssertionError("content-y -3900 should show row 195 first, was ${listState.firstVisibleItemIndex}")
        }
        if (listState.visibleRowCount != 5) {
            throw AssertionError("content-y -3900 should show five rows, saw ${listState.visibleRowCount}")
        }
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val row195 = rule.onNodeWithTag("row-195", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("row 195 top", row195.top - root.top, 0f)
        rule.onNodeWithTag("row-194", useUnmergedTree = true).assertDoesNotExist()
        val row199 = rule.onNodeWithTag("row-199", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("row 199 bottom", row199.bottom - root.top, 100f)
        val range = listState.contentHeight - 100f
        assertClose("uniform range", range, 3900f)
        val geometry = listState.scrollbarGeometry(100f)
        assertClose("uniform scrollbar range", geometry.range, 3900f)
        assertClose("uniform scrollbar fraction", geometry.fraction, 1f)
    }

    // What: `wrappedRowsMeasureAtTheAssignedWidth` checks two differently wrapping rows sum their measured heights.
    // Why: row height is the wrapped text height at 328 - 24 - 16 = 288 px, not a fixed row height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('wrapped row heights', () => { ... });
    // ```
    @Test
    fun wrappedRowsMeasureAtTheAssignedWidth() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        // The short notice that stays on one line.
        val shortText = "One short notice"
        // The long notice that wraps many lines in a 288 px text column.
        val longText = List(60) { place -> "notice${place}" }.joinToString(separator = " ")
        // The font used by both notices.
        val style = TextStyle(fontSize = 16.sp, lineHeight = 20.sp)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(328.dp, 400.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 2,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .heightIn(min = 14.dp)
                                .testTag("row-$index"),
                        ) {
                            Text(
                                text = if (index == 0) shortText else longText,
                                style = style,
                                modifier = Modifier
                                    .padding(start = 24.dp, end = 16.dp)
                                    .fillMaxWidth(),
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val row0 = rule.onNodeWithTag("row-0", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val row1 = rule.onNodeWithTag("row-1", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        if (row1.height <= row0.height) {
            throw AssertionError("the long notice should wrap taller: row0=${row0.height}, row1=${row1.height}")
        }
        assertClose("wrapped contentHeight", listState.contentHeight, row0.height + row1.height, 1.5f)
        assertClose("wrapped row 0 height", row0.height, row0.bottom - root.top, 1f)
        val notFixed = listState.contentHeight != 2f * 14f
        if (!notFixed) {
            throw AssertionError("contentHeight should not be count * 14, was ${listState.contentHeight}")
        }
    }

    // What: `pageHomeAndEndWriteContentY` checks the page step, Home and End numbers.
    // Why: page keys write content-y, and End must put the last row's bottom at the viewport bottom.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('page step, Home and End', () => { ... });
    // ```
    @Test
    fun pageHomeAndEndWriteContentY() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 200,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        FixedRow(index, 20)
                    }
                }
            }
        }
        rule.waitForIdle()
        // PageDown of the licences handler moves 90 percent of the 100 px viewport.
        rule.runOnIdle { listState.contentY = listState.contentY - listState.viewportHeight * 0.9f }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 4) {
            throw AssertionError("page step should show row 4 first, was ${listState.firstVisibleItemIndex}")
        }
        assertClose("page step offset", listState.firstVisibleItemScrollOffset.toFloat(), 10f)
        val stepRange = listState.contentHeight - listState.viewportHeight
        val geometry = listState.scrollbarGeometry(listState.viewportHeight)
        assertClose("page step scrollbar fraction", geometry.fraction, 90f / stepRange)
        // Home writes content-y 0.
        rule.runOnIdle { listState.contentY = 0f }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 0) {
            throw AssertionError("Home should show row 0 first, was ${listState.firstVisibleItemIndex}")
        }
        // End writes min(0, height - contentHeight).
        rule.runOnIdle { listState.contentY = minOf(0f, listState.viewportHeight - listState.contentHeight) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 195) {
            throw AssertionError("End should show row 195 first, was ${listState.firstVisibleItemIndex}")
        }
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val last = rule.onNodeWithTag("row-199", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("End last row bottom", last.bottom - root.top, 100f)
    }

    // What: `endShowsTheLastRowOfAMixedHeightList` checks End puts the last row's bottom at the viewport bottom
    // when the rows differ in height from the rows first seen.
    // Why: the Licenses page lists wrapped prose lines and blank gaps, and End must reach the last notice line there too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('End shows the last row of a mixed-height list', () => { ... });
    // ```
    @Test
    fun endShowsTheLastRowOfAMixedHeightList() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 200,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        FixedRow(index, if (index < 10) 20 else 60)
                    }
                }
            }
        }
        rule.waitForIdle()
        // The viewport first sees only the short rows, so its row-height estimate starts low.
        rule.runOnIdle { listState.contentY = minOf(0f, listState.viewportHeight - listState.contentHeight) }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val last = rule.onNodeWithTag("row-199", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("End last row bottom", last.bottom - root.top, 100f)
    }

    // What: `ensureRowVisibleLeavesAVisibleRowAndAlignsOthersToTheTop` checks the three ensure-row-visible cases.
    // Why: an off-screen row comes to the top, a fully visible row is left alone, and a tall row aligns to its top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('ensure row visible', () => { ... });
    // ```
    @Test
    fun ensureRowVisibleLeavesAVisibleRowAndAlignsOthersToTheTop() {
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        // Whether the list draws the tall-row case.
        val tallMode = mutableStateOf(false)
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 200.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    val tall = tallMode.value
                    val count = if (tall) 3 else 200
                    SlintListView(
                        state = listState,
                        count = count,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        val rowHeight = if (tall && index == 2) 300 else 40
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(rowHeight.dp)
                                .background(Color.LightGray)
                                .testTag("row-$index"),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        // Row 100 is below the viewport: it becomes the first row at the top.
        rule.runOnIdle { listState.ensureRowVisible(100, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 100) {
            throw AssertionError("row 100 should be first after ensureRowVisible, was ${listState.firstVisibleItemIndex}")
        }
        assertClose("row 100 offset", listState.firstVisibleItemScrollOffset.toFloat(), 0f)
        // Row 3 is fully visible when the list is at offset 20: ensureRowVisible leaves the view unchanged.
        rule.runOnIdle { listState.contentY = -20f }
        rule.waitForIdle()
        val beforeY = listState.contentY
        val beforeIndex = listState.firstVisibleItemIndex
        val beforeOffset = listState.firstVisibleItemScrollOffset
        rule.runOnIdle { listState.ensureRowVisible(3, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        assertClose("visible row keeps contentY", listState.contentY, beforeY)
        if (listState.firstVisibleItemIndex != beforeIndex || listState.firstVisibleItemScrollOffset != beforeOffset) {
            throw AssertionError("ensureRowVisible(3) should leave a fully visible row alone")
        }
        // A row taller than the viewport aligns its top to the viewport top.
        rule.runOnIdle { tallMode.value = true }
        rule.waitForIdle()
        rule.runOnIdle { listState.contentY = 0f }
        rule.waitForIdle()
        rule.runOnIdle { listState.ensureRowVisible(2, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 2) {
            throw AssertionError("tall row 2 should be first after ensureRowVisible, was ${listState.firstVisibleItemIndex}")
        }
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val tallRow = rule.onNodeWithTag("row-2", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("tall row top", tallRow.top - root.top, 0f)
    }

    // What: `aTallRowAlignedToTheTop` checks a 300 px row in a 200 px viewport aligns its top after ensureRowVisible.
    // Why: the design's ensure-row-visible test names this case separately from the fully-visible case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('tall row ensure visible', () => { ... });
    // ```
    @Test
    fun aTallRowAlignedToTheTop() {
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
                        count = 3,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height((if (index == 2) 300 else 40).dp)
                                .background(Color.LightGray)
                                .testTag("row-$index"),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { listState.ensureRowVisible(2, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 2) {
            throw AssertionError("tall row 2 should be first, was ${listState.firstVisibleItemIndex}")
        }
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val row = rule.onNodeWithTag("row-2", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("tall row top at viewport top", row.top - root.top, 0f)
    }

    // What: `rotationKeepsRowFortyAndItsOffset` recreates the composition and checks the top row survives.
    // Why: a fold or rotation drops the composition and restores the saved list state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('keep place across recreation', () => { ... });
    // ```
    @Test
    fun rotationKeepsRowFortyAndItsOffset() {
        // The restoration helper drops and recreates the composition with saved state.
        val restoration = StateRestorationTester(rule)
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        restoration.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 200.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 200,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        FixedRow(index, 20)
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { listState.contentY = -(40f * 20f + 12f) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 40) {
            throw AssertionError("row 40 should be first before recreation, was ${listState.firstVisibleItemIndex}")
        }
        restoration.emulateSavedInstanceStateRestore()
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 40) {
            throw AssertionError("row 40 should be first after recreation, was ${listState.firstVisibleItemIndex}")
        }
        assertClose("restored offset", listState.firstVisibleItemScrollOffset.toFloat(), 12f, 1f)
    }

    // What: `textSizeChangeKeepsTheTopRowAndClampsItsOffset` changes font scale and checks the top row stays.
    // Why: a larger text remeasures rows; the top row must stay first and its offset stay inside its new height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('text-size change keeps place', () => { ... });
    // ```
    @Test
    fun textSizeChangeKeepsTheTopRowAndClampsItsOffset() {
        // The font scale the device reports; 1 is normal text size.
        val fontScale = mutableStateOf(1f)
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                val inherited = LocalDensity.current
                CompositionLocalProvider(LocalDensity provides Density(inherited.density, fontScale.value)) {
                    Box(
                        Modifier
                            .requiredSize(200.dp, 200.dp)
                            .testTag("list-viewport"),
                    ) {
                        listState = rememberSlintListViewState()
                        SlintListView(
                            state = listState,
                            count = 200,
                            modifier = Modifier.fillMaxSize().testTag("list"),
                            key = { index -> index },
                        ) { index ->
                            val density = LocalDensity.current
                            val rowHeight = with(density) { 24.sp.toDp() }
                            Box(
                                Modifier
                                    .fillMaxWidth()
                                    .height(rowHeight)
                                    .background(Color.LightGray)
                                    .testTag("row-$index"),
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val normalHeight = rule.onNodeWithTag("row-0", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot.height
        rule.runOnIdle { listState.contentY = -(40f * normalHeight + 18f) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 40) {
            throw AssertionError("row 40 should be first before text-size change, was ${listState.firstVisibleItemIndex}")
        }
        // Shrinking text narrows every row; offset 18 is taller than the new rows.
        rule.runOnIdle { fontScale.value = 0.5f }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 40) {
            throw AssertionError("row 40 should stay first after smaller text, was ${listState.firstVisibleItemIndex}")
        }
        // Row 41 is fully visible and has the same remeasured height as row 40.
        val newHeight = rule.onNodeWithTag("row-41", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot.height
        if (listState.firstVisibleItemScrollOffset.toFloat() >= newHeight) {
            throw AssertionError(
                "offset ${listState.firstVisibleItemScrollOffset} should clamp below row height $newHeight",
            )
        }
        // Growing text again keeps the same row and a valid offset.
        rule.runOnIdle { fontScale.value = 1.5f }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 40) {
            throw AssertionError("row 40 should stay first after larger text, was ${listState.firstVisibleItemIndex}")
        }
    }

    // What: `prependingRowsKeepsTheTopKey` adds five rows above and checks the same row stays at the top.
    // Why: stable keys let the list keep the row the user was reading when rows are added above it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('rows added above keep the top row', () => { ... });
    // ```
    @Test
    fun prependingRowsKeepsTheTopKey() {
        // The stable keys currently in the list.
        val keys = mutableStateListOf<String>()
        for (index in 0 until 100) keys.add("item-%05d".format(index))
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
                    val currentKeys = keys.toList()
                    SlintListView(
                        state = listState,
                        count = currentKeys.size,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> currentKeys[index] },
                    ) { index ->
                        val key = currentKeys[index]
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(20.dp)
                                .background(Color.LightGray)
                                .testTag(key),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { listState.contentY = -(40f * 20f) }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val topBefore = rule.onNodeWithTag("item-00040", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("item-00040 top before prepend", topBefore.top - root.top, 0f)
        // Five new rows arrive above the row the user was reading.
        rule.runOnIdle {
            for (index in 0 until 5) keys.add(0, "new-%05d".format(index))
        }
        rule.waitForIdle()
        val topAfter = rule.onNodeWithTag("item-00040", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("item-00040 top after prepend", topAfter.top - root.top, 0f)
    }

    // What: `openingInTheMiddleShowsWholeRowsAtTheTopAtOnce` starts the list at row 5000 of 10000.
    // Why: opening in the middle must not jump and every visible row must be whole in the first frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('open in the middle', () => { ... });
    // ```
    @Test
    fun openingInTheMiddleShowsWholeRowsAtTheTopAtOnce() {
        // The state opened at row 5000.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 200.dp)
                        .testTag("list-viewport"),
                ) {
                    listState = rememberSlintListViewState(initialFirstVisibleItemIndex = 5000)
                    SlintListView(
                        state = listState,
                        count = 10000,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        FixedRow(index, 40)
                    }
                }
            }
        }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 5000) {
            throw AssertionError("the list should open at row 5000, was ${listState.firstVisibleItemIndex}")
        }
        assertClose("opening contentY", listState.contentY, -(5000f * 40f))
        val root = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val first = rule.onNodeWithTag("row-5000", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("opening first row top", first.top - root.top, 0f)
        assertClose("opening first row height", first.height, 40f)
        val second = rule.onNodeWithTag("row-5001", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertClose("opening second row top", second.top - root.top, 40f)
        assertClose("opening second row height", second.height, 40f)
    }

    // What: `drawnPictureShowsTheListAndItsRows` captures the list frame and verifies the rows are drawn.
    // Why: a listener sees drawn pixels; bounds alone must not stand for a picture of the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('draw the list', () => { ... });
    // ```
    @Test
    fun drawnPictureShowsTheListAndItsRows() {
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .background(Color.White)
                        .testTag("list-viewport"),
                ) {
                    val listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = 200,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(20.dp)
                                .background(if (index % 2 == 0) Color.Red else Color.Blue)
                                .testTag("row-$index"),
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        val picture = rule.onNodeWithTag("list-viewport", useUnmergedTree = true).captureToImage()
        if (picture.width <= 0 || picture.height <= 0) {
            throw AssertionError("the list picture was empty: ${picture.width} by ${picture.height}")
        }
        val bitmap = picture.asAndroidBitmap()
        val topPixel = bitmap.getPixel(10, 10)
        if (topPixel == android.graphics.Color.WHITE) {
            throw AssertionError("the first row's fill was not drawn: pixel was $topPixel")
        }
    }

    // What: `draggingTheScrollbarThumbHalfwayOverAMillionRowsMovesHalfway` checks the two-way scrollbar over 1M rows.
    // Why: the user drags the thumb and the list must land halfway while the thumb stays where the user put it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('scrollbar drag over a million rows', () => { ... });
    // ```
    @Test
    fun draggingTheScrollbarThumbHalfwayOverAMillionRowsMovesHalfway() {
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
                        count = 1_000_000,
                        modifier = Modifier.fillMaxWidth().height(200.dp).testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        FixedRow(index, 20)
                    }
                    SlintScrollbar(
                        state = listState,
                        modifier = Modifier.fillMaxSize().testTag("scrollbar"),
                    )
                }
            }
        }
        rule.waitForIdle()
        val range = listState.contentHeight - listState.viewportHeight
        assertClose("million-row range", range, 1_000_000f * 20f - 200f, 1f)
        val geometry = listState.scrollbarGeometry(200f)
        assertClose("scrollbar thumb height", geometry.thumbHeight, 48f)
        val travel = geometry.travel
        rule.onNodeWithTag("scrollbar", useUnmergedTree = true).performTouchInput {
            val start = android.graphics.PointF(centerX, geometry.thumbTop + geometry.thumbHeight / 2f)
            down(androidx.compose.ui.geometry.Offset(start.x, start.y))
            val targetY = geometry.thumbTop + travel * 0.5f + geometry.thumbHeight / 2f
            for (step in 1..10) {
                advanceEventTime(16L)
                moveTo(
                    androidx.compose.ui.geometry.Offset(
                        centerX,
                        start.y + (targetY - start.y) * step / 10f,
                    ),
                )
            }
            up()
        }
        rule.waitForIdle()
        assertClose("dragged contentY", listState.contentY, -0.5f * range, range * 0.01f + 1f)
        val draggedGeometry = listState.scrollbarGeometry(200f)
        assertClose("dragged thumb fraction", draggedGeometry.fraction, 0.5f, 0.02f)
        // The million-row list starts near half way, not hidden at the top.
        if (listState.firstVisibleItemIndex < 400_000 || listState.firstVisibleItemIndex > 600_000) {
            throw AssertionError("half-way drag landed on row ${listState.firstVisibleItemIndex}")
        }
        // A fling updates content-y and the thumb fraction follows it.
        rule.onNodeWithTag("list", useUnmergedTree = true).performTouchInput {
            swipeUp(startY = 190f, endY = 140f, durationMillis = 100L)
        }
        rule.waitForIdle()
        val afterFling = listState.contentY
        if (afterFling == -0.5f * range) {
            throw AssertionError("the fling did not move contentY from ${-0.5f * range}")
        }
        val flingGeometry = listState.scrollbarGeometry(200f)
        val expectedFraction = (-afterFling / range).coerceIn(0f, 1f)
        assertClose("fling thumb fraction follows contentY", flingGeometry.fraction, expectedFraction, 0.001f)
    }

    // What: `talkBackHearsTheListCountTheRowOrderAndTheRowInFocus` checks the semantics a screen reader receives.
    // Why: a listener hears the row count, rows in declaration order, each row once, and the row holding focus.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('screen reader list and rows', () => { ... });
    // ```
    @Test
    fun talkBackHearsTheListCountTheRowOrderAndTheRowInFocus() {
        // The focus requesters of the first hundred rows.
        val requesters = ArrayList<FocusRequester>()
        for (index in 0 until 100) requesters.add(FocusRequester())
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
                        count = 100,
                        modifier = Modifier.fillMaxSize().testTag("list"),
                        key = { index -> index },
                    ) { index ->
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(40.dp)
                                .testTag("row-$index")
                                .focusRequester(requesters[index])
                                .focusable()
                                .semantics(mergeDescendants = true) {
                                    contentDescription = "Row $index"
                                    role = Role.Button
                                    collectionItemInfo = CollectionItemInfo(index, 1, 0, 1)
                                },
                        ) {
                            Text(
                                text = "Row $index",
                                modifier = Modifier.clearAndSetSemantics { },
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val listNode = rule.onNodeWithTag("list", useUnmergedTree = true).fetchSemanticsNode()
        val collection = listNode.config.getOrNull(SemanticsProperties.CollectionInfo)
        if (collection != CollectionInfo(100, 1)) {
            throw AssertionError("the list should announce 100 rows in one column, was $collection")
        }
        val scrollRange = listNode.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
        if (scrollRange == null) {
            throw AssertionError("the list should announce a vertical scroll range")
        }
        val tags = ArrayList<String>()
        collectTags(listNode, tags)
        val rowTags = tags.filter { it.startsWith("row-") }
        val expectedOrder = (0 until 5).map { index -> "row-$index" }
        if (rowTags.take(5) != expectedOrder) {
            throw AssertionError("the rows should be read in declaration order, were $rowTags")
        }
        val row0 = rule.onNodeWithTag("row-0", useUnmergedTree = true).fetchSemanticsNode()
        val descriptions = row0.config.getOrNull(SemanticsProperties.ContentDescription)
        if (descriptions != listOf("Row 0")) {
            throw AssertionError("the row should be spoken once, was $descriptions")
        }
        val role = row0.config.getOrNull(SemanticsProperties.Role)
        if (role != Role.Button) {
            throw AssertionError("the authored button role should be heard, was $role")
        }
        // Bringing row 50 into view and focusing it leaves focus on the authored row.
        rule.runOnIdle { listState.ensureRowVisible(50, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        rule.runOnIdle { requesters[50].requestFocus() }
        rule.waitForIdle()
        rule.onNodeWithTag("row-50", useUnmergedTree = true).assertIsFocused()
        val row50 = rule.onNodeWithTag("row-50", useUnmergedTree = true).fetchSemanticsNode()
        val itemInfo = row50.config.getOrNull(SemanticsProperties.CollectionItemInfo)
        if (itemInfo == null || itemInfo.rowIndex != 50) {
            throw AssertionError("the focused row should announce item index 50, was $itemInfo")
        }
    }

    // What: `keylessListDrawsEqualRowsAndRowsWhoseHashesAreEqual` draws two equal rows and two hash-colliding rows.
    // Why: Slint rows carry no keys, so equal rows and different rows with equal hashes both stay visible.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('equal rows and hash collision rows draw', () => { ... });
    // ```
    @Test
    fun keylessListDrawsEqualRowsAndRowsWhoseHashesAreEqual() {
        // The row labels the list draws; both equal rows come first.
        val rows = mutableStateOf(listOf("Same Song", "Same Song"))
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 200.dp)
                        .testTag("equal-viewport"),
                ) {
                    // The current labels captured by this composition.
                    val currentRows = rows.value
                    val listState = rememberSlintListViewState()
                    SlintListView(
                        state = listState,
                        count = currentRows.size,
                        modifier = Modifier.fillMaxSize().testTag("equal-list"),
                    ) { index ->
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(40.dp)
                                .testTag("equal-row-$index")
                                .semantics(mergeDescendants = true) {
                                    contentDescription = currentRows[index]
                                },
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        // Both equal rows draw and both speak their own label.
        rule.onAllNodesWithContentDescription("Same Song").assertCountEquals(2)
        // "Aa" and "BB" hash alike but are different rows; both draw too.
        rule.runOnIdle { rows.value = listOf("Aa", "BB") }
        rule.waitForIdle()
        rule.onAllNodesWithContentDescription("Aa").assertCountEquals(1)
        rule.onAllNodesWithContentDescription("BB").assertCountEquals(1)
    }

    // What: `keylessListKeepsTheOffsetFocusAndTalkBackPlaceWhenRowsAreInsertedAbove` inserts one row at the top.
    // Why: Slint keeps the scroll offset, not the row; it measures focus, TalkBack's place and recomposition too.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('keyless list keeps offset, focus and TalkBack place on insert', () => { ... });
    // ```
    @Test
    fun keylessListKeepsTheOffsetFocusAndTalkBackPlaceWhenRowsAreInsertedAbove() {
        // The row labels the list draws, uniform 20 px rows with item-00040 at the scrolled top.
        val rows = mutableStateOf((0 until 100).map { index -> "item-%05d".format(index) })
        // The focus requesters of the first hundred rows.
        val requesters = ArrayList<FocusRequester>()
        for (index in 0 until 100) requesters.add(FocusRequester())
        // The state created by the composition under test.
        lateinit var listState: SlintListViewState
        // Whether row bodies are counted after the insertion.
        var countingCompositions = false
        // How many row bodies composed while the insertion was applied.
        var rowCompositions = 0
        rule.setContent {
            MaterialTheme {
                Box(
                    Modifier
                        .requiredSize(200.dp, 200.dp)
                        .testTag("insert-viewport"),
                ) {
                    listState = rememberSlintListViewState()
                    // The current labels captured by this composition.
                    val currentRows = rows.value
                    SlintListView(
                        state = listState,
                        count = currentRows.size,
                        modifier = Modifier.fillMaxSize().testTag("insert-list"),
                    ) { index ->
                        if (countingCompositions) rowCompositions += 1
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .height(20.dp)
                                .background(Color.LightGray)
                                .testTag("insert-row-$index")
                                .focusRequester(requesters[index])
                                .focusable()
                                .semantics(mergeDescendants = true) {
                                    contentDescription = "Item ${currentRows[index]}"
                                    role = Role.Button
                                    collectionItemInfo = CollectionItemInfo(index, 1, 0, 1)
                                },
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        // Scroll row 40 to the top and give it keyboard focus.
        rule.runOnIdle { listState.contentY = -(40f * 20f) }
        rule.waitForIdle()
        rule.runOnIdle { requesters[40].requestFocus() }
        rule.waitForIdle()
        val beforeRow = rule.onNodeWithTag("insert-row-40", useUnmergedTree = true).fetchSemanticsNode()
        val beforeDescription = beforeRow.config.getOrNull(SemanticsProperties.ContentDescription)
        println(
            "MEASURE keyless-before contentY=${listState.contentY} firstIndex=${listState.firstVisibleItemIndex} " +
                "offset=${listState.firstVisibleItemScrollOffset} row40=$beforeDescription",
        )
        if (beforeDescription != listOf("Item item-00040")) {
            throw AssertionError("row 40 should show item-00040 before insertion, was $beforeDescription")
        }
        rowCompositions = 0
        countingCompositions = true
        // Insert one new row above the row in view.
        rule.runOnIdle { rows.value = listOf("new-00000") + rows.value }
        rule.waitForIdle()
        countingCompositions = false
        val afterRow = rule.onNodeWithTag("insert-row-40", useUnmergedTree = true).fetchSemanticsNode()
        val afterDescription = afterRow.config.getOrNull(SemanticsProperties.ContentDescription)
        val itemInfo = afterRow.config.getOrNull(SemanticsProperties.CollectionItemInfo)
        val listNode = rule.onNodeWithTag("insert-list", useUnmergedTree = true).fetchSemanticsNode()
        val collection = listNode.config.getOrNull(SemanticsProperties.CollectionInfo)
        println(
            "MEASURE keyless-after contentY=${listState.contentY} firstIndex=${listState.firstVisibleItemIndex} " +
                "offset=${listState.firstVisibleItemScrollOffset} row40=$afterDescription " +
                "itemIndex=${itemInfo?.rowIndex} rowCount=${collection?.rowCount} " +
                "visible=${listState.visibleRowCount} compositions=$rowCompositions",
        )
        // The viewport keeps its pixel offset while the row that was there moves down one place.
        assertClose("insert offset kept", listState.contentY, -800f, 1.5f)
        if (listState.firstVisibleItemIndex != 40 || listState.firstVisibleItemScrollOffset != 0) {
            throw AssertionError(
                "the list should keep index 40 at offset 0, was index ${listState.firstVisibleItemIndex} " +
                    "offset ${listState.firstVisibleItemScrollOffset}",
            )
        }
        // The focused node stays at place 40 and now shows the item that moved into that place.
        rule.onNodeWithTag("insert-row-40", useUnmergedTree = true).assertIsFocused()
        if (afterDescription != listOf("Item item-00039")) {
            throw AssertionError("row 40 should show item-00039 after one insertion, was $afterDescription")
        }
        // TalkBack still hears the same place index 40 and the new row count of 101 rows.
        if (itemInfo == null || itemInfo.rowIndex != 40) {
            throw AssertionError("the focused row should announce item index 40, was $itemInfo")
        }
        if (collection != CollectionInfo(101, 1)) {
            throw AssertionError("the list should announce 101 rows in one column, was $collection")
        }
        // Every row drawn again by the insertion is a composed row at its place, not only the new top row.
        if (rowCompositions <= 1) {
            throw AssertionError("expected the rows in view to compose again, got $rowCompositions")
        }
    }
}

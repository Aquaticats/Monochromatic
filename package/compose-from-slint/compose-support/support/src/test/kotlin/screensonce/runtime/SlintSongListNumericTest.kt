// What: Robolectric checks for the player's song-list shape drawn over SlintListView and held against Slint's drawing.
// Why: the list support must show the same rows, playing bar, second line and playing tap as Slint, and hold at
// 200 percent text, in a right-to-left layout and for a screen reader and the keyboard.
package screensonce.runtime

// What: `androidx.compose.foundation.background` paints the case window white.
// Why: Slint's fixture draws a white window and the picture check reads the bar's pixel.
//
// In TS you'd write (pseudocode):
// ```ts
// import { background } from '@compose/foundation';
// ```
import androidx.compose.foundation.background
// What: `androidx.compose.foundation.layout.Box` and `requiredSize` fix the case window to Slint's size.
// Why: Slint's measurements are in a 320 by 260 logical pixel window.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.material3.LocalTextStyle` and `MaterialTheme` give the fixture's Inter font and colors.
// Why: Slint and Compose must measure the same font for row heights to agree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalTextStyle, MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.LocalTextStyle
import androidx.compose.material3.MaterialTheme
// What: `androidx.compose.runtime.CompositionLocalProvider`, `mutableStateOf`, `getValue` and `setValue` set scale and direction.
// Why: the text-size and right-to-left cases change the same locals the device sets.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CompositionLocalProvider, getValue, mutableStateOf, setValue } from '@compose/runtime';
// ```
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier` attaches the case window's size, background and test tag.
// Why: the test reads the window root's bounds.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
// What: `androidx.compose.ui.graphics.Color` fills the white case window.
// Why: the fixture draws a white window behind its rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color
// What: `androidx.compose.ui.platform.LocalDensity` and `LocalLayoutDirection` set the text scale and reading direction.
// Why: the 200 percent and right-to-left cases use the same locals Android uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity, LocalLayoutDirection } from '@compose/ui';
// ```
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
// What: `androidx.compose.ui.platform.testTag` finds the case window, list, rows, texts and bar.
// Why: bounds and semantics are read through the tags the test gives the drawn tree.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from '@compose/ui';
// ```
import androidx.compose.ui.platform.testTag
// What: `androidx.compose.ui.semantics` reads the list count, row label, state and actions.
// Why: a screen reader hears the list and each song row once, with "Current track" on the playing row.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CollectionInfo, SemanticsProperties, getOrNull } from '@compose/ui/semantics';
// ```
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
// What: `androidx.compose.ui.test` drives taps, finds nodes and captures the picture.
// Why: the test acts through the accessibility nodes and real gestures a listener uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import { assertCountEquals, captureToImage, onAllNodesWithText, onNodeWithTag, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.graphics.asAndroidBitmap
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertHasNoClickAction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
// What: `androidx.compose.ui.text.TextStyle` sets the shared Inter font and line settings.
// Why: both engines measure with the same font file.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TextStyle } from '@compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle
// What: `androidx.compose.ui.unit` builds the test density, direction and units.
// Why: mdpi dp equals Slint logical pixels in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Density, LayoutDirection, TextUnit, dp, sp } from '@compose/ui/unit';
// ```
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
// What: `java.io.File` and `org.json.JSONObject` read Slint's measured numbers from the fixture file.
// Why: Slint's own drawing supplies every expected number.
//
// In TS you'd write (pseudocode):
// ```ts
// // Node fs and JSON.parse
// ```
import java.io.File
import java.util.Locale
import kotlin.math.abs
import org.json.JSONObject
// What: `org.junit.*` and `Robolectric` annotations run the Compose test on the real renderer.
// Why: bounds, pixels and semantics come from native graphics and talkback's tree.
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

// What: `SongListBox` holds one measured element's bounds from Slint.
// Why: the test compares each drawn element with these four numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// type SongListBox = { x: number; y: number; width: number; height: number };
// ```
private data class SongListBox(
    val x: Float,
    val y: Float,
    val width: Float,
    val height: Float,
)

// What: `SongListFixture` holds one song-list fixture's measured rows and named elements.
// Why: the Compose screen is checked against the same rows and elements Slint drew.
//
// In TS you'd write (pseudocode):
// ```ts
// type SongListFixture = { width: number; height: number; rows: SongListBox[]; elements: Record<string, SongListBox[]> };
// ```
private data class SongListFixture(
    val width: Float,
    val height: Float,
    val rows: List<SongListBox>,
    val elements: Map<String, List<SongListBox>>,
)

// What: `songListBox` reads one `{x, y, width, height}` object from the measurement file.
// Why: every expected bound comes from the same file shape.
//
// In TS you'd write (pseudocode):
// ```ts
// function songListBox(o: any): SongListBox { return { x: o.x, y: o.y, width: o.width, height: o.height }; }
// ```
private fun songListBox(o: JSONObject): SongListBox = SongListBox(
    x = o.getDouble("x").toFloat(),
    y = o.getDouble("y").toFloat(),
    width = o.getDouble("width").toFloat(),
    height = o.getDouble("height").toFloat(),
)

// What: `loadSongListFixture` reads Slint's song-list measurements from the fixtures folder.
// Why: the expected numbers are a committed capture of slint-viewer's drawing.
//
// In TS you'd write (pseudocode):
// ```ts
// function loadSongListFixture(): SongListFixture { return JSON.parse(readFileSync(join(repoRoot, 'package/compose-from-slint/compose-support/fixtures/slint_song_list_measurements.json'), 'utf8'))['player_song_list.slint']; }
// ```
private fun loadSongListFixture(): SongListFixture {
    val path = File(
        flexboxRepositoryRoot(),
        "package/compose-from-slint/compose-support/fixtures/slint_song_list_measurements.json",
    )
    val root = JSONObject(path.readText()).getJSONObject("player_song_list.slint")
    val rowsArray = root.getJSONArray("rows")
    val rows = ArrayList<SongListBox>()
    for (index in 0 until rowsArray.length()) {
        rows.add(songListBox(rowsArray.getJSONObject(index)))
    }
    val elementsObject = root.getJSONObject("elements")
    val elements = HashMap<String, List<SongListBox>>()
    for (key in elementsObject.keys()) {
        val array = elementsObject.getJSONArray(key)
        val boxes = ArrayList<SongListBox>()
        for (index in 0 until array.length()) {
            boxes.add(songListBox(array.getJSONObject(index)))
        }
        elements[key] = boxes
    }
    return SongListFixture(
        width = root.getDouble("width").toFloat(),
        height = root.getDouble("height").toFloat(),
        rows = rows,
        elements = elements,
    )
}

// What: `assertSongClose` compares one measured number with Slint's expected number.
// Why: a failure names the tag, the field and both numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertSongClose(label: string, actual: number, expected: number, tolerance: number): void { if (Math.abs(actual - expected) > tolerance) throw new Error(...); }
// ```
private fun assertSongClose(
    label: String,
    actual: Float,
    expected: Float,
    tolerance: Float,
) {
    if (abs(actual - expected) > tolerance) {
        throw AssertionError(
            String.format(
                Locale.ROOT,
                "%s: expected %.2f, measured %.2f (difference %.2f)",
                label,
                expected,
                actual,
                abs(actual - expected),
            ),
        )
    }
}

// What: `collectSemanticsTags` walks a semantics tree in traversal order and collects test tags.
// Why: the screen-reader order of the rows and the list is the traversal order of the tagged nodes.
//
// In TS you'd write (pseudocode):
// ```ts
// function collectSemanticsTags(node: SemanticsNode, out: string[]) { const tag = node.config.getOrNull(TestTag); if (tag) out.push(tag); node.children.forEach(c => collectSemanticsTags(c, out)); }
// ```
private fun collectSemanticsTags(
    node: SemanticsNode,
    out: MutableList<String>,
) {
    val tag = node.config.getOrNull(SemanticsProperties.TestTag)
    if (tag != null) out.add(tag)
    for (child in node.children) {
        collectSemanticsTags(child, out)
    }
}

// What: `SlintSongListNumericTest` draws the invented song list and checks Slint's numbers and a listener's actions.
// Why: the list support serves the player's track pane, so rows, bar, text size, reading direction and screen reader matter.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner::class) class SlintSongListNumericTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w1200dp-h1200dp-mdpi")
class SlintSongListNumericTest {
    // What: `rule` starts the Compose test activity that draws the case.
    // Why: bounds, pixels and semantics come from the real renderer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `songListMatchesSlintsRowsTextsBarAndListNumbers` compares the drawn song list with Slint's measurements.
    // Why: the rows, their heights from the wrapped name, the second line and the playing bar must match Slint's drawing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('song list matches Slint', () => { ... });
    // ```
    @Test
    fun songListMatchesSlintsRowsTextsBarAndListNumbers() {
        // Slint's measured fixture.
        val fixture = loadSongListFixture()
        // The shared Inter font family.
        val fontFamily = flexboxSharedFontFamily()
        // The list state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(inherited.density, 1f),
                        LocalLayoutDirection provides LayoutDirection.Ltr,
                    ) {
                        val metrics = rememberSlintTextMetrics()
                        Box(
                            Modifier
                                .requiredSize(fixture.width.dp, fixture.height.dp)
                                .background(Color.White)
                                .testTag("song-root"),
                        ) {
                            listState = rememberSlintListViewState()
                            DrawPlayerSongList(
                                metrics = metrics,
                                listState = listState,
                                rightToLeft = false,
                                onPlay = { },
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("song-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // Every row has Slint's place and height.
        for ((index, expected) in fixture.rows.withIndex()) {
            val bounds = rule.onNodeWithTag("row-$index", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            assertSongClose("row $index x", bounds.left - root.left, expected.x, 1.25f)
            assertSongClose("row $index y", bounds.top - root.top, expected.y, 4f)
            assertSongClose("row $index width", bounds.width, expected.width, 1.25f)
            assertSongClose("row $index height", bounds.height, expected.height, 4f)
        }
        // Every title and second line sits where Slint drew it.
        val titles = fixture.elements.getValue("title-text")
        val lines = fixture.elements.getValue("supporting-text")
        for (index in fixture.rows.indices) {
            val title = rule.onNodeWithTag("title-$index", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            assertSongClose("title $index x", title.left - root.left, titles[index].x, 1.25f)
            assertSongClose("title $index y", title.top - root.top, titles[index].y, 4f)
            assertSongClose("title $index width", title.width, titles[index].width, 1.25f)
            assertSongClose("title $index height", title.height, titles[index].height, 4f)
            val line = rule.onNodeWithTag("line-$index", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
            assertSongClose("line $index x", line.left - root.left, lines[index].x, 1.25f)
            assertSongClose("line $index y", line.top - root.top, lines[index].y, 4f)
            assertSongClose("line $index width", line.width, lines[index].width, 1.25f)
            assertSongClose("line $index height", line.height, lines[index].height, 4f)
        }
        // The playing row carries its bar where Slint draws it.
        val bar = rule.onNodeWithTag("bar-2", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val expectedBar = fixture.elements.getValue("current-bar")[0]
        assertSongClose("bar x", bar.left - root.left, expectedBar.x, 1.25f)
        assertSongClose("bar y", bar.top - root.top, expectedBar.y, 4f)
        assertSongClose("bar width", bar.width, expectedBar.width, 0.75f)
        assertSongClose("bar height", bar.height, expectedBar.height, 4f)
        // The live list projections use logical pixels and the same measured heights.
        val measuredTotal = listState.contentHeight
        assertSongClose("content height", measuredTotal, fixture.rows.sumOf { it.height.toDouble() }.toFloat(), 4f)
        assertSongClose("visible height", listState.visibleHeight, fixture.height, 1.25f)
        assertSongClose("viewport width", listState.viewportWidth, fixture.width, 1.25f)
        assertSongClose("viewport y", listState.viewportY, 0f, 1f)
    }

    // What: `playingBarIsDrawnATapPlaysAndTalkBackHearsEachRowOnce` draws, taps and reads the list's semantics.
    // Why: a listener sees the bar, plays a song by tapping it and hears one label per row with "Current track".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('bar, tap and TalkBack', () => { ... });
    // ```
    @Test
    fun playingBarIsDrawnATapPlaysAndTalkBackHearsEachRowOnce() {
        // The shared Inter font family.
        val fontFamily = flexboxSharedFontFamily()
        // The library index the play callback received.
        var played = -1
        // The list state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val metrics = rememberSlintTextMetrics()
                    Box(
                        Modifier
                            .requiredSize(320.dp, 260.dp)
                            .background(Color.White)
                            .testTag("song-root"),
                    ) {
                        listState = rememberSlintListViewState()
                        DrawPlayerSongList(
                            metrics = metrics,
                            listState = listState,
                            rightToLeft = false,
                            onPlay = { index -> played = index },
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("song-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The playing row's bar is drawn in its color, while the plain row above has no such pixel.
        val picture = rule.onNodeWithTag("song-root", useUnmergedTree = true).captureToImage()
        val bitmap = picture.asAndroidBitmap()
        val playingRow = rule.onNodeWithTag("row-2", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val plainRow = rule.onNodeWithTag("row-1", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val barPixel = bitmap.getPixel(2, (playingRow.top - root.top).toInt() + 12)
        val plainPixel = bitmap.getPixel(2, (plainRow.top - root.top).toInt() + 12)
        if (barPixel != android.graphics.Color.rgb(0x1B, 0x4F, 0x8A)) {
            throw AssertionError("the playing bar pixel was ${Integer.toHexString(barPixel)}")
        }
        if (plainPixel == android.graphics.Color.rgb(0x1B, 0x4F, 0x8A)) {
            throw AssertionError("a plain row drew the playing bar color")
        }
        // The current row background is drawn on the playing row and not on the plain row.
        val playingFill = bitmap.getPixel(40, (playingRow.top - root.top).toInt() + 12)
        val plainFill = bitmap.getPixel(40, (plainRow.top - root.top).toInt() + 12)
        if (playingFill != android.graphics.Color.rgb(0xDD, 0xE8, 0xF5)) {
            throw AssertionError("the playing row fill was ${Integer.toHexString(playingFill)}")
        }
        if (plainFill == android.graphics.Color.rgb(0xDD, 0xE8, 0xF5)) {
            throw AssertionError("a plain row drew the playing row fill")
        }
        // TalkBack finds the list with its row count and a vertical scroll range.
        val listNode = rule.onNodeWithTag("song-list", useUnmergedTree = true).fetchSemanticsNode()
        val collection = listNode.config.getOrNull(SemanticsProperties.CollectionInfo)
        if (collection != CollectionInfo(4, 1)) {
            throw AssertionError("the song list should announce 4 rows in one column, was $collection")
        }
        if (listNode.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange) == null) {
            throw AssertionError("the song list should announce a vertical scroll range")
        }
        // Rows are read in declaration order.
        val tags = ArrayList<String>()
        collectSemanticsTags(listNode, tags)
        val rowTags = tags.filter { it.startsWith("row-") }
        if (rowTags != listOf("row-0", "row-1", "row-2", "row-3")) {
            throw AssertionError("the song rows should be read in order, were $rowTags")
        }
        // A row speaks its label once and the drawn texts add no second reading.
        val paperRow = rule.onNodeWithContentDescription("Paper Harbour, 2:10").fetchSemanticsNode()
        val description = paperRow.config.getOrNull(SemanticsProperties.ContentDescription)
        if (description != listOf("Paper Harbour, 2:10")) {
            throw AssertionError("the row label should be heard once, was $description")
        }
        rule.onAllNodesWithText("Paper Harbour").assertCountEquals(0)
        val currentRow = rule.onNodeWithContentDescription("Moss and Lantern, 3:45").fetchSemanticsNode()
        val stateText = currentRow.config.getOrNull(SemanticsProperties.StateDescription)
        if (stateText != "Current track") {
            throw AssertionError("the playing row should say Current track, was $stateText")
        }
        // A heading row is not a touch target; a track row taps to play.
        rule.onNodeWithTag("row-0", useUnmergedTree = true).assertHasNoClickAction()
        rule.onNodeWithContentDescription("Paper Harbour, 2:10").performClick()
        rule.waitForIdle()
        if (played != 1) {
            throw AssertionError("tapping the first song should play index 1, was $played")
        }
    }

    // What: `rightToLeftPutsThePlayingBarOnTheRightEdge` draws the song list in a right-to-left layout.
    // Why: a listener reading right to left sees the playing bar at the row's end edge and the rows whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('right to left song list', () => { ... });
    // ```
    @Test
    fun rightToLeftPutsThePlayingBarOnTheRightEdge() {
        // The shared Inter font family.
        val fontFamily = flexboxSharedFontFamily()
        // The list state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(inherited.density, 1f),
                        LocalLayoutDirection provides LayoutDirection.Rtl,
                    ) {
                        val metrics = rememberSlintTextMetrics()
                        Box(
                            Modifier
                                .requiredSize(320.dp, 260.dp)
                                .background(Color.White)
                                .testTag("song-root"),
                        ) {
                            listState = rememberSlintListViewState()
                            DrawPlayerSongList(
                                metrics = metrics,
                                listState = listState,
                                rightToLeft = true,
                                onPlay = { },
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("song-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        val bar = rule.onNodeWithTag("bar-2", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertSongClose("rtl bar width", bar.width, 4f, 0.75f)
        assertSongClose("rtl bar right edge", bar.right - root.left, 320f, 1.25f)
        val row = rule.onNodeWithTag("row-1", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertSongClose("rtl row width", row.width, 320f, 1.25f)
        assertSongClose("rtl row height", row.height, 61f, 4f)
    }

    // What: `largerTextGrowsRowsKeepsTheTopRowAndKeyboardWritesScroll` checks 200 percent text and scroll calls.
    // Why: at a larger text size the rows remeasure taller, the top row stays, and keyboard page calls move the list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('200 percent text and keyboard scrolling', () => { ... });
    // ```
    @Test
    fun largerTextGrowsRowsKeepsTheTopRowAndKeyboardWritesScroll() {
        // The shared Inter font family.
        val fontFamily = flexboxSharedFontFamily()
        // The device text scale, 1 at default and 2 at 200 percent.
        val fontScale = mutableStateOf(1f)
        // The list state created by the composition under test.
        lateinit var listState: SlintListViewState
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalTextStyle provides TextStyle(
                        fontFamily = fontFamily,
                        letterSpacing = 0.sp,
                        lineHeight = TextUnit.Unspecified,
                    ),
                ) {
                    val inherited = LocalDensity.current
                    CompositionLocalProvider(
                        LocalDensity provides Density(inherited.density, fontScale.value),
                        LocalLayoutDirection provides LayoutDirection.Ltr,
                    ) {
                        val metrics = rememberSlintTextMetrics()
                        Box(
                            Modifier
                                .requiredSize(320.dp, 160.dp)
                                .background(Color.White)
                                .testTag("song-root"),
                        ) {
                            listState = rememberSlintListViewState()
                            DrawPlayerSongList(
                                metrics = metrics,
                                listState = listState,
                                rightToLeft = false,
                                onPlay = { },
                            )
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
        val root = rule.onNodeWithTag("song-root", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        // The keyboard ring reveals row 3: the last row's bottom meets the viewport bottom.
        rule.runOnIdle { listState.ensureRowVisible(3, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        val row3 = rule.onNodeWithTag("row-3", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertSongClose("revealed row bottom", row3.bottom - root.top, 160f, 2f)
        // End writes min(0, viewport - content height): the last row's bottom meets the viewport bottom.
        rule.runOnIdle { listState.contentY = minOf(0f, listState.visibleHeight - listState.contentHeight) }
        rule.waitForIdle()
        val row3AtEnd = rule.onNodeWithTag("row-3", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertSongClose("End last row bottom", row3AtEnd.bottom - root.top, 160f, 2f)
        // Go back to the top and reveal row 1, whose top can align to the viewport top.
        rule.runOnIdle { listState.contentY = 0f }
        rule.waitForIdle()
        rule.runOnIdle { listState.ensureRowVisible(1, SlintScrollBehavior.Instant) }
        rule.waitForIdle()
        if (listState.firstVisibleItemIndex != 1) {
            throw AssertionError("ensureRowVisible(1) should show row 1 first, was ${listState.firstVisibleItemIndex}")
        }
        val row1 = rule.onNodeWithTag("row-1", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot
        assertSongClose("revealed row top", row1.top - root.top, 0f, 1.5f)
        val heightBefore = row1.height
        // A heading and a long name both grow, so the whole content grows.
        val totalBefore = listState.contentHeight
        rule.runOnIdle { fontScale.value = 2f }
        rule.waitForIdle()
        val heightAfter = rule.onNodeWithTag("row-1", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot.height
        if (heightAfter <= heightBefore + 1f) {
            throw AssertionError("row 1 should grow at 200 percent text: before $heightBefore, after $heightAfter")
        }
        if (listState.contentHeight <= totalBefore + 1f) {
            throw AssertionError("the content should grow at 200 percent text: before $totalBefore, after ${listState.contentHeight}")
        }
        if (listState.firstVisibleItemIndex != 1) {
            throw AssertionError("row 1 should stay first at 200 percent text, was ${listState.firstVisibleItemIndex}")
        }
        val offset = listState.firstVisibleItemScrollOffset.toFloat()
        if (offset >= heightAfter) {
            throw AssertionError("offset $offset should stay inside row 1 height $heightAfter")
        }
    }
}

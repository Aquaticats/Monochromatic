// Counts what one scroll step of the song list composes, measures and draws in the window.

// What:     `package dev.monochromatic.musicplayer.wiring` places the scroll count test with the other wiring tests.
// Why:      The test renders the real player host under Robolectric and uses the shared invented-track fixtures.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `Box` and `requiredSize` give the host the window size a listener's screen offers.
// Why:      The list lays out rows only inside a bounded box, so the test needs a real window size.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
// What:     `MaterialTheme` supplies the theme the app's host expects.
// Why:      The host and its generated window draw under the app's Material theme.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from '@compose/material3';
// ```
import androidx.compose.material3.MaterialTheme
// What:     `Modifier`, `drawWithContent` and `layout` attach the outside-list counters to the test box.
// Why:      A draw or layout pass reaching the box means the window outside the list was measured or drawn again.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, drawWithContent, layout } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.layout.layout
// What:     `SemanticsActions` and `performSemanticsAction` scroll the list by exact pixel amounts.
// Why:      The test needs a step shorter than a row, exactly one row, and one page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SemanticsActions, performSemanticsAction } from '@compose/ui-test';
// ```
import androidx.compose.ui.semantics.SemanticsActions
// What:     `createAndroidComposeRule` hosts the host in a real activity whose Back dispatcher the menu case presses.
// Why:      The real renderer and layout pass produce the counts, and Back is system Back.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createAndroidComposeRule } from '@compose/ui-test-junit4';
// ```
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
// What:     `ComponentActivity` is the empty activity the rule launches.
// Why:      Its Back dispatcher delivers system Back to the song menu.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ComponentActivity } from 'androidx/activity';
// ```
import androidx.activity.ComponentActivity
// What:     `ViewConfiguration` gives the platform's long-press time.
// Why:      A resting finger opens the menu only after that hold, not at a guessed time.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Android reports the long-press timeout.
// ```
import android.view.ViewConfiguration
// What:     `hasContentDescription`, `hasAnyAncestor` and `hasTestTag` find an open menu row.
// Why:      The test checks what a listener and a screen reader meet, not an internal flag.
//
// In TS you'd write (pseudocode):
// ```ts
// import { hasContentDescription, hasAnyAncestor, hasTestTag } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasClickAction
// What:     `onNodeWithTag` and `performScrollToIndex` find and reset the list between measured steps.
// Why:      Each step starts from the top so the row crossing count is exact.
//
// In TS you'd write (pseudocode):
// ```ts
// import { onNodeWithTag, performScrollToIndex } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.performTouchInput
// What:     `getUnclippedBoundsInRoot` reads the laid-out row height and list viewport height.
// Why:      The scroll deltas come from the actual drawing rather than a guessed number.
//
// In TS you'd write (pseudocode):
// ```ts
// import { getUnclippedBoundsInRoot } from '@compose/ui-test';
// ```
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import android.content.Context
import dev.monochromatic.musicplayer.CompositionTestHook
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.MEASURE_TAG
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.generated.support.SlintMeasurement
// What:     `TextLayoutRecord` is one text layout request with the characters, logical width and caller.
// Why:      The one-row assertion counts a row's text layouts and names the widths they used.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextLayoutRecord } from 'dev.monochromatic.musicplayer.generated.support';
// ```
import dev.monochromatic.musicplayer.generated.support.TextLayoutRecord
import dev.monochromatic.musicplayer.playerHost
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import org.robolectric.shadows.ShadowLog

/** Number of invented songs in the open folder, large enough that the list scrolls by rows and pages. */
private const val SCROLL_LIBRARY_SONGS: Int = 1_000

/** Name of the displayed folder all invented songs belong to. */
private const val SCROLL_FOLDER_NAME: String = "Lantern Harbour"

/** Width of the test window in dp, a cover-width phone shape the app supports. */
private const val SCROLL_WINDOW_WIDTH_DP: Int = 411

/** Height of the test window in dp. */
private const val SCROLL_WINDOW_HEIGHT_DP: Int = 891

/** Moves in which a finger is drawn over the list. */
private const val FINGER_MOVES: Int = 8

/** Steps without movement in which the host's start may still end; each waits until the composition is idle. */
private const val STILL_STEPS_AT_MOST: Int = 20

/** Longest wait for the page's first measures and read ahead to finish, in milliseconds. */
private const val READ_SETTLE_MS: Long = 10_000L

/** File name the menu heading shows for the first song. */
private val MENU_TITLE: String = titleOf(0) + ".mp3"

/** Every whole-window part whose composition the counter records. */
private val WHOLE_WINDOW_PARTS: List<String> = listOf(
    "wholeWindowFocus",
    "wholeWindowInsets",
    "wholeWindowDeck",
    "wholeWindowFirstStart",
    "wholeWindowFolders",
    "wholeWindowHeaders",
    "wholeWindowFrame",
    "wholeWindowMessages",
    "wholeWindowReadingOrder",
    "wholeWindowSongMenuAndFileDetails",
    "wholeWindowSearch",
    "wholeWindowSettings",
    "wholeWindowEditor",
    "wholeWindowSettingsPages",
    "wholeWindowDrawing",
    "wholeWindowTracks",
)

// What:     `@RunWith(...)` and `@Config(...)` run the cases under Robolectric at a fixed phone window size.
// Why:      Compose's real renderer needs the Android test runtime and a definite viewport.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('whole window scroll counts', () => { ... });
// ```
/** Counts the compositions, hand-over runs and outside-list passes of one scroll step in each frame. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class WholeWindowScrollCountsWiringTest {
    // What:     `composeTestRule` hosts the real player host in a test activity.
    // Why:      Only a real composition, layout and draw pass produces the numbers the rule checks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const composeTestRule = createComposeRule();
    // ```
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    // What:     `controller` drives a fake engine, so no native library or audio device is involved.
    // Why:      The host draws from the controller's state without needing real playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const controller = new PlayerController(new ReportingAudioEngine());
    // ```
    private val controller = PlayerController(ReportingAudioEngine())

    // What:     `@Before fun resetProcessState()` puts process-wide settings into the shape the host expects.
    // Why:      Robolectric keeps classes loaded across cases, so each case starts with its own template and sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // beforeEach(() => { saveTemplate(...); saveAutoPlay(false); SweepProgress.reset(); });
    // ```
    @Before
    fun resetProcessState() {
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    // What:     `@After fun finish()` stops the counting and closes the search host.
    // Why:      Other test classes share the process-wide counters and the controller's search service.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // afterEach(() => { CompositionTestHook.stop(); controller.searchHost?.close(); });
    // ```
    @After
    fun finish() {
        CompositionTestHook.stop()
        SlintMeasurement.stop()
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** Returns one thousand invented songs of the one displayed folder. */
    private fun scrollLibrary(): List<Track> = (0 until SCROLL_LIBRARY_SONGS).map { number ->
        Track(
            uri = "content://invented/scroll/document/$number",
            displayPath = "$SCROLL_FOLDER_NAME/${titleOf(number)}.mp3",
        )
    }

    /**
     * Shows the host with the invented library and returns the laid-out row height and list viewport height, in pixels.
     * The outside counter keeps the measure count in [0] and the draw count in [1] for the box around the host.
     */
    private fun showHost(outside: IntArray): Pair<Float, Float> {
        val library: List<Track> = scrollLibrary()
        controller.openLibrary(library)
        composeTestRule.setContent {
            MaterialTheme {
                Box(
                    modifier = Modifier
                        .requiredSize(width = SCROLL_WINDOW_WIDTH_DP.dp, height = SCROLL_WINDOW_HEIGHT_DP.dp)
                        .layout { measurable, constraints ->
                            outside[0] += 1
                            val placeable = measurable.measure(constraints)
                            layout(placeable.width, placeable.height) { placeable.place(0, 0) }
                        }
                        .drawWithContent {
                            outside[1] += 1
                            drawContent()
                        },
                ) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        // The page's measure pass and the first read ahead finish before any measured step, so their answers cannot
        // compose the host during a step.
        composeTestRule.waitUntil(READ_SETTLE_MS) {
            /** What the measure reads have logged so far. */
            val lines: List<String> = ShadowLog.getLogsForTag(MEASURE_TAG).map { entry -> entry.msg }
            lines.any { line -> line.startsWith("page measures are complete") } &&
                lines.any { line -> line == "scroll read ahead done" } &&
                controller.uiState.measures.size == SCROLL_LIBRARY_SONGS
        }
        composeTestRule.waitForIdle()
        /** Bounds of the first shown row, whose height is one scroll row. */
        val rowHeight: Float = composeTestRule.onNode(rowNamed(titleOf(0)), useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot.height
        /** Bounds of the list viewport, which is one page. */
        val pageHeight: Float = composeTestRule.onNodeWithTag(TRACK_LIST_TAG).fetchSemanticsNode().boundsInRoot.height
        return rowHeight to pageHeight
    }

    /** Scrolls the list to its top before one measured step. */
    private fun prepareStep() {
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performScrollToIndex(0)
        composeTestRule.waitForIdle()
    }

    /** Runs one measured scroll step and prints its whole count table, returning the live counters. */
    private fun measureStep(
        label: String,
        deltaPx: Float,
        outside: IntArray,
    ): StepCounts = measure(label = label, outside = outside) {
        composeTestRule.onNodeWithTag(TRACK_LIST_TAG).performSemanticsAction(SemanticsActions.ScrollBy) { scroll ->
            scroll(0f, deltaPx)
        }
    }

    /** Runs [step] with every counter on and prints its whole count table, returning the live counters. */
    private fun measure(
        label: String,
        outside: IntArray,
        step: () -> Unit,
    ): StepCounts {
        outside[0] = 0
        outside[1] = 0
        CompositionTestHook.reset()
        SlintMeasurement.reset()
        step()
        composeTestRule.waitForIdle()
        CompositionTestHook.stop()
        SlintMeasurement.stop()
        val appCounts: Map<String, Int> = CompositionTestHook.snapshot()
        val generatedCounts: Map<String, Long> = SlintMeasurement.compositionCounts()
        val textLayouts: List<TextLayoutRecord> = SlintMeasurement.textLayouts()
        println("PERF scroll-counts $label outsideMeasures=${outside[0]} outsideDraws=${outside[1]}")
        println("PERF scroll-counts $label composedInsideMeasuring=${SlintMeasurement.compositionsInsideMeasuring}")
        println("PERF scroll-counts $label textLayouts=${textLayouts.size}")
        for (layout in textLayouts) {
            println("PERF scroll-counts $label text-layout origin=${layout.origin} width=${layout.width} text=${layout.text}")
        }
        for ((name, value) in appCounts.toSortedMap()) {
            println("PERF scroll-counts $label app $name=$value")
        }
        for ((name, value) in generatedCounts.toSortedMap()) {
            println("PERF scroll-counts $label generated $name=$value")
        }
        return StepCounts(
            app = appCounts,
            generated = generatedCounts,
            outsideMeasures = outside[0],
            outsideDraws = outside[1],
            insideMeasuring = SlintMeasurement.compositionsInsideMeasuring,
            textLayouts = textLayouts,
        )
    }

    /**
     * Waits until nothing composes while nothing moves.
     *
     * The host reads files in the background as it starts, and an answer that arrives during the first step would count as
     * the scroll's doing.
     */
    private fun waitUntilTheStartIsOver(outside: IntArray) {
        repeat(STILL_STEPS_AT_MOST) {
            if (appCount(measureStep("still", deltaPx = 0f, outside = outside), "playerHost") == 0) {
                return
            }
        }
        throw AssertionError("the host still composes after $STILL_STEPS_AT_MOST steps in which nothing moved")
    }

    /** Counts of one measured step. */
    private data class StepCounts(
        /** Composition and hand-over counts of the app's own composables. */
        val app: Map<String, Int>,
        /** Composition counts of generated components. */
        val generated: Map<String, Long>,
        /** Measure passes that reached the box around the host. */
        val outsideMeasures: Int,
        /** Draw passes that reached the box around the host. */
        val outsideDraws: Int,
        /** Generated components whose children were composed while measuring, each at the cost of a composition. */
        val insideMeasuring: Long,
        /** Every row text layout requested while this step ran, with its logical width and caller. */
        val textLayouts: List<TextLayoutRecord>,
    )

    /** Returns the count of [name] in the app's recorded compositions. */
    private fun appCount(counts: StepCounts, name: String): Int = counts.app[name] ?: 0

    /** Returns the count of [name] in the app's recorded hand-over runs. */
    private fun handCount(counts: StepCounts, namePart: String): Int =
        counts.app.filterKeys { key -> key.startsWith("handToWindow:") && key.contains(namePart) }.values.sum()

    /** Returns every whole-window part's composition count in [counts]. */
    private fun partCounts(counts: StepCounts): Map<String, Int> =
        WHOLE_WINDOW_PARTS.associateWith { name -> appCount(counts, name) }

    /** Fails when any whole-window part or host composed at all in [counts]. */
    private fun assertHostComposedNothing(counts: StepCounts, label: String) {
        assertEquals("$label: playerHost composed", 0, appCount(counts, "playerHost"))
        for ((name, count) in partCounts(counts)) {
            assertEquals("$label: $name composed", 0, count)
        }
        assertEquals("$label: AppWindow composed", 0L, counts.generated["AppWindow"] ?: 0L)
        assertEquals("$label: trackListPane composed", 0, appCount(counts, "trackListPane"))
    }

    /** Checks that the generated window composes nothing and draws or measures nothing outside the list on these steps. */
    @Test(timeout = CASE_LIMIT_MS)
    fun scrollStepsOfTheGeneratedWindowComposeOnlyNewRows() {
        val outside = intArrayOf(0, 0)
        val (rowHeight, pageHeight) = showHost(outside)
        prepareStep()
        waitUntilTheStartIsOver(outside)
        // A step shorter than one row crosses no boundary and must compose nothing.
        val withinRow = measureStep("within-row", deltaPx = rowHeight / 2f, outside = outside)
        assertHostComposedNothing(withinRow, label = "within-row")
        assertEquals("within-row: no row composed", 0, appCount(withinRow, "trackRow"))
        assertEquals("within-row: no heading composed", 0, appCount(withinRow, "headingRow"))
        assertEquals("within-row: no hand-over block ran", 0, handCount(withinRow, "handToWindow"))
        assertEquals("within-row: window outside the list measured", 0, withinRow.outsideMeasures)
        assertEquals("within-row: window outside the list drew", 0, withinRow.outsideDraws)
        assertEquals("within-row: window root measured", 0, appCount(withinRow, "windowRoot:measure"))
        assertEquals("within-row: window root drew", 0, appCount(withinRow, "windowRoot:draw"))
        // A step of exactly one row brings one row into view and composes that row alone.
        prepareStep()
        val oneRow = measureStep("one-row", deltaPx = rowHeight, outside = outside)
        assertHostComposedNothing(oneRow, label = "one-row")
        assertEquals("one-row: exactly the entering row composed", 1, appCount(oneRow, "trackRow"))
        assertTrue(
            "one-row: only the row itself may wait for its bounds, and ${oneRow.insideMeasuring} components did",
            oneRow.insideMeasuring <= appCount(oneRow, "trackRow"),
        )
        for (part in listOf("StateLayer", "FocusRing")) {
            assertTrue(
                "one-row: $part of the entering row composed ${oneRow.generated[part]} times",
                (oneRow.generated[part] ?: 0L) <= appCount(oneRow, "trackRow"),
            )
        }
        // The entering row's own texts, named by the characters their layout records carry.
        val rowTexts: Set<String> = oneRow.textLayouts.map { layout -> layout.text }.toSet()
        assertTrue(
            "one-row: ${oneRow.textLayouts.size} text layouts for ${rowTexts.size} row texts, " +
                "with ${oneRow.textLayouts.count { layout -> layout.origin == "natural" }} natural widths",
            oneRow.textLayouts.size <= rowTexts.size + 1,
        )
        assertEquals("one-row: no heading composed", 0, appCount(oneRow, "headingRow"))
        assertEquals("one-row: no hand-over block ran", 0, handCount(oneRow, "handToWindow"))
        assertEquals("one-row: window outside the list measured", 0, oneRow.outsideMeasures)
        assertEquals("one-row: window outside the list drew", 0, oneRow.outsideDraws)
        assertEquals("one-row: window root measured", 0, appCount(oneRow, "windowRoot:measure"))
        assertEquals("one-row: window root drew", 0, appCount(oneRow, "windowRoot:draw"))
        // A page step composes its entering rows and still nothing outside the list.
        prepareStep()
        val onePage = measureStep("one-page", deltaPx = pageHeight, outside = outside)
        assertHostComposedNothing(onePage, label = "one-page")
        assertEquals("one-page: no hand-over block ran", 0, handCount(onePage, "handToWindow"))
        assertEquals("one-page: window outside the list measured", 0, onePage.outsideMeasures)
        assertEquals("one-page: window outside the list drew", 0, onePage.outsideDraws)
        assertEquals("one-page: window root measured", 0, appCount(onePage, "windowRoot:measure"))
        assertEquals("one-page: window root drew", 0, appCount(onePage, "windowRoot:draw"))
    }

    /**
     * A finger that is put down and drawn up the list composes no part of the window but the rows.
     *
     * On a tablet one frame near the start of every swipe took five times as long as it may, because the touch or the
     * start of the scroll composed the whole window once. The steps by command do not touch the screen and stayed silent.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFingerThatScrollsTheListComposesOnlyRows() {
        val outside = intArrayOf(0, 0)
        val (rowHeight, _) = showHost(outside)
        prepareStep()
        waitUntilTheStartIsOver(outside)
        val list = composeTestRule.onNodeWithTag(TRACK_LIST_TAG)
        for (swipe in listOf("first", "second", "third")) {
            assertHostComposedNothing(
                // The finger moves at once: one that rests opens the song menu.
                measure(label = "$swipe finger drawn", outside = outside) {
                    list.performTouchInput {
                        down(center)
                        repeat(FINGER_MOVES) { moveBy(Offset(0f, -rowHeight / FINGER_MOVES * 2f)) }
                    }
                },
                label = "$swipe finger drawn",
            )
            assertHostComposedNothing(
                measure(label = "$swipe finger up", outside = outside) { list.performTouchInput { up() } },
                label = "$swipe finger up",
            )
        }
    }

    /** Opens the song menu on a row by resting the finger on it, as a listener does. */
    private fun restFingerOnRow(title: String) {
        /** The row the finger rests on, found by its spoken title. */
        val row = composeTestRule.onNode(rowNamed(title), useUnmergedTree = true)
        row.performTouchInput { down(center) }
        composeTestRule.mainClock.advanceTimeBy(ViewConfiguration.getLongPressTimeout().toLong() + 100L)
        composeTestRule.waitForIdle()
        row.performTouchInput { up() }
        composeTestRule.waitForIdle()
    }

    /** Whether the song menu of the first song is drawn now, judged by its Play row being on screen. */
    private fun menuIsOpen(): Boolean =
        composeTestRule.onAllNodes(
            hasContentDescription("Play", substring = true) and hasClickAction() and
                hasAnyAncestor(hasContentDescription(MENU_TITLE)),
        ).fetchSemanticsNodes().isNotEmpty()

    /**
     * A resting finger opens only the song menu, and Back closes only the song menu.
     *
     * Opening the menu changes the host's menu state, so the host composes once; the player panel and the
     * whole-window parts around the menu must not compose at all.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aRestingFingerOpensTheMenuAndBackClosesItWithoutComposingThePlayerPanel() {
        /** Measure and draw counts of the box around the host, kept in [0] and [1]. */
        val outside = intArrayOf(0, 0)
        showHost(outside)
        prepareStep()
        waitUntilTheStartIsOver(outside)
        /** Composition counts of the long press that opens the menu and its animation. */
        val opened = measure(label = "resting finger opens the menu", outside = outside) {
            restFingerOnRow(titleOf(0))
        }
        assertTrue("the resting finger opened the menu", menuIsOpen())
        /** Composition counts of the system Back that closes the menu. */
        val closed = measure(label = "Back closes the menu", outside = outside) {
            composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        }
        assertTrue("Back closed the menu", !menuIsOpen())
        assertEquals("opening: playerHost composed once", 1, appCount(opened, "playerHost"))
        assertEquals(
            "opening: the menu part composed once",
            1,
            appCount(opened, "wholeWindowSongMenuAndFileDetails"),
        )
        for ((name, count) in partCounts(opened)) {
            if (name != "wholeWindowSongMenuAndFileDetails") {
                assertEquals("opening: $name composed", 0, count)
            }
        }
        assertEquals("opening: AppWindow composed", 0L, opened.generated["AppWindow"] ?: 0L)
        assertEquals("opening: TransportDeck composed", 0L, opened.generated["TransportDeck"] ?: 0L)
        assertEquals("opening: DeckAsAButton composed", 0L, opened.generated["DeckAsAButton"] ?: 0L)
        assertTrue("opening: TrackMenu composed", (opened.generated["TrackMenu"] ?: 0L) >= 1L)
        assertEquals("closing: playerHost composed once", 1, appCount(closed, "playerHost"))
        assertEquals(
            "closing: the menu part composed once",
            1,
            appCount(closed, "wholeWindowSongMenuAndFileDetails"),
        )
        for ((name, count) in partCounts(closed)) {
            if (name != "wholeWindowSongMenuAndFileDetails") {
                assertEquals("closing: $name composed", 0, count)
            }
        }
        assertEquals("closing: AppWindow composed", 0L, closed.generated["AppWindow"] ?: 0L)
        assertEquals("closing: TransportDeck composed", 0L, closed.generated["TransportDeck"] ?: 0L)
        assertEquals("closing: DeckAsAButton composed", 0L, closed.generated["DeckAsAButton"] ?: 0L)
        assertEquals("closing: TrackMenu composed", 0L, closed.generated["TrackMenu"] ?: 0L)
    }
}

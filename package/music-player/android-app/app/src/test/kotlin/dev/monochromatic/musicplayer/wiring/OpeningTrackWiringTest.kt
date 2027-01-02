// A track that is being opened says so on its row without moving anything, and the message about one that never
// opened is whole in every form of the screen, up to the largest font.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.text.TextLayoutResult
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.HeldOpenEngine
import dev.monochromatic.musicplayer.LOADING_NOTICE_DELAY_MS
import dev.monochromatic.musicplayer.LoadFailure
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TRACK_LOAD_ERROR_ID
import dev.monochromatic.musicplayer.feedbackPartTag
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The largest font size Android's settings offer. */
private const val LARGEST_FONT: Float = 2.0f

/** A file name as long as the message keeps one, so its first line wraps as far as it ever does. */
private const val LONG_NAME: String = "A very long track name that goes on and on and on.flac"

private const val BLOCKED_ROW: String = "Pz silent"

/** End inset of a row's text in a pane without a crease, and the circle's side, both as the list draws them. */
private const val ROW_INSET_DP: Float = 16f
private const val CIRCLE_DP: Float = 12f

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class OpeningTrackWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val engine = HeldOpenEngine()

    private val controller = PlayerController(engine)

    private fun show(second: String) {
        controller.openLibrary(
            listOf(
                Track(uri = "content://media/1", displayPath = "Alpha/Playing.mp3"),
                Track(uri = "content://media/2", displayPath = "Alpha/$second"),
            ),
        )
        controller.playIndex(0)
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    private fun waitingRows(): Int = composeTestRule
        .onAllNodes(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Opening"))
        .fetchSemanticsNodes()
        .size

    /** Where the list and the deck show [text]; the message about a failed track names it too and is left out. */
    private fun boundsOf(text: String): List<Rect> {
        /** Bounds of drawn row titles whose row's one spoken name holds [text]. */
        val rows = composeTestRule
            .onAllNodes(
                hasTestTag("title-text") and hasAnyAncestor(hasContentDescription(text, substring = true)),
                useUnmergedTree = true,
            )
            .fetchSemanticsNodes()
            .map { node -> node.boundsInRoot }
        /** Bounds of drawn texts outside the feedback message that hold [text]. */
        val texts = composeTestRule
            .onAllNodes(
                hasText(text, substring = true) and !hasTestTag(feedbackPartTag(TRACK_LOAD_ERROR_ID)),
                useUnmergedTree = true,
            )
            .fetchSemanticsNodes()
            .map { node -> node.boundsInRoot }
        return rows + texts
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theTappedRowSaysItIsBeingOpenedAndNothingMoves() {
        show(second = "$BLOCKED_ROW.mp3")
        composeTestRule.waitForIdle()
        val rowsBefore: List<Rect> = boundsOf(BLOCKED_ROW)
        val playingBefore: List<Rect> = boundsOf("Playing")
        assertEquals(0, waitingRows())
        composeTestRule.runOnIdle { controller.activateRow(1, autoPlayOnSelect = true) }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { waitingRows() == 1 }
        assertEquals("rows saying they are being opened", 1, waitingRows())
        assertEquals("the tapped row moved", rowsBefore, boundsOf(BLOCKED_ROW))
        assertEquals("the playing track's texts moved", playingBefore, boundsOf("Playing"))
        composeTestRule.runOnIdle { engine.fail() }
        composeTestRule.waitForIdle()
        assertEquals(0, waitingRows())
    }

    private fun circles(): Int = composeTestRule
        .onAllNodes(
            SemanticsMatcher.expectValue(SemanticsProperties.ProgressBarRangeInfo, ProgressBarRangeInfo.Indeterminate),
            useUnmergedTree = true,
        )
        .fetchSemanticsNodes()
        .size

    /** Plays frames until [milliseconds] have passed, and reports the most circles and waiting rows any showed. */
    private fun mostShownWithin(milliseconds: Long): Int {
        val end: Long = composeTestRule.mainClock.currentTime + milliseconds
        var most = 0
        while (composeTestRule.mainClock.currentTime < end) {
            composeTestRule.mainClock.advanceTimeByFrame()
            most = maxOf(most, circles(), waitingRows())
        }
        return most
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun anOpenThatIsQuickShowsNoCircleInAnyFrame() {
        show(second = "$BLOCKED_ROW.mp3")
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread { controller.activateRow(1, autoPlayOnSelect = true) }
        assertEquals(0, mostShownWithin(LOADING_NOTICE_DELAY_MS / 2))
        composeTestRule.runOnUiThread { engine.open() }
        assertEquals(0, mostShownWithin(LOADING_NOTICE_DELAY_MS * 2))
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aSlowOpenShowsTheCircleAndItGoesWithTheTakeover() {
        show(second = "$BLOCKED_ROW.mp3")
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread { controller.activateRow(1, autoPlayOnSelect = true) }
        assertEquals("before the wait is over", 0, mostShownWithin(LOADING_NOTICE_DELAY_MS / 2))
        assertTrue("after it", mostShownWithin(LOADING_NOTICE_DELAY_MS) > 0)
        assertEquals(1, circles())
        composeTestRule.runOnUiThread { engine.open() }
        composeTestRule.mainClock.advanceTimeByFrame()
        assertEquals("after the takeover", 0, mostShownWithin(LOADING_NOTICE_DELAY_MS))
    }

    /** A list whose second row is chosen after it failed to open with nothing loaded, as after a tap on it. */
    private fun showUnopenedRow() {
        engine.holdsFromSilence = true
        controller.openLibrary(
            listOf(
                Track(uri = "content://media/1", displayPath = "Alpha/Playing.mp3"),
                Track(uri = "content://media/2", displayPath = "Alpha/$BLOCKED_ROW.mp3"),
            ),
        )
        controller.activateRow(1, autoPlayOnSelect = true)
        engine.fail()
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        // The host words the failure off the main thread, which waiting for idle does not wait for.
        composeTestRule.waitUntil(WAIT_LIMIT_MS) {
            composeTestRule
                .onAllNodesWithTag(feedbackPartTag(TRACK_LOAD_ERROR_ID), useUnmergedTree = true)
                .fetchSemanticsNodes()
                .isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun playWithNothingLoadedMarksTheRowAfterTheSameWait() {
        showUnopenedRow()
        val rowsBefore: List<Rect> = boundsOf(BLOCKED_ROW)
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread { controller.togglePlay() }
        assertEquals("before the wait is over", 0, mostShownWithin(LOADING_NOTICE_DELAY_MS / 2))
        assertTrue("after it", mostShownWithin(LOADING_NOTICE_DELAY_MS) > 0)
        assertEquals(1, circles())
        assertEquals("rows saying they are being opened", 1, waitingRows())
        composeTestRule
            .onNode(SemanticsMatcher.expectValue(SemanticsProperties.StateDescription, "Opening"))
            .assert(SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite))
        assertEquals("the row moved", rowsBefore, boundsOf(BLOCKED_ROW))
        composeTestRule.runOnUiThread { engine.openFromSilence() }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.mainClock.advanceTimeByFrame()
        assertEquals("the circle stays after the file is open", 0, circles())
        assertEquals(0, waitingRows())
    }

    // At rest the seek slider's length is not known, and a listener meets a determinate slider resting at its
    // start saying the elapsed time, never an indeterminate progress that would pass for a loading circle.
    @Test(timeout = CASE_LIMIT_MS)
    fun theSeekSliderAtRestIsDeterminateAndSaysOnlyTheTime() {
        show(second = "$BLOCKED_ROW.mp3")
        val seek = composeTestRule
            .onAllNodesWithTag("seek-stop", useUnmergedTree = true)
            .fetchSemanticsNodes()
            .single { node -> node.layoutInfo.isPlaced }
        val range = seek.config[SemanticsProperties.ProgressBarRangeInfo]
        assertFalse(
            "the seek slider at rest reads as an indeterminate progress: $range",
            range == ProgressBarRangeInfo.Indeterminate,
        )
        assertEquals("the seek slider rests at its start", 0f, range.current, 0f)
        assertEquals(0f..1f, range.range)
        assertEquals("0:00", seek.config[SemanticsProperties.StateDescription])
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aRestoredTrackThatOpensAtOnceShowsNoCircle() {
        showUnopenedRow()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread { controller.togglePlay() }
        assertEquals(0, mostShownWithin(LOADING_NOTICE_DELAY_MS / 2))
        composeTestRule.runOnUiThread { engine.openFromSilence() }
        assertEquals(0, mostShownWithin(LOADING_NOTICE_DELAY_MS * 2))
    }

    /** The circle stays clear of a rounded screen's edge and out of the text's column. */
    private fun assertCircleStandsInsideTheInset() {
        show(second = "$BLOCKED_ROW.mp3")
        composeTestRule.runOnIdle { controller.activateRow(1, autoPlayOnSelect = true) }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { circles() == 1 }
        val circle: Rect = composeTestRule
            .onNode(
                SemanticsMatcher.expectValue(
                    SemanticsProperties.ProgressBarRangeInfo,
                    ProgressBarRangeInfo.Indeterminate,
                ),
                useUnmergedTree = true,
            )
            .fetchSemanticsNode()
            .boundsInRoot
        val window: Rect = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot
        val density: Float = composeTestRule.density.density
        val fromEdge: Float = (window.right - circle.right) / density
        val textEnd: Float = (window.right - circle.left) / density
        assertTrue("the circle hugs the edge: $fromEdge dp", fromEdge >= ROW_INSET_DP - CIRCLE_DP)
        assertTrue("the circle reaches into the text: $textEnd dp from the edge", textEnd <= ROW_INSET_DP)
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theCircleStandsInsideTheInsetOnAPhone() {
        assertCircleStandsInsideTheInset()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w320dp-h480dp-xhdpi")
    fun theCircleStandsInsideTheInsetInASmallWindow() {
        assertCircleStandsInsideTheInset()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w841dp-h721dp-xhdpi")
    fun theCircleStandsInsideTheInsetUnfolded() {
        assertCircleStandsInsideTheInset()
    }

    private fun assertMessageIsWhole() {
        RuntimeEnvironment.setFontScale(LARGEST_FONT)
        show(second = LONG_NAME)
        composeTestRule.runOnIdle { controller.activateRow(1, autoPlayOnSelect = true) }
        composeTestRule.runOnIdle { engine.fail(LoadFailure.TIMED_OUT) }
        val tag: String = feedbackPartTag(TRACK_LOAD_ERROR_ID)
        composeTestRule.waitUntil(WAIT_LIMIT_MS) {
            composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
        val node = composeTestRule.onAllNodesWithTag(tag, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .first { candidate -> candidate.config.contains(SemanticsProperties.Text) }
        val layouts: MutableList<TextLayoutResult> = mutableListOf()
        node.config[SemanticsActions.GetTextLayoutResult].action?.invoke(layouts)
        val layout: TextLayoutResult = layouts.single()
        val last: Int = layout.lineCount - 1
        assertFalse(
            "the message ends in an ellipsis: lines=${layout.lineCount} size=${layout.size} " +
                "constraints=${layout.layoutInput.constraints} " +
                "root=${composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot}",
            layout.isLineEllipsized(last),
        )
        assertEquals("the message is cut short", layout.layoutInput.text.length, layout.getLineEnd(last))
        val window: Rect = composeTestRule.onRoot().fetchSemanticsNode().boundsInRoot
        assertTrue(
            "the message leaves the window: ${node.boundsInRoot} in $window",
            node.boundsInRoot.top >= window.top && node.boundsInRoot.height >= layout.size.height,
        )
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theMessageIsWholeOnAPhoneAtTheLargestFont() {
        assertMessageIsWhole()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w891dp-h411dp-land-xxhdpi")
    fun theMessageIsWholeOnAPhoneHeldSidewaysAtTheLargestFont() {
        assertMessageIsWhole()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w320dp-h480dp-xhdpi")
    fun theMessageIsWholeInASmallWindowAtTheLargestFont() {
        assertMessageIsWhole()
    }

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w841dp-h721dp-xhdpi")
    fun theMessageIsWholeUnfoldedAtTheLargestFont() {
        assertMessageIsWhole()
    }
}

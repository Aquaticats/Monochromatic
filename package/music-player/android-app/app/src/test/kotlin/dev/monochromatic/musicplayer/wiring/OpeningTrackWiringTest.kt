// A track that is being opened says so on its row without moving anything, and the message about one that never
// opened is whole in every form of the screen, up to the largest font.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag
import androidx.compose.ui.test.onAllNodesWithText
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

    private fun boundsOf(text: String): List<Rect> = composeTestRule
        .onAllNodesWithText(text, substring = true, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .map { node -> node.boundsInRoot }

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

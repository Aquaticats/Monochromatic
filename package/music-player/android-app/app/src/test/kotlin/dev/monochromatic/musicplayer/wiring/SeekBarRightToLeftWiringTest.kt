// In right-to-left reading the generated player panel's seek bar fills from the elapsed clock on: the elapsed
// clock stands at the right edge, and the filled track, the handle and the end dot grow from that side, where a
// finger lands and the Left and Right keys follow the reading direction. What TalkBack is told does not change.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.click
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.unit.LayoutDirection
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.generated.Theme
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The invented song stands at forty-two seconds of two hundred forty-five. */
private const val ELAPSED_SEC: Double = 42.0

/** Length of the invented song, in seconds. */
private const val LENGTH_SEC: Double = 245.0

/** The seek bar's spoken time at the invented place, the same in either reading direction. */
private const val SPOKEN_TIME: String = "0:42 of 4:05"

/** The elapsed time one Left or Right key moves by, in seconds (D217). */
private const val ARROW_STEP_SEC: Int = 5

/** Pixels of tolerance for a drawn place, a few device pixels at the cover density. */
private const val PLACE_SLACK_PX: Float = 6f

/** Fraction across the bar near the elapsed clock in right-to-left reading. */
private const val NEAR_ELAPSED_FRACTION: Float = 0.9f

/** Fraction across the bar near the total clock in right-to-left reading. */
private const val NEAR_TOTAL_FRACTION: Float = 0.1f

/** Gap in dp between the end dot and the track's reading end edge. */
private const val END_DOT_GAP_DP: Float = 6f

/** Diameter of the end dot in dp. */
private const val END_DOT_SIZE_DP: Float = 4f

/** Pixels inside a track edge sampled for its colour, between the edge and any rounded corner. */
private const val EDGE_PROBE_PX: Float = 2f

/** Shows the player over a fake engine in right-to-left reading, with the invented song paused at its place. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class SeekBarRightToLeftWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val engine = ReportingAudioEngine()

    private val controller = PlayerController(engine)

    /** What the seek bar tells a screen reader now, from its StateDescription. */
    private fun sliderSpeech(): String? = composeTestRule
        .onAllNodesWithContentDescription("Track position", useUnmergedTree = true)
        .fetchSemanticsNodes()
        .firstOrNull { node -> node.layoutInfo.isPlaced }
        ?.config?.getOrNull(SemanticsProperties.StateDescription)

    /** Bounds of the placed element [tag] names. */
    private fun placedBounds(tag: String): Rect = composeTestRule
        .onAllNodes(hasTestTag(tag), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .first { node -> node.layoutInfo.isPlaced }
        .boundsInRoot

    /** Colour drawn at root pixel ([x], [y]) of the whole screen. */
    private fun pixelAt(x: Float, y: Float): Int =
        composeTestRule.onRoot().captureToImage().toPixelMap()[x.toInt(), y.toInt()].toArgb()

    /** Shows the host in right-to-left reading and waits until the invented song stands at its place. */
    private fun showPlayingAtPlace() {
        composeTestRule.setContent {
            CompositionLocalProvider(LocalLayoutDirection provides LayoutDirection.Rtl) {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                        firstRunMessage = null,
                        libraryName = libraryDisplayName(null),
                        folderOpen = false,
                    )
                }
            }
        }
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(Track(uri = "content://media/1", displayPath = "Alpha/Only.mp3")))
            controller.playIndex(0)
            engine.positionSecValue = ELAPSED_SEC
            engine.durationSecValue = LENGTH_SEC
            engine.pause()
        }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { sliderSpeech() == SPOKEN_TIME }
    }

    /** Elapsed seconds the seek bar speaks now. */
    private fun spokenElapsedSec(): Int {
        val speech = sliderSpeech()
        assertTrue("the seek bar speaks a time, found $speech", speech != null)
        val elapsed = speech!!.substringBefore(" of ")
        val parts = elapsed.split(":")
        return parts[0].toInt() * 60 + parts[1].toInt()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theSeekBarFillsFromTheElapsedClockInRightToLeftReading() {
        showPlayingAtPlace()
        /** The elapsed clock stands at the reading start, the right edge, past the total clock. */
        val elapsedClock = placedBounds("elapsed-text")
        val totalClock = placedBounds("total-text")
        assertTrue(
            "the elapsed clock at ${elapsedClock.center.x} stands right of the total clock at ${totalClock.center.x}",
            elapsedClock.center.x > totalClock.center.x,
        )
        /** The bar's own box, from the stop TalkBack rests on. */
        val slider = composeTestRule
            .onNodeWithContentDescription("Track position", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** Drawn places of the filled part, the handle and the unfilled part. */
        val filled = placedBounds("seek-filled")
        val thumb = placedBounds("seek-thumb")
        val unfilled = placedBounds("seek-unfilled")
        // In right-to-left reading the filled part hugs the elapsed clock's side: its right edge is the bar's
        // right edge, and at forty-two of two hundred forty-five seconds it is the short part, right of centre.
        assertTrue(
            "the filled track ends at the bar's right edge, filled $filled in slider $slider",
            (slider.right - filled.right).let { gap -> gap >= -PLACE_SLACK_PX && gap <= PLACE_SLACK_PX },
        )
        assertTrue(
            "the short filled part stands right of the bar's centre, filled $filled in slider $slider",
            filled.left > slider.center.x,
        )
        // The unfilled part hugs the total clock's side, the bar's left edge.
        assertTrue(
            "the unfilled track starts at the bar's left edge, unfilled $unfilled in slider $slider",
            (unfilled.left - slider.left).let { gap -> gap >= -PLACE_SLACK_PX && gap <= PLACE_SLACK_PX },
        )
        // The handle stands mirrored: at this place its centre is the fraction in from the right edge.
        val expectedCentre = slider.right - thumb.width / 2
            - (slider.width - thumb.width) * (ELAPSED_SEC / LENGTH_SEC).toFloat()
        assertTrue(
            "the handle centre ${thumb.center.x} stands at the mirrored place $expectedCentre in slider $slider",
            (thumb.center.x - expectedCentre).let { diff -> diff >= -PLACE_SLACK_PX && diff <= PLACE_SLACK_PX },
        )
        // Drawn pixels on the track's own line: unfilled at the left edge, the end dot a gap in from it, and the
        // filled colour at the right edge. The dot is four dp wide and keeps a six dp gap from the track end.
        val trackY = slider.center.y
        val filledColour = Theme.primary.value.toArgb()
        val unfilledColour = Theme.secondaryContainer.value.toArgb()
        assertEquals(
            "the track's left edge draws the unfilled colour",
            unfilledColour,
            pixelAt(slider.left + EDGE_PROBE_PX, trackY),
        )
        assertEquals(
            "the end dot draws the filled colour just inside the left edge",
            filledColour,
            pixelAt(slider.left + PIXELS_PER_DP * (END_DOT_GAP_DP + END_DOT_SIZE_DP / 2f), trackY),
        )
        assertEquals(
            "the track's right edge draws the filled colour",
            filledColour,
            pixelAt(slider.right - EDGE_PROBE_PX, trackY),
        )
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aFingerFollowsTheReadingDirectionInRightToLeftReading() {
        showPlayingAtPlace()
        /** The bar's own box, from the stop TalkBack rests on. */
        val slider = composeTestRule
            .onNodeWithContentDescription("Track position", useUnmergedTree = true)
            .fetchSemanticsNode().boundsInRoot
        /** Finger place near the elapsed clock, nine tenths across the bar from its left edge. */
        val nearElapsed = Offset(slider.width * NEAR_ELAPSED_FRACTION, slider.height / 2)
        composeTestRule.onNodeWithContentDescription("Track position", useUnmergedTree = true)
            .performTouchInput { click(nearElapsed) }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { spokenElapsedSec() != ELAPSED_SEC.toInt() }
        assertTrue(
            "a finger near the right edge seeks near the song's start, speaking ${sliderSpeech()}",
            spokenElapsedSec() < ELAPSED_SEC.toInt(),
        )
        /** Finger place near the total clock, a tenth across the bar from its left edge. */
        val nearTotal = Offset(slider.width * NEAR_TOTAL_FRACTION, slider.height / 2)
        composeTestRule.onNodeWithContentDescription("Track position", useUnmergedTree = true)
            .performTouchInput { click(nearTotal) }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { spokenElapsedSec() > ELAPSED_SEC.toInt() }
        assertTrue(
            "a finger near the left edge seeks near the song's end, speaking ${sliderSpeech()}",
            spokenElapsedSec() > LENGTH_SEC.toInt() / 2,
        )
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theLeftArrowFollowsTheReadingDirectionInRightToLeftReading() {
        showPlayingAtPlace()
        /** The seek bar stop, focused as a keyboard user focuses it. */
        val sliderNode = composeTestRule.onNodeWithContentDescription("Track position", useUnmergedTree = true)
        sliderNode.requestFocus()
        sliderNode.assertIsFocused()
        // Left points along the reading direction in right-to-left reading, so it moves the place forward.
        sliderNode.performKeyInput { pressKey(Key.DirectionLeft) }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { sliderSpeech() != SPOKEN_TIME }
        assertEquals(
            "the Left arrow moves forward in right-to-left reading",
            ELAPSED_SEC.toInt() + ARROW_STEP_SEC,
            spokenElapsedSec(),
        )
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theRightArrowFollowsTheReadingDirectionInRightToLeftReading() {
        showPlayingAtPlace()
        /** The seek bar stop, focused as a keyboard user focuses it. */
        val sliderNode = composeTestRule.onNodeWithContentDescription("Track position", useUnmergedTree = true)
        sliderNode.requestFocus()
        sliderNode.assertIsFocused()
        // Right points against the reading direction in right-to-left reading, so it moves the place back.
        sliderNode.performKeyInput { pressKey(Key.DirectionRight) }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { sliderSpeech() != SPOKEN_TIME }
        assertEquals(
            "the Right arrow moves back in right-to-left reading",
            ELAPSED_SEC.toInt() - ARROW_STEP_SEC,
            spokenElapsedSec(),
        )
    }
}

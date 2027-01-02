// The elapsed and total time belong to the loaded track: in the very frame in which the last track goes, the seek
// row reads zero, never the time of the track that is gone.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onRoot
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.libraryDisplayName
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

/** Where the track that goes stands, in seconds, and its length, with the two times the seek row writes for them. */
private const val ELAPSED_SEC: Double = 1.0

private const val LENGTH_SEC: Double = 100.0

private const val ELAPSED_LABEL: String = "0:01"

private const val LENGTH_LABEL: String = "1:40"

/** Frames looked at after the track goes, more than one position poll lasts. */
private const val FRAMES_AFTER: Int = 30

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class TimeGoesWithTheTrackWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val engine = ReportingAudioEngine()

    private val controller = PlayerController(engine)

    /** What the seek bar tells a screen reader now: the elapsed time, and the total while a length is known. */
    private fun sliderSpeech(): String? = composeTestRule
        .onAllNodesWithContentDescription("Track position", useUnmergedTree = true)
        .fetchSemanticsNodes()
        .firstOrNull { node -> node.layoutInfo.isPlaced }
        ?.config?.getOrNull(SemanticsProperties.StateDescription)

    /** Bounds of the placed clock cell [tag] shows. */
    private fun clockBounds(tag: String): Rect = composeTestRule
        .onAllNodes(hasTestTag(tag), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .first { node -> node.layoutInfo.isPlaced }
        .boundsInRoot

    /** Drawn pixels of the placed clock cell [tag] shows, row by row. */
    private fun clockPixels(tag: String): IntArray {
        val bounds: Rect = clockBounds(tag)
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        val left: Int = bounds.left.toInt().coerceIn(0, pixels.width - 1)
        val top: Int = bounds.top.toInt().coerceIn(0, pixels.height - 1)
        val right: Int = bounds.right.toInt().coerceIn(left + 1, pixels.width)
        val bottom: Int = bounds.bottom.toInt().coerceIn(top + 1, pixels.height)
        return IntArray((right - left) * (bottom - top)) { at ->
            pixels[left + at % (right - left), top + at / (right - left)].toArgb()
        }
    }

    /** Drawn pixels of the placed Play button, so the test judges the picture rather than its delayed semantics. */
    private fun playButtonPixels(): IntArray {
        val bounds: Rect = composeTestRule
            .onAllNodesWithContentDescription("Play")
            .fetchSemanticsNodes()
            .first { node -> node.layoutInfo.isPlaced }
            .boundsInRoot
        val pixels = composeTestRule.onRoot().captureToImage().toPixelMap()
        val left: Int = bounds.left.toInt().coerceIn(0, pixels.width - 1)
        val top: Int = bounds.top.toInt().coerceIn(0, pixels.height - 1)
        val right: Int = bounds.right.toInt().coerceIn(left + 1, pixels.width)
        val bottom: Int = bounds.bottom.toInt().coerceIn(top + 1, pixels.height)
        return IntArray((right - left) * (bottom - top)) { at ->
            pixels[left + at % (right - left), top + at / (right - left)].toArgb()
        }
    }

    /** Ink pixels of the placed clock cell [tag] shows: every pixel past the cell's own corner colour. */
    private fun clockInk(tag: String): Int {
        val drawn: IntArray = clockPixels(tag)
        return drawn.count { it != drawn.first() }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theTimeGoesInTheFrameInWhichTheLastTrackGoes() {
        composeTestRule.setContent {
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
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(Track(uri = "content://media/1", displayPath = "Alpha/Only.mp3")))
            controller.playIndex(0)
            engine.positionSecValue = ELAPSED_SEC
            engine.durationSecValue = LENGTH_SEC
            engine.pause()
        }
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { sliderSpeech() == "$ELAPSED_LABEL of $LENGTH_LABEL" }
        assertEquals("the elapsed clock is drawn before", true, clockInk("elapsed-text") > 0)
        assertEquals("the total clock is drawn before", true, clockInk("total-text") > 0)
        /** Elapsed clock pixels while the track stands at one second; the same pixels after would be its time lingering. */
        val elapsedBefore: IntArray = clockPixels("elapsed-text")
        val playBefore: IntArray = playButtonPixels()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.runOnUiThread {
            controller.openLibrary(emptyList())
            // An engine that unloads reports zero from then on.
            engine.positionSecValue = 0.0
            engine.durationSecValue = 0.0
        }
        val stale: MutableList<Int> = mutableListOf()
        var framesWithoutTrack = 0
        for (frame in 0 until FRAMES_AFTER) {
            composeTestRule.mainClock.advanceTimeByFrame()
            // A drawn frame shows the track gone once its Play button picture has changed; the time may not stand beside that.
            if (!playButtonPixels().contentEquals(playBefore)) {
                framesWithoutTrack += 1
                val speech: String? = sliderSpeech()
                val totalLingers: Boolean = clockInk("total-text") > 0
                val elapsedLingers: Boolean = clockPixels("elapsed-text").contentEquals(elapsedBefore)
                if (speech?.contains(LENGTH_LABEL) == true || totalLingers || elapsedLingers) {
                    stale += frame
                }
            }
        }
        assertTrue("the window never showed the track gone", framesWithoutTrack > 0)
        assertEquals("frames showing the gone track's time", emptyList<Int>(), stale)
    }
}

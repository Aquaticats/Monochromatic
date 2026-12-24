// The elapsed and total time belong to the loaded track: in the very frame in which the last track goes, the seek
// row reads zero, never the time of the track that is gone.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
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

    private fun shown(text: String): Int = composeTestRule
        .onAllNodesWithText(text, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .count { node -> node.layoutInfo.isPlaced }

    private fun playSwitchedOff(): Boolean = composeTestRule
        .onAllNodesWithContentDescription("Play")
        .fetchSemanticsNodes()
        .any { node -> node.layoutInfo.isPlaced && node.config.contains(SemanticsProperties.Disabled) }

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
        composeTestRule.waitUntil(WAIT_LIMIT_MS) { shown(LENGTH_LABEL) == 1 }
        assertEquals("the elapsed time before", 1, shown(ELAPSED_LABEL))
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
            // A frame shows the track gone once its Play button is switched off; the time may not stand beside that.
            if (playSwitchedOff()) {
                framesWithoutTrack += 1
                if (shown(LENGTH_LABEL) + shown(ELAPSED_LABEL) > 0) {
                    stale += frame
                }
            }
        }
        assertTrue("the window never showed the track gone", framesWithoutTrack > 0)
        assertEquals("frames showing the gone track's time", emptyList<Int>(), stale)
    }
}

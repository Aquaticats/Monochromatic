//! Tells where the row and the opened card stand in the short generated window and which nodes match the row name.
package dev.monochromatic.musicplayer.wiring

import androidx.activity.ComponentActivity
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.performClick
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h430dp-mdpi")
class DeckCardPressProbeTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    private val controller = PlayerController(ReportingAudioEngine())

    @Test(timeout = 90_000)
    fun probe() {
        controller.openLibrary(
            (0 until 10).map { track ->
                Track(uri = "content://invented/alpha/probe/$track", displayPath = "Alpha/${titleOf(track)}.mp3")
            },
        )
        controller.playIndex(0)
        rule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        rule.waitForIdle()
        val all = rule.onAllNodes(hasContentDescription("Playback controls", substring = true), useUnmergedTree = true)
        val placedIndex = all.fetchSemanticsNodes().indexOfFirst { node -> node.layoutInfo.isPlaced }
        all[placedIndex].performClick()
        rule.mainClock.advanceTimeBy(1_000)
        rule.waitForIdle()
        val info = StringBuilder()
        val rows = rule.onAllNodes(
            hasText(titleOf(0)) or hasContentDescription(titleOf(0), substring = true),
            useUnmergedTree = true,
        )
        val beforeClick = rows.fetchSemanticsNodes().indexOfFirst { node -> node.layoutInfo.isPlaced }
        rows[beforeClick].performClick()
        rule.mainClock.advanceTimeBy(1_000)
        rule.waitForIdle()
        info.append("afterClick currentIndex=").append(controller.uiState.currentIndex).append("\n")
        val afterRows = rule.onAllNodes(
            hasText(titleOf(0)) or hasContentDescription(titleOf(0), substring = true),
            useUnmergedTree = true,
        )
        val nodes = afterRows.fetchSemanticsNodes()
        info.append("matching title nodes=").append(nodes.size).append("\n")
        for ((i, node) in nodes.withIndex()) {
            info.append("node ").append(i).append(" placed=").append(node.layoutInfo.isPlaced)
                .append(" bounds=").append(node.boundsInRoot)
                .append(" config=").append(node.config.toString().replace("\n", " ")).append("\n")
        }
        val deck = rule.onAllNodesWithContentDescription("Repeat track", useUnmergedTree = true).fetchSemanticsNodes()
        info.append("deck nodes=").append(deck.size).append("\n")
        for ((i, node) in deck.withIndex()) {
            info.append("deck ").append(i).append(" placed=").append(node.layoutInfo.isPlaced)
                .append(" bounds=").append(node.boundsInRoot).append("\n")
        }
        error(info.toString())
    }
}

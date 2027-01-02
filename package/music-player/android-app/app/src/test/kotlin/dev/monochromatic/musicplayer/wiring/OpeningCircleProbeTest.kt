// Probe: names every node that carries a progress range before any song opens, so the phantom circle in
// OpeningTrackWiringTest can be identified by its bounds and spoken words. Temporary; deleted after use.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.HeldOpenEngine
import dev.monochromatic.musicplayer.PlayerController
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
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class OpeningCircleProbeTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    @Test(timeout = CASE_LIMIT_MS)
    fun nameEveryProgressNodeAtRest() {
        val engine = HeldOpenEngine()
        val controller = PlayerController(engine)
        controller.openLibrary(
            listOf(
                Track(uri = "content://media/1", displayPath = "Alpha/Playing.mp3"),
                Track(uri = "content://media/2", displayPath = "Alpha/Second.mp3"),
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
        val density = composeTestRule.density.density
        val nodes = composeTestRule
            .onAllNodes(
                SemanticsMatcher.keyIsDefined(SemanticsProperties.ProgressBarRangeInfo),
                useUnmergedTree = true,
            )
            .fetchSemanticsNodes()
        val report = StringBuilder()
        for (node in nodes) {
            val info = node.config[SemanticsProperties.ProgressBarRangeInfo]
            val bounds = node.boundsInRoot
            report.append(
                "node id=${node.id} boundsDp=[${bounds.left / density},${bounds.top / density} -> " +
                    "${bounds.right / density},${bounds.bottom / density}] " +
                    "info=$info current=${info.current} range=${info.range} steps=${info.steps} " +
                    "equalsIndeterminate=${info == ProgressBarRangeInfo.Indeterminate} " +
                    "config=${node.config}\n",
            )
        }
        // The whole unmerged tree, for any ancestor chain the lines above cannot show.
        val tree = composeTestRule.onRoot(useUnmergedTree = true).printToString()
        System.err.println("PROBE-BEGIN progress nodes=${nodes.size}\n$report\nTREE-BEGIN\n$tree\nPROBE-END")
        throw AssertionError("probe report:\n$report")
    }
}

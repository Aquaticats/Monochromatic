// Temporary probe of the first-run pane at 360 by 300 dp with text at 200 percent in the generated window.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.OPEN_FOLDER_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.trackListMessage
import java.io.File
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h300dp-xhdpi")
class ProbeShortFirstRunTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val controller = PlayerController(ReportingAudioEngine())
    private var message: TrackListMessage? by mutableStateOf(null)
    private val out = StringBuilder()

    @Before
    fun saveTemplate() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    private fun messageOf(state: FirstRunState): TrackListMessage = trackListMessage(
        state = state,
        folderName = "Albums",
        onAllowAccess = { },
        onOpenFolder = { },
    )

    private fun dump(label: String, node: SemanticsNode) {
        val tag = node.config.getOrNull(SemanticsProperties.TestTag) ?: ""
        val desc = node.config.getOrNull(SemanticsProperties.ContentDescription) ?: emptyList()
        val text = node.config.getOrNull(SemanticsProperties.Text)?.map { it.text } ?: emptyList()
        val role = node.config.getOrNull(SemanticsProperties.Role)
        val traversal = node.config.getOrNull(SemanticsProperties.TraversalIndex)
        val isGroup = node.config.contains(SemanticsProperties.IsTraversalGroup)
        val range = node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
        val scroll = node.config.contains(SemanticsActions.ScrollBy)
        out.appendLine(
            "$label id=${node.id} placed=${node.layoutInfo.isPlaced} bounds=${node.boundsInRoot} " +
                "tag=$tag desc=$desc text=$text role=$role traversal=$traversal group=$isGroup scrollBy=$scroll " +
                "range=${range?.let { r -> "${r.value()}..${r.maxValue()}" }} disabled=${node.config.contains(SemanticsProperties.Disabled)}",
        )
    }

    private fun nodes(): List<SemanticsNode> =
        composeTestRule.onAllNodes(SemanticsMatcher("all") { true }, useUnmergedTree = true).fetchSemanticsNodes()

    private fun nodeSpeaking(name: String): SemanticsNode? = nodes().firstOrNull { node ->
        node.layoutInfo.isPlaced &&
            node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty().any { it == name }
    }

    @Test
    fun probe() {
        RuntimeEnvironment.setFontScale(2f)
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = message,
                    libraryName = libraryDisplayName(null),
                    folderOpen = false,
                )
            }
        }
        repeat(4) { composeTestRule.mainClock.advanceTimeByFrame() }
        composeTestRule.runOnUiThread {
            controller.openLibrary(emptyList())
            message = messageOf(FirstRunState.DECLINED)
        }
        repeat(6) { composeTestRule.mainClock.advanceTimeByFrame() }
        out.appendLine("=== after message, frames advanced")
        for (node in nodes()) {
            if (node.layoutInfo.isPlaced) dump("node", node)
        }
        val allow = nodeSpeaking(ALLOW_ACCESS_LABEL)
        val open = nodeSpeaking(OPEN_FOLDER_LABEL)
        out.appendLine("allow=${allow?.boundsInRoot} open=${open?.boundsInRoot}")
        val round = nodes().firstOrNull { node ->
            node.layoutInfo.isPlaced &&
                node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty().any { it.startsWith("Playback controls") }
        }
        out.appendLine("round=${round?.boundsInRoot}")
        // Scroll ancestor of the Allow access button.
        if (allow != null) {
            var ancestor: SemanticsNode? = allow.parent
            while (ancestor != null && !ancestor.config.contains(SemanticsActions.ScrollBy)) {
                ancestor = ancestor.parent
            }
            out.appendLine("scroll ancestor=${ancestor?.id} bounds=${ancestor?.boundsInRoot}")
            if (ancestor != null) {
                val range = ancestor.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
                out.appendLine("range before=${range?.value()}..${range?.maxValue()}")
                val aBounds = ancestor.boundsInRoot
                val bBounds = allow.boundsInRoot
                val wantBottom = aBounds.bottom
                val deltaY = bBounds.bottom - wantBottom
                out.appendLine("scrollBy deltaY=$deltaY")
                composeTestRule.runOnUiThread {
                    val handled = ancestor.config[SemanticsActions.ScrollBy].action?.invoke(0f, deltaY)
                    out.appendLine("scrollBy handled=$handled")
                }
                repeat(6) { composeTestRule.mainClock.advanceTimeByFrame() }
                val rangeAfter = ancestor.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
                out.appendLine("range after=${rangeAfter?.value()}..${rangeAfter?.maxValue()}")
                val allowAfter = nodeSpeaking(ALLOW_ACCESS_LABEL)
                val openAfter = nodeSpeaking(OPEN_FOLDER_LABEL)
                out.appendLine("after scroll allow=${allowAfter?.boundsInRoot} open=${openAfter?.boundsInRoot}")
                val roundAfter = nodes().firstOrNull { node ->
                    node.layoutInfo.isPlaced &&
                        node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty().any { it.startsWith("Playback controls") }
                }
                out.appendLine("after scroll round=${roundAfter?.boundsInRoot}")
            }
        }
        // Advance many frames and see whether bounds stay the same.
        val before = nodeSpeaking(ALLOW_ACCESS_LABEL)?.boundsInRoot
        repeat(20) { composeTestRule.mainClock.advanceTimeByFrame() }
        val after = nodeSpeaking(ALLOW_ACCESS_LABEL)?.boundsInRoot
        val rangeEnd = nodes().firstOrNull { it.config.contains(SemanticsProperties.VerticalScrollAxisRange) }
            ?.config?.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
        out.appendLine("settle before=$before after=$after range=${rangeEnd?.value()}..${rangeEnd?.maxValue()}")
        File("/root/probe.txt").writeText(out.toString())
    }
}

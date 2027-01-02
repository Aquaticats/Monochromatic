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

    private fun nodes(): List<SemanticsNode> =
        composeTestRule.onAllNodes(SemanticsMatcher("all") { true }, useUnmergedTree = true).fetchSemanticsNodes()

    private fun placedSpeaking(name: String): SemanticsNode? = nodes().firstOrNull { node ->
        node.layoutInfo.isPlaced &&
            node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty().any { it == name }
    }

    private fun placedRound(): SemanticsNode? = nodes().firstOrNull { node ->
        node.layoutInfo.isPlaced &&
            node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty().any { it.startsWith("Playback controls") }
    }

    private fun placedPane(): SemanticsNode? = nodes().firstOrNull { node ->
        node.layoutInfo.isPlaced && node.config.getOrNull(SemanticsProperties.TraversalIndex) == 1f &&
            node.config.contains(SemanticsProperties.IsTraversalGroup)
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
        for (frame in 1..20) {
            composeTestRule.mainClock.advanceTimeByFrame()
            val allow: Rect? = placedSpeaking(ALLOW_ACCESS_LABEL)?.boundsInRoot
            val open: Rect? = placedSpeaking(OPEN_FOLDER_LABEL)?.boundsInRoot
            val pane: Rect? = placedPane()?.boundsInRoot
            out.appendLine("frame=$frame pane=$pane allow=$allow open=$open round=${placedRound()?.boundsInRoot}")
        }
        val allow = placedSpeaking(ALLOW_ACCESS_LABEL)
        if (allow != null) {
            var scroll: SemanticsNode? = null
            var node: SemanticsNode? = allow
            while (node != null) {
                if (node.config.contains(SemanticsActions.ScrollBy) &&
                    node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange) != null
                ) {
                    val max = node.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)?.maxValue() ?: 0f
                    if (max > 0f && scroll == null) scroll = node
                }
                node = node.parent
            }
            val rangeBefore = scroll?.config?.getOrNull(SemanticsProperties.VerticalScrollAxisRange)?.let { r -> r.value().toString() + ".." + r.maxValue().toString() }
            out.appendLine("scroll=" + scroll?.boundsInRoot + " range=" + rangeBefore)
            if (scroll != null) {
                val a = scroll.boundsInRoot
                val b = allow.boundsInRoot
                val deltaY = b.bottom - a.bottom
                out.appendLine("deltaY=$deltaY viewport=$a allow=$b")
                composeTestRule.runOnUiThread {
                    val handled = scroll.config[SemanticsActions.ScrollBy].action?.invoke(0f, deltaY)
                    out.appendLine("handled=$handled")
                }
                repeat(4) { composeTestRule.mainClock.advanceTimeByFrame() }
                val rangeAfter = scroll.config.getOrNull(SemanticsProperties.VerticalScrollAxisRange)
                out.appendLine("after range=${rangeAfter?.value()}..${rangeAfter?.maxValue()} allow=${placedSpeaking(ALLOW_ACCESS_LABEL)?.boundsInRoot} open=${placedSpeaking(OPEN_FOLDER_LABEL)?.boundsInRoot} round=${placedRound()?.boundsInRoot}")
            }
        }
        File("/root/probe.txt").writeText(out.toString())
    }
}

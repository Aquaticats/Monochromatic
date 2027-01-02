// Temporary probe of the list-area semantics nodes in both frames.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.FirstRunState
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
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class ProbeAreasTest {
    @get:Rule
    val rule = createComposeRule()

    private val controller = PlayerController(ReportingAudioEngine())
    private var message: TrackListMessage? by mutableStateOf(null)
    private val out = StringBuilder()

    @Before
    fun save() {
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    private fun dump(node: SemanticsNode, label: String) {
        val tag = node.config.getOrNull(SemanticsProperties.TestTag) ?: ""
        out.appendLine("$label id=${node.id} pos=${node.positionInRoot} size=${node.boundsInRoot} tag=$tag group=${node.config.contains(SemanticsProperties.IsTraversalGroup)}")
    }

    @Test
    fun probe() {
        RuntimeEnvironment.setFontScale(2f)
        rule.setContent {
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
        rule.runOnIdle {
            controller.openLibrary(emptyList())
            message = trackListMessage(
                state = FirstRunState.DECLINED,
                folderName = "Albums",
                onAllowAccess = { },
                onOpenFolder = { },
            )
        }
        rule.waitForIdle()
        out.appendLine("=== merged")
        for (tag in listOf("track-list-placeholder", "words-box", "content", TRACK_LIST_TAG)) {
            for (node in rule.onAllNodes(hasTestTag(tag)).fetchSemanticsNodes()) dump(node, "merged $tag")
        }
        out.appendLine("=== unmerged")
        for (tag in listOf("track-list-placeholder", "words-box", "content", TRACK_LIST_TAG)) {
            for (node in rule.onAllNodes(hasTestTag(tag), useUnmergedTree = true).fetchSemanticsNodes()) dump(node, "unmerged $tag")
        }
        val words = rule.onAllNodes(hasTestTag("words-box"), useUnmergedTree = true).fetchSemanticsNodes().first()
        var current: SemanticsNode? = words.parent
        while (current != null) {
            dump(current, "ancestor")
            current = current.parent
        }
        out.appendLine("placeholder node=" + runCatching { rule.onNodeWithTag("track-list-placeholder").getUnclippedBoundsInRoot() })
        rule.runOnIdle { controller.openLibrary(tracks()) }
        rule.waitForIdle()
        out.appendLine("=== tracks")
        for (tag in listOf(TRACK_LIST_TAG)) {
            for (node in rule.onAllNodes(hasTestTag(tag)).fetchSemanticsNodes()) dump(node, "merged $tag")
            for (node in rule.onAllNodes(hasTestTag(tag), useUnmergedTree = true).fetchSemanticsNodes()) dump(node, "unmerged $tag")
        }
        File("/root/areas.txt").writeText(out.toString())
    }

    private fun tracks() = listOf(
        dev.monochromatic.musicplayer.Track(uri = "content://media/1", displayPath = "Alpha/Track 1.mp3"),
    )
}

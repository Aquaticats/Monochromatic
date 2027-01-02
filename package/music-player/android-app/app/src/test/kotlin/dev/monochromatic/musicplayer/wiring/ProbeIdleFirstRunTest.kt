// Temporary probe: does waitForIdle settle in the short first-run pane of the generated window?
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.semantics.getOrNull
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.trackListMessage
import java.io.File
import java.util.concurrent.atomic.AtomicBoolean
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
class ProbeIdleFirstRunTest {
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

    private fun dumpStacks(tag: String) {
        val stacks = Thread.getAllStackTraces()
        for ((thread, frames) in stacks) {
            if (thread.name.contains("Test worker") || thread.name.contains("SDK") || thread.name.contains("main")) {
                out.appendLine("=== $tag thread=${thread.name} state=${thread.state}")
                for (frame in frames.take(60)) out.appendLine("  at $frame")
            }
        }
        File("/root/waitdump.txt").writeText(out.toString())
    }

    @Test
    fun probe() {
        RuntimeEnvironment.setFontScale(2f)
        var container = ""
        composeTestRule.setContent {
            val info = androidx.compose.ui.platform.LocalWindowInfo.current
            container = info.containerDpSize.toString() + " density=" + androidx.compose.ui.platform.LocalDensity.current.density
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
        out.appendLine("after show container=$container")
        composeTestRule.waitForIdle()
        out.appendLine("show idle done")
        composeTestRule.runOnUiThread {
            controller.openLibrary(emptyList())
            message = messageOf(FirstRunState.DECLINED)
        }
        out.appendLine("message set")
        val done = AtomicBoolean(false)
        val watchdog = Thread {
            try {
                Thread.sleep(12000)
                if (!done.get()) {
                    dumpStacks("watchdog")
                }
            } catch (interrupted: InterruptedException) {
                // ended
            }
        }
        watchdog.start()
        composeTestRule.waitForIdle()
        done.set(true)
        watchdog.interrupt()
        out.appendLine("message idle done")
        val nodes = composeTestRule.onAllNodes(
            androidx.compose.ui.test.SemanticsMatcher("all") { true },
            useUnmergedTree = true,
        ).fetchSemanticsNodes()
        for (node in nodes) {
            val desc = node.config.getOrElse(androidx.compose.ui.semantics.SemanticsProperties.ContentDescription) { emptyList() }
            val traversal = node.config.getOrNull(androidx.compose.ui.semantics.SemanticsProperties.TraversalIndex)
            val tag = node.config.getOrNull(androidx.compose.ui.semantics.SemanticsProperties.TestTag) ?: ""
            if (node.layoutInfo.isPlaced && (desc.any { it.contains("Allow") || it.contains("Folder") || it.contains("Playback") } || traversal == 1f)) {
                out.appendLine("node tag=$tag desc=$desc traversal=$traversal bounds=${node.boundsInRoot}")
            }
        }
        File("/root/waitdump.txt").writeText(out.toString())
    }
}

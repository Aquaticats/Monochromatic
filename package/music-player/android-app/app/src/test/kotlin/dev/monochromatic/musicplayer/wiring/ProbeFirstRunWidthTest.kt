// Temporary probe of the generated first-run pane's width inside a vertical layout.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.deckLabelAnswers
import dev.monochromatic.musicplayer.generated.AppWindow
import dev.monochromatic.musicplayer.generated.AppWindowState
import dev.monochromatic.musicplayer.generated.FirstRunPaneState
import dev.monochromatic.musicplayer.generated.FolderNamesApp
import dev.monochromatic.musicplayer.generated.FolderNamesState
import dev.monochromatic.musicplayer.generated.TrackListPaneApp
import dev.monochromatic.musicplayer.generated.TrackListPaneState
import dev.monochromatic.musicplayer.generatedScreenHost
import java.io.File
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

private class EmptyFolderNames : FolderNamesApp {
    @Composable
    override fun FolderNames(state: FolderNamesState, modifier: Modifier) = Unit

    override fun focusList(state: FolderNamesState) = Unit

    override fun requestScroll(state: FolderNamesState, key: String) = Unit

    override fun revealCurrent(state: FolderNamesState) = Unit

    override fun revealRing(state: FolderNamesState) = Unit
}

private class EmptyTrackList : TrackListPaneApp {
    @Composable
    override fun TrackListPane(state: TrackListPaneState, modifier: Modifier) = Unit
}

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w360dp-h300dp-xhdpi")
class ProbeFirstRunWidthTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val out = StringBuilder()

    private fun info(state: FirstRunPaneState, label: String) {
        val h = state.infoH(Float.NaN)
        out.appendLine("$label infoH min=${h.min} pref=${h.preferred} max=${h.max} stretch=${h.stretch}")
        val g = state.wordsArea
        val gh = g.infoH(Float.NaN)
        out.appendLine("  wordsArea infoH min=${gh.min} pref=${gh.preferred} max=${gh.max} stretch=${gh.stretch}")
        val words = state.scope_FirstRunPane_wordsState
        if (words != null) {
            val wh = words.infoH(Float.NaN)
            out.appendLine("  words infoH min=${wh.min} pref=${wh.preferred} max=${wh.max} stretch=${wh.stretch}")
            val wl = words.wordsLayout.infoH(Float.NaN)
            out.appendLine("  wordsLayout infoH min=${wl.min} pref=${wl.preferred} max=${wl.max} stretch=${wl.stretch}")
            val ft = words.foldTitle.infoH(Float.NaN)
            out.appendLine("  foldTitle infoH min=${ft.min} pref=${ft.preferred} max=${ft.max} stretch=${ft.stretch}")
            val hl = words.headline.infoH(Float.NaN)
            out.appendLine("  headline infoH min=${hl.min} pref=${hl.preferred} max=${hl.max} stretch=${hl.stretch} text=${words.headline.text.value}")
            val fb = words.foldBody.infoH(Float.NaN)
            out.appendLine("  foldBody infoH min=${fb.min} pref=${fb.preferred} max=${fb.max} stretch=${fb.stretch}")
            val bl = words.bodyLine.infoH(Float.NaN)
            out.appendLine("  bodyLine infoH min=${bl.min} pref=${bl.preferred} max=${bl.max} stretch=${bl.stretch}")
            val ann = words.firstRunAnnouncement.infoH(Float.NaN)
            out.appendLine("  announcement infoH min=${ann.min} pref=${ann.preferred} max=${ann.max} stretch=${ann.stretch}")
        }
        val bx = state.wordsBox.infoH(Float.NaN)
        out.appendLine("  wordsBox infoH min=${bx.min} pref=${bx.preferred} max=${bx.max}")
        val br = state.buttonRow.infoH(Float.NaN)
        out.appendLine("  buttonRow infoH min=${br.min} pref=${br.preferred} max=${br.max}")
        val fbut = state.foldButtons.infoH(Float.NaN)
        out.appendLine("  foldButtons infoH min=${fbut.min} pref=${fbut.preferred} max=${fbut.max}")
    }

    private var window: AppWindowState? = null

    @Composable
    private fun TmpWindow(state: AppWindowState) {
        AppWindow(state)
    }

    @Test
    fun probe() {
        RuntimeEnvironment.setFontScale(2f)
        val state = AppWindowState(EmptyFolderNames(), EmptyTrackList())
        window = state
        state.folderTriggerEnabled.value = false
        state.libraryAvailable.value = true
        state.firstRunState.value = 1
        state.offerWidth(360f)
        state.offerHeight(300f)
        composeTestRule.setContent {
            generatedScreenHost {
                deckLabelAnswers(widthBeforeLayout = 360f)
                Box(Modifier) {
                    TmpWindow(state)
                }
            }
        }
        composeTestRule.waitForIdle()
        out.appendLine("first frame pane=${state.scope_AppWindow_firstRunPaneState != null}")
        composeTestRule.runOnIdle {
            state.firstRunTitle.value = "The device music library can't be read"
            state.firstRunBody.value =
                "It is open as your library, but access to music on this device was not granted. Allow access, or open a folder instead."
            state.firstRunSpokenLabel.value = "The device music library can't be read\nIt is open as your library."
            state.firstRunPrimaryLabel.value = "Allow access"
            state.firstRunSecondaryLabel.value = "Open a folder"
            state.firstRunLeftInset.value = 16f
            state.firstRunRightInset.value = 16f
            state.firstRunWordsTop.value = 8f
        }
        composeTestRule.waitForIdle()
        val pane = window?.scope_AppWindow_firstRunPaneState
        out.appendLine("pane=${pane != null}")
        out.appendLine("window assignedWidth=${window?.assignedWidth} keyScope width=${window?.keyScope?.width?.value} height=${window?.keyScope?.height?.value}")
        val vl = window?.verticalLayout
        if (vl != null) {
            val vh = vl.infoH(Float.NaN)
            out.appendLine("verticalLayout assignedWidth=${vl.assignedWidth} assignedHeight=${vl.assignedHeight} infoH min=${vh.min} pref=${vh.preferred} max=${vh.max} width=${vl.width.value}")
        }
        if (pane != null) {
            out.appendLine("pane width=${pane.width.value} assignedWidth=${pane.assignedWidth}")
            info(pane, "pane")
        }
        out.appendLine("primary stop bounds=" + composeTestRule.onNodeWithTag("primary-stop").getUnclippedBoundsInRoot())
        out.appendLine("headline bounds=" + composeTestRule.onNodeWithTag("headline", useUnmergedTree = true).getUnclippedBoundsInRoot())
        File("/root/probe-width.txt").writeText(out.toString())
    }
}

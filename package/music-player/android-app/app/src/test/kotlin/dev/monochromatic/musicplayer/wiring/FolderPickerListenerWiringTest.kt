//! What a listener meets on the folder picker: the shared drawing tells TalkBack which folder is current.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** The invented folder shown as current. */
private const val CURRENT_FOLDER: String = "Aster Vale"

/** Another invented folder, not current. */
private const val OTHER_FOLDER: String = "Another folder"

/** An invented folder name that needs more than two lines in the picker and is cut with an ellipsis. */
private const val LONG_CURRENT_FOLDER: String =
    "An invented folder name that keeps going across the picker line and needs more than two lines to show all of it"

/** Width of the pane in the cut-name case, in dp. */
private const val CUT_PANE_WIDTH_DP: Int = 411

/** Height of the pane in the cut-name case, in dp. */
private const val CUT_PANE_HEIGHT_DP: Int = 640

/** Width of the pane in the current-folder case, in dp. */
private const val PANE_WIDTH_DP: Int = 360

/** Height of the pane in the current-folder case, in dp. */
private const val PANE_HEIGHT_DP: Int = 640

/** Longest wait, in milliseconds, for the window's folder picker to show the library. */
private const val SHOW_WAIT_MS: Long = 10_000

/** Matches the node that speaks a folder's exact name, whether it carries it as text or as description. */
private fun speaksName(name: String): SemanticsMatcher = SemanticsMatcher("speaks $name") { node ->
    val text: String? = node.config.getOrNull(SemanticsProperties.Text)?.joinToString("") { part -> part.text }
    val described: Boolean = node.config.getOrNull(SemanticsProperties.ContentDescription)
        ?.contains(name) == true
    text == name || described
}

/** Draws the real folder picker in the generated window and checks what TalkBack is told about the current folder. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPickerListenerWiringTest {
    /** Compose test rule that hosts the picker in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Real player controller whose library the picker shows. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape the window expects. */
    @Before
    fun resetProcessState() {
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Releases any search host the controller opened for the case. */
    @After
    fun finish() {
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker(): SemanticsMatcher = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Nodes matching [matcher] that the layout placed on the screen. */
    private fun placedNodes(matcher: SemanticsMatcher): List<SemanticsNode> =
        composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced }

    /** One invented track whose folder is [name]. */
    private fun trackInFolder(name: String): Track =
        Track(uri = "content://invented/tree/listener/$name/document/0", displayPath = "$name/${titleOf(0)}.mp3")

    /** Shows the window over [library] with [current] open and opens the folder picker on the folded cover. */
    private fun showPicker(
        library: List<String>,
        current: String,
        widthDp: Int = PANE_WIDTH_DP,
        heightDp: Int = PANE_HEIGHT_DP,
    ) {
        controller.openLibrary(library.map { name -> trackInFolder(name) })
        /** Position of the current folder in the library's pages. */
        val page: Int = controller.uiState.pageLabels.indexOf(current)
        assertTrue("the library lists $current", page >= 0)
        controller.selectPage(page)
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(widthDp.dp, heightDp.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(current)).performClick()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            placedNodes(speaksName(current) and inPicker()).isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** The shown folder says "Current folder" to a screen reader and no other folder says so. */
    @Test
    fun theCurrentFolderIsToldAsCurrentFolder() {
        showPicker(listOf(CURRENT_FOLDER, OTHER_FOLDER), current = CURRENT_FOLDER)
        /** The placed node that speaks the current folder's name. */
        val current: SemanticsNode = placedNodes(speaksName(CURRENT_FOLDER) and inPicker()).single()
        /** The placed node that speaks the other folder's name. */
        val other: SemanticsNode = placedNodes(speaksName(OTHER_FOLDER) and inPicker()).single()
        assertEquals(
            "Current folder",
            current.config.getOrNull(SemanticsProperties.StateDescription),
        )
        assertNull(other.config.getOrNull(SemanticsProperties.StateDescription))
    }

    /** A cut folder name is still spoken once with its name, place, count, current words, and opens on double tap. */
    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    @Config(qualifiers = "w411dp-h640dp-xhdpi")
    fun aCutFolderNameKeepsItsWordsPlaceCountAndOpens() {
        controller.openLibrary(
            listOf(LONG_CURRENT_FOLDER, CURRENT_FOLDER).map { name -> trackInFolder(name) },
        )
        /** Position of the long folder in the library's pages. */
        val longPage: Int = controller.uiState.pageLabels.indexOf(LONG_CURRENT_FOLDER)
        assertTrue("the library lists the cut folder", longPage >= 0)
        controller.selectPage(longPage)
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(CUT_PANE_WIDTH_DP.dp, CUT_PANE_HEIGHT_DP.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(LONG_CURRENT_FOLDER))
            .performClick()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            placedNodes(speaksName(LONG_CURRENT_FOLDER) and inPicker()).isNotEmpty()
        }
        composeTestRule.waitForIdle()
        /** Every placed semantics node that speaks the cut folder's name, which must be one. */
        val spoken: List<SemanticsNode> = placedNodes(speaksName(LONG_CURRENT_FOLDER) and inPicker())
        assertEquals("the cut folder name is spoken once", 1, spoken.size)
        /** The one node TalkBack rests on for the cut folder. */
        val node: SemanticsNode = spoken.single()
        val text = node.config.getOrNull(SemanticsProperties.Text)?.joinToString("") { part -> part.text }
        assertEquals("the cut name keeps its whole text", LONG_CURRENT_FOLDER, text)
        /** Layout the drawn node reports, which must hold at most two lines and end in an ellipsis. */
        val layouts: MutableList<TextLayoutResult> = mutableListOf()
        node.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(layouts)
        /** Visible layout the node reports to accessibility services. */
        val layout: TextLayoutResult = layouts.single()
        assertEquals("the cut name keeps two lines", 2, layout.lineCount)
        assertTrue("the cut name ends in an ellipsis", layout.layoutInput.text.text.endsWith("…"))
        assertEquals(
            "the cut name says it is current",
            "Current folder",
            node.config.getOrNull(SemanticsProperties.StateDescription),
        )
        /** Place of the cut name among all folder names. */
        val place: CollectionItemInfo? = node.config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertEquals("the cut name knows its place", 0, place?.rowIndex)
        /** The list's count of folder names, which TalkBack reads beside the place. */
        val count: CollectionInfo? = generateSequence(node.parent) { parent -> parent.parent }
            .mapNotNull { ancestor -> ancestor.config.getOrNull(SemanticsProperties.CollectionInfo) }
            .firstOrNull()
        assertEquals("the list knows how many folders it has", 2, count?.rowCount)
        // Another folder is current now, so TalkBack's double tap on the cut name has a new page to open.
        composeTestRule.runOnIdle {
            controller.selectPage(controller.uiState.pageLabels.indexOf(CURRENT_FOLDER))
        }
        composeTestRule.waitForIdle()
        // The placed node that opens the folder on TalkBack's default action.
        val target = composeTestRule.onAllNodes(speaksName(LONG_CURRENT_FOLDER) and inPicker(), useUnmergedTree = true)
        /** Position of the placed node among all nodes that speak the name. */
        val placedAt: Int = target.fetchSemanticsNodes().indexOfFirst { candidate -> candidate.layoutInfo.isPlaced }
        target[placedAt].performSemanticsAction(SemanticsActions.OnClick)
        composeTestRule.waitForIdle()
        assertEquals(
            "double tap activates the cut folder",
            LONG_CURRENT_FOLDER,
            controller.uiState.pageLabels[controller.uiState.selectedPage],
        )
    }
}

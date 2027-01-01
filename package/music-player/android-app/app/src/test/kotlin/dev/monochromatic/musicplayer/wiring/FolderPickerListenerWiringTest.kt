//! What a listener meets on the folder picker: the shared drawing tells TalkBack which folder is current.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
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

/** Matches the node that speaks a folder's exact name, whether it carries it as text or as description. */
private fun speaksName(name: String): SemanticsMatcher = SemanticsMatcher("speaks $name") { node ->
    val text: String? = node.config.getOrNull(SemanticsProperties.Text)?.joinToString("") { part -> part.text }
    val described: Boolean = node.config.getOrNull(SemanticsProperties.ContentDescription)
        ?.contains(name) == true
    text == name || described
}

/** Draws the real folder picker and checks what TalkBack is told about the current folder. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPickerListenerWiringTest {
    /** Compose test rule that hosts the picker in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Draws the picker with [CURRENT_FOLDER] as the current folder. */
    private fun showPicker() {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(360.dp, 640.dp)) {
                    folderPickerPane(
                        sections = railFor(listOf(CURRENT_FOLDER, OTHER_FOLDER)),
                        currentFolder = CURRENT_FOLDER,
                        onSelectFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** The shown folder says "Current folder" to a screen reader and no other folder says so. */
    @Test
    fun theCurrentFolderIsToldAsCurrentFolder() {
        showPicker()
        val current = composeTestRule.onNode(speaksName(CURRENT_FOLDER))
        val other = composeTestRule.onNode(speaksName(OTHER_FOLDER))
        assertEquals(
            "Current folder",
            current.fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription),
        )
        assertNull(other.fetchSemanticsNode().config.getOrNull(SemanticsProperties.StateDescription))
    }

    /** A cut folder name is still spoken once with its name, place, count, current words, and opens on double tap. */
    @Test
    @GraphicsMode(GraphicsMode.Mode.NATIVE)
    @Config(qualifiers = "w411dp-h640dp-xhdpi")
    fun aCutFolderNameKeepsItsWordsPlaceCountAndOpens() {
        /** Folder whose name was activated by the screen reader's default action. */
        var opened: String? = null
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(CUT_PANE_WIDTH_DP.dp, CUT_PANE_HEIGHT_DP.dp)) {
                    folderPickerPane(
                        sections = railFor(listOf(LONG_CURRENT_FOLDER, CURRENT_FOLDER)),
                        currentFolder = LONG_CURRENT_FOLDER,
                        onSelectFolder = { name -> opened = name },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        /** Every semantics node that speaks the cut folder's name, which must be one. */
        val spoken = composeTestRule.onAllNodes(speaksName(LONG_CURRENT_FOLDER)).fetchSemanticsNodes()
        assertEquals("the cut folder name is spoken once", 1, spoken.size)
        /** The one node TalkBack rests on for the cut folder. */
        val node = spoken.single()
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
        val count: CollectionInfo? = node.parent?.config?.getOrNull(SemanticsProperties.CollectionInfo)
        assertEquals("the list knows how many folders it has", 2, count?.rowCount)
        composeTestRule.onNode(speaksName(LONG_CURRENT_FOLDER))
            .performSemanticsAction(SemanticsActions.OnClick)
        composeTestRule.waitForIdle()
        assertEquals("double tap activates the cut folder", LONG_CURRENT_FOLDER, opened)
    }
}

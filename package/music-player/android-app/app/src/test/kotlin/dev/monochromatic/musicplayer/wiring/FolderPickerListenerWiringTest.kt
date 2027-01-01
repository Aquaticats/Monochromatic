//! What a listener meets on the folder picker: the shared drawing tells TalkBack which folder is current.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The invented folder shown as current. */
private const val CURRENT_FOLDER: String = "Aster Vale"

/** Another invented folder, not current. */
private const val OTHER_FOLDER: String = "Another folder"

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
}

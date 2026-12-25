//! The names of the first view stand in the pane before a large library is laid out
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Folders under each of the two letters: together far more than are laid out during composition. */
private const val FOLDERS_A_LETTER: Int = 50_000

/** Renders the folder picker over a large library and looks before the layout off the main thread is done. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPickerFirstViewWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Names under two letters, told apart from other cases' libraries by [mark]. */
    private fun twoLetters(mark: String): List<String> =
        List(FOLDERS_A_LETTER) { at -> "A $mark %06d".format(at) } +
            List(FOLDERS_A_LETTER) { at -> "M $mark %06d".format(at) }

    /** Opens the pane on [names] with [current] as the current folder, and asserts that [seen] is shown at once. */
    private fun assertShownAtOnce(names: List<String>, current: String?, seen: String) {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(360.dp, 640.dp)) {
                    folderPickerPane(sections = railFor(names), currentFolder = current, onSelectFolder = { })
                }
            }
        }
        composeTestRule.onNodeWithText(seen).assertIsDisplayed()
    }

    @Test
    fun showsTheStartOfTheListAtOnce() =
        assertShownAtOnce(twoLetters("start"), current = null, seen = "A start 000000")

    @Test
    fun showsTheCurrentFoldersLetterAtOnce() =
        assertShownAtOnce(twoLetters("current"), current = "M current 000001", seen = "M current 000000")
}

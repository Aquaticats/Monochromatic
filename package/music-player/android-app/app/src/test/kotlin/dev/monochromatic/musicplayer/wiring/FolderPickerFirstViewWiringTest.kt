//! The names of the first view stand in the pane before a large library is laid out
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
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
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Folders under each of the two letters: together far more than are laid out during composition. */
private const val FOLDERS_A_LETTER: Int = 50_000

/** Width of the pane each case renders, a phone's width. */
private const val PANE_WIDTH_DP: Int = 360

/** Height of the pane each case renders. */
private const val PANE_HEIGHT_DP: Int = 640

/** Renders the folder picker in the generated window over a large library and looks before the layout is done. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPickerFirstViewWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Real player controller whose library the window shows. */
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

    /** Names under two letters, told apart from other cases' libraries by [mark]. */
    private fun twoLetters(mark: String): List<String> =
        List(FOLDERS_A_LETTER) { at -> "A $mark %06d".format(at) } +
            List(FOLDERS_A_LETTER) { at -> "M $mark %06d".format(at) }

    /** One invented track per folder name, each URI inside a granted folder tree. */
    private fun libraryOf(names: List<String>): List<Track> = names.mapIndexed { at, name ->
        Track(
            uri = "content://invented/tree/first/$at/document/0",
            displayPath = "$name/${titleOf(0)}.mp3",
        )
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker() = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Opens the window on [names] with [current] as the current folder, and asserts that [seen] is shown at once. */
    private fun assertShownAtOnce(names: List<String>, current: String, seen: String) {
        controller.openLibrary(libraryOf(names))
        /** Position of the chosen folder among the library's pages. */
        val page: Int = controller.uiState.pageLabels.indexOf(current)
        controller.selectPage(page)
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(PANE_WIDTH_DP.dp, PANE_HEIGHT_DP.dp)) {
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
        composeTestRule.onNode(hasText(seen) and inPicker(), useUnmergedTree = true).assertIsDisplayed()
    }

    @Test
    fun showsTheStartOfTheListAtOnce() =
        assertShownAtOnce(twoLetters("start"), current = "A start 000000", seen = "A start 000000")

    @Test
    fun showsTheCurrentFoldersLetterAtOnce() =
        assertShownAtOnce(twoLetters("current"), current = "M current 000001", seen = "M current 000000")
}

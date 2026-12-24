//! How many folder names the picker composes at several library sizes, and how long opening it takes
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.NAMES_LAID_OUT_AT_ONCE
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/** Width of the pane each case renders, a phone's width. */
private const val PANE_WIDTH_DP: Int = 360

/** Height of the pane each case renders. */
private const val PANE_HEIGHT_DP: Int = 640

/** Smallest side of a folder name target, which bounds how many lines and names fit in the pane. */
private const val TARGET_DP: Int = 48

/** How many panes' worth of names may stand composed: the one seen, and a little beside it. */
private const val PANES_COMPOSED: Int = 3

/** Most names the pane may compose, from the targets that fit into the composed height and width. */
private const val COMPOSED_LIMIT: Int = (PANE_HEIGHT_DP / TARGET_DP) * (PANE_WIDTH_DP / TARGET_DP) * PANES_COMPOSED

/** How long a case waits for the names of a large library to be laid out. */
private const val LAYOUT_WAIT_MS: Long = 120_000

/** Small, middling and million-track library sizes, in folders. */
private val FOLDER_COUNTS: List<Int> = listOf(100, 1_000, 100_000)

/** Whether the layout off the main thread has said it is done; Robolectric empties its log between cases. */
internal fun wholeRowsLaidOut(): Boolean =
    ShadowLog.getLogsForTag("MusicPlayerFolderPane").any { line -> line.msg.startsWith("folder names laid out") }

/** Renders the folder picker over invented libraries and counts the names it composes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPickerComposesWhatIsSeenWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Names of [count] folders, all under one letter. */
    private fun underOneLetter(count: Int): List<String> = List(count) { at -> "A folder %06d".format(at) }

    /** Names of [count] folders, spread over the Latin letters in turn. */
    private fun spreadOverLetters(count: Int): List<String> = List(count) { at ->
        "${'A' + at % ('Z' - 'A' + 1)} folder %06d".format(at)
    }

    /** Opens the pane on [names], and asserts that only what is seen and a little beside it is composed. */
    private fun assertComposesWhatIsSeen(label: String, names: List<String>) {
        val sections: List<RailSection> = railFor(names)
        val began: Long = System.nanoTime()
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.size(PANE_WIDTH_DP.dp, PANE_HEIGHT_DP.dp)) {
                    folderPickerPane(sections = sections, currentFolder = null, onSelectFolder = { })
                }
            }
        }
        val matcher = hasText("folder", substring = true)
        composeTestRule.waitUntil(timeoutMillis = LAYOUT_WAIT_MS) {
            // Up to 256 names are whole at once; more are whole only when laid out off the main thread.
            (names.size <= NAMES_LAID_OUT_AT_ONCE || wholeRowsLaidOut()) &&
                composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
        val openedMs: Long = (System.nanoTime() - began) / 1_000_000
        val composed: Int = composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes().size
        println("folder pane: $label, ${names.size} folders, composed $composed, opened in $openedMs ms")
        assertTrue("$label: composed $composed of ${names.size} names", composed <= COMPOSED_LIMIT)
    }

    @Test
    fun composesHundredFoldersOneLetter() = assertComposesWhatIsSeen("under one letter", underOneLetter(FOLDER_COUNTS[0]))

    @Test
    fun composesThousandFoldersOneLetter() = assertComposesWhatIsSeen("under one letter", underOneLetter(FOLDER_COUNTS[1]))

    @Test
    fun composesHundredThousandFoldersOneLetter() = assertComposesWhatIsSeen("under one letter", underOneLetter(FOLDER_COUNTS[2]))

    @Test
    fun composesHundredFoldersSpread() = assertComposesWhatIsSeen("spread over letters", spreadOverLetters(FOLDER_COUNTS[0]))

    @Test
    fun composesThousandFoldersSpread() = assertComposesWhatIsSeen("spread over letters", spreadOverLetters(FOLDER_COUNTS[1]))

    @Test
    fun composesHundredThousandFoldersSpread() = assertComposesWhatIsSeen("spread over letters", spreadOverLetters(FOLDER_COUNTS[2]))
}

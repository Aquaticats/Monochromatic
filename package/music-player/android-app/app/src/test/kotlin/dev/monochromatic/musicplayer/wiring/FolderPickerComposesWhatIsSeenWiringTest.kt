//! How many folder names the picker composes at several library sizes, and how long opening it takes
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NAMES_LAID_OUT_AT_ONCE
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertTrue
import org.junit.Before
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

/** Renders the folder picker in the generated window and counts the names it composes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPickerComposesWhatIsSeenWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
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

    /** Names of [count] folders, all under one letter. */
    private fun underOneLetter(count: Int): List<String> = List(count) { at -> "A folder %06d".format(at) }

    /** Names of [count] folders, spread over the Latin letters in turn. */
    private fun spreadOverLetters(count: Int): List<String> = List(count) { at ->
        "${'A' + at % ('Z' - 'A' + 1)} folder %06d".format(at)
    }

    /** One invented track per folder name, each URI inside a granted folder tree. */
    private fun libraryOf(names: List<String>): List<Track> = names.mapIndexed { at, name ->
        Track(
            uri = "content://invented/tree/folder/$at/document/0",
            displayPath = "$name/${titleOf(0)}.mp3",
        )
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker() = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Opens the pane on [names], and asserts that only what is seen and a little beside it is composed. */
    private fun assertComposesWhatIsSeen(label: String, names: List<String>) {
        controller.openLibrary(libraryOf(names))
        // The folder the trigger names, which is the first page the library shows.
        val current: String = controller.uiState.pageLabels.first()
        val began: Long = System.nanoTime()
        ShadowLog.clear()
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
        composeTestRule.waitForIdle()
        val matcher = hasText("folder", substring = true) and inPicker()
        try {
            composeTestRule.waitUntil(timeoutMillis = 5_000) {
                // Up to 256 names are whole at once; more are whole only when laid out off the main thread.
                (names.size <= NAMES_LAID_OUT_AT_ONCE || wholeRowsLaidOut()) &&
                    composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
            }
        } catch (timeout: Throwable) {
            /** Names present in the picker when the wait ended. */
            val present = composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes().size
            /** Left pane picker tag presence. */
            val tags = composeTestRule.onAllNodes(hasOneTagOf(FOLDER_PICKER_TAGS), useUnmergedTree = true)
                .fetchSemanticsNodes().map { node -> node.config.getOrNull(SemanticsProperties.TestTag) }
            /** Layout logs this run wrote. */
            val logs = ShadowLog.getLogsForTag("MusicPlayerFolderPane").map { line -> line.msg }
            throw AssertionError("$label present=$present tags=$tags logs=$logs", timeout)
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

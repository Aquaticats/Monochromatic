//! What the open folder pane holds on the heap for each folder, and how many names it composes, at the folders of a
//! million songs under one letter
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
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
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.liveHeapBytes
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/** A million songs at 120 to a folder. */
private const val MANY_FOLDERS: Int = 8_400

/** Folders of the smaller library, whose pane holds all that does not grow with the folders. */
private const val FEW_FOLDERS: Int = 1_000

/**
 * Most bytes a folder may add to what the open pane holds.
 *
 * At 8,400 folders this allows under 9 MB, of the 256 MB a phone gives the app.
 */
private const val BYTES_A_FOLDER: Long = 1_024

/** Most names that may stand composed in the pane of this test: what fits into three panes of 48 dp targets. */
private const val COMPOSED_AT_MOST: Int = (640 / 48) * (360 / 48) * 3

/** Width of the pane each case renders, a phone's width. */
private const val PANE_WIDTH_DP: Int = 360

/** Height of the pane each case renders. */
private const val PANE_HEIGHT_DP: Int = 640

/** How long the layout of a library may take. */
private const val HEAP_LAYOUT_WAIT_MS: Long = 120_000

/** Renders the generated window with its folder picker open over libraries of several sizes. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w360dp-h640dp-xhdpi")
class FolderPaneHeapWiringTest {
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

    /** One invented track in each of [count] folders under one letter. */
    private fun tracksOf(count: Int): List<Track> = List(count) { at ->
        Track(
            uri = "content://invented/tree/heap/$at/document/0",
            displayPath = "A folder %05d/${titleOf(0)}.mp3".format(at),
        )
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker() = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Matches composed folder names in the picker, read from the merged tree as the target count. */
    private fun namesMatcher() = hasText("folder", substring = true) and inPicker()

    /** Waits until [count] folders have their names laid out and at least one name stands in the picker. */
    private fun awaitNames(count: Int) {
        composeTestRule.waitUntil(timeoutMillis = HEAP_LAYOUT_WAIT_MS) {
            // The names are asked for first: asking is what lets the state written from outside reach the screen.
            composeTestRule.onAllNodes(namesMatcher()).fetchSemanticsNodes().isNotEmpty() &&
                (count <= NAMES_LAID_OUT_AT_ONCE || wholeRowsLaidOut())
        }
        composeTestRule.waitForIdle()
    }

    /** How many folder targets the merged tree holds in the open picker. */
    private fun composedNames(): Int = composeTestRule.onAllNodes(namesMatcher()).fetchSemanticsNodes().size

    @Test
    fun aFolderCostsAnOpenPaneLittle() {
        // Both libraries are built before the first count, so their names weigh in both counts alike.
        /** Library of the smaller size, built before the first count. */
        val few: BuiltLibrary = buildLibrary(tracksOf(FEW_FOLDERS))
        /** Library of the larger size, built before the first count. */
        val many: BuiltLibrary = buildLibrary(tracksOf(MANY_FOLDERS))
        controller.openBuilt(few, feedSearch = false)
        /** Folder the trigger names, which is the first page the library shows. */
        val current: String = controller.uiState.pageLabels.first()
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
        ShadowLog.clear()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(current)).performClick()
        awaitNames(FEW_FOLDERS)
        val heldWithFew: Long = liveHeapBytes()
        ShadowLog.clear()
        composeTestRule.runOnIdle { controller.openBuilt(many, feedSearch = false) }
        awaitNames(MANY_FOLDERS)
        val composed: Int = composedNames()
        val heldWithMany: Long = liveHeapBytes()
        val aFolder: Long = (heldWithMany - heldWithFew) / (MANY_FOLDERS - FEW_FOLDERS)
        println("folder pane: $aFolder bytes a folder, $composed names composed at $MANY_FOLDERS folders")
        assertTrue("$aFolder bytes a folder, over $BYTES_A_FOLDER", aFolder <= BYTES_A_FOLDER)
        assertTrue("$composed names composed, over $COMPOSED_AT_MOST", composed in 1..COMPOSED_AT_MOST)
    }
}

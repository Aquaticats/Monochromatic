// Cases of the folder list inside the generated whole window: the picker opens from the folder trigger and closes
// with Back on the narrow window, the names stand in the app's lazy list with headings and the current folder marked,
// a rail tap reaches the far letter, and the rail and names answer the arrow keys.

package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.withKeyDown
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FOLDER_PICKER_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.wholeWindowFromSlintIsOn
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Count of folders under each of the two letters of the large library. */
private const val FOLDERS_PER_LETTER: Int = 80

/** Width in dp of the unfolded two-pane window. */
private const val UNFOLDED_WIDTH_DP: Int = 851

/** Width in dp of the folded narrow window. */
private const val NARROW_WIDTH_DP: Int = 411

/** Height in dp of the window in every case. */
private const val WINDOW_HEIGHT_DP: Int = 891

/** Renders the generated whole window with the folder list and checks what a listener meets there. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class WholeWindowFoldersWiringTest {
    /** Hosts the window in an activity whose Back dispatcher the cases press. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        wholeWindowFromSlintIsOn = true
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Gives the other test classes of this process the hand-written pages back. */
    @After
    fun drawTheHandWrittenPagesAgain() {
        wholeWindowFromSlintIsOn = false
    }

    /** Shows the generated window [widthDp] wide and waits for its first frames. */
    private fun showWindow(widthDp: Int) {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(width = widthDp.dp, height = WINDOW_HEIGHT_DP.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Whether a node or one of its ancestors carries the test tag [tag]. */
    private fun insideTag(node: androidx.compose.ui.semantics.SemanticsNode, tag: String): Boolean {
        var current: androidx.compose.ui.semantics.SemanticsNode? = node
        while (current != null) {
            if (current.config.getOrNull(SemanticsProperties.TestTag) == tag) return true
            current = current.parent
        }
        return false
    }

    /** Count of nodes whose text list holds exactly [text]. */
    private fun countText(text: String): Int =
        composeTestRule.onAllNodes(hasText(text), useUnmergedTree = true).fetchSemanticsNodes().size

    /** Count of nodes that show [text] or speak it, since a generated button draws no separate text node. */
    private fun countSpoken(text: String): Int =
        composeTestRule.onAllNodes(
            SemanticsMatcher("shows or speaks $text") { node ->
                val texts = node.config.getOrNull(SemanticsProperties.Text)?.map { item -> item.text }.orEmpty()
                val spoken = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
                texts.any { line -> line == text } || spoken.any { line -> line.contains(text) }
            },
            useUnmergedTree = true,
        ).fetchSemanticsNodes().size

    /** Two invented folders, each with one song. */
    private fun twoFolders(): List<Track> = listOf(
        Track(uri = "content://invented/tree/alpha/document/0", displayPath = "Alpha/${titleOf(0)}.mp3"),
        Track(uri = "content://invented/tree/beta/document/1", displayPath = "Beta/${titleOf(1)}.mp3"),
    )

    /** Many invented folders under two letters, enough that the names list scrolls. */
    private fun twoLetterLibrary(): List<Track> = buildList {
        for (at in 0 until FOLDERS_PER_LETTER) {
            add(
                Track(
                    uri = "content://invented/tree/a/document/$at",
                    displayPath = "A folder %03d/${titleOf(at % 40)}.mp3".format(at),
                ),
            )
        }
        for (at in 0 until FOLDERS_PER_LETTER) {
            add(
                Track(
                    uri = "content://invented/tree/b/document/$at",
                    displayPath = "B folder %03d/${titleOf(at % 40)}.mp3".format(at),
                ),
            )
        }
    }

    /** On the narrow window the trigger opens the list in place of the songs and Back closes it. */
    @Test
    fun theTriggerOpensTheFolderListAndBackClosesIt() {
        controller.openLibrary(twoFolders())
        showWindow(NARROW_WIDTH_DP)
        composeTestRule.onNodeWithContentDescription(
            folderTriggerContentDescription("Alpha"),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        assertTrue("the folder names show, found Beta", countText("Beta") >= 1)
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        assertTrue("the songs are back once Back closed the list", countSpoken(titleOf(0)) >= 1)
    }

    /** Tapping a folder name in the open list selects its folder and closes the list. */
    @Test
    fun tappingAFolderNameSelectsIt() {
        controller.openLibrary(twoFolders())
        showWindow(NARROW_WIDTH_DP)
        composeTestRule.onNodeWithContentDescription(
            folderTriggerContentDescription("Alpha"),
            useUnmergedTree = true,
        ).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText("Beta"), useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertEquals("Beta became the shown page", 1, controller.uiState.selectedPage)
        assertTrue("the folder's song shows after the pick closes", countSpoken(titleOf(1)) >= 1)
    }

    /** The unfolded window lists the folders in the app's lazy list, with headings and the current folder marked. */
    @Test
    fun theUnfoldedWindowShowsTheAppLazyList() {
        controller.openLibrary(twoFolders())
        controller.selectPage(1)
        showWindow(UNFOLDED_WIDTH_DP)
        composeTestRule.onNodeWithTag(FOLDER_PICKER_TAG, useUnmergedTree = true).assertExists()
        /** The folder names list inside the picker. */
        val names = composeTestRule.onNode(
            hasScrollToIndexAction() and hasAnyAncestor(hasTestTag(FOLDER_PICKER_TAG)),
            useUnmergedTree = true,
        ).fetchSemanticsNode()
        /** Collection count the list reports to TalkBack. */
        val collection = names.config.getOrNull(SemanticsProperties.CollectionInfo)
        assertEquals("the names list counts both folders", 2, collection?.rowCount)
        assertTrue(
            "the letter heading shows",
            composeTestRule.onAllNodes(
                hasText("A") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading),
                useUnmergedTree = true,
            ).fetchSemanticsNodes().isNotEmpty(),
        )
        assertEquals(
            "the open folder says it is current",
            "Current folder",
            composeTestRule.onNode(hasText("Beta"), useUnmergedTree = true).fetchSemanticsNode()
                .config.getOrNull(SemanticsProperties.StateDescription),
        )
    }

    /** A rail tap scrolls the names list to the far letter on both panes. */
    @Test
    fun aRailTapReachesTheFarLetter() {
        controller.openLibrary(twoLetterLibrary())
        showWindow(UNFOLDED_WIDTH_DP)
        composeTestRule.onNode(hasText("B"), useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        println("WOFTEST bounds=${composeTestRule.onNode(hasText("B folder 000"), useUnmergedTree = true).getUnclippedBoundsInRoot()} root=${composeTestRule.onRoot().getUnclippedBoundsInRoot()}")
        println("WOFTEST a000=${composeTestRule.onAllNodes(hasText("A folder 000"), useUnmergedTree = true).fetchSemanticsNodes().map { composeTestRule.onNode(hasText("A folder 000"), useUnmergedTree = true).getUnclippedBoundsInRoot() }}")
        println("WOFTEST railB=${composeTestRule.onNode(hasText("B"), useUnmergedTree = true).getUnclippedBoundsInRoot()}")
        println("WOFTEST scrollNode=${composeTestRule.onAllNodes(hasScrollToIndexAction(), useUnmergedTree = true).fetchSemanticsNodes().map { node -> node.config.getOrNull(SemanticsProperties.CollectionInfo) }}")
        println("WOFTEST visibleTexts=${composeTestRule.onAllNodes(hasText("B folder 000"), useUnmergedTree = true).fetchSemanticsNodes().size} a000=${composeTestRule.onAllNodes(hasText("A folder 000"), useUnmergedTree = true).fetchSemanticsNodes().size}")
        composeTestRule.onNode(hasText("B folder 000"), useUnmergedTree = true).assertIsDisplayed()
    }

    /** The names list takes focus from the host chord and walks to the last folder with End. */
    @Test
    fun arrowKeysWalkTheNamesList() {
        controller.openLibrary(twoLetterLibrary())
        showWindow(UNFOLDED_WIDTH_DP)
        composeTestRule.onRoot().performKeyInput {
            withKeyDown(Key.AltLeft) {
                pressKey(Key.One)
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText("B folder 079"), useUnmergedTree = true).assertIsDisplayed()
    }

    /** Tab reaches the rail's own stop and arrow keys plus Enter choose the next letter. */
    @Test
    fun arrowKeysChooseARailLetter() {
        controller.openLibrary(listOf(
            Track(uri = "content://invented/tree/alpha/document/0", displayPath = "Alpha/${titleOf(0)}.mp3"),
            Track(uri = "content://invented/tree/beta/document/1", displayPath = "Beta/${titleOf(1)}.mp3"),
            Track(uri = "content://invented/tree/gamma/document/2", displayPath = "Gamma/${titleOf(2)}.mp3"),
        ))
        showWindow(UNFOLDED_WIDTH_DP)
        var found = false
        for (press in 0 until 8) {
            composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
            composeTestRule.waitForIdle()
            /** Focused node that tab landed on. */
            val focused = composeTestRule.onAllNodes(
                SemanticsMatcher.keyIsDefined(SemanticsProperties.Focused),
                useUnmergedTree = true,
            ).fetchSemanticsNodes().filter { node -> node.config.getOrNull(SemanticsProperties.Focused) == true }
            if (focused.any { node -> node.config.getOrNull(SemanticsProperties.TestTag) == "rail-stop" }) {
                found = true
                break
            }
        }
        assertTrue("Tab reaches the rail stop", found)
        composeTestRule.onRoot().performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.Enter) }
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText("Gamma"), useUnmergedTree = true).assertIsDisplayed()
    }
}

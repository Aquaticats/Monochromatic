//! What the lazy rows of the folder picker must keep: the jumps, the place, the ring, the hinge and the reader's words
package dev.monochromatic.musicplayer.wiring

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.mutableStateOf
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.HostKeyLocalContext
import dev.monochromatic.musicplayer.HostKeyLocalFocusRequest
import dev.monochromatic.musicplayer.LocalTabletopBand
import dev.monochromatic.musicplayer.core.HostKeyContext
import dev.monochromatic.musicplayer.core.HostKeyLayout
import dev.monochromatic.musicplayer.core.HostKeyRoute
import dev.monochromatic.musicplayer.core.HostKeyZone
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.railFor
import dev.monochromatic.musicplayer.folderPickerPane
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** How long a case waits for the names of a large library to be laid out. */
private const val ROWS_WAIT_MS: Long = 120_000

/** Folders under each of the two letters of the large library, far above what is laid out during composition. */
private const val FOLDERS_A_LETTER: Int = 3_000

/** How far one scroll of a case moves the list, in pixels; several lines. */
private const val SCROLL_PX: Float = 1_000f

/** The hinge band of the tabletop case, in window pixels. */
private val BAND = TabletopBand(topPx = 600, bottomPx = 700)

/** Drives the folder picker over a library large enough to be laid out off the main thread. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w480dp-h640dp-xhdpi")
class FolderPickerRowsBehaviourWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Library of two letters. */
    private val sections: List<RailSection> = railFor(
        List(FOLDERS_A_LETTER) { at -> "A folder %05d".format(at) } +
            List(FOLDERS_A_LETTER) { at -> "B folder %05d".format(at) },
    )

    /** Width the pane is drawn at. */
    private val width = mutableStateOf(360)

    /** Folder marked as current. */
    private val current = mutableStateOf<String?>(null)

    /** Sections the pane is given. */
    private val given = mutableStateOf(sections)

    /** Input-mode manager of the rendered pane. */
    private lateinit var inputModes: InputModeManager

    /**
     * Forgets the rows kept from the case before, which had the same library: each case then lays its own out off
     * the main thread, and [wholeRowsLaidOut] can tell when it has.
     */
    @Before
    fun forgetKeptRows() {
        val kept = Class.forName("dev.monochromatic.musicplayer.FolderNameRowsStateKt").getDeclaredField("lastLaidOut")
        kept.isAccessible = true
        kept.set(null, null)
    }

    /** The pane under test, with the host's key state around it when [keys] is set. */
    @androidx.compose.runtime.Composable
    private fun pane(band: TabletopBand? = null, keys: Boolean = false) {
        inputModes = LocalInputModeManager.current
        MaterialTheme {
            CompositionLocalProvider(
                LocalTabletopBand provides band,
                HostKeyLocalContext provides if (keys) keyContext() else null,
                HostKeyLocalFocusRequest provides if (keys) HostKeyZone.NAMES else null,
            ) {
                Box(modifier = Modifier.size(width.value.dp, 640.dp)) {
                    folderPickerPane(sections = given.value, currentFolder = current.value, onSelectFolder = { })
                }
            }
        }
    }

    /** Host state in which the names list holds focus. */
    private fun keyContext() = HostKeyContext(
        route = HostKeyRoute.PLAYER,
        menuOpen = false,
        textFieldFocused = false,
        rootFocused = false,
        playbackMode = PlaybackMode.IN_ORDER,
        layout = HostKeyLayout.UNFOLDED,
        zone = HostKeyZone.NAMES,
    )

    /** Waits until all the library's rows are laid out, not only those of a first view, and the name is composed. */
    private fun awaitName(name: String) {
        composeTestRule.waitUntil(ROWS_WAIT_MS) {
            wholeRowsLaidOut() && composeTestRule.onAllNodes(hasText(name), useUnmergedTree = true).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** Asserts that the name stands in view. */
    private fun assertSeen(name: String) {
        composeTestRule.onNode(hasText(name), useUnmergedTree = true).assertIsDisplayed()
    }

    /** Scrolls the names list down by [SCROLL_PX]. */
    private fun scrollDown() {
        composeTestRule.onNode(hasScrollToIndexAction())
            .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> check(scroll(0f, SCROLL_PX)) }
        composeTestRule.waitForIdle()
    }

    /** The first name in view, in reading order. */
    private fun firstNameSeen(): String = composeTestRule
        .onAllNodes(hasText("folder", substring = true), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .filter { node -> node.boundsInRoot.top > 0f && node.boundsInRoot.height > 0f }
        .minWith(compareBy({ node -> node.boundsInRoot.top }, { node -> node.boundsInRoot.left }))
        .config[SemanticsProperties.Text]
        .first()
        .text

    /** The list opens at the current folder's letter, its first name under the heading. */
    @Test
    fun opensAtTheCurrentFoldersLetter() {
        current.value = "B folder 00007"
        composeTestRule.setContent { pane() }
        awaitName("B folder 00007")
        assertSeen("B folder 00000")
        composeTestRule.onNode(hasText("B") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
            .assertIsDisplayed()
    }

    /** A rail tap scrolls to the heading of a letter thousands of names away. */
    @Test
    fun railTapReachesAFarLetter() {
        composeTestRule.setContent { pane() }
        awaitName("A folder 00000")
        composeTestRule.onNode(hasText("B") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Selected))
            .performClick()
        awaitName("B folder 00000")
        assertSeen("B folder 00000")
    }

    /** The End key puts the ring on the last name and brings its line into view. */
    @Test
    fun theRingBringsItsLineIntoView() {
        composeTestRule.setContent { pane(keys = true) }
        awaitName("A folder 00000")
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.onRoot().performKeyInput { pressKey(Key.MoveEnd) }
        awaitName("B folder 02999")
        assertSeen("B folder 02999")
    }

    /** A new width breaks the lines elsewhere, and the name at the top stays in view. */
    @Test
    fun aNewWidthKeepsTheNamesInView() {
        composeTestRule.setContent { pane() }
        awaitName("A folder 00000")
        scrollDown()
        scrollDown()
        val top: String = firstNameSeen()
        composeTestRule.runOnIdle { width.value = 480 }
        // The new rows are in once two names of one line stand farther apart to the right than the old width allows.
        composeTestRule.waitUntil(ROWS_WAIT_MS) {
            composeTestRule.onAllNodes(hasText("folder", substring = true), useUnmergedTree = true)
                .fetchSemanticsNodes()
                .any { node -> node.boundsInRoot.right > composeTestRule.density.run { 360.dp.toPx() } }
        }
        composeTestRule.waitForIdle()
        assertSeen(top)
    }

    /** A screen built anew, as after a rotation, shows the names it showed. */
    @Test
    fun aRebuiltScreenShowsTheSameNames() {
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent { pane() }
        awaitName("A folder 00000")
        scrollDown()
        scrollDown()
        val top: String = firstNameSeen()
        width.value = 480
        restoration.emulateSavedInstanceStateRestore()
        awaitName(top)
        assertSeen(top)
    }

    /** While a changed library is laid out, the names shown before stay. */
    @Test
    fun theOldNamesStayWhileNewOnesAreLaidOut() {
        composeTestRule.setContent { pane() }
        awaitName("A folder 00000")
        composeTestRule.runOnIdle { given.value = railFor(List(FOLDERS_A_LETTER * 4) { at -> "A folder %05d".format(at) }) }
        composeTestRule.waitForIdle()
        assertSeen("A folder 00000")
    }

    /** A screen reader hears each letter as a heading and each name with its place among all names. */
    @Test
    fun lettersAreHeadingsAndNamesKnowTheirPlace() {
        current.value = "B folder 00000"
        composeTestRule.setContent { pane() }
        awaitName("B folder 00000")
        composeTestRule.onNode(hasText("B") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
            .assertIsDisplayed()
        val place = composeTestRule.onNode(hasText("B folder 00000"))
            .fetchSemanticsNode().config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertEquals(FOLDERS_A_LETTER, place?.rowIndex)
    }

    /** No name lies on the hinge band, at opening or after scrolling deep into a long letter. */
    @Test
    fun noNameLiesOnTheHingeBand() {
        composeTestRule.setContent { pane(band = BAND) }
        awaitName("A folder 00000")
        repeat(3) { step ->
            val cut = composeTestRule.onAllNodes(hasText("folder", substring = true), useUnmergedTree = true)
                .fetchSemanticsNodes()
                .map { node -> node.boundsInRoot }
                .filter { bounds -> bounds.height > 0f && bounds.top < BAND.bottomPx && bounds.bottom > BAND.topPx }
            assertTrue("step $step: names on the band: $cut", cut.isEmpty())
            scrollDown()
        }
        assertTrue("names are shown below the band after scrolling", firstNameSeen().isNotEmpty())
    }
}

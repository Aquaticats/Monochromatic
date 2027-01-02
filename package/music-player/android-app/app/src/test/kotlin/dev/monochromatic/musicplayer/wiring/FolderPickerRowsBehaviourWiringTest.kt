//! What the lazy rows of the folder picker must keep: the jumps, the place, the ring, the hinge and the reader's words
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.size
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.withKeyDown
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.flowOf
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/** How long a case waits for the names of a large library to be laid out. */
private const val ROWS_WAIT_MS: Long = 120_000

/** Longest wait, in milliseconds, for the picker to appear. */
private const val SHOW_WAIT_MS: Long = 10_000

/** Folders under each of the two letters of the large library, far above what is laid out during composition. */
private const val FOLDERS_A_LETTER: Int = 3_000

/** How far one scroll of a case moves the list, in pixels; several lines. */
private const val SCROLL_PX: Float = 1_000f

/** The hinge band of the tabletop case, in window pixels. */
private val BAND = TabletopBand(topPx = 600, bottomPx = 700)

/** Width the window is drawn at when a case starts, in dp. */
private const val START_WIDTH_DP: Int = 360

/** Width a case changes the window to, in dp. */
private const val WIDE_WIDTH_DP: Int = 480

/** Height of the window in every case, in dp. */
private const val WINDOW_HEIGHT_DP: Int = 640

/** Drives the folder picker in the generated window over a library large enough to be laid out off the main thread. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w480dp-h640dp-xhdpi")
class FolderPickerRowsBehaviourWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Real player controller whose library the window shows. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Library of two letters. */
    private val baseNames: List<String> =
        List(FOLDERS_A_LETTER) { at -> "A folder %05d".format(at) } +
            List(FOLDERS_A_LETTER) { at -> "B folder %05d".format(at) }

    /** Width the window is drawn at. */
    private val width = mutableStateOf(START_WIDTH_DP)

    /** Folder marked as current, or null for the first folder of the library. */
    private val current = mutableStateOf<String?>(null)

    /** Input-mode manager of the rendered window. */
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
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Puts the real platform window tracker back after a case supplied its own fold. */
    @After
    fun restoreWindowTracker() {
        WindowInfoTracker.reset()
    }

    /** One invented track per folder name, each URI inside a granted folder tree. */
    private fun tracksFor(names: List<String>): List<Track> = names.mapIndexed { at, name ->
        Track(
            uri = "content://invented/tree/rows/$at/document/0",
            displayPath = "$name/${titleOf(0)}.mp3",
        )
    }

    /** Matches a node inside either copy of the folder picker in the generated window. */
    private fun inPicker(): SemanticsMatcher = hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Matches the names list of the folder picker. */
    private fun namesList(): SemanticsMatcher =
        hasScrollToIndexAction() and hasAnyAncestor(hasOneTagOf(FOLDER_PICKER_TAGS))

    /** Nodes matching [matcher] that the layout placed on the screen. */
    private fun placedNodes(matcher: SemanticsMatcher): List<SemanticsNode> =
        composeTestRule.onAllNodes(matcher, useUnmergedTree = true).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced }

    /** The placed interaction matching [matcher], which must have one placed node. */
    private fun placedInteraction(matcher: SemanticsMatcher): SemanticsNodeInteraction {
        /** Every node matching, placed or not. */
        val all = composeTestRule.onAllNodes(matcher, useUnmergedTree = true)
        /** Position of the first placed node, or -1. */
        val index: Int = all.fetchSemanticsNodes().indexOfFirst { node -> node.layoutInfo.isPlaced }
        check(index >= 0) { "no placed node matches $matcher" }
        return all[index]
    }

    /** Follows the platform's window layout report with [fold] across the middle of the window. */
    private fun reportBand() {
        /** The horizontal fold that puts a tabletop hinge band across the window. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, BAND.topPx, 2000, BAND.bottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        /** The one layout report the fake tracker emits. */
        val info = WindowLayoutInfo(listOf(fold))
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = flowOf(info)
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = flowOf(info)
            }
        })
    }

    /** The window under test, with the host's key state around it. */
    @Composable
    private fun windowContent() {
        inputModes = LocalInputModeManager.current
        MaterialTheme {
            Box(modifier = Modifier.size(width.value.dp, WINDOW_HEIGHT_DP.dp)) {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                )
            }
        }
    }

    /** Opens the window over [names] and its folder picker on the folded cover. */
    private fun showWindow(names: List<String> = baseNames, withBand: Boolean = false) {
        if (withBand) {
            reportBand()
        }
        controller.openLibrary(tracksFor(names))
        current.value?.let { folder -> controller.selectPage(controller.uiState.pageLabels.indexOf(folder)) }
        composeTestRule.setContent { windowContent() }
        composeTestRule.waitForIdle()
        /** Folder the trigger names, which is the chosen one or the first page the library shows. */
        val open: String = current.value ?: controller.uiState.pageLabels.first()
        ShadowLog.clear()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(open)).performClick()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            composeTestRule.firstOnScreen(hasOneTagOf(FOLDER_PICKER_TAGS)) != null
        }
        composeTestRule.waitForIdle()
    }

    /** Waits until all the library's rows are laid out, not only those of a first view, and the name is composed. */
    private fun awaitName(name: String) {
        composeTestRule.waitUntil(ROWS_WAIT_MS) {
            wholeRowsLaidOut() && placedNodes(hasText(name) and inPicker()).isNotEmpty()
        }
        composeTestRule.waitForIdle()
    }

    /** Asserts that the name stands in view in the picker. */
    private fun assertSeen(name: String) {
        placedInteraction(hasText(name) and inPicker()).assertIsDisplayed()
    }

    /** Scrolls the names list down by [SCROLL_PX]. */
    private fun scrollDown() {
        placedInteraction(namesList())
            .performSemanticsAction(SemanticsActions.ScrollBy) { scroll -> check(scroll(0f, SCROLL_PX)) }
        composeTestRule.waitForIdle()
    }

    /** The first name in view, in reading order. */
    private fun firstNameSeen(): String = placedNodes(hasText("folder", substring = true) and inPicker())
        .filter { node -> node.boundsInRoot.top > 0f && node.boundsInRoot.height > 0f }
        .minWith(compareBy({ node -> node.boundsInRoot.top }, { node -> node.boundsInRoot.left }))
        .config[SemanticsProperties.Text]
        .first()
        .text

    /** The list opens at the current folder's letter, its first name under the heading. */
    @Test
    fun opensAtTheCurrentFoldersLetter() {
        current.value = "B folder 00007"
        showWindow()
        awaitName("B folder 00007")
        assertSeen("B folder 00000")
        placedInteraction(hasText("B") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading) and inPicker())
            .assertIsDisplayed()
    }

    /** A rail tap scrolls to the heading of a letter thousands of names away. */
    @Test
    fun railTapReachesAFarLetter() {
        showWindow()
        awaitName("A folder 00000")
        placedInteraction(hasText("B") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Selected) and inPicker())
            .performClick()
        composeTestRule.waitForIdle()
        awaitName("B folder 00000")
        assertSeen("B folder 00000")
    }

    /** The End key puts the ring on the last name and brings its line into view. */
    @Test
    fun theRingBringsItsLineIntoView() {
        showWindow()
        awaitName("A folder 00000")
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput {
            withKeyDown(Key.AltLeft) { pressKey(Key.One) }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onRoot().performKeyInput { pressKey(Key.MoveEnd) }
        composeTestRule.waitForIdle()
        awaitName("B folder 02999")
        assertSeen("B folder 02999")
    }

    /** A new width breaks the lines elsewhere, and the name at the top stays in view. */
    @Test
    fun aNewWidthKeepsTheNamesInView() {
        showWindow()
        awaitName("A folder 00000")
        scrollDown()
        scrollDown()
        val top: String = firstNameSeen()
        composeTestRule.runOnIdle { width.value = WIDE_WIDTH_DP }
        // The new rows are in once two names of one line stand farther apart to the right than the old width allows.
        composeTestRule.waitUntil(ROWS_WAIT_MS) {
            placedNodes(hasText("folder", substring = true) and inPicker())
                .any { node -> node.boundsInRoot.right > composeTestRule.density.run { START_WIDTH_DP.dp.toPx() } }
        }
        composeTestRule.waitForIdle()
        assertSeen(top)
    }

    /** A screen built anew, as after a rotation, shows the names it showed. */
    @Test
    fun aRebuiltScreenShowsTheSameNames() {
        val restoration = StateRestorationTester(composeTestRule)
        controller.openLibrary(tracksFor(baseNames))
        /** Folder the trigger names, which is the first page the library shows. */
        val open: String = controller.uiState.pageLabels.first()
        restoration.setContent { windowContent() }
        composeTestRule.waitForIdle()
        ShadowLog.clear()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription(open)).performClick()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            composeTestRule.firstOnScreen(hasOneTagOf(FOLDER_PICKER_TAGS)) != null
        }
        composeTestRule.waitForIdle()
        awaitName("A folder 00000")
        scrollDown()
        scrollDown()
        val top: String = firstNameSeen()
        ShadowLog.clear()
        width.value = WIDE_WIDTH_DP
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
        composeTestRule.waitUntil(SHOW_WAIT_MS) {
            composeTestRule.firstOnScreen(hasOneTagOf(FOLDER_PICKER_TAGS)) != null
        }
        try {
            composeTestRule.waitUntil(SHOW_WAIT_MS) {
                wholeRowsLaidOut()
            }
        } catch (timeout: Throwable) {
            /** Names the restored picker shows. */
            val restoredNames = placedNodes(hasText("folder", substring = true) and inPicker()).map { node ->
                node.config[SemanticsProperties.Text].first().text
            }
            throw AssertionError("after restore top=$top laidOut=${wholeRowsLaidOut()} names=$restoredNames", timeout)
        }
        composeTestRule.waitForIdle()
        /** Names the restored picker shows. */
        val restoredNames = placedNodes(hasText("folder", substring = true) and inPicker()).map { node ->
            node.config[SemanticsProperties.Text].first().text
        }
        assertTrue("after restore top=$top names=$restoredNames", top in restoredNames)
        assertSeen(top)
    }

    /** While a changed library is laid out, the names shown before stay. */
    @Test
    fun theOldNamesStayWhileNewOnesAreLaidOut() {
        showWindow()
        awaitName("A folder 00000")
        /** The larger library that replaces the shown one while its rows are laid out. */
        val larger = List(FOLDERS_A_LETTER * 4) { at -> "A folder %05d".format(at) }
        composeTestRule.runOnIdle { controller.openLibrary(tracksFor(larger)) }
        composeTestRule.waitForIdle()
        assertSeen("A folder 00000")
    }

    /** A screen reader hears each letter as a heading and each name with its place among all names. */
    @Test
    fun lettersAreHeadingsAndNamesKnowTheirPlace() {
        current.value = "B folder 00000"
        showWindow()
        awaitName("B folder 00000")
        placedInteraction(hasText("B") and SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading) and inPicker())
            .assertIsDisplayed()
        val place = placedInteraction(hasText("B folder 00000") and inPicker())
            .fetchSemanticsNode().config.getOrNull(SemanticsProperties.CollectionItemInfo)
        assertEquals(FOLDERS_A_LETTER, place?.rowIndex)
    }

    /** No name lies on the hinge band, at opening or after scrolling deep into a long letter. */
    @Test
    fun noNameLiesOnTheHingeBand() {
        showWindow(withBand = true)
        awaitName("A folder 00000")
        repeat(3) { step ->
            val cut = placedNodes(hasText("folder", substring = true) and inPicker())
                .map { node -> node.boundsInRoot }
                .filter { bounds -> bounds.height > 0f && bounds.top < BAND.bottomPx && bounds.bottom > BAND.topPx }
            assertTrue("step $step: names on the band: $cut", cut.isEmpty())
            scrollDown()
        }
        assertTrue("names are shown below the band after scrolling", firstNameSeen().isNotEmpty())
    }
}

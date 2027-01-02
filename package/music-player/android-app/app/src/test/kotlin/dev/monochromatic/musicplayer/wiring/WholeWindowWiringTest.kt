// Wiring cases of the generated whole window, rendered for real under Robolectric over a controller that drives a
// fake engine: the library shows, a tap plays a song and the panel names it, Settings opens and Back returns, a turn
// and a fold keep the place, and TalkBack walks the player in the shared reading order.

package dev.monochromatic.musicplayer.wiring

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue

import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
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
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Extra-data key the Compose accessibility delegate fills with the next node's semantics id. */
private const val NEXT_IN_TRAVERSAL_KEY: String =
    "android.view.accessibility.extra.EXTRA_DATA_TEST_TRAVERSALBEFORE_VAL"

/** Width of the reporting phone whose whole window the narrow deck case renders. */
private const val NARROW_PHONE_WIDTH_DP: Int = 320

/** Vertical gap in window pixels beyond which two stop centers stand in different rows. */
private const val ROW_CENTER_TOLERANCE_PX: Float = 24f

/** Extra-data key the Compose accessibility delegate fills with the previous node's semantics id. */
private const val PREVIOUS_IN_TRAVERSAL_KEY: String =
    "android.view.accessibility.extra.EXTRA_DATA_TEST_TRAVERSALAFTER_VAL"

/** One stop of Android's TalkBack traversal: the words a screen reader reads and where it stands. */
private data class WholeWindowStop(
    /** Words a screen reader reads for this stop. */
    val label: String,
    /** Placed rectangle of the node in root pixels. */
    val bounds: Rect,
)

/** Renders the generated whole window over a real controller and checks what a listener sees. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class WholeWindowWiringTest {
    /** Hosts the content in an empty activity, as the reading-order cases do. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Invented tracks of the first folder, `Alpha/Track NN.mp3`. */
    private fun alpha(count: Int): List<Track> = (0 until count).map { track ->
        Track(uri = "content://invented/tree/alpha/document/$track", displayPath = "Alpha/${titleOf(track)}.mp3")
    }

    /** Invented tracks of the second folder, `Beta/Other NN.mp3`. */
    private fun beta(count: Int): List<Track> = (0 until count).map { track ->
        Track(
            uri = "content://invented/tree/beta/document/$track",
            displayPath = "Beta/Other " + track.toString().padStart(2, '0') + ".mp3",
        )
    }

    /** Invented tracks of the two folders, so each folder keeps its own name as a page label. */
    private fun library(): List<Track> = alpha(count = 8) + beta(count = 8)

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        wholeWindowFromSlintIsOn = true
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        /** The platform's accessibility manager of the test application. */
        val manager: AccessibilityManager = context.getSystemService(AccessibilityManager::class.java)
        shadowOf(manager).setEnabled(true)
        shadowOf(manager).setTouchExplorationEnabled(true)
        shadowOf(manager).setEnabledAccessibilityServiceList(listOf(AccessibilityServiceInfo()))
    }

    /** Closes nothing the fake controller holds beyond the case. */
    @After
    fun finish() {
        wholeWindowFromSlintIsOn = false
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** Shows the generated whole window over [controller] and waits for its first frames. */
    private fun showWindow(widthDp: Int = 411, heightDp: Int = 891) {
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(width = widthDp.dp, height = heightDp.dp)) {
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

    /** Count of composed nodes whose text list holds exactly [text]. */
    private fun countNodesWithText(text: String): Int =
        composeTestRule.onAllNodes(hasText(text), useUnmergedTree = true).fetchSemanticsNodes().size

    /** Count of nodes that speak [words] as text or inside a description. */
    private fun countSpoken(words: String): Int =
        composeTestRule.onAllNodes(androidx.compose.ui.test.SemanticsMatcher("any") { true }, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .count { node ->
                val texts = node.config.getOrNull(SemanticsProperties.Text)?.map { item -> item.text }.orEmpty()
                val spoken = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
                texts.any { text -> text == words } || spoken.any { line -> line.contains(words) }
            }

    /** Every text and spoken description node the unmerged tree holds, for a readable failure. */
    private fun allWords(): List<String> =
        composeTestRule.onAllNodes(androidx.compose.ui.test.SemanticsMatcher("any") { true }, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .flatMap { node ->
                val texts = node.config.getOrNull(SemanticsProperties.Text)?.map { item -> item.text }.orEmpty()
                val spoken = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
                texts + spoken
            }
            .distinct()

    /** The generated window shows the folder and its songs on the first frame. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theWindowShowsTheLibrary() {
        controller.openLibrary(library())
        showWindow()
        assertTrue(
            "the folder name shows, found ${allWords()}",
            countNodesWithText("Alpha") >= 1 || countSpoken("Folder: Alpha") >= 1,
        )
        assertTrue("the first song shows, found ${allWords()}", countSpoken(titleOf(0)) >= 1)
        assertTrue("the fourth song shows, found ${allWords()}", countSpoken(titleOf(3)) >= 1)
    }

    /** A tap on a song row plays it and the panel names it. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTapPlaysASongAndThePanelShowsIt() {
        controller.openLibrary(library())
        showWindow()
        composeTestRule.onAllNodes(hasText(titleOf(3)) or hasContentDescription(titleOf(3), substring = true))[0].performClick()
        composeTestRule.waitForIdle()
        assertEquals("the tapped song is current", 3, controller.uiState.currentIndex)
        assertTrue("the panel names the playing song, found ${allWords()}", countSpoken(titleOf(3)) >= 1)
        composeTestRule.onAllNodes(currentTrackRowState(), useUnmergedTree = true)
            .fetchSemanticsNodes().size.let { rows -> assertTrue("the current row says so", rows >= 1) }
    }

    /**
     * D1 and D18 through the hand-over the whole window uses:
     * at the reporting phone's narrow width,
     * the panel names the tapped song's folder and the four play orders stand in four rows,
     * because the complete labels at the Camellia width set the arrangement and never the folder name.
     */
    @Test(timeout = CASE_LIMIT_MS)
    fun aNarrowWholeWindowKeepsThePanelInFourRows() {
        controller.openLibrary(library())
        showWindow(widthDp = NARROW_PHONE_WIDTH_DP)
        composeTestRule.onAllNodes(hasText(titleOf(3)) or hasContentDescription(titleOf(3), substring = true))[0].performClick()
        composeTestRule.waitForIdle()
        assertEquals("the tapped song is current", 3, controller.uiState.currentIndex)
        /** Every TalkBack stop of the rendered window, in reading order. */
        val stops: List<WholeWindowStop> = traversalStops()
        /** The four play-order stops, by the words a listener is given for each segment. */
        val segments: List<WholeWindowStop> = stops.filter { stop ->
            stop.label == "Repeat track" ||
                stop.label == "Play in order" ||
                (stop.label.startsWith("Shuffle ") && stop.label != "Shuffle all folders") ||
                stop.label == "Shuffle all folders"
        }
        assertEquals(
            "the four play orders are TalkBack stops, found stops ${stops.map { it.label }}",
            4,
            segments.size,
        )
        /** Sorted vertical centers of the four play-order stops, which count the rows they stand in. */
        val centers: List<Float> = segments.map { stop -> stop.bounds.center.y }.sorted()
        /** Rows counted by a gap larger than [ROW_CENTER_TOLERANCE_PX] between neighbouring centers. */
        var countedRows: Int = 1
        /** Last center seen, to compare the next stop with. */
        var lastCenter: Float = centers.first()
        for (center in centers.drop(1)) {
            if (center - lastCenter > ROW_CENTER_TOLERANCE_PX) {
                countedRows++
            }
            lastCenter = center
        }
        assertEquals(
            "$NARROW_PHONE_WIDTH_DP dp keeps the four play orders in four rows, stops ${segments.map { it.label to it.bounds }}",
            4,
            countedRows,
        )
    }

    /** Settings opens from the top bar and Android's Back returns to the player. */
    @Test(timeout = CASE_LIMIT_MS)
    fun settingsOpensAndBackReturns() {
        controller.openLibrary(library())
        showWindow()
        composeTestRule.onNodeWithContentDescription("Settings", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertTrue("the Settings page shows, found ${allWords()}", countSpoken("Auto-play on select") >= 1)
        clickSettingsBack()
        composeTestRule.waitForIdle()
        assertTrue("the player is back, found ${allWords()}", countSpoken("Auto-play on select") == 0)
        assertTrue("the songs are back", countSpoken(titleOf(0)) >= 1)
    }

    /** A turn of the device keeps the open page and Settings; a fold keeps the open folder. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aTurnAndAFoldKeepThePlace() {
        controller.openLibrary(library())
        controller.selectPage(1)
        /** Width of the window in dp, changed by the fold case. */
        var widthDp: Int by mutableStateOf(411)
        /** Tester that saves and restores state like a turn of the device. */
        val restoration = StateRestorationTester(composeTestRule)
        restoration.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(width = widthDp.dp, height = 891.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        assertTrue("the second folder shows before the turn", countSpoken("Other 00") >= 1)
        restoreAfterTurn(restoration)
        assertTrue("the second folder shows after the turn", countSpoken("Other 00") >= 1)
        // The fold unfolds the window into two panes, and the open folder keeps its place.
        composeTestRule.runOnIdle { widthDp = 851 }
        composeTestRule.waitForIdle()
        assertTrue("the second folder shows unfolded", countSpoken("Other 00") >= 1)
        // Folding it back keeps the place too.
        composeTestRule.runOnIdle { widthDp = 411 }
        composeTestRule.waitForIdle()
        assertTrue("the second folder shows folded again", countSpoken("Other 00") >= 1)
        composeTestRule.onNodeWithContentDescription("Settings", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        restoreAfterTurn(restoration)
        assertTrue("Settings stays open after the turn, found ${allWords()}", countSpoken("Auto-play on select") >= 1)
        clickSettingsBack()
        composeTestRule.waitForIdle()
        assertTrue("the second folder stays after returning from Settings", countSpoken("Other 00") >= 1)
    }

    /**
     * Clicks the Settings page's Back target by the name Android listeners hear in both forms, hand-written and
     * generated: Back to player.
     */
    private fun clickSettingsBack() {
        composeTestRule.onNodeWithContentDescription("Back to player", useUnmergedTree = true).performClick()
    }

    /** Restores saved state the way a recreated activity does. */
    private fun restoreAfterTurn(restoration: StateRestorationTester) {
        restoration.emulateSavedInstanceStateRestore()
        composeTestRule.waitForIdle()
    }

    /**
     * TalkBack walks the two-pane window in today's order: the folder header and its letter strip, the panel,
     * the track header, Search, Settings, then the songs.
     *
     * The case runs on the unfolded screen the two-pane window needs, in the sized box the other window cases
     * use. It checks the order a listener meets by the stops' own words:
     * Open folder and the letter strip's first letter stand for the folder area (the folder names list is
     * another part's stops), Next track for the panel, the track header's folder name for the right header,
     * then Search, Settings and the first song.
     */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w851dp-h883dp-390dpi")
    fun talkBackWalksTheWindowInOrder() {
        controller.openLibrary(library())
        showWindow(widthDp = 851, heightDp = 883)
        /** Stops of Android's TalkBack traversal, in reading order. */
        val stops: List<WholeWindowStop> = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth: Float = windowRoot().boundsInRoot.width / 2f
        /** Index of the first stop whose words hold [words], or -1. */
        fun at(words: String): Int = stops.indexOfFirst { stop -> stop.label.contains(words, ignoreCase = true) }
        /** Index of the first song stop. */
        val song: Int = at(titleOf(0))
        /** Index of the letter strip's first letter stop, which stands for the folder area. */
        val rail: Int = stops.indexOfFirst { stop -> stop.label == "A" }
        /** Index of the Open folder stop of the left header. */
        val open: Int = at("Open folder")
        /** Index of the next-track stop of the panel. */
        val nextTrack: Int = at("Next track")
        /** Index of the track header's folder-name stop, in the right pane. */
        val trackHeader: Int = stops.indexOfFirst { stop -> stop.label == "Alpha" && stop.bounds.left >= halfWidth }
        /** Index of the Search action stop. */
        val search: Int = at("Search music")
        /** Index of the Settings action stop. */
        val settings: Int = at("Settings")
        /** Stops with their places, for a failure to name what a listener met. */
        val readout: List<String> = stops.map { stop ->
            "${stop.label}@${stop.bounds.left.toInt()},${stop.bounds.top.toInt()}"
        }
        assertTrue("the Open folder stop is a TalkBack stop, found stops $readout", open >= 0)
        assertTrue("the letter strip is a TalkBack stop, found stops ${stops.map { it.label }}", rail >= 0)
        assertTrue("the first song is a TalkBack stop, found stops ${stops.map { it.label }}", song >= 0)
        assertTrue("the panel's next-track control is a TalkBack stop, found stops ${stops.map { it.label }}", nextTrack >= 0)
        assertTrue("the track header is a TalkBack stop, found stops ${stops.map { it.label }}", trackHeader >= 0)
        assertTrue("the Search action is a TalkBack stop, found stops ${stops.map { it.label }}", search >= 0)
        assertTrue("the Settings action is a TalkBack stop, found stops ${stops.map { it.label }}", settings >= 0)
        assertTrue("the folder area comes before the panel, found $rail before $nextTrack", rail < nextTrack)
        assertTrue("the panel comes before the track header, found $nextTrack before $trackHeader", nextTrack < trackHeader)
        assertTrue("the track header comes before Search, found $trackHeader before $search", trackHeader < search)
        assertTrue("Search comes before Settings, found $search before $settings", search < settings)
        assertTrue("Settings comes before the songs, found $settings before $song", settings < song)
    }

    /** Words a screen reader reads for [node], taking its own description or gathering its descendants' words. */
    private fun labelOf(node: SemanticsNode): String {
        /** The node's own spoken description, when it carries one. */
        val ownDescription: String? = node.config.getOrNull(SemanticsProperties.ContentDescription)
            ?.joinToString(" | ")
        if (!ownDescription.isNullOrEmpty()) {
            return ownDescription
        }
        /** Words found in this node's subtree, in depth-first order. */
        val words = mutableListOf<String>()
        /** Depth-first walk gathering text and descendant descriptions. */
        fun visit(current: SemanticsNode) {
            current.config.getOrNull(SemanticsProperties.Text)?.forEach { item -> words.add(item.text) }
            if (current !== node) {
                current.config.getOrNull(SemanticsProperties.ContentDescription)?.forEach { item -> words.add(item) }
            }
            current.children.forEach { child -> visit(child) }
        }
        visit(node)
        return words.joinToString(" | ")
    }

    /** Root semantics node of the window. */
    private fun windowRoot(): SemanticsNode = composeTestRule.onRoot(useUnmergedTree = true).fetchSemanticsNode()

    /** The view Compose draws into, whose provider answers accessibility node requests. */
    private fun composeView(): View = (windowRoot().root as ViewRootForTest).view

    /** Asks the provider for the traversal extras of semantics id [id] and reads the before/after ids. */
    private fun traversalIds(provider: AccessibilityNodeProvider, id: Int): Pair<Int, Int> {
        /** Node info the provider builds for this id. */
        val info: AccessibilityNodeInfo = provider.createAccessibilityNodeInfo(id)
            ?: error("no accessibility node for semantics id $id")
        provider.addExtraDataToAccessibilityNodeInfo(id, info, NEXT_IN_TRAVERSAL_KEY, null)
        provider.addExtraDataToAccessibilityNodeInfo(id, info, PREVIOUS_IN_TRAVERSAL_KEY, null)
        /** Before and after ids from the extras the delegate fills on request. */
        val extras = info.extras
        return extras.getInt(NEXT_IN_TRAVERSAL_KEY, -99) to extras.getInt(PREVIOUS_IN_TRAVERSAL_KEY, -99)
    }

    /** Every stop Android's accessibility provider exposes, in the order its traversal links give. */
    private fun traversalStops(): List<WholeWindowStop> {
        /** Every unmerged semantics node of the window. */
        val allNodes = mutableListOf<SemanticsNode>()
        /** Depth-first walk collecting nodes. */
        fun collect(node: SemanticsNode) {
            allNodes.add(node)
            node.children.forEach { child -> collect(child) }
        }
        collect(windowRoot())
        /** Semantics nodes by their id. */
        val byId: Map<Int, SemanticsNode> = allNodes.associateBy { node -> node.id }
        /** Provider of the drawn view. */
        val provider: AccessibilityNodeProvider = composeView().accessibilityNodeProvider
        /** Accessible ids whose node is one TalkBack stops on. */
        val infos = allNodes.map { node -> node to provider.createAccessibilityNodeInfo(node.id) }
        val focusableIds = infos.mapNotNull { (node, info) -> if (info != null && info.isScreenReaderFocusable) node.id else null }
        /** First stop of the reading order: the focusable node with no previous stop. */
        val firstId: Int = focusableIds.firstOrNull { id ->
            traversalIds(provider, id).second == -99
        } ?: error("no focusable node starts the traversal chain; focusable=${focusableIds.map { id -> id to traversalIds(provider, id) }}; rootId=${windowRoot().id}; children=${allNodes.size}; infos=${infos.count { it.second != null }}; am=${ApplicationProvider.getApplicationContext<Context>().getSystemService(AccessibilityManager::class.java).isEnabled}/${ApplicationProvider.getApplicationContext<Context>().getSystemService(AccessibilityManager::class.java).isTouchExplorationEnabled}")
        /** Stops collected in reading order. */
        val stops = mutableListOf<WholeWindowStop>()
        /** Ids already read, so a cycle stops the walk. */
        val seen = mutableSetOf<Int>()
        /** Next semantics id to read. */
        var nextId: Int? = firstId
        while (nextId != null && seen.add(nextId)) {
            /** The semantics node of this id. */
            val node: SemanticsNode = byId[nextId] ?: error("no semantics node for id $nextId")
            stops.add(WholeWindowStop(label = labelOf(node), bounds = node.boundsInRoot))
            /** Before link names the next node in reading order. */
            val before: Int = traversalIds(provider, nextId).first
            nextId = before.takeIf { id -> id >= 0 }
        }
        assertEquals(
            "the traversal chain reaches every focusable node once",
            focusableIds.toSet(),
            seen,
        )
        return stops
    }
}

/** Checks that Android's system Back leaves the generated window's Settings page for the player. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class WholeWindowAndroidBackWiringTest {
    /** Hosts the window in an activity whose Back dispatcher the case presses. */
    @get:Rule
    val composeTestRule = createAndroidComposeRule<ComponentActivity>()

    /** Controller over a fake engine. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Puts the process's saved settings into the shape the case expects. */
    @Before
    fun resetProcessState() {
        wholeWindowFromSlintIsOn = true
        /** Application context that holds the saved templates and flags. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Whether any node speaks [words] as text or inside a description. */
    private fun says(words: String): Boolean =
        composeTestRule.onAllNodes(androidx.compose.ui.test.SemanticsMatcher("any") { true }, useUnmergedTree = true)
            .fetchSemanticsNodes()
            .any { node ->
                val texts = node.config.getOrNull(SemanticsProperties.Text)?.map { item -> item.text }.orEmpty()
                val spoken = node.config.getOrNull(SemanticsProperties.ContentDescription).orEmpty()
                texts.any { text -> text.contains(words) } || spoken.any { line -> line.contains(words) }
            }

    /** Gives the other test classes of this process the hand-written pages back. */
    @After
    fun drawTheHandWrittenPagesAgain() {
        wholeWindowFromSlintIsOn = false
    }

    /** System Back on the generated Settings page returns to the player. */
    @Test(timeout = CASE_LIMIT_MS)
    fun androidBackReturnsFromSettings() {
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/tree/alpha/document/0", displayPath = "Alpha/${titleOf(0)}.mp3"),
                Track(uri = "content://invented/tree/beta/document/1", displayPath = "Beta/${titleOf(1)}.mp3"),
            ),
        )
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(width = 411.dp, height = 891.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription("Settings", useUnmergedTree = true).performClick()
        composeTestRule.waitForIdle()
        assertTrue("the Settings page shows", says("Auto-play on select"))
        composeTestRule.runOnUiThread { composeTestRule.activity.onBackPressedDispatcher.onBackPressed() }
        composeTestRule.waitForIdle()
        assertTrue("the Settings page is gone", !says("Auto-play on select"))
        assertTrue("the songs are back", says(titleOf(0)))
    }
}

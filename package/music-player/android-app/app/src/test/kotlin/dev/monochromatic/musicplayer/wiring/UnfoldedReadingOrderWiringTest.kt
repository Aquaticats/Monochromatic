// Wiring cases of the unfolded reading order: what Android is told to give TalkBack on the player, in Search and in
// Settings (D39, D76 and the Settings panes), and what stays as it is on the folded cover.
//
// Regions are read the way a listener meets them, in both builds: from the traversal group a stop stands in and
// the words it speaks, not from tags or pane titles only the hand-drawn pages carry. The generated window groups
// its panes in the shared file; the hand-drawn pages group theirs with the same numbers, and the folded cover,
// which has no groups there, is read by its spoken labels and tags.

package dev.monochromatic.musicplayer.wiring

import android.accessibilityservice.AccessibilityServiceInfo
import android.content.Context
import android.view.View
import android.view.accessibility.AccessibilityManager
import android.view.accessibility.AccessibilityNodeInfo
import android.view.accessibility.AccessibilityNodeProvider
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.platform.ViewRootForTest
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.DECK_BUTTON_TAG
import dev.monochromatic.musicplayer.FEEDBACK_OVERLAY_TAG
import dev.monochromatic.musicplayer.FOLDER_PICKER_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL
import dev.monochromatic.musicplayer.core.FeedbackKind
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.OPEN_FOLDER_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_BACK_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_CLEAR_LABEL
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.TRASH_UNDO_ACTION_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.trashUndoMessage
import dev.monochromatic.musicplayer.feedbackDismissDescription
import dev.monochromatic.musicplayer.SHUFFLE_PREFIX
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.trackListMessage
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
private const val TRAVERSAL_BEFORE_KEY: String =
    "android.view.accessibility.extra.EXTRA_DATA_TEST_TRAVERSALBEFORE_VAL"

/** Extra-data key the Compose accessibility delegate fills with the previous node's semantics id. */
private const val TRAVERSAL_AFTER_KEY: String =
    "android.view.accessibility.extra.EXTRA_DATA_TEST_TRAVERSALAFTER_VAL"

/** Slack in physical pixels for bounds at the edge of a pane. */
private const val EDGE_SLACK_PX: Float = 1f

/** Qualifiers of the Fold inner display upright: 851 dp wide by 883 dp high at 390 dpi. */
private const val UPRIGHT_INNER: String = "w851dp-h883dp-390dpi"

/** Qualifiers of the Fold inner display short enough for the round deck button. */
private const val SHORT_INNER: String = "w851dp-h411dp-mdpi"

/** Invented folder of the first tracks. */
private const val FIRST_FOLDER: String = "Album One"

/** Invented folder of the last track. */
private const val SECOND_FOLDER: String = "Album Two"

/** Name the fake library reports. */
private const val LIBRARY_NAME: String = "Invented library"

/** One stop of Android's TalkBack traversal: the semantics node behind an accessibility node id and its readable label. */
private data class TraversalStop(
    /** Semantics id, equal to the accessibility node's virtual view id. */
    val id: Int,
    /** The unmerged semantics node Android built the accessibility node from. */
    val node: SemanticsNode,
    /** Words a screen reader reads for this stop, gathered the way merged semantics would. */
    val label: String,
    /** Placed rectangle of the node in root pixels. */
    val bounds: Rect,
) {
    /** Whether this stop or one of its ancestors carries the test tag [tag]. */
    fun hasAncestorTag(tag: String): Boolean {
        var current: SemanticsNode? = node
        while (current != null) {
            if (current.config.getOrNull(SemanticsProperties.TestTag) == tag) {
                return true
            }
            current = current.parent
        }
        return false
    }

    /** Whether this stop or one of its ancestors carries the pane title [title]. */
    fun hasAncestorPaneTitle(title: String): Boolean {
        var current: SemanticsNode? = node
        while (current != null) {
            if (current.config.getOrNull(SemanticsProperties.PaneTitle) == title) {
                return true
            }
            current = current.parent
        }
        return false
    }

    /**
     * Reading-order number of the nearest numbered traversal group this stop or an ancestor stands in, or null
     * when the page groups nothing: the hand-drawn unfolded pages and the generated window both number their
     * regions, and a list's own group that carries no number is passed over.
     */
    fun traversalGroupIndex(): Int? {
        var current: SemanticsNode? = node
        while (current != null) {
            if (current.config.getOrNull(SemanticsProperties.IsTraversalGroup) == true) {
                val index: Float? = current.config.getOrNull(SemanticsProperties.TraversalIndex)
                if (index != null) {
                    return index.toInt()
                }
            }
            current = current.parent
        }
        return null
    }

    /** Whether this stop or one of its ancestors carries any of the test tags [tags]. */
    fun hasAncestorTagIn(tags: Set<String>): Boolean {
        var current: SemanticsNode? = node
        while (current != null) {
            val tag: String? = current.config.getOrNull(SemanticsProperties.TestTag)
            if (tag != null && tag in tags) {
                return true
            }
            current = current.parent
        }
        return false
    }
}

/** Renders the real host on the unfolded screen and reads the order Android gives TalkBack. */
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = UPRIGHT_INNER)
class UnfoldedReadingOrderWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Height of the window in root pixels, remembered by [traversalStops] for stops read by their place. */
    private var windowHeightPx: Float = 0f

    /** Controller over a reporting engine, so no audio device is involved. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Feedback queue the host reads. */
    private val feedback = FeedbackHostState()

    /** Resets process-wide settings and switches the screen reader on. */
    @Before
    fun resetState() {
        /** Application context that holds the saved settings. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        NotificationQuestion.answered()
        /** The platform's accessibility manager of the test application. */
        val manager: AccessibilityManager = context.getSystemService(AccessibilityManager::class.java)
        shadowOf(manager).setEnabled(true)
        shadowOf(manager).setTouchExplorationEnabled(true)
        shadowOf(manager).setEnabledAccessibilityServiceList(listOf(AccessibilityServiceInfo()))
    }

    /** Closes the Search service a case started, so its worker thread ends with the case. */
    @After
    fun closeSearchHost() {
        controller.searchHost?.close()
        controller.searchHost = null
    }

    /** Invented library: two folders, with tracks in each so the rail, grid and track pane all have content. */
    private fun library(): List<Track> = listOf(
        Track(uri = "content://invented/one/0", displayPath = "$FIRST_FOLDER/${titleOf(0)}.mp3"),
        Track(uri = "content://invented/one/1", displayPath = "$FIRST_FOLDER/${titleOf(1)}.mp3"),
        Track(uri = "content://invented/two/2", displayPath = "$SECOND_FOLDER/${titleOf(2)}.mp3"),
    )

    /** Shows the real host over [controller]'s library and waits for its frames. */
    private fun showHost(firstRunMessage: dev.monochromatic.musicplayer.TrackListMessage? = null) {
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(
                    controller = controller,
                    feedback = feedback,
                    onChooseFolder = { },
                    firstRunMessage = firstRunMessage,
                    libraryName = LIBRARY_NAME,
                )
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Word a screen reader reads for [node], taking its own description or gathering its descendants' words. */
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
        provider.addExtraDataToAccessibilityNodeInfo(id, info, TRAVERSAL_BEFORE_KEY, null)
        provider.addExtraDataToAccessibilityNodeInfo(id, info, TRAVERSAL_AFTER_KEY, null)
        /** Before and after ids from the extras the delegate fills on request. */
        val extras = info.extras
        return extras.getInt(TRAVERSAL_BEFORE_KEY, -99) to extras.getInt(TRAVERSAL_AFTER_KEY, -99)
    }

    /** Every stop Android's accessibility provider exposes, in the order its traversal links give. */
    private fun traversalStops(): List<TraversalStop> {
        windowHeightPx = windowRoot().boundsInRoot.height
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
        val focusableIds = allNodes.mapNotNull { node ->
            /** Node info the provider builds for this semantics node. */
            val info: AccessibilityNodeInfo? = provider.createAccessibilityNodeInfo(node.id)
            if (info != null && info.isScreenReaderFocusable) node.id else null
        }
        /** First stop of the reading order: the focusable node with no previous stop. */
        val firstId: Int = focusableIds.firstOrNull { id ->
            traversalIds(provider, id).second == -99
        } ?: error("no focusable node starts the traversal chain")
        /** Stops collected in reading order. */
        val stops = mutableListOf<TraversalStop>()
        /** Ids already read, so a cycle stops the walk. */
        val seen = mutableSetOf<Int>()
        /** Next semantics id to read. */
        var nextId: Int? = firstId
        while (nextId != null && seen.add(nextId)) {
            /** The semantics node of this id. */
            val node: SemanticsNode = byId[nextId] ?: error("no semantics node for id $nextId")
            stops.add(
                TraversalStop(
                    id = nextId,
                    node = node,
                    label = labelOf(node),
                    bounds = node.boundsInRoot,
                ),
            )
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

    /** Checks that every stop belongs to one region and the region numbers never step back. */
    private fun assertRegionsInOrder(stops: List<TraversalStop>, regionOf: (TraversalStop) -> Int) {
        /** Region number of each stop in reading order. */
        val regions = stops.map(regionOf)
        /** Stops and their regions, for a failure to name what a listener met. */
        val readout: List<String> = stops.mapIndexed { index, stop ->
            "$index:${stop.label}@${stop.bounds.left.toInt()},${stop.bounds.top.toInt()}=${regions[index]}"
        }
        /** Index of each region number that must appear. */
        val expected = regions.toSet().sorted()
        assertTrue("the page has regions, found $regions, stops $readout", expected.isNotEmpty())
        assertEquals("regions count up from zero, stops $readout", expected, (0..expected.last()).toList())
        for (index in 1 until stops.size) {
            assertTrue(
                "stop ${index - 1} (${stops[index - 1].label}) in region ${regions[index - 1]} comes before " +
                    "stop $index (${stops[index].label}) in region ${regions[index]}",
                regions[index] >= regions[index - 1],
            )
        }
        // Each region's stops are contiguous because the sequence never steps back.
        for (region in expected) {
            assertTrue(
                "region $region has a stop: $regions",
                regions.contains(region),
            )
        }
        assertTrue(
            "every stop belongs to a region: ${stops.mapIndexed { index, stop -> stop.label to regions[index] }}",
            regions.all { region -> region >= 0 },
        )
    }

    /** Spoken names of the deck's own stops, in both builds. */
    private val deckLabels: Set<String> = setOf(
        "Track position",
        "Previous track",
        "Play",
        "Pause",
        "Next track",
        "Repeat track",
        "Play in order",
        "Shuffle all folders",
    )

    /** Test tags naming a deck in either build: the hand-drawn deck's and the generated window's element ids. */
    private val deckTags: Set<String> = setOf(
        TRANSPORT_DECK_TAG,
        DECK_BUTTON_TAG,
        "deck",
        "side-deck",
        "card-deck",
        "deck-button",
    )

    /** Whether [stop] speaks as one of the deck's own controls, by its words or its tags in either build. */
    private fun isDeckStop(stop: TraversalStop): Boolean =
        stop.label in deckLabels || stop.label.startsWith(SHUFFLE_PREFIX) || stop.hasAncestorTagIn(deckTags)

    /**
     * Region number on the unfolded player: folder area 0, deck 1, track pane 2, a floating message 3.
     *
     * A stop in a numbered traversal group takes that group's number, in both builds. A stop in no group (the
     * folded cover's pages) is read by what it speaks and where it stands: the deck's own words, and a wordless
     * stop low in the left pane, which is the deck heading or the round button's place.
     */
    private fun playerRegionOf(stop: TraversalStop, halfWidth: Float): Int {
        stop.traversalGroupIndex()?.let { return it }
        if (isDeckStop(stop)) {
            return 1
        }
        if (stop.label.isEmpty() && stop.bounds.left < halfWidth && stop.bounds.top > windowHeightPx * 0.55f) {
            return 1
        }
        if (stop.bounds.right <= halfWidth + EDGE_SLACK_PX) {
            return 0
        }
        return 2
    }

    /** Region number on the folded cover: header 0, list 1, deck 2, read by spoken words and tags in both builds. */
    private fun foldedRegionOf(stop: TraversalStop): Int {
        stop.traversalGroupIndex()?.let { return it }
        if (isDeckStop(stop)) {
            return 2
        }
        if (stop.label.isEmpty() && stop.bounds.top > windowHeightPx * 0.55f) {
            return 2
        }
        if (stop.hasAncestorTag(TRACK_LIST_TAG) || stop.label.contains(".mp3")) {
            return 1
        }
        return 0
    }

    /** Region number on the unfolded Search page: Search region 0, folder region 1, deck 2. */
    private fun searchRegionOf(stop: TraversalStop, halfWidth: Float): Int {
        stop.traversalGroupIndex()?.let { return it }
        if (isDeckStop(stop)) {
            return 2
        }
        if (stop.label.isEmpty() && stop.bounds.left < halfWidth && stop.bounds.top > windowHeightPx * 0.55f) {
            return 2
        }
        if (stop.bounds.left >= halfWidth - EDGE_SLACK_PX) {
            return 0
        }
        return 1
    }

    /**
     * Region number on the wide Settings page: left list 0, right pane 1.
     *
     * The pane's traversal group names its half in both builds; the pane titles the hand-drawn page puts on its
     * panes remain as the fallback for a stop in no group.
     */
    private fun settingsRegionOf(stop: TraversalStop): Int = when {
        stop.traversalGroupIndex() != null -> stop.traversalGroupIndex() ?: -1
        stop.hasAncestorPaneTitle("Settings list") -> 0
        stop.hasAncestorPaneTitle("Settings editor") -> 1
        else -> -1
    }

    /** Asserts the four play modes appear in the required order among [stops]. */
    private fun assertModesInOrder(stops: List<TraversalStop>) {
        /** Spoken label of each play mode, in the required order. */
        val expectedLabels: List<String> = listOf(
            "Repeat track",
            "Play in order",
            SHUFFLE_PREFIX + FIRST_FOLDER,
            "Shuffle all folders",
        )
        /** Labels of the stops that are play modes, in reading order. */
        val actualLabels: List<String> = stops.mapNotNull { stop ->
            stop.label.takeIf { label -> expectedLabels.any { expected -> label == expected } }
        }
        assertEquals("the four play orders keep their order", expectedLabels, actualLabels)
    }

    /** The unfolded player reads the folder area, then the deck, then the track pane (D39). */
    @Test(timeout = CASE_LIMIT_MS)
    fun theUnfoldedPlayerReadsFolderAreaThenDeckThenTrackPane() {
        controller.openLibrary(library())
        showHost()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth = windowRoot().boundsInRoot.width / 2f
        assertRegionsInOrder(stops) { stop -> playerRegionOf(stop, halfWidth) }
        assertModesInOrder(stops)
        assertTrue(
            "the track pane keeps its rows last: ${stops.map { it.label }}",
            stops.any { stop -> stop.label.contains(titleOf(0)) && playerRegionOf(stop, halfWidth) == 2 },
        )
        assertTrue(
            "the folder region keeps its letter strip: ${stops.map { it.label }}",
            stops.any { stop ->
                (stop.hasAncestorTag(FOLDER_PICKER_TAG) || stop.label == "A") &&
                    playerRegionOf(stop, halfWidth) == 0
            },
        )
    }

    /** The empty player keeps its message in the track pane, after the header and before its buttons. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theEmptyPlayerKeepsItsMessageInTheTrackPane() {
        controller.openLibrary(emptyList())
        /** First-run message with both actions, as the activity hands it to the host. */
        val firstRun = trackListMessage(
            state = FirstRunState.NOT_ASKED,
            folderName = null,
            onAllowAccess = { },
            onOpenFolder = { },
        )
        showHost(firstRunMessage = firstRun)
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth = windowRoot().boundsInRoot.width / 2f
        assertRegionsInOrder(stops) { stop -> playerRegionOf(stop, halfWidth) }
        /** Track pane stops in reading order. */
        val trackStops = stops.filter { stop -> playerRegionOf(stop, halfWidth) == 2 }
        /** Index of the message stop within the track pane. */
        val messageAt = trackStops.indexOfFirst { stop ->
            stop.label.contains(firstRun.copy.title) && stop.label.contains(firstRun.copy.body)
        }
        /** Index of the Allow access button within the track pane. */
        val allowAt = trackStops.indexOfFirst { stop -> stop.label.contains(ALLOW_ACCESS_LABEL) }
        /** Index of the Open a folder button within the track pane. */
        val openAt = trackStops.indexOfFirst { stop -> stop.label.contains(OPEN_FOLDER_LABEL) }
        assertTrue("the track pane has the message: ${trackStops.map { it.label }}", messageAt >= 0)
        assertTrue("the message follows the track header", messageAt >= 2)
        assertTrue("Allow access follows the message", allowAt > messageAt)
        assertTrue("Open a folder follows the message", openAt > messageAt)
    }

    /** Unfolded Search reads the Search region, then the whole folder region, then the deck (D76). */
    @Test(timeout = CASE_LIMIT_MS)
    fun unfoldedSearchReadsTheSearchRegionThenFolderRegionThenDeck() {
        controller.searchHost = SearchHost()
        controller.openLibrary(library())
        showHost()
        composeTestRule.onNodeWithContentDescription("Search music").performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithContentDescription(SEARCH_FIELD_LABEL).performTextInput(titleOf(0))
        /** Matches the result row that shows the typed title. */
        val resultRow = hasClickAction() and !hasSetTextAction() and
            (hasText(titleOf(0), substring = true) or hasContentDescription(titleOf(0), substring = true))
        composeTestRule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
            composeTestRule.onAllNodes(resultRow).fetchSemanticsNodes().isNotEmpty()
        }
        composeTestRule.waitForIdle()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth = windowRoot().boundsInRoot.width / 2f
        assertRegionsInOrder(stops) { stop -> searchRegionOf(stop, halfWidth) }
        assertModesInOrder(stops)
        /** Search region stops in reading order. */
        val searchStops = stops.filter { stop -> searchRegionOf(stop, halfWidth) == 0 }
        /** Index of the stop whose label holds [token]. */
        fun searchIndex(token: String): Int = searchStops.indexOfFirst { stop -> stop.label.contains(token) }
        assertTrue("Back is in the Search region", searchIndex(SEARCH_BACK_LABEL) >= 0)
        assertTrue("the query field is in the Search region", searchIndex(SEARCH_FIELD_LABEL) >= 0)
        assertTrue("Clear is in the Search region", searchIndex(SEARCH_CLEAR_LABEL) >= 0)
        assertTrue("the result is in the Search region", searchIndex(titleOf(0)) >= 0)
        assertTrue("Back precedes the query field", searchIndex(SEARCH_BACK_LABEL) < searchIndex(SEARCH_FIELD_LABEL))
        assertTrue("the query field precedes Clear", searchIndex(SEARCH_FIELD_LABEL) < searchIndex(SEARCH_CLEAR_LABEL))
        assertTrue("Clear precedes the result", searchIndex(SEARCH_CLEAR_LABEL) < searchIndex(titleOf(0)))
    }

    /** Wide Settings reads the whole left list, then the right pane with its own heading first. */
    @Test(timeout = CASE_LIMIT_MS)
    fun unfoldedSettingsReadsTheLeftHalfThenTheRightHalfHeadingFirst() {
        controller.openLibrary(library())
        showHost()
        composeTestRule.onNodeWithContentDescription("Settings").performClick()
        composeTestRule.waitForIdle()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        assertRegionsInOrder(stops) { stop -> settingsRegionOf(stop) }
        /** Right pane stops in reading order. */
        val rightStops = stops.filter { stop -> settingsRegionOf(stop) == 1 }
        /** First stop of the right pane. */
        val firstRight = rightStops.firstOrNull() ?: error("the right pane has stops")
        assertTrue(
            "the right pane's own heading comes first: ${rightStops.map { it.label }}",
            firstRight.label.contains(TemplateKind.TRACK_ROWS.label),
        )
        assertTrue(
            "the right pane's first stop is a heading: ${firstRight.label}",
            firstRight.node.config.contains(SemanticsProperties.Heading),
        )
    }

    /** The folded cover keeps its top-to-bottom reading order. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = COVER_LIGHT)
    fun theFoldedCoverKeepsItsTopToBottomOrder() {
        controller.openLibrary(library())
        showHost()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        assertRegionsInOrder(stops) { stop -> foldedRegionOf(stop) }
        /** Last stop, which the deck owns on the cover. */
        val last = stops.last()
        assertTrue(
            "the deck ends the cover's order: ${stops.map { it.label }}",
            foldedRegionOf(last) == 2,
        )
    }

    /** In a short window the round deck button takes the deck's place in the unfolded player's order. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SHORT_INNER)
    fun theShortWindowDeckButtonTakesTheDecksPlace() {
        controller.openLibrary(library())
        showHost()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth = windowRoot().boundsInRoot.width / 2f
        assertRegionsInOrder(stops) { stop -> playerRegionOf(stop, halfWidth) }
        /** Stop of the round button, by its tag in the hand-drawn build and its spoken name in the generated one. */
        val button = stops.firstOrNull { stop ->
            stop.hasAncestorTag(DECK_BUTTON_TAG) || stop.hasAncestorTag("deck-button") ||
                stop.label.contains("Opens the playback controls")
        } ?: error("the short window draws the round deck button")
        assertEquals(
            "the round button stands in the deck's region",
            1,
            playerRegionOf(button, halfWidth),
        )
    }

    /** In a short window the Search page's round deck button follows the folder region. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SHORT_INNER)
    fun theShortWindowDeckButtonFollowsTheFolderRegionInSearch() {
        controller.openLibrary(library())
        showHost()
        composeTestRule.onNodeWithContentDescription("Search music").performClick()
        composeTestRule.waitForIdle()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth = windowRoot().boundsInRoot.width / 2f
        assertRegionsInOrder(stops) { stop -> searchRegionOf(stop, halfWidth) }
        /** Stop of the round button, by its tag in the hand-drawn build and its spoken name in the generated one. */
        val button = stops.firstOrNull { stop ->
            stop.hasAncestorTag(DECK_BUTTON_TAG) || stop.hasAncestorTag("deck-button") ||
                stop.label.contains("Opens the playback controls")
        } ?: error("the short window draws the round deck button")
        assertEquals("the round button stands in the deck's region", 2, searchRegionOf(button, halfWidth))
    }

    /** The Undo message follows the track pane it floats over. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theUndoMessageFollowsTheTrackPane() {
        controller.openLibrary(library())
        showHost()
        /** One invented trash record whose Undo message floats over the track pane. */
        val record = TrashRecord(
            id = "invented-trash",
            displayName = "Track 03.mp3",
            route = TrashRoute.SAF_DELETE_WITH_COPY_BACK,
            trackUri = "content://invented/alpha/3",
            treeUri = null,
            parentDocumentId = null,
            mimeType = "audio/mpeg",
            copyPath = null,
            sizeBytes = 0L,
        )
        /** Production Undo message the host draws. */
        val message = trashUndoMessage(record)
        composeTestRule.runOnIdle { feedback.showFeedback(message) }
        composeTestRule.waitForIdle()
        /** Stops in Android's traversal order. */
        val stops = traversalStops()
        /** Half the window width in root pixels. */
        val halfWidth = windowRoot().boundsInRoot.width / 2f
        /** Overlay stops in reading order: the message region, numbered last in both builds. */
        val overlayStops = stops.filter { stop -> playerRegionOf(stop, halfWidth) == 3 }
        assertEquals(
            "the overlay has the message and its two actions",
            3,
            overlayStops.size,
        )
        assertTrue("the message text is first", overlayStops[0].label.contains(message.text))
        assertTrue("Undo follows the message", overlayStops[1].label.contains(TRASH_UNDO_ACTION_LABEL))
        assertTrue(
            "Dismiss follows Undo: ${overlayStops.map { it.label }}",
            overlayStops[2].label.contains(feedbackDismissDescription(FeedbackKind.UNDO)),
        )
        /** Last track pane stop before the overlay. */
        val lastTrackAt = stops.indexOfLast { stop -> playerRegionOf(stop, halfWidth) == 2 }
        /** Index of the first overlay stop. */
        val firstOverlayAt = stops.indexOf(overlayStops[0])
        assertTrue("the overlay follows the track pane", firstOverlayAt > lastTrackAt)
    }
}

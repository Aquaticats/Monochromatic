// The player without tracks: the header, the list area and the playback controls stand from the first frame, the
// message stands where the tracks would be, and no passage between those states moves the header or the controls.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import android.graphics.Rect as AndroidRect
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.semantics.LiveRegionMode
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.isFocused
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import androidx.compose.ui.unit.toSize
import androidx.test.core.app.ApplicationProvider
import androidx.window.layout.FoldingFeature
import androidx.window.layout.WindowInfoTracker
import androidx.window.layout.WindowInfoTrackerDecorator
import androidx.window.layout.WindowLayoutInfo
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.NotificationQuestion
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.RAIL_BOUNDARY_TAG
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.TRACK_LIST_PLACEHOLDER_TAG
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.TrackListMessage
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.core.ALLOW_ACCESS_LABEL
import dev.monochromatic.musicplayer.core.CREASE_FLOOR_WIDTH_PX
import dev.monochromatic.musicplayer.core.FirstRunState
import dev.monochromatic.musicplayer.core.OPEN_FOLDER_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.tieShortWords
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.spokenMessage
import dev.monochromatic.musicplayer.trackListMessage
import kotlin.math.ceil
import kotlin.math.floor
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** A cover-sized window. */
private const val COVER: String = "w411dp-h891dp-xxhdpi"

/** An unfolded window. */
private const val UNFOLDED: String = "w852dp-h883dp-xhdpi"

/** A phone held sideways. */
private const val SIDEWAYS: String = "w891dp-h411dp-xhdpi"

/** A small phone's window. */
private const val SMALL_COVER: String = "w360dp-h640dp-xhdpi"

/** Matches the folder title trigger by the word its spoken name starts with. */
private fun folderTrigger(): SemanticsMatcher = SemanticsMatcher("is the folder trigger") { node ->
    node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
        .any { spoken -> spoken.startsWith(folderTriggerContentDescription("")) }
}

/** Smallest hit area a button may have. */
private val MIN_HIT = 48.dp

/** Spoken names of the header and playback controls that every state shows. */
private val FIXED_CONTROLS: List<String> = listOf(
    "Settings",
    "Search music",
    "Track position",
    "Previous track",
    "Play",
    "Next track",
    "Repeat track",
    "Play in order",
    "Shuffle all folders",
)

/** Controls that are switched off while there is no track. */
private val PLAYBACK_CONTROLS: List<String> = FIXED_CONTROLS - listOf("Settings", "Search music")

/** Spoken name prefix of the round button that stands for the deck in a short window (D162). */
private const val ROUND_BUTTON_NAME: String = "Playback controls"

/** Id of the shared first-run message words, which both frames draw through the same shared pane. */
private const val FIRST_RUN_WORDS_TAG: String = "words-box"

/** Renders the real player host over a controller and passes it from state to state. */
/** Pixels read inward from the window's left edge, wide enough to cross both bands of a focus ring. */
private const val EDGE_PIXELS: Int = 24

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER)
class PlayerWithoutTracksWiringTest {
    /** Compose test rule that hosts each case's content. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Controller over a test engine, whose first snapshot is the loading state. */
    private val controller = PlayerController(ReportingAudioEngine())

    /** Message the host is handed, which a case changes as the screen's owner would. */
    private var message: TrackListMessage? by mutableStateOf(null)

    /** Presses of each button, in order. */
    private val presses: MutableList<String> = mutableListOf()

    /** Saves the track-row template the host reads rows through. */
    @Before
    fun saveTemplate() {
        // A question left waiting by another class would be a second live region here (D170).
        NotificationQuestion.answered()
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
    }

    private fun messageOf(state: FirstRunState): TrackListMessage = trackListMessage(
        state = state,
        folderName = "Albums",
        onAllowAccess = { presses += ALLOW_ACCESS_LABEL },
        onOpenFolder = { presses += OPEN_FOLDER_LABEL },
    )

    /** Switches the input mode, which the keyboard case needs. */
    private lateinit var inputModes: InputModeManager

    /** Name of the chosen folder the host is told is open, or null when none is. */
    private var openedFolder: String? = null

    private fun show() {
        composeTestRule.setContent {
            inputModes = LocalInputModeManager.current
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = message,
                    libraryName = libraryDisplayName(openedFolder),
                    folderOpen = openedFolder != null,
                )
            }
        }
    }

    /** Three tracks in a folder of a short name, and one in a second folder so that the first keeps its own name. */
    private fun tracks(): List<Track> = (1..3).map { number ->
        Track(uri = "content://media/$number", displayPath = "Alpha/Track $number.mp3")
    } + Track(uri = "content://media/other", displayPath = "Zulu/Other.mp3")

    /** The one drawn element of that spoken name; the deck also measures copies of its buttons it never draws. */
    private fun drawn(name: String): SemanticsNode = composeTestRule
        .onAllNodesWithContentDescription(name, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .single { node -> node.layoutInfo.isPlaced }

    private fun boundsOf(name: String): Rect = drawn(name).let { node ->
        Rect(offset = node.positionInRoot, size = node.size.toSize())
    }

    /** Whether the drawn control of that name is told as switched off. */
    private fun switchedOff(name: String): Boolean {
        val nodes = composeTestRule.onAllNodesWithContentDescription(name).fetchSemanticsNodes()
        return nodes.single { node -> node.layoutInfo.isPlaced }.config.contains(SemanticsProperties.Disabled)
    }

    /** Bounds in dp of [node], taken from where its box stands and how large it is. */
    private fun dpBounds(node: SemanticsNode): DpRect = with(composeTestRule.density) {
        DpRect(
            node.positionInRoot.x.toDp(),
            node.positionInRoot.y.toDp(),
            (node.positionInRoot.x + node.size.width).toDp(),
            (node.positionInRoot.y + node.size.height).toDp(),
        )
    }

    /** Placed nodes that speak the round button's name, whichever frame draws it. */
    private fun roundButtonNodes(): List<SemanticsNode> = composeTestRule
        .onAllNodesWithContentDescription(ROUND_BUTTON_NAME, substring = true, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .filter { node -> node.layoutInfo.isPlaced }
        .filter { node ->
            node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
                .any { spoken -> spoken.startsWith(ROUND_BUTTON_NAME) }
        }

    /** Scrolls [label] into its scrollable viewport like a screen reader's scroll action, and returns its new bounds. */
    private fun scrollIntoView(label: String): DpRect {
        val node: SemanticsNode = composeTestRule.onNodeWithContentDescription(label).fetchSemanticsNode()
        var parent: SemanticsNode? = node.parent
        while (parent != null && !parent.config.contains(SemanticsActions.ScrollBy)) {
            parent = parent.parent
        }
        val scrollable = parent ?: throw AssertionError("$label stands in no scrollable area")
        val left = node.positionInRoot.x
        val top = node.positionInRoot.y
        val right = left + node.size.width
        val bottom = top + node.size.height
        val area = scrollable.positionInRoot
        val areaRight = area.x + scrollable.size.width
        val areaBottom = area.y + scrollable.size.height
        val deltaY = when {
            bottom > areaBottom -> bottom - areaBottom
            top < area.y -> top - area.y
            else -> 0f
        }
        val deltaX = when {
            right > areaRight -> right - areaRight
            left < area.x -> left - area.x
            else -> 0f
        }
        composeTestRule.runOnUiThread {
            scrollable.config[SemanticsActions.ScrollBy].action?.invoke(deltaX, deltaY)
        }
        composeTestRule.mainClock.advanceTimeByFrame()
        composeTestRule.waitForIdle()
        return composeTestRule.onNodeWithContentDescription(label).getUnclippedBoundsInRoot()
    }

    /** Where the round button stands, whichever frame draws it. */
    private fun roundButtonBounds(): DpRect = dpBounds(theOnePlaced(roundButtonNodes(), "the round button"))

    /** Bounds of the list area, which holds the message without tracks and the song list once tracks arrive. */
    private fun listAreaBounds(): DpRect {
        val tracks = composeTestRule.onAllNodes(hasTestTag(TRACK_LIST_TAG)).fetchSemanticsNodes()
        if (tracks.isNotEmpty()) {
            return composeTestRule.onNodeWithTag(TRACK_LIST_TAG).getUnclippedBoundsInRoot()
        }
        val placeholder = composeTestRule.onAllNodes(hasTestTag(TRACK_LIST_PLACEHOLDER_TAG)).fetchSemanticsNodes()
        if (placeholder.isNotEmpty()) {
            return dpBounds(theOnePlaced(placeholder, "the message area"))
        }
        /** A part of the message pane shared by both frames. */
        val words: SemanticsNode = composeTestRule
            .onNodeWithTag(FIRST_RUN_WORDS_TAG, useUnmergedTree = true)
            .fetchSemanticsNode()
        var area: SemanticsNode? = words.parent
        while (area != null) {
            val tag = area.config.getOrElse(SemanticsProperties.TestTag) { "" }
            if (area.config.contains(SemanticsProperties.IsTraversalGroup)) {
                return dpBounds(area)
            }
            if (tag == TRACK_LIST_PLACEHOLDER_TAG) {
                return dpBounds(area)
            }
            area = area.parent
        }
        throw AssertionError("the list area around the first-run message was not found")
    }

    /** The one placed node among [nodes], or a failure naming every candidate and where it stands. */
    private fun theOnePlaced(nodes: List<SemanticsNode>, what: String): SemanticsNode {
        val placed = nodes.filter { node -> node.layoutInfo.isPlaced }
        if (placed.size == 1) {
            return placed.single()
        }
        val dump = nodes.joinToString(separator = "\n") { node ->
            val descriptions = node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
            val tag = node.config.getOrElse(SemanticsProperties.TestTag) { "" }
            "id=${node.id} placed=${node.layoutInfo.isPlaced} bounds=${node.boundsInRoot} " +
                "testTag=$tag contentDescription=$descriptions"
        }
        throw AssertionError("$what: ${placed.size} placed of ${nodes.size} candidates:\n$dump")
    }

    /** Where the Open action stands, whether it shows its label or its icon alone. */
    private fun openBounds(): Rect {
        val node: SemanticsNode = theOnePlaced(
            composeTestRule
                .onAllNodes(hasClickAction() and hasContentDescription("Open folder"))
                .fetchSemanticsNodes(),
            "the Open action",
        )
        return Rect(offset = node.positionInRoot, size = node.size.toSize())
    }

    /** Where the header and every playback control stand. */
    private fun frame(): Map<String, Rect> {
        // A short window has no deck under the list: its round button (D162) is what has to stay where it is. It is
        // the only control whose spoken name starts with the round button's, whichever frame draws it.
        val button = roundButtonNodes()
        val controls: Map<String, Rect> = if (button.isEmpty()) {
            FIXED_CONTROLS.associateWith { name -> boundsOf(name) }
        } else {
            (FIXED_CONTROLS - PLAYBACK_CONTROLS.toSet()).associateWith { name -> boundsOf(name) } +
                ("round button" to theOnePlaced(button, "the round button").boundsInRoot)
        }
        return controls + ("Open" to openBounds())
    }

    /** Every passage of one window keeps the header, the controls and the list area where they were. */
    private fun assertPassagesKeepTheFrame() {
        show()
        composeTestRule.waitForIdle()
        val start: Map<String, Rect> = frame()
        val area: DpRect = listAreaBounds()
        val steps: List<Pair<String, () -> Unit>> = listOf(
            "asked for" to { message = messageOf(FirstRunState.NOT_ASKED) },
            "refused" to { message = messageOf(FirstRunState.DECLINED) },
            "allowed, library being read" to {
                message = null
                controller.beginLoad()
            },
            "tracks arrive" to { controller.openLibrary(tracks()) },
            "last track goes" to {
                controller.openLibrary(emptyList())
                message = messageOf(FirstRunState.SYSTEM_NO_AUDIO)
            },
            "folder chosen, being read" to {
                message = null
                controller.beginLoad()
            },
            "folder cannot be read" to {
                controller.libraryLoadFailed()
                message = messageOf(FirstRunState.FOLDER_UNAVAILABLE)
            },
            "folder comes back" to {
                message = null
                controller.openLibrary(tracks())
            },
        )
        for ((step, change) in steps) {
            composeTestRule.runOnIdle(change)
            composeTestRule.waitForIdle()
            assertEquals("header and controls after: $step", start, frame())
            assertEquals("list area after: $step", area, listAreaBounds())
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun noPassageMovesTheFrameOnTheCover() = assertPassagesKeepTheFrame()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED)
    fun noPassageMovesTheFrameUnfolded() = assertPassagesKeepTheFrame()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SIDEWAYS)
    fun noPassageMovesTheFrameSideways() = assertPassagesKeepTheFrame()

    @Test(timeout = CASE_LIMIT_MS)
    fun noPassageMovesTheFrameOnTheCoverAtLargestText() = atLargestText()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SMALL_COVER)
    fun noPassageMovesTheFrameOnASmallCover() = assertPassagesKeepTheFrame()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SMALL_COVER)
    fun noPassageMovesTheFrameOnASmallCoverAtLargestText() = atLargestText()

    private fun atLargestText() {
        RuntimeEnvironment.setFontScale(2f)
        assertPassagesKeepTheFrame()
    }

    /** With no folder open the narrow bar holds neither word nor caret; tracks bring their folder's name. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNarrowBarNamesNothingWhileNoFolderIsOpen() {
        show()
        composeTestRule.waitForIdle()
        composeTestRule.onAllNodes(folderTrigger()).assertCountEquals(0)
        composeTestRule.runOnIdle { controller.openLibrary(tracks()) }
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription("Alpha")).assertIsEnabled()
    }

    /** A chosen folder without tracks keeps its name, its caret switched off. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theNarrowBarNamesAnOpenedFolderWithoutTracks() {
        openedFolder = "Albums"
        show()
        composeTestRule.runOnIdle { controller.openLibrary(emptyList()) }
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription("Albums")).assertIsNotEnabled()
    }

    /** The rule beside the letter rail belongs to the letters: none without folders, there with them. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED)
    fun theRailRuleStandsOnlyWithLetters() {
        show()
        composeTestRule.onNodeWithTag(RAIL_BOUNDARY_TAG, useUnmergedTree = true).assertDoesNotExist()
        composeTestRule.runOnIdle { controller.openLibrary(tracks()) }
        composeTestRule.onNodeWithTag(RAIL_BOUNDARY_TAG, useUnmergedTree = true).assertExists()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun thePlaybackControlsAreSwitchedOffUntilThereAreTracks() {
        show()
        composeTestRule.waitForIdle()
        for (name in PLAYBACK_CONTROLS) {
            assert(switchedOff(name)) { "$name is not switched off" }
        }
        assert(!switchedOff("Settings") && !switchedOff("Search music"))
        composeTestRule.runOnIdle { controller.openLibrary(tracks()) }
        composeTestRule.waitForIdle()
        for (name in PLAYBACK_CONTROLS) {
            assert(!switchedOff(name)) { "$name stays switched off" }
        }
    }

    /** One element holds the whole message and keeps its identity, so a screen reader hears each message once. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theMessageIsOneLiveElementThatAScreenReaderHearsOnce() {
        show()
        composeTestRule.waitForIdle()
        val live = SemanticsMatcher.expectValue(SemanticsProperties.LiveRegion, LiveRegionMode.Polite)
        val first: TrackListMessage = messageOf(FirstRunState.NOT_ASKED)
        composeTestRule.runOnIdle { message = first }
        composeTestRule.waitForIdle()
        val firstNode = composeTestRule.onNodeWithContentDescription(spokenMessage(first.copy)).fetchSemanticsNode()
        val shown: TrackListMessage = messageOf(FirstRunState.DECLINED)
        composeTestRule.runOnIdle { message = shown }
        composeTestRule.waitForIdle()
        val spoken = composeTestRule.onNodeWithContentDescription(spokenMessage(shown.copy))
        spoken.assert(live)
        spoken.assert(SemanticsMatcher.keyIsDefined(SemanticsProperties.Heading))
        assertEquals("the element that spoke", firstNode.id, spoken.fetchSemanticsNode().id)
        composeTestRule.onNodeWithText(tieShortWords(shown.copy.title)).assertDoesNotExist()
        composeTestRule.onNodeWithText(tieShortWords(shown.copy.body)).assertDoesNotExist()
    }

    /** Every state draws its own buttons only, each at least 48 dp both ways, and each runs its action. */
    @Test(timeout = CASE_LIMIT_MS)
    fun eachStateDrawsItsButtonsAtFullHitSize() {
        show()
        composeTestRule.runOnIdle { controller.openLibrary(emptyList()) }
        for (state in FirstRunState.entries) {
            val shown: TrackListMessage = messageOf(state)
            composeTestRule.runOnIdle { message = shown }
            presses.clear()
            val labels: List<String> = listOfNotNull(shown.copy.primaryAction, shown.copy.secondaryAction)
            for (label in labels) {
                val button = composeTestRule.onNodeWithContentDescription(label)
                button.assertIsDisplayed()
                val bounds: DpRect = button.getUnclippedBoundsInRoot()
                assert(bounds.height.value >= MIN_HIT.value - 0.05f && bounds.width.value >= MIN_HIT.value - 0.05f) {
                    "$state $label is $bounds"
                }
                button.performClick()
            }
            assertEquals("$state", labels, presses)
        }
        composeTestRule.onNodeWithText("Settings").assertDoesNotExist()
    }

    private fun textsOf(node: SemanticsNode): List<String> =
        node.config.getOrElse(SemanticsProperties.Text) { emptyList() }.map { text -> text.text } +
            node.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }

    @OptIn(ExperimentalTestApi::class)
    @Test(timeout = CASE_LIMIT_MS)
    fun theKeyboardReachesBothButtons() {
        show()
        composeTestRule.runOnIdle {
            controller.openLibrary(emptyList())
            message = messageOf(FirstRunState.DECLINED)
        }
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        for (label in listOf(ALLOW_ACCESS_LABEL, OPEN_FOLDER_LABEL)) {
            var reached = false
            for (press in 1..30) {
                composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
                composeTestRule.waitForIdle()
                val focused = composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes()
                if (focused.any { node -> label in textsOf(node) }) {
                    reached = true
                    break
                }
            }
            assert(reached) { "Tab never reached $label" }
            composeTestRule.onNodeWithContentDescription(label).assertIsFocused()
        }
    }

    /** Every stop of the Tab key at a first start is a control that shows its focus, never the unmarked host. */
    @OptIn(ExperimentalTestApi::class)
    @Test(timeout = CASE_LIMIT_MS)
    fun noTabStopAtAFirstStartIsWithoutAFocus() {
        show()
        composeTestRule.runOnIdle {
            controller.openLibrary(emptyList())
            message = messageOf(FirstRunState.NOT_ASKED)
        }
        composeTestRule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        composeTestRule.waitForIdle()
        /** For each stop of two rounds and more, what it says it is and the pixels at the window's left edge. */
        val stops: List<Pair<List<String>, List<Int>>> = (1..16).map {
            composeTestRule.onRoot().performKeyInput { pressKey(Key.Tab) }
            composeTestRule.waitForIdle()
            /** The node that holds focus after this press. */
            val focused: SemanticsNode = composeTestRule.onAllNodes(isFocused()).fetchSemanticsNodes().single()
            /** The drawn window. */
            val drawnWindow = composeTestRule.onRoot().captureToImage().toPixelMap()
            val says: List<String> =
                textsOf(focused) + focused.config.getOrElse(SemanticsProperties.ContentDescription) { emptyList() }
            says to (0 until EDGE_PIXELS).map { x -> drawnWindow[x, drawnWindow.height / 2].toArgb() }
        }
        /** The edge pixels while a button holds focus, so no ring of the host is drawn. */
        val bare: Set<List<Int>> = stops.filter { stop -> stop.first.isNotEmpty() }.map { stop -> stop.second }.toSet()
        /** The stops that say nothing: the playback area itself. */
        val unnamed = stops.filter { stop -> stop.first.isEmpty() }
        assert(unnamed.isNotEmpty()) { "the walk never reached the playback area: $stops" }
        assert(unnamed.none { stop -> stop.second in bare }) { "a stop without a focus: $stops" }
    }

    /** At the largest text size the buttons stay inside the list area, in view. */
    private fun assertButtonsStayInReachAtLargestText() {
        RuntimeEnvironment.setFontScale(2f)
        show()
        composeTestRule.runOnIdle {
            controller.openLibrary(emptyList())
            message = messageOf(FirstRunState.DECLINED)
        }
        composeTestRule.waitForIdle()
        val area: DpRect = listAreaBounds()
        for (label in listOf(ALLOW_ACCESS_LABEL, OPEN_FOLDER_LABEL)) {
            val bounds: DpRect = composeTestRule.onNodeWithContentDescription(label).getUnclippedBoundsInRoot()
            assert(bounds.top >= area.top && bounds.bottom <= area.bottom) { "$label at $bounds leaves $area" }
            assert(bounds.height >= MIN_HIT) { "$label is $bounds" }
        }
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun theButtonsStayInReachAtTheLargestTextOnTheCover() = assertButtonsStayInReachAtLargestText()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SIDEWAYS)
    fun theButtonsStayInReachAtTheLargestTextSideways() = assertButtonsStayInReachAtLargestText()

    /** The headline starts at the left edge of a track title, its first line centred on that title's line. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theHeadlineStandsWhereTheFirstTrackTitleWould() {
        show()
        val shown: TrackListMessage = messageOf(FirstRunState.DECLINED)
        composeTestRule.runOnIdle {
            controller.openLibrary(emptyList())
            message = shown
        }
        val headline: DpRect = composeTestRule.onNodeWithTag("headline", useUnmergedTree = true)
            .getUnclippedBoundsInRoot()
        composeTestRule.runOnIdle {
            message = null
            controller.openLibrary(tracks())
        }
        /** Drawn bounds in root pixels of the first track's title. */
        val titlePx: Rect = composeTestRule.drawnTextNode("title-text", "Track 1").boundsInRoot
        /** Drawn bounds in dp of the first track's title. */
        val title: DpRect = with(composeTestRule.density) {
            DpRect(titlePx.left.toDp(), titlePx.top.toDp(), titlePx.right.toDp(), titlePx.bottom.toDp())
        }
        assertEquals("left edge", title.left.value, headline.left.value, 0.5f)
        // Line heights of the title style (28 sp) and the track-title style (24 sp) at font scale 1.
        assertEquals("first line's middle", title.top.value + 12f, headline.top.value + 14f, 1f)
    }

    /** In an area too short for pinned buttons the whole message scrolls, so both buttons can still be brought up. */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w360dp-h300dp-xhdpi")
    fun aShortAreaScrollsBothButtonsIntoView() {
        RuntimeEnvironment.setFontScale(2f)
        show()
        composeTestRule.runOnIdle {
            controller.openLibrary(emptyList())
            message = messageOf(FirstRunState.DECLINED)
        }
        composeTestRule.waitForIdle()
        // A stuck frame loop spins Compose's waitForIdle past the case's timeout; freezing the clock lets each scroll
        // step end at a frame and fail the assertion instead of hanging the whole run.
        composeTestRule.mainClock.autoAdvance = false
        try {
            for (label in listOf(ALLOW_ACCESS_LABEL, OPEN_FOLDER_LABEL)) {
                val brought: DpRect = scrollIntoView(label)
                composeTestRule.onNodeWithContentDescription(label).assertIsDisplayed()
                // The short window's round button (D162) floats at the bottom and covers no button brought up.
                val round: DpRect = roundButtonBounds()
                assert(brought.bottom <= round.top) { "$label at $brought is under the round button at $round" }
            }
        } finally {
            composeTestRule.mainClock.autoAdvance = true
        }
    }

    /** Restores the platform fold tracker after each case. */
    @After
    fun restoreFoldTracker() {
        WindowInfoTracker.reset()
    }

    /** Makes the window report [reports] from the platform layout tracker. */
    private fun reportFolds(reports: MutableStateFlow<WindowLayoutInfo>) {
        WindowInfoTracker.overrideDecorator(object : WindowInfoTrackerDecorator {
            override fun decorate(tracker: WindowInfoTracker): WindowInfoTracker = object : WindowInfoTracker {
                override fun windowLayoutInfo(context: Context): Flow<WindowLayoutInfo> = reports
                override fun windowLayoutInfo(activity: android.app.Activity): Flow<WindowLayoutInfo> = reports
            }
        })
    }

    /** In tabletop posture no text of the message or its buttons stays on the hinge (E3). */
    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = "w400dp-h800dp-mdpi")
    fun theMessageHopsTheHinge() {
        /** Window layout reports this test sends to the host. */
        val reports = MutableStateFlow(WindowLayoutInfo(emptyList()))
        reportFolds(reports)
        show()
        val shown: TrackListMessage = messageOf(FirstRunState.DECLINED)
        composeTestRule.runOnIdle {
            controller.openLibrary(emptyList())
            message = shown
        }
        composeTestRule.waitForIdle()
        fun boxes(): List<Rect> = listOf(
            composeTestRule.onNodeWithTag("headline", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot,
            composeTestRule.onNodeWithTag("body-line", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot,
            composeTestRule.onNodeWithContentDescription(ALLOW_ACCESS_LABEL).fetchSemanticsNode().boundsInRoot,
            composeTestRule.onNodeWithContentDescription(OPEN_FOLDER_LABEL).fetchSemanticsNode().boundsInRoot,
        )
        /** Middle of the sentence in root pixels, where the reported fold crosses it. */
        val middlePx = boxes()[1].center.y
        /** Top edge in root pixels of the horizontal fold across the middle of the sentence. */
        val foldTopPx = (middlePx - 12f).toInt()
        /** Bottom edge in root pixels of that fold. */
        val foldBottomPx = (middlePx + 12f).toInt()
        /** The horizontal fold the platform reports across the middle of the sentence. */
        val fold = object : FoldingFeature {
            override val bounds: AndroidRect = AndroidRect(0, foldTopPx, 2000, foldBottomPx)
            override val isSeparating: Boolean = true
            override val occlusionType: FoldingFeature.OcclusionType = FoldingFeature.OcclusionType.FULL
            override val orientation: FoldingFeature.Orientation = FoldingFeature.Orientation.HORIZONTAL
            override val state: FoldingFeature.State = FoldingFeature.State.HALF_OPENED
        }
        reports.value = WindowLayoutInfo(listOf(fold))
        composeTestRule.waitForIdle()
        /** Pixels per logical pixel of this window. */
        val density = composeTestRule.density.density
        /** Middle of the reported fold in logical pixels. */
        val centreDp = (foldTopPx + foldBottomPx) / 2f / density
        /** The physical crease floor in logical pixels. */
        val floorDp = CREASE_FLOOR_WIDTH_PX / density
        /** Half of the taller of the physical floor and the reported fold band in logical pixels. */
        val halfDp = maxOf(floorDp, (foldBottomPx - foldTopPx) / density) / 2f
        /** Top of the widened band in logical pixels, rounded as the Fold global rounds it. */
        val topDp = floor(centreDp - halfDp)
        /** Bottom of the widened band in logical pixels. */
        val bottomDp = ceil(centreDp + halfDp)
        for (box in boxes()) {
            val top = box.top / density
            val bottom = box.bottom / density
            assert(
                top <= topDp + 0.5f || bottom >= bottomDp - 0.5f,
            ) { "a message box at $top..$bottom lies on the fold band $topDp..$bottomDp" }
        }
    }
}

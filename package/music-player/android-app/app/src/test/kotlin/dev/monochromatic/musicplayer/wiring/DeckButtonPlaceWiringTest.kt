//! Where the round button and its opened deck stand (D162): at the usual place of the deck, to the pixel, and with
//! everything outside the deck left as it is.
package dev.monochromatic.musicplayer.wiring

// What:     The Compose test tools: a test screen, a clock that can be stopped, pictures of what was drawn, and the
//           platform's window insets, which the test invents.
// Why:      Where something stands is known only from a laid-out and drawn screen.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render, screen, fireEvent } from '@testing-library/react';
// ```
import android.content.Context
import android.view.View
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.imePadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.core.graphics.Insets
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import androidx.test.core.app.ApplicationProvider
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.performTextInput
import dev.monochromatic.musicplayer.DeckButtonState
import dev.monochromatic.musicplayer.FEEDBACK_EDGE_INSET
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SearchHost
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.core.TrashRecord
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.closesDeckButton
import dev.monochromatic.musicplayer.core.DeckButtonValues
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailScript
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.SEARCH_FIELD_LABEL
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.core.Track
import dev.monochromatic.musicplayer.core.leftPaneClearance
import dev.monochromatic.musicplayer.deckBesideSearch
import dev.monochromatic.musicplayer.playerContent
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.reportsDeckHeader
import dev.monochromatic.musicplayer.core.trashUndoMessage
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Spoken label of the top bar's Search button. */
private const val SEARCH_BUTTON_LABEL: String = "Search music"

/** A window tall enough for any height a case asks for, one column wide. */
private const val ONE_COLUMN: String = "w411dp-h891dp-mdpi"

/** The same for two panes, at an odd width, so that the panes differ by rounding. */
private const val TWO_PANES: String = "w891dp-h891dp-mdpi"

/** Half of a split screen on a phone. */
private const val SPLIT_SCREEN: String = "w411dp-h430dp-mdpi"

/** A height at which the one column is short. */
private const val SHORT_DP: Int = 430

/** A phone's height held sideways, at which two panes are short. */
private const val SIDEWAYS_DP: Int = 411

/** Height at which every layout here keeps its deck under the list. */
private const val TALL_DP: Int = 891

/** Longer than any part of the motion. */
private const val SETTLE_MS: Long = 1_000

/** An invented crease, in pixels, which are dp on these screens. */
private const val CREASE_PX: Float = 40f

/** An invented navigation bar, in pixels. */
private const val BAR_PX: Int = 48

/** An invented keyboard, in pixels. */
private const val KEYBOARD_PX: Int = 300

/** Names enough to make either list longer than its room. */
private const val MANY: Int = 60

/** Tag of the box that stands for the window's content. */
private const val SCREEN_TAG: String = "screen"

/** The folder name at the end of the folder list. */
private fun folderName(index: Int): String = "Album " + index.toString().padStart(2, '0')

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = TWO_PANES)
class DeckButtonPlaceWiringTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    /** Height of the window's content in dp. */
    private var heightDp: Int by mutableStateOf(TALL_DP)

    /** Whether the unfolded Search page's deck stands in place of the player. */
    private var search: Boolean by mutableStateOf(false)

    /** Width of the window's crease in pixels, or null. */
    private var crease: Float? by mutableStateOf(null)

    private val state = DeckButtonState(restoredShort = null, restoredOpen = false)

    private val played: MutableList<Int> = mutableListOf()

    private var settingsPressed: Int = 0

    private var occupiedDp: Float = 0f

    /** View the invented insets are dispatched to. */
    private lateinit var view: View

    /** Colour of the thin edge in the theme of the screen. */
    private var outline: Int = 0

    private val deckActions = TransportDeckActions({ }, { }, { }, { }, { })

    private val model = PlayerContentModel(
        sections = listOf(
            RailSection(
                script = RailScript.LATIN,
                label = "A",
                cells = listOf(RailCell(key = "latin-a", label = "A", names = List(MANY) { folderName(it) })),
            ),
        ),
        currentFolder = folderName(0),
        folderTitle = folderName(0),
        entries = flatPage(MANY),
        deck = TransportDeckModel(
            title = "Night Tide",
            subtitle = "1 of 60",
            positionSec = 0.0,
            durationSec = 100.0,
            playing = true,
            mode = PlaybackMode.IN_ORDER,
            shuffleFolderLabel = folderName(0),
            folderLabel = folderName(0),
        ),
        libraryName = "Music",
        folderOpen = true,
    )

    private fun show(direction: LayoutDirection = LayoutDirection.Ltr) {
        rule.setContent {
            view = LocalView.current
            MaterialTheme {
                outline = MaterialTheme.colorScheme.outline.toArgb()
                CompositionLocalProvider(LocalLayoutDirection provides direction) {
                    // The app draws every page on a Surface, which hands icons their colour. The window's content
                    // stands at the bottom, so a shorter window leaves the deck at the same pixels of the screen.
                    Surface {
                        Box(modifier = Modifier.fillMaxSize(), contentAlignment = Alignment.BottomStart) {
                            Box(
                                modifier = Modifier.testTag(SCREEN_TAG).fillMaxWidth().height(heightDp.dp)
                                    .closesDeckButton(state),
                            ) {
                                if (search) searchDeck() else player()
                            }
                        }
                    }
                }
            }
        }
        rule.waitForIdle()
    }

    @androidx.compose.runtime.Composable
    private fun player() {
        playerContent(
            model = model,
            pickerOpen = false,
            actions = PlayerContentActions(
                onToggleFolderPicker = { },
                onSelectFolder = { },
                onOpen = { },
                onSettings = { settingsPressed++ },
                onPlay = { index -> played.add(index) },
                deck = deckActions,
            ),
            creaseWidthPx = crease,
            onDeckHeight = { height -> occupiedDp = height.value },
            deckButton = state,
        )
    }

    @androidx.compose.runtime.Composable
    private fun searchDeck() {
        deckBesideSearch(
            hasDeck = true,
            state = state,
            model = model.deck,
            actions = deckActions,
            failed = false,
            creaseWidthPx = crease,
        ) { slot ->
            Column(modifier = Modifier.fillMaxSize().imePadding()) {
                Box(modifier = Modifier.reportsDeckHeader().fillMaxWidth().height(64.dp))
                Box(modifier = Modifier.weight(1f))
                slot()
            }
        }
    }

    private fun resize(dp: Int) {
        heightDp = dp
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        rule.waitForIdle()
    }

    private fun bounds(tag: String): Rect = rule.onNodeWithTag(tag).fetchSemanticsNode().boundsInRoot

    /** Whether the round button stands on screen; the deck's transport buttons share its tag but not its description. */
    private fun roundButtonPlaced(): Boolean =
        rule.onAllNodes(hasContentDescription("Opens the playback controls"))
            .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }

    /** Bounds of the round button, found by what it says; the deck's transport buttons share its tag. */
    private fun roundButtonBounds(): Rect =
        rule.onNode(hasContentDescription("Opens the playback controls")).fetchSemanticsNode().boundsInRoot

    private fun placed(tag: String): Boolean =
        rule.onAllNodes(hasTestTag(tag)).fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }

    /** Whether the player panel stands on the screen, whichever frame drew it. */
    private fun deckPlaced(): Boolean = rule.firstOnScreen(hasOneTagOf(DECK_TAGS)) != null

    /** Bounds of the player panel that stands on the screen. */
    private fun deckOnScreen(): Rect {
        /** The panel, or null while none stands on the screen. */
        val panel = rule.firstOnScreen(hasOneTagOf(DECK_TAGS)) ?: error("no player panel stands on the screen")
        return panel.fetchSemanticsNode().boundsInRoot
    }

    private fun openDeck() {
        rule.onNode(hasContentDescription("Opens the playback controls")).performClick()
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        assertTrue("the deck opened", deckPlaced())
    }

    private fun assertClosed() {
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        assertTrue("the deck closed", !deckPlaced() && roundButtonPlaced())
    }

    private fun deckPixels(): IntArray {
        val pixels = rule.onNodeWithTag(TRANSPORT_DECK_TAG).captureToImage().toPixelMap()
        return IntArray(pixels.width * pixels.height) { at -> pixels[at % pixels.width, at / pixels.width].toArgb() }
    }

    /**
     * Fails unless [actual] is [expected] picture, plus the shared card's one pixel edge line when [edgeLine].
     *
     * The docked decks of the player and Search pages carry no card edge line, so their comparison is strict.
     */
    private fun assertSamePicture(expected: IntArray, actual: IntArray, edgeLine: Boolean = true) {
        assertEquals("the same number of pixels", expected.size, actual.size)
        val deck: Rect = bounds(TRANSPORT_DECK_TAG)
        val width: Int = deck.width.toInt()
        val edge: Int = dev.monochromatic.musicplayer.generated.Theme.outlineVariant.value.toArgb()
        val hasEndEdge: Boolean = deck.width < bounds(SCREEN_TAG).width
        val differ: List<Int> = expected.indices.filter { at ->
            val x = at % width
            val y = at / width
            val onTopEdge: Boolean = edgeLine && y == 0
            val onEndEdge: Boolean = edgeLine && hasEndEdge && x == width - 1
            if (onTopEdge || onEndEdge) {
                assertEquals("the shared edge at x $x, y $y", edge, actual[at])
                false
            } else {
                expected[at] != actual[at]
            }
        }
        if (differ.isEmpty()) return
        val xs: List<Int> = differ.map { at -> at % width }
        val ys: List<Int> = differ.map { at -> at / width }
        val first: Int = differ.first()
        throw AssertionError(
            "${differ.size} pixels differ in x ${xs.min()}..${xs.max()}, y ${ys.min()}..${ys.max()}; " +
                "first ${Integer.toHexString(expected[first])} became ${Integer.toHexString(actual[first])}",
        )
    }

    /** The deck's left edge, width, height and distance from the window's bottom. */
    private fun deckPlace(): List<Float> {
        val deck: Rect = bounds(TRANSPORT_DECK_TAG)
        return listOf(deck.left, deck.width, deck.height, bounds(SCREEN_TAG).bottom - deck.bottom)
    }

    /** Opens the deck of a short window and holds it against the deck of the tall window of the same width. */
    private fun assertTheOpenedDeckIsTheTallWindowsDeck(shortDp: Int) {
        val tall: List<Float> = deckPlace()
        val tallPixels: IntArray = deckPixels()
        resize(shortDp)
        openDeck()
        assertEquals(tall, deckPlace())
        assertSamePicture(tallPixels, deckPixels())
    }

    @Test
    @Config(qualifiers = ONE_COLUMN)
    fun inOneColumnTheOpenedDeckIsTheTallWindowsDeckAcrossTheWholeBottom() {
        show()
        assertEquals(bounds(SCREEN_TAG).width, bounds(TRANSPORT_DECK_TAG).width, 0f)
        assertTheOpenedDeckIsTheTallWindowsDeck(SHORT_DP)
    }

    @Test
    fun inTwoPanesTheOpenedDeckIsTheTallWindowsDeckAcrossTheLeftPane() {
        show()
        assertEquals("the pane ends where the track list starts", bounds(TRACK_LIST_TAG).left,
            bounds(TRANSPORT_DECK_TAG).right, 0f)
        assertTheOpenedDeckIsTheTallWindowsDeck(SIDEWAYS_DP)
    }

    @Test
    fun besideACreaseTheOpenedDeckIsStillTheTallWindowsDeck() {
        crease = CREASE_PX
        show()
        assertTheOpenedDeckIsTheTallWindowsDeck(SIDEWAYS_DP)
    }

    @Test
    fun theSearchPagesDeckClearsTheCreaseAsThePlayersDoes() {
        crease = CREASE_PX
        show()
        val place: List<Float> = deckPlace()
        val pixels: IntArray = deckPixels()
        search = true
        rule.waitForIdle()
        assertEquals(place, deckPlace())
        assertSamePicture(pixels, deckPixels(), edgeLine = false)
        resize(SIDEWAYS_DP)
        openDeck()
        assertEquals(place, deckPlace())
    }

    private fun insets(bottomBarPx: Int, keyboardPx: Int, statusBarPx: Int = 0) {
        rule.runOnUiThread {
            ViewCompat.dispatchApplyWindowInsets(
                view,
                WindowInsetsCompat.Builder()
                    .setInsets(WindowInsetsCompat.Type.statusBars(), Insets.of(0, statusBarPx, 0, 0))
                    .setInsets(WindowInsetsCompat.Type.navigationBars(), Insets.of(0, 0, 0, bottomBarPx))
                    .setInsets(WindowInsetsCompat.Type.ime(), Insets.of(0, 0, 0, keyboardPx))
                    .setVisible(WindowInsetsCompat.Type.ime(), keyboardPx > 0)
                    .build(),
            )
        }
        rule.mainClock.advanceTimeBy(SETTLE_MS)
        rule.waitForIdle()
    }

    @Test
    fun theKeyboardLiftsTheSearchPagesDeckAndButton() {
        search = true
        show()
        insets(bottomBarPx = BAR_PX, keyboardPx = KEYBOARD_PX)
        assertEquals(bounds(SCREEN_TAG).bottom - KEYBOARD_PX, bounds(TRANSPORT_DECK_TAG).bottom, 0f)
        resize(SHORT_DP + KEYBOARD_PX / 2)
        assertEquals(
            bounds(SCREEN_TAG).bottom - KEYBOARD_PX - DeckButtonValues.MARGIN_DP,
            roundButtonBounds().bottom,
            0f,
        )
    }

    private fun assertButtonInTheLowerEndCorner(end: Float) {
        val button: Rect = roundButtonBounds()
        assertEquals(end - DeckButtonValues.MARGIN_DP, button.right, 1f)
        assertEquals(bounds(SCREEN_TAG).bottom - DeckButtonValues.MARGIN_DP, button.bottom, 1f)
    }

    @Test
    @Config(qualifiers = ONE_COLUMN)
    fun inOneColumnTheButtonStandsInTheLowerEndCornerOfTheWindow() {
        heightDp = SHORT_DP
        show()
        assertButtonInTheLowerEndCorner(end = bounds(SCREEN_TAG).right)
    }

    @Test
    fun inTwoPanesTheButtonStandsInTheLowerEndCornerOfTheLeftPane() {
        heightDp = SIDEWAYS_DP
        show()
        assertButtonInTheLowerEndCorner(end = bounds(TRACK_LIST_TAG).left)
    }

    @Test
    fun besideACreaseTheButtonKeepsClearOfIt() {
        heightDp = SIDEWAYS_DP
        crease = CREASE_PX
        show()
        val clear: Float = leftPaneClearance(creaseWidthPx = CREASE_PX, density = 1f).endDp
        assertTrue("the invented crease asks for room", clear > 0f)
        assertButtonInTheLowerEndCorner(end = bounds(TRACK_LIST_TAG).left - clear)
    }

    @Test
    fun rightToLeftMirrorsTheButtonAndTheDeck() {
        heightDp = SIDEWAYS_DP
        show(direction = LayoutDirection.Rtl)
        val paneLeft: Float = bounds(TRACK_LIST_TAG).right
        assertEquals(paneLeft + DeckButtonValues.MARGIN_DP, roundButtonBounds().left, 1f)
        openDeck()
        assertEquals(paneLeft, bounds(TRANSPORT_DECK_TAG).left, 0f)
        assertEquals(bounds(SCREEN_TAG).right, bounds(TRANSPORT_DECK_TAG).right, 0f)
    }

    @Test
    fun theButtonStandsAboveTheNavigationBar() {
        heightDp = SIDEWAYS_DP
        show()
        insets(bottomBarPx = BAR_PX, keyboardPx = 0)
        assertEquals(
            bounds(SCREEN_TAG).bottom - BAR_PX - DeckButtonValues.MARGIN_DP,
            roundButtonBounds().bottom,
            0f,
        )
    }

    /** Opens the deck in a window lower than the deck is high and checks what it leaves in view. */
    private fun assertTheHeaderStaysInViewAtTheLowestWindow() {
        val natural: Float = bounds(TRANSPORT_DECK_TAG).height
        val low = 240
        resize(low)
        openDeck()
        val deck: Rect = bounds(TRANSPORT_DECK_TAG)
        assertTrue("the window is lower than the deck", low - state.headerPx < natural)
        assertTrue("there is a header", state.headerPx > 0)
        assertEquals("the deck starts under the header", bounds(SCREEN_TAG).top + state.headerPx, deck.top, 0f)
        assertEquals("and ends at the window's bottom", bounds(SCREEN_TAG).bottom, deck.bottom, 0f)
    }

    @Test
    @Config(qualifiers = ONE_COLUMN)
    fun inOneColumnTheOpenedDeckNeverCoversTheTopRow() {
        show()
        assertTheHeaderStaysInViewAtTheLowestWindow()
    }

    @Test
    fun inTwoPanesTheOpenedDeckNeverCoversTheHeader() {
        show()
        assertTheHeaderStaysInViewAtTheLowestWindow()
    }

    private fun pixelAt(x: Float, y: Float): Int = rule.onRoot().captureToImage().toPixelMap()[x.toInt(), y.toInt()]
        .toArgb()

    @Test
    fun theThinEdgeRunsWhereTheDeckBordersSomethingAndTheTallWindowHasNone() {
        show()
        val tall: Rect = bounds(TRANSPORT_DECK_TAG)
        assertNotEquals(outline, pixelAt(tall.right, tall.center.y))
        resize(SIDEWAYS_DP)
        openDeck()
        val deck: Rect = bounds(TRANSPORT_DECK_TAG)
        val edge: Int = dev.monochromatic.musicplayer.generated.Theme.outlineVariant.value.toArgb()
        assertEquals("over the list", edge, pixelAt(deck.center.x, deck.top))
        assertEquals("beside the other pane", edge, pixelAt(deck.right - 1f, deck.center.y))
    }

    @Test
    fun aWindowThatGrowsTallWhileTheDeckIsOpenMovesNothing() {
        heightDp = SIDEWAYS_DP
        show()
        openDeck()
        val before: List<Float> = deckPlace()
        rule.mainClock.autoAdvance = false
        heightDp = TALL_DP
        repeat(30) {
            rule.mainClock.advanceTimeByFrame()
            rule.waitForIdle()
            assertEquals(before, deckPlace())
            assertTrue("no button on the way", !roundButtonPlaced())
        }
        assertTrue("the list made room", bounds(TRACK_LIST_TAG).bottom == bounds(SCREEN_TAG).bottom)
        assertTrue(
            "the folder list made room",
            rule.onNodeWithText(folderName(1)).fetchSemanticsNode().boundsInRoot.bottom <=
                bounds(TRANSPORT_DECK_TAG).top,
        )
    }

    @Test
    fun aPressOnTheOtherPaneClosesTheDeckAndActs() {
        heightDp = SIDEWAYS_DP
        show()
        openDeck()
        rule.onNode(rowNamed(titleOf(0)) and hasClickAction()).performClick()
        assertEquals(listOf(libraryIndexOf(0)), played)
        assertClosed()
    }

    @Test
    fun aPressOnTheHeaderClosesTheDeckAndActs() {
        heightDp = SIDEWAYS_DP
        show()
        openDeck()
        rule.onNodeWithContentDescription("Settings").performClick()
        assertEquals(1, settingsPressed)
        assertClosed()
    }

    @Test
    fun onlyTheListUnderTheButtonKeepsRoomForIt() {
        heightDp = SIDEWAYS_DP
        show()
        rule.onNodeWithTag(TRACK_LIST_TAG).performScrollToIndex(MANY - 1)
        rule.onNodeWithTag(TRACK_LIST_TAG).performTouchInput { swipeUp() }
        rule.waitForIdle()
        val last: Rect =
            rule.onNode(rowNamed(titleOf(MANY - 1)) and hasClickAction()).fetchSemanticsNode().boundsInRoot
        assertTrue(
            "the track list keeps its whole height: the last row ends at ${last.bottom}",
            last.bottom > roundButtonBounds().top,
        )
        repeat(8) {
            rule.onNodeWithTag(SCREEN_TAG).performTouchInput {
                down(Offset(200f, SIDEWAYS_DP * 0.75f))
                moveTo(Offset(200f, SIDEWAYS_DP * 0.25f))
                up()
            }
        }
        rule.waitForIdle()
        val folder: Rect = rule.onNodeWithText(folderName(MANY - 1)).fetchSemanticsNode().boundsInRoot
        assertTrue("the last folder ends at ${folder.bottom}", folder.bottom <= roundButtonBounds().top)
        assertTrue("and is in view", folder.height > 0f)
    }

    @Test
    fun theSearchResultsKeepNoRoomForTheButtonBesideThem() {
        /** Room the folder list beside the results would keep. */
        val clearance = 200
        /** Application context whose saved settings the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        /** Controller over a fake engine with a library of invented tracks. */
        val controller = PlayerController(ReportingAudioEngine())
        controller.searchHost = SearchHost()
        controller.openLibrary(
            (0 until MANY).map { index ->
                Track(
                    uri = "content://invented/alpha/$index",
                    displayPath = "Alpha/${titleOf(index)}.mp3",
                )
            },
        )
        try {
            rule.setContent {
                playerTheme {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
            rule.waitForIdle()
            rule.onNodeWithContentDescription(SEARCH_BUTTON_LABEL, useUnmergedTree = true).performClick()
            rule.waitForIdle()
            rule.onNode(hasContentDescription(SEARCH_FIELD_LABEL) and hasSetTextAction())
                .performTextInput("track")
            rule.waitForIdle()
            rule.waitUntil(timeoutMillis = WAIT_LIMIT_MS) {
                rule.onAllNodes(hasContentDescription(titleOf(0), substring = true))
                    .fetchSemanticsNodes().isNotEmpty()
            }
            repeat(20) {
                rule.onRoot().performTouchInput {
                    down(Offset(700f, 700f))
                    moveTo(Offset(700f, 100f))
                    up()
                }
            }
            rule.waitForIdle()
            /** Bounds of the last result row, below where the deck button would keep room. */
            val last: Rect = rule.onNodeWithContentDescription(titleOf(MANY - 1), substring = true)
                .fetchSemanticsNode().boundsInRoot
            assertTrue("the last result ends at ${last.bottom}", last.bottom > rule.onRoot()
                .fetchSemanticsNode().boundsInRoot.bottom - clearance)
        } finally {
            controller.searchHost?.close()
            controller.searchHost = null
        }
    }

    /** Shows the real host with one Undo message, whose clock stands still so the message stays. */
    private fun showHostWithAMessage(): FeedbackHostState {
        val feedback = FeedbackHostState(clockMs = { 0L })
        val controller = PlayerController(ReportingAudioEngine())
        rule.setContent {
            view = LocalView.current
            MaterialTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        rule.runOnIdle {
            feedback.showFeedback(
                trashUndoMessage(
                    TrashRecord(
                        id = "invented-trash",
                        displayName = "Track 03.mp3",
                        route = TrashRoute.SAF_DELETE_WITH_COPY_BACK,
                        trackUri = "content://invented/alpha/3",
                        treeUri = null,
                        parentDocumentId = null,
                        mimeType = "audio/mpeg",
                        copyPath = null,
                        sizeBytes = 0L,
                    ),
                ),
            )
        }
        rule.waitForIdle()
        return feedback
    }

    @Test
    @Config(qualifiers = "w411dp-h240dp-mdpi")
    fun inOneColumnAMessageOverADeckThatTakesTheRestStaysUnderTheStatusBar() {
        showHostWithAMessage()
        insets(bottomBarPx = 0, keyboardPx = 0, statusBarPx = BAR_PX)
        openDeck()
        val message: Rect = bounds(FEEDBACK_MESSAGE_TAG)
        assertTrue("the message starts at ${message.top}", message.top >= BAR_PX)
    }

    @Test
    fun withTwoPanesTheMessageStandsInTheRightHalfWhetherTheDeckIsOpenOrNot() {
        showHostWithAMessage()
        val tall: Rect = bounds(FEEDBACK_MESSAGE_TAG)
        assertTrue("in the right half: $tall", tall.left >= rule.onRoot().fetchSemanticsNode().size.width / 2f)
    }

    @Test
    @Config(qualifiers = "w891dp-h411dp-mdpi")
    fun openingTheDeckLeavesTheMessageWhereItStandsAndDoesNotCoverIt() {
        showHostWithAMessage()
        val closed: Rect = bounds(FEEDBACK_MESSAGE_TAG)
        openDeck()
        val open: Rect = bounds(FEEDBACK_MESSAGE_TAG)
        assertEquals("the same place", closed, open)
        assertTrue("beside the deck, not over it", open.left >= deckOnScreen().right)
        val window: Rect = rule.onRoot().fetchSemanticsNode().boundsInRoot
        assertEquals("at the bottom", window.bottom - FEEDBACK_EDGE_INSET.value, open.bottom, 1f)
    }

    @Test
    @Config(qualifiers = SPLIT_SCREEN)
    fun aPressOnAMessageClosesTheDeckAndTheMessageStands() {
        val feedback: FeedbackHostState = showHostWithAMessage()
        openDeck()
        val message: Rect = bounds(FEEDBACK_MESSAGE_TAG)
        assertTrue("the message stands above the open deck", message.bottom <= deckOnScreen().top)
        rule.onNodeWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
            .performTouchInput { down(Offset(2f, centerY)); up() }
        assertClosed()
        assertEquals("above the button", 1, feedback.queue.visible().size)
    }
}

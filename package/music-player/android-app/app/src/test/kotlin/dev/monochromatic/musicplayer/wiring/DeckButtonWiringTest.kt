//! The round button on the player screen: when it stands for the deck, how it opens and closes, and what it leaves
//! in place (D162).
package dev.monochromatic.musicplayer.wiring

// What:     The Compose test tools: a test screen, a clock that can be stopped, and finders over what a screen
//           reader would see.
// Why:      The button's rules are about placement, input and time, which only a laid-out screen shows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render, screen, fireEvent } from '@testing-library/react';
// ```
import dev.monochromatic.musicplayer.rememberDeckButtonState
import dev.monochromatic.musicplayer.deckBesideSearch
import androidx.compose.foundation.layout.Column
import androidx.compose.ui.test.junit4.StateRestorationTester
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.foundation.focusable
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.size
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.tween
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.unit.Density
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.input.InputModeManager
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.requestFocus
import androidx.compose.ui.test.pressKey
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.DeckButtonState
import dev.monochromatic.musicplayer.DeckFace
import dev.monochromatic.musicplayer.LocalDeckButton
import dev.monochromatic.musicplayer.reportsDeckHeader
import dev.monochromatic.musicplayer.PlayerContentActions
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.closesDeckButton
import dev.monochromatic.musicplayer.core.DeckButtonValues
import dev.monochromatic.musicplayer.core.DeckStatus
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.deckStage
import dev.monochromatic.musicplayer.firstShownCharacter
import dev.monochromatic.musicplayer.playerContent
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** A phone held sideways. */
private const val SIDEWAYS: String = "w891dp-h411dp-mdpi"

/** Half of a split screen on a phone. */
private const val SPLIT: String = "w411dp-h430dp-mdpi"

/** A phone held upright. */
private const val UPRIGHT: String = "w411dp-h891dp-mdpi"

/** Test tag of the box that starts a small animation. */
private const val SMALL_TAG: String = "small-animation"

/** Time of the small animation a test starts, such as a check mark's. */
private const val SMALL_MS: Int = 200

/** Longer than any part of the motion. */
private const val SETTLED_MS: Long = 1_000

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = SPLIT)
class DeckButtonWiringTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    /** Rows the list was asked to play. */
    private val played: MutableList<Int> = mutableListOf()

    /** Heights the screen reported for messages to keep above, in dp. */
    private var occupiedDp: Float = 0f

    /** Where the small animation of one test is to end. */
    private var smallTarget: Float by mutableStateOf(0f)

    /** Height of the window's content in dp, or 0 for the whole screen. */
    private var heightDp: Int by mutableStateOf(0)

    /** Text scale of the screen. */
    private var fontScale: Float = 1f

    /** Holds focus as the host's root does, so keys have somewhere to go. */
    private val focus = FocusRequester()

    /** Input-mode switch of the test window, which a keyboard case turns to keyboard input. */
    private lateinit var inputModes: InputModeManager

    private var state = DeckButtonState(restoredShort = null, restoredOpen = false)

    /** Folder name the test's invented song stands in. */
    private var folder by mutableStateOf("Harbour")

    /** Track title of the test's invented playing song. */
    private var title by mutableStateOf("Night Tide")

    private fun model(title: String = this.title): PlayerContentModel = PlayerContentModel(
        sections = emptyList(),
        currentFolder = folder,
        folderTitle = folder,
        entries = flatPage(60),
        deck = TransportDeckModel(
            title = title,
            subtitle = "1 of 60",
            positionSec = 0.0,
            durationSec = 100.0,
            playing = true,
            mode = PlaybackMode.IN_ORDER,
            shuffleFolderLabel = folder,
            folderLabel = folder,
        ),
        libraryName = "Music",
        folderOpen = true,
    )

    private fun show(direction: LayoutDirection = LayoutDirection.Ltr) {
        rule.setContent {
            MaterialTheme {
                CompositionLocalProvider(
                    LocalLayoutDirection provides direction,
                    LocalDensity provides Density(LocalDensity.current.density, fontScale),
                ) {
                    val size: Modifier = if (heightDp == 0) {
                        Modifier.fillMaxSize()
                    } else {
                        Modifier.fillMaxWidth().height(heightDp.dp)
                    }
                    inputModes = LocalInputModeManager.current
                    LaunchedEffect(Unit) { focus.requestFocus() }
                    Box(modifier = size.closesDeckButton(state).focusRequester(focus).focusable()) {
                        playerContent(
                            model = model(),
                            pickerOpen = false,
                            actions = PlayerContentActions(
                                onToggleFolderPicker = { },
                                onSelectFolder = { },
                                onOpen = { },
                                onSettings = { },
                                onPlay = { index -> played.add(index) },
                                deck = TransportDeckActions({ }, { }, { }, { }, { }),
                            ),
                            onDeckHeight = { height -> occupiedDp = height.value },
                            deckButton = state,
                        )
                    }
                }
            }
        }
        rule.waitForIdle()
    }

    /** Whether the deck is on the screen at all; a composed but unplaced deck is not. */
    private fun deckIsPlaced(): Boolean = rule.onAllNodes(androidx.compose.ui.test.hasTestTag(TRANSPORT_DECK_TAG))
        .fetchSemanticsNodes()
        .any { node -> node.layoutInfo.isPlaced }

    /** Whether the round button stands on screen; the deck's transport buttons share its tag but not its description. */
    private fun buttonIsPlaced(): Boolean = rule.onAllNodes(hasContentDescription("Opens the playback controls"))
        .fetchSemanticsNodes()
        .any { node -> node.layoutInfo.isPlaced }

    private fun bounds(tag: String): Rect = rule.onNodeWithTag(tag).fetchSemanticsNode().boundsInRoot

    /** Bounds of the round button, found by what it says; the deck's transport buttons share its tag. */
    private fun roundButtonBounds(): Rect =
        rule.onNode(hasContentDescription("Opens the playback controls")).fetchSemanticsNode().boundsInRoot

    private fun openDeck() {
        rule.onNode(hasContentDescription("Opens the playback controls")).performClick()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue("the deck opened", deckIsPlaced())
    }

    private fun assertClosed() {
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue("the button is back", buttonIsPlaced())
        assertTrue("the deck is gone", !deckIsPlaced())
    }

    @Test
    fun aSplitScreenShowsTheButtonInPlaceOfTheDeck() {
        show()
        assertTrue(buttonIsPlaced())
        assertTrue(!deckIsPlaced())
    }

    @Test
    @Config(qualifiers = SIDEWAYS)
    fun aPhoneHeldSidewaysShowsTheButtonAtTheEndOfTheList() {
        show()
        assertTrue(buttonIsPlaced())
        assertTrue(!deckIsPlaced())
        assertTrue("in the left pane", roundButtonBounds().right < bounds(TRACK_LIST_TAG).left)
    }

    @Test
    @Config(qualifiers = UPRIGHT)
    fun anUprightPhoneKeepsTheDeck() {
        show()
        assertTrue(deckIsPlaced())
        assertTrue(!buttonIsPlaced())
        assertEquals(bounds(TRANSPORT_DECK_TAG).height, occupiedDp, 1f)
    }

    @Test
    @Config(qualifiers = UPRIGHT)
    fun largeTextMakesAnUprightPhoneShort() {
        fontScale = 2f
        heightDp = 540
        show()
        assertTrue(buttonIsPlaced())
    }

    @Test
    fun theButtonIsOneTargetThatSaysWhatItStandsFor() {
        show()
        val button: Rect = roundButtonBounds()
        assertEquals(DeckButtonValues.DIAMETER_DP.toFloat(), button.width, 1f)
        assertEquals(DeckButtonValues.DIAMETER_DP.toFloat(), button.height, 1f)
        val spoken: String = rule.onNode(hasContentDescription("Opens the playback controls")).fetchSemanticsNode()
            .config[SemanticsProperties.ContentDescription].joinToString()
        assertEquals(
            "Playback controls. Playing: Harbour, Night Tide. Play in order., Opens the playback controls",
            spoken,
        )
    }

    @Test
    fun theButtonGrowsWithLargeTextAndStaysInTheCorner() {
        fontScale = 2f
        show()
        val button: Rect = roundButtonBounds()
        val screen: Rect = rule.onRoot().fetchSemanticsNode().boundsInRoot
        val margin: Float = DeckButtonValues.MARGIN_DP.toFloat()
        assertTrue("the button grows with its letters: ${button.width}", button.width > DeckButtonValues.DIAMETER_DP)
        assertEquals("the disc stays round", button.width, button.height, 1f)
        assertEquals("the end edge stays clear", screen.right - margin, button.right, 1f)
        assertEquals("the foot stays clear", screen.bottom - margin, button.bottom, 1f)
    }

    @Test
    fun aKeyboardFocusShowsTheRoundRingAroundTheButton() {
        show()
        /** Bounds of the round button, whose top edge the ring hugs. */
        val button: Rect = roundButtonBounds()
        /** Pixel just above the top of the disc, where the near ring band stands. */
        fun ringPixel(): Int {
            val pixels = rule.onRoot().captureToImage().toPixelMap()
            return pixels[button.center.x.toInt(), (button.top - 1f).toInt()].toArgb()
        }
        /** Ring pixel before focus, which is the list behind the button in the resting state. */
        val resting: Int = ringPixel()
        rule.runOnUiThread { inputModes.requestInputMode(InputMode.Keyboard) }
        rule.onNode(hasContentDescription("Opens the playback controls")).requestFocus()
        rule.waitForIdle()
        /** Ring pixel while the button holds keyboard focus. */
        val focused: Int = ringPixel()
        assertTrue(
            "the near ring paints primary over the resting pixel: " +
                Integer.toHexString(resting) + " became " + Integer.toHexString(focused),
            focused != resting &&
                (focused shr 16 and 0xFF) < (focused and 0xFF) - 20,
        )
    }

    @Test
    fun nothingIsDrawnBetweenTheQuarters() {
        show()
        val pixels = rule.onNode(hasContentDescription("Opens the playback controls")).captureToImage().toPixelMap()
        // Above the upper quarters and left of the start quarters, on both middle lines and just beside them.
        val middle: Int = pixels.width / 2
        val near: Int = DeckButtonValues.QUARTER_GAP_DP * 2
        assertEquals("upright middle line", pixels[middle - near, near * 2], pixels[middle, near * 2])
        assertEquals("level middle line", pixels[near * 2, middle - near], pixels[near * 2, middle])
    }

    @Test
    fun theQuartersShowTheFirstLettersOfTheFolderAndTitle() {
        show()
        val first: IntArray = buttonPixels()
        rule.runOnIdle {
            folder = "Zebra"
            title = "Quiet Sea"
        }
        rule.waitForIdle()
        assertTrue("the two letters changed", !first.contentEquals(buttonPixels()))
    }

    /** The drawn round button, row by row. */
    private fun buttonPixels(): IntArray {
        val pixels = rule.onNode(hasContentDescription("Opens the playback controls")).captureToImage().toPixelMap()
        return IntArray(pixels.width * pixels.height) { at -> pixels[at % pixels.width, at / pixels.width].hashCode() }
    }

    @Test
    fun theFirstCharacterIsWhatAReaderSeesFirst() {
        assertEquals("0", firstShownCharacter("01 Paper Boats"))
        assertEquals("H", firstShownCharacter("  Harbour"))
        assertEquals("\uD83D\uDC68\u200D\uD83D\uDC69\u200D\uD83D\uDC67", firstShownCharacter(
            "\u200B\uD83D\uDC68\u200D\uD83D\uDC69\u200D\uD83D\uDC67 family",
        ))
        assertEquals("e\u0301", firstShownCharacter("e\u0301tude"))
        assertEquals("", firstShownCharacter(" \uFEFF "))
    }

    @Test
    fun aPressOnTheListClosesTheDeckAndPlaysWhatItHits() {
        show()
        openDeck()
        assertTrue(
            "row 0 stands clear of the deck",
            bounds(TRANSPORT_DECK_TAG).top > rule.onNode(rowNamed(titleOf(0))).fetchSemanticsNode()
                .boundsInRoot.center.y,
        )
        rule.onNode(rowNamed(titleOf(0))).performClick()
        assertEquals(listOf(libraryIndexOf(0)), played)
        assertClosed()
    }

    @Test
    fun aScrollBesideTheDeckClosesItAndMovesTheList() {
        show()
        openDeck()
        rule.onNodeWithTag(TRACK_LIST_TAG).performTouchInput {
            swipeUp(startY = 20f, endY = -200f)
        }
        assertClosed()
        val first = rule.onAllNodes(rowNamed(titleOf(0))).fetchSemanticsNodes()
        assertTrue("the list moved", first.none { node -> node.layoutInfo.isPlaced })
    }

    @Test
    fun aRebuiltScreenKeepsTheDeckAsItStood() {
        val restoration = StateRestorationTester(rule)
        var held: DeckButtonState? = null
        restoration.setContent { held = rememberDeckButtonState() }
        rule.runOnIdle {
            held!!.short = true
            held!!.open = true
        }
        val before: DeckButtonState = held!!
        restoration.emulateSavedInstanceStateRestore()
        rule.runOnIdle {
            assertTrue("a new holder was made", held !== before)
            assertTrue("it remembers the short window", held!!.restoredShort == true && held!!.short)
            assertTrue("it remembers the open deck", held!!.open)
        }
    }

    @Test
    fun theSearchPageShowsTheButtonOnlyWhereItHasADeck() {
        var hasDeck: Boolean by mutableStateOf(true)
        rule.setContent {
            MaterialTheme {
                deckBesideSearch(
                    hasDeck = hasDeck,
                    state = state,
                    model = model().deck,
                    actions = TransportDeckActions({ }, { }, { }, { }, { }),
                    failed = false,
                    creaseWidthPx = null,
                ) { slot ->
                    Column(modifier = Modifier.fillMaxSize()) {
                        Box(modifier = Modifier.reportsDeckHeader().fillMaxWidth().height(64.dp))
                        Box(modifier = Modifier.weight(1f))
                        slot()
                    }
                }
            }
        }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue("the search page of a short window shows the button", buttonIsPlaced())
        rule.runOnIdle { hasDeck = false }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue("a page without a deck shows no button", !buttonIsPlaced() && !deckIsPlaced())
    }

    @Test
    fun aPressOnTheDeckLeavesItOpenAndReachesNoRowUnderIt() {
        show()
        openDeck()
        rule.onNodeWithTag(TRANSPORT_DECK_TAG).performTouchInput { down(Offset(4f, 4f)); up() }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue(deckIsPlaced())
        assertEquals("the rows under the deck were not pressed", emptyList<Int>(), played)
    }

    @Test
    fun backClosesTheDeck() {
        show()
        openDeck()
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        assertClosed()
    }

    @OptIn(ExperimentalTestApi::class)
    @Test
    fun escapeClosesTheDeck() {
        show()
        openDeck()
        rule.onRoot().performKeyInput { pressKey(Key.Escape) }
        assertClosed()
    }

    @Test
    fun theListBesideTheOpenDeckIsNotDarkened() {
        show()
        val list: Rect = bounds(TRACK_LIST_TAG)
        fun strip(): IntArray {
            val pixels = rule.onRoot().captureToImage().toPixelMap()
            return IntArray(100) { step -> pixels[step * 4, list.top.toInt() + 4].hashCode() }
        }
        val closed: IntArray = strip()
        openDeck()
        assertTrue("the strip is above the deck", bounds(TRANSPORT_DECK_TAG).top > list.top + 8f)
        assertArrayEquals(closed, strip())
    }

    @Test
    fun theLastRowScrollsFreeOfTheButton() {
        show()
        rule.onNodeWithTag(TRACK_LIST_TAG).performScrollToIndex(59)
        rule.onNodeWithTag(TRACK_LIST_TAG).performTouchInput { swipeUp() }
        rule.waitForIdle()
        val last: Rect = rule.onNode(rowNamed(titleOf(59))).fetchSemanticsNode().boundsInRoot
        assertTrue("last row ends at ${last.bottom}", last.bottom <= roundButtonBounds().top)
    }

    @Test
    fun messagesKeepAboveTheButtonAndTheOpenDeck() {
        show()
        val screen: Float = bounds(TRACK_LIST_TAG).bottom
        assertEquals(screen - roundButtonBounds().top, occupiedDp, 1f)
        openDeck()
        assertEquals(screen - bounds(TRANSPORT_DECK_TAG).top, occupiedDp, 1f)
    }

    @Test
    fun aRightToLeftScreenPutsTheButtonOnTheLeft() {
        show(direction = LayoutDirection.Rtl)
        assertEquals(DeckButtonValues.MARGIN_DP.toFloat(), roundButtonBounds().left, 1f)
    }

    @Test
    @Config(qualifiers = UPRIGHT)
    fun shrinkingTheWindowTravelsToTheButtonAndGrowingTravelsBack() {
        heightDp = 891
        show()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.mainClock.autoAdvance = false
        heightDp = 430
        rule.mainClock.advanceTimeBy(96)
        assertTrue("the deck is on its way", deckIsPlaced())
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue(buttonIsPlaced() && !deckIsPlaced())
        heightDp = 891
        rule.mainClock.advanceTimeBy(96)
        assertTrue("the button is on its way", buttonIsPlaced())
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue(deckIsPlaced() && !buttonIsPlaced())
    }

    @Test
    @Config(qualifiers = UPRIGHT)
    fun theSameHeightAtNormalTextKeepsTheDeck() {
        heightDp = 540
        show()
        assertTrue(deckIsPlaced())
    }

    @Test
    fun aWindowRebuiltShorterStillTravelsFromTheDeck() {
        // Split screen builds the activity anew; what the old one saved says where the motion starts.
        state = DeckButtonState(restoredShort = false, restoredOpen = false)
        rule.mainClock.autoAdvance = false
        show()
        rule.mainClock.advanceTimeBy(96)
        assertTrue("the deck is on its way", deckIsPlaced())
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        assertTrue(buttonIsPlaced() && !deckIsPlaced())
    }

    /** Sets one of the system's motion scales and tells who watches it, as the settings app does. */
    private fun scale(name: String, value: Float) {
        rule.runOnUiThread {
            val resolver = rule.activity.contentResolver
            Settings.Global.putFloat(resolver, name, value)
            resolver.notifyChange(Settings.Global.getUriFor(name), null)
        }
    }

    /** Presses the button and expects the deck in the next frames, with no button left on the way. */
    private fun assertOpensAtOnce() {
        rule.mainClock.autoAdvance = false
        rule.onNode(hasContentDescription("Opens the playback controls")).performClick()
        rule.mainClock.advanceTimeByFrame()
        rule.mainClock.advanceTimeByFrame()
        assertTrue("open at once", deckIsPlaced() && !buttonIsPlaced())
    }

    /** Shows the screen with one scale at zero from the start. */
    private fun showWithout(name: String) {
        Settings.Global.putFloat(rule.activity.contentResolver, name, 0f)
        show()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
    }

    @Test
    fun noWindowAnimationsMakeNoTravel() {
        showWithout(Settings.Global.WINDOW_ANIMATION_SCALE)
        assertOpensAtOnce()
    }

    @Test
    fun noTransitionAnimationsMakeNoTravel() {
        showWithout(Settings.Global.TRANSITION_ANIMATION_SCALE)
        assertOpensAtOnce()
    }

    @Test
    fun noAnimatorAnimationsMakeNoTravel() {
        showWithout(Settings.Global.ANIMATOR_DURATION_SCALE)
        assertOpensAtOnce()
    }

    @Test
    fun aScaleTurnedOffWhileTheScreenShowsIsFollowed() {
        show()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        scale(Settings.Global.TRANSITION_ANIMATION_SCALE, 0f)
        rule.waitForIdle()
        assertOpensAtOnce()
    }

    @Test
    fun aSmallAnimationStillTakesItsTimeWithoutTransitionAnimations() {
        Settings.Global.putFloat(rule.activity.contentResolver, Settings.Global.TRANSITION_ANIMATION_SCALE, 0f)
        /** Every value the small animation was drawn with. */
        val drawn: MutableList<Float> = mutableListOf()
        rule.setContent {
            MaterialTheme {
                // As a change of color or a check mark is one, beside the button that changes places at once.
                val small: Float = animateFloatAsState(smallTarget, tween(SMALL_MS, easing = LinearEasing)).value
                SideEffect { drawn.add(small) }
                Box(modifier = Modifier.fillMaxSize()) {
                    playerContent(
                        model = model(),
                        pickerOpen = false,
                        actions = PlayerContentActions(
                            onToggleFolderPicker = { },
                            onSelectFolder = { },
                            onOpen = { },
                            onSettings = { },
                            onPlay = { },
                            deck = TransportDeckActions({ }, { }, { }, { }, { }),
                        ),
                        deckButton = state,
                    )
                    // Started by a press, as a check mark's is.
                    Box(modifier = Modifier.testTag(SMALL_TAG).size(48.dp).clickable { smallTarget = 1f })
                }
            }
        }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.mainClock.autoAdvance = false
        rule.onNodeWithTag(SMALL_TAG).performClick()
        repeat(SETTLED_MS.toInt() / 16) { rule.mainClock.advanceTimeByFrame() }
        assertTrue("it passed through values between: $drawn", drawn.any { value -> value > 0f && value < 1f })
        assertEquals(1f, drawn.last(), 0f)
    }

    @Test
    fun theMotionNeitherComposesNorMeasuresTheDeckInEveryFrame() {
        var composed = 0
        var measured = 0
        rule.setContent {
            MaterialTheme {
              CompositionLocalProvider(LocalDeckButton provides state) {
                deckStage(
                    state = state,
                    dockShare = 1f,
                    between = 0.dp,
                    face = DeckFace("Harbour", "Night Tide", DeckStatus.PLAYING, PlaybackMode.IN_ORDER),
                    modeText = "In order",
                    onOccupied = { },
                    deck = {
                        SideEffect { composed++ }
                        Box(
                            modifier = Modifier.testTag(TRANSPORT_DECK_TAG).layout { measurable, constraints ->
                                measured++
                                val placed = measurable.measure(constraints)
                                layout(constraints.maxWidth, 300) { placed.place(0, 0) }
                            },
                        )
                    },
                ) { slot ->
                    androidx.compose.foundation.layout.Column(modifier = Modifier.fillMaxSize()) {
                        Box(modifier = Modifier.fillMaxWidth().height(100.dp).reportsDeckHeader())
                        slot()
                    }
                }
              }
            }
        }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.mainClock.autoAdvance = false
        rule.onNode(hasContentDescription("Opens the playback controls")).performClick()
        rule.waitForIdle()
        rule.mainClock.advanceTimeByFrame()
        rule.mainClock.advanceTimeByFrame()
        val composedAtStart: Int = composed
        val measuredAtStart: Int = measured
        repeat(20) { rule.mainClock.advanceTimeByFrame() }
        assertEquals(composedAtStart, composed)
        assertEquals(measuredAtStart, measured)
        assertTrue(deckIsPlaced())
    }
}

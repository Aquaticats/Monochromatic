//! The round button on the generated window's player screen: what it says, how it grows, and what it leaves in place.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToIndex
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.swipeUp
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.firstShownCharacter
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** A phone held sideways. */
private const val SIDEWAYS: String = "w891dp-h411dp-mdpi"

/** Half of a split screen on a phone. */
private const val SPLIT: String = "w411dp-h430dp-mdpi"

/** A phone held upright. */
private const val UPRIGHT: String = "w411dp-h891dp-mdpi"

/** An upright phone whose 540 dp height still keeps the full panel. */
private const val UPRIGHT_540: String = "w411dp-h540dp-mdpi"

/** Longer than any part of the motion. */
private const val SETTLED_MS: Long = 1_000

/** Room the round button keeps from the deck place's edges (D162). */
private val ROUND_BUTTON_MARGIN: Dp = 16.dp

/** Edge length of the round button at ordinary text (D162, D227). */
private val ROUND_BUTTON_SIZE: Dp = 56.dp

/** Room between a quarter's square and the disc's middle lines (D162). */
private val QUARTER_GAP: Dp = 2.dp

/** The shown controller and its fake engine. */
private data class Shown(val controller: PlayerController, val engine: ReportingAudioEngine)

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = SPLIT)
class DeckButtonWiringTest {
    @get:Rule
    val rule = createComposeRule()

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        /** Application context whose saved template the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
        RuntimeEnvironment.setFontScale(1f)
    }

    /** The invented tracks: one in Harbour playing, and one elsewhere keeping Harbour as its folder page. */
    private fun harbourTracks(count: Int = 1): List<Track> =
        (0 until count).map { track ->
            Track(
                uri = "content://invented/deck-button/harbour/$track",
                displayPath = "Harbour/" + if (track == 0) "Night Tide.mp3" else "${titleOf(track)}.mp3",
            )
        } + Track(uri = "content://invented/deck-button/elsewhere", displayPath = "Elsewhere/Other.mp3")

    /** Shows the real host over [tracks] in [direction], playing the first song. */
    private fun show(
        tracks: List<Track> = harbourTracks(),
        direction: LayoutDirection = LayoutDirection.Ltr,
        largeText: Boolean = false,
    ): Shown {
        /** Engine double that reports playing at once. */
        val engine = ReportingAudioEngine()
        /** Controller over that engine. */
        val controller = PlayerController(engine)
        controller.openLibrary(tracks)
        controller.playIndex(0)
        engine.durationSecValue = 100.0
        engine.positionSecValue = 0.0
        rule.setContent {
            playerTheme {
                CompositionLocalProvider(
                    LocalLayoutDirection provides direction,
                    LocalDensity provides Density(LocalDensity.current.density, if (largeText) 2f else 1f),
                ) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        return Shown(controller = controller, engine = engine)
    }

    /** Whether the round button stands on screen. */
    private fun buttonIsPlaced(): Boolean = rule
        .onAllNodes(hasContentDescription("Opens the playback controls"), useUnmergedTree = true)
        .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }

    /** Whether the panel's play-order controls stand on screen. */
    private fun deckControlsArePlaced(): Boolean = rule
        .onAllNodes(hasContentDescription("Repeat track"), useUnmergedTree = true)
        .fetchSemanticsNodes().any { node -> node.layoutInfo.isPlaced }

    /** The one placed round button. */
    private fun button(): SemanticsNodeInteraction {
        val all = rule.onAllNodes(hasContentDescription("Opens the playback controls"), useUnmergedTree = true)
        val nodes = all.fetchSemanticsNodes()
        val index = nodes.indexOfFirst { node -> node.layoutInfo.isPlaced }
        assertTrue("the round button is placed", index >= 0)
        return all[index]
    }

    /** Opens the deck from the round button and waits out the travel. */
    private fun openDeck() {
        button().performClick()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        assertTrue("the deck opened", deckControlsArePlaced())
    }

    /** Waits out any closing travel and checks the button is back and the deck is gone. */
    private fun assertClosed() {
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        assertTrue("the button is back", buttonIsPlaced())
        assertTrue("the deck is gone", !deckControlsArePlaced())
    }

    /** The drawn round button, row by row, as colours. */
    private fun buttonPixels(): IntArray {
        val pixels = button().captureToImage().toPixelMap()
        return IntArray(pixels.width * pixels.height) { at -> pixels[at % pixels.width, at / pixels.width].toArgb() }
    }

    @Test
    fun aSplitScreenShowsTheButtonInPlaceOfTheDeck() {
        show()
        assertTrue(buttonIsPlaced())
        assertTrue(!deckControlsArePlaced())
    }

    @Test
    @Config(qualifiers = UPRIGHT)
    fun anUprightPhoneKeepsTheDeck() {
        show()
        assertTrue(deckControlsArePlaced())
        assertTrue(!buttonIsPlaced())
    }

    @Test
    @Config(qualifiers = UPRIGHT_540)
    fun theSameHeightAtNormalTextKeepsTheDeck() {
        show()
        assertTrue(deckControlsArePlaced())
        assertTrue(!buttonIsPlaced())
    }

    @Test
    fun theButtonIsOneTargetThatSaysWhatItStandsFor() {
        show()
        val bounds = button().getUnclippedBoundsInRoot()
        assertEquals(ROUND_BUTTON_SIZE.value, (bounds.right - bounds.left).value, 1f)
        assertEquals(ROUND_BUTTON_SIZE.value, (bounds.bottom - bounds.top).value, 1f)
        val spoken: String = button().fetchSemanticsNode()
            .config[SemanticsProperties.ContentDescription].joinToString()
        assertEquals(
            "Playback controls. Playing: Harbour, Night Tide. Play in order., Opens the playback controls",
            spoken,
        )
    }

    @Test
    fun theButtonGrowsWithLargeTextAndStaysInTheCorner() {
        show(largeText = true)
        val bounds = button().getUnclippedBoundsInRoot()
        val screen = rule.onRoot().getUnclippedBoundsInRoot()
        assertTrue("the button grows with its letters: ${bounds.right - bounds.left}", bounds.right - bounds.left > ROUND_BUTTON_SIZE)
        assertEquals("the disc stays round", (bounds.right - bounds.left).value, (bounds.bottom - bounds.top).value, 1f)
        assertEquals("the end edge stays clear", (screen.right - ROUND_BUTTON_MARGIN).value, bounds.right.value, 1f)
        assertEquals("the foot stays clear", (screen.bottom - ROUND_BUTTON_MARGIN).value, bounds.bottom.value, 1f)
    }

    @Test
    fun nothingIsDrawnBetweenTheQuarters() {
        show()
        val pixels = button().captureToImage().toPixelMap()
        val middle: Int = pixels.width / 2
        val near: Int = with(rule.density) { (QUARTER_GAP * 2).roundToPx() }
        assertEquals("upright middle line", pixels[middle - near, near * 2], pixels[middle, near * 2])
        assertEquals("level middle line", pixels[near * 2, middle - near], pixels[near * 2, middle])
    }

    @Test
    fun theQuartersShowTheFirstLettersOfTheFolderAndTitle() {
        val shown = show()
        val first: IntArray = buttonPixels()
        rule.runOnIdle {
            shown.controller.openLibrary(
                listOf(
                    Track(uri = "content://invented/deck-button/zebra", displayPath = "Zebra/Quiet Sea.mp3"),
                    Track(uri = "content://invented/deck-button/elsewhere", displayPath = "Elsewhere/Other.mp3"),
                ),
            )
            shown.controller.playIndex(0)
        }
        rule.waitForIdle()
        assertTrue("the two letters changed", !first.contentEquals(buttonPixels()))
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
    fun aScrollBesideTheDeckClosesItAndMovesTheList() {
        show(tracks = harbourTracks(count = 60))
        openDeck()
        rule.onNodeWithTag(TRACK_LIST_TAG).performTouchInput {
            swipeUp(startY = 20f, endY = -200f)
        }
        assertClosed()
        val first = rule.onAllNodes(rowNamed(titleOf(0)), useUnmergedTree = true).fetchSemanticsNodes()
        assertTrue("the list moved", first.none { node -> node.layoutInfo.isPlaced })
    }

    @Test
    fun aPressOnTheDeckLeavesItOpenAndReachesNoRowUnderIt() {
        val shown = show(tracks = harbourTracks(count = 60))
        openDeck()
        val panels = rule.onAllNodes(hasOneTagOf(DECK_TAGS), useUnmergedTree = true).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced && node.boundsInRoot.width > 0f && node.boundsInRoot.height > 0f }
        assertTrue("the open panel is placed", panels.isNotEmpty())
        val deck = panels.first().boundsInRoot
        rule.onRoot().performTouchInput {
            down(Offset(deck.left + 4f, deck.top + 4f)); up()
        }
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        assertTrue("the deck stays open", deckControlsArePlaced())
        assertEquals("the rows under the deck were not pressed", 1, shown.engine.loads.size)
    }

    @Test
    fun theListBesideTheOpenDeckIsNotDarkened() {
        show(tracks = harbourTracks(count = 60))
        val list = rule.onNodeWithTag(TRACK_LIST_TAG).fetchSemanticsNode().boundsInRoot
        fun strip(): IntArray {
            val pixels = rule.onRoot().captureToImage().toPixelMap()
            return IntArray(100) { step -> pixels[step * 4, (list.top + 4f).toInt()].toArgb() }
        }
        val closed: IntArray = strip()
        openDeck()
        val panels = rule.onAllNodes(hasOneTagOf(DECK_TAGS), useUnmergedTree = true).fetchSemanticsNodes()
            .filter { node -> node.layoutInfo.isPlaced && node.boundsInRoot.height > 0f }
        assertTrue("the panel is above the strip", panels.any { node -> node.boundsInRoot.top > list.top + 8f })
        assertTrue("the strip is unchanged", closed.contentEquals(strip()))
    }

    @Test
    fun theLastRowScrollsFreeOfTheButton() {
        show(tracks = harbourTracks(count = 60))
        rule.onNodeWithTag(TRACK_LIST_TAG).performScrollToIndex(59)
        rule.onNodeWithTag(TRACK_LIST_TAG).performTouchInput { swipeUp() }
        rule.waitForIdle()
        val lastRows = rule.onAllNodes(rowNamed(titleOf(59)), useUnmergedTree = true).fetchSemanticsNodes()
        val last = requireNotNull(lastRows.firstOrNull { node -> node.layoutInfo.isPlaced })
        assertTrue(
            "last row ends at ${last.boundsInRoot.bottom}, above the button at ${button().fetchSemanticsNode().boundsInRoot.top}",
            last.boundsInRoot.bottom <= button().fetchSemanticsNode().boundsInRoot.top,
        )
    }

    @Test
    fun aRightToLeftScreenPutsTheButtonOnTheLeft() {
        show(direction = LayoutDirection.Rtl)
        val bounds = button().getUnclippedBoundsInRoot()
        assertEquals("the button stands at the start edge", ROUND_BUTTON_MARGIN.value, bounds.left.value, 1f)
    }
}

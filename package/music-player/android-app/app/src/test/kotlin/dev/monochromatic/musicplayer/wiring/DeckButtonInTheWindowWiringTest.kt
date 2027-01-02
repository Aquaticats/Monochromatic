//! The round button and its opened deck through the real player host, in a short window, whichever frame draws the
//! player: the generated whole window when the switch is on, the hand-written pages when it is off (D162, D213).
//!
//! These cases speak only what a listener meets: the one round button that says what plays, the opened deck's own
//! controls placed over the list, and Back, Escape and a press on the list each closing the deck while the press
//! still does what it always does. No case names a test tag of either frame, so the same cases run both ways.

package dev.monochromatic.musicplayer.wiring

import androidx.activity.ComponentActivity
import androidx.compose.ui.input.key.Key
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performKeyInput
import androidx.compose.ui.test.pressKey
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Half of a split screen on a phone, where the deck would leave fewer than two track rows in view. */
private const val SPLIT_SCREEN: String = "w411dp-h430dp-mdpi"

/** Longer than any part of the button's travel. */
private const val SETTLED_MS: Long = 1_000

/** How many invented tracks the library in these cases holds. */
private const val TRACK_COUNT: Int = 10

/** Spoken name prefix of the round button, the one target that stands for the deck (D162). */
private const val ROUND_BUTTON_NAME: String = "Playback controls"

/** Spoken name of the first play order, drawn only while the deck stands open or docked. */
private const val FIRST_PLAY_ORDER: String = "Repeat track"

/** Position in the opened library of the song beside the deck this case presses, one other than the playing song. */
private const val PRESSED_TRACK: Int = 1

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = SPLIT_SCREEN)
class DeckButtonInTheWindowWiringTest {
    @get:Rule
    val rule = createAndroidComposeRule<ComponentActivity>()

    /** Controller over a fake engine that reports playing at once. */
    private val controller = PlayerController(ReportingAudioEngine())

    /**
     * Shows the real host over an invented library with the first song playing and auto-play on select on, and waits
     * for its first frames.
     */
    private fun showHost() {
        // Selecting another row starts it at once, so the press beside the deck shows the pressed song playing.
        SessionStore.saveAutoPlayOnSelect(ApplicationProvider.getApplicationContext(), enabled = true)
        controller.openLibrary(
            (0 until TRACK_COUNT).map { track ->
                Track(uri = "content://invented/alpha/deck-button-window/$track", displayPath = "Alpha/${titleOf(track)}.mp3")
            },
        )
        controller.playIndex(0)
        rule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        rule.waitForIdle()
    }

    /** The one placed node speaking [words], whichever frame drew it. */
    private fun placedSpeaking(words: String): SemanticsNodeInteraction {
        val all = rule.onAllNodes(hasContentDescription(words, substring = true), useUnmergedTree = true)
        val nodes = all.fetchSemanticsNodes()
        val index = nodes.indexOfFirst { node -> node.layoutInfo.isPlaced }
        assertTrue("a placed node says $words", index >= 0)
        return all[index]
    }

    /** Whether the round button stands on screen. */
    private fun buttonIsPlaced(): Boolean = rule
        .onAllNodes(hasContentDescription(ROUND_BUTTON_NAME, substring = true), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .any { node -> node.layoutInfo.isPlaced }

    /** Whether the opened deck's controls stand on screen. */
    private fun deckIsOpen(): Boolean = rule
        .onAllNodesWithContentDescription(FIRST_PLAY_ORDER, useUnmergedTree = true)
        .fetchSemanticsNodes()
        .any { node -> node.layoutInfo.isPlaced }

    /** Opens the deck from the round button and waits out the travel. */
    private fun openDeck() {
        placedSpeaking(ROUND_BUTTON_NAME).performClick()
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        assertTrue("the deck opened", deckIsOpen())
    }

    /** Waits out any closing travel and checks the button is back and the deck is gone. */
    private fun assertClosed() {
        rule.mainClock.advanceTimeBy(SETTLED_MS)
        rule.waitForIdle()
        assertTrue("the button is back", buttonIsPlaced())
        assertTrue("the deck is gone", !deckIsOpen())
    }

    /** Android's Back closes the opened deck and leaves the player. */
    @Test(timeout = CASE_LIMIT_MS)
    fun backClosesTheOpenedDeck() {
        showHost()
        assertTrue("the button stands for the deck in a short window", buttonIsPlaced() && !deckIsOpen())
        openDeck()
        rule.runOnUiThread { rule.activity.onBackPressedDispatcher.onBackPressed() }
        assertClosed()
    }

    /** Escape closes the opened deck. */
    @OptIn(ExperimentalTestApi::class)
    @Test(timeout = CASE_LIMIT_MS)
    fun escapeClosesTheOpenedDeck() {
        showHost()
        openDeck()
        rule.onRoot().performKeyInput { pressKey(Key.Escape) }
        assertClosed()
    }

    /** A press on the list closes the deck and still plays the song it hits. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aPressOnTheListClosesTheDeckAndPlaysWhatItHits() {
        showHost()
        openDeck()
        // A song row speaks its title as its one name, as text or inside its description, in both frames.
        val rows = rule.onAllNodes(
            hasText(titleOf(PRESSED_TRACK)) or hasContentDescription(titleOf(PRESSED_TRACK), substring = true),
            useUnmergedTree = true,
        )
        val nodes = rows.fetchSemanticsNodes()
        val index = nodes.indexOfFirst { node -> node.layoutInfo.isPlaced }
        assertTrue("the pressed row is placed", index >= 0)
        rows[index].performClick()
        assertClosed()
        assertEquals("the tapped song is chosen", PRESSED_TRACK, controller.uiState.currentIndex)
        assertTrue("the tapped song plays", controller.uiState.playing)
    }

    /** The opened deck's own play button pauses, as the docked deck's does. */
    @Test(timeout = CASE_LIMIT_MS)
    fun pressingPlayInTheOpenedDeckPauses() {
        showHost()
        openDeck()
        assertEquals("the song is playing before the press", true, controller.uiState.playing)
        placedSpeaking("Pause").performClick()
        rule.waitForIdle()
        assertEquals("the opened deck paused it", false, controller.uiState.playing)
        assertTrue("the deck stays open", deckIsOpen())
    }
}

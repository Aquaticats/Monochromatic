// The play-order buttons stand in their final rows from the first frame the window draws: no frame shows them in a
// row too narrow for them before they move into more rows.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.unit.toSize
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.performClick
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** An unfolded window, which a half folded phone also has. */
private const val UNFOLDED_WINDOW: String = "w852dp-h883dp-xhdpi"

/** A phone held sideways. */
private const val SIDEWAYS_WINDOW: String = "w891dp-h411dp-xhdpi"

/** A small phone's window. */
private const val SMALL_WINDOW: String = "w360dp-h640dp-xhdpi"

/** The text scale Android's largest setting gives. */
private const val LARGEST_TEXT: Float = 2f

/** Most frames between the press on the round button and the first frame that shows its card. */
private const val CARD_FRAMES: Int = 6

/** The number of play-order buttons, one for each mode. */
private val MODE_COUNT: Int = PlaybackMode.entries.size

/** Matches the play-order buttons, which are the player's only radio buttons. */
private val PLAY_ORDER_BUTTON: SemanticsMatcher =
    SemanticsMatcher.expectValue(SemanticsProperties.Role, Role.RadioButton)

/** Matches the round button by the description it gives a listener, never the deck's transport buttons. */
private val ROUND_BUTTON: SemanticsMatcher = hasContentDescription("Opens the playback controls")

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class ModeControlFirstFrameWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val controller = PlayerController(ReportingAudioEngine())

    /** The spoken name and bounds of every drawn play-order button, in the order of the names. */
    private fun buttons(): List<Pair<String, Rect>> = composeTestRule
        .onAllNodes(PLAY_ORDER_BUTTON)
        .fetchSemanticsNodes()
        .filter { node -> node.layoutInfo.isPlaced && node.config.contains(SemanticsProperties.ContentDescription) }
        .map { node -> spokenName(node) to Rect(offset = node.positionInRoot, size = node.size.toSize()) }
        .sortedBy { (name, _) -> name }

    private fun spokenName(node: SemanticsNode): String =
        node.config[SemanticsProperties.ContentDescription].joinToString()

    /**
     * Draws the player for a library that is already there, takes the first frame, lets every later frame run, and
     * holds the two against each other.
     */
    private fun assertFirstFrameIsFinal() {
        // The clock stands still, so the window shows what its first composition and measurement gave.
        composeTestRule.mainClock.autoAdvance = false
        controller.openLibrary(
            (1..3).map { number -> Track(uri = "content://media/$number", displayPath = "Alpha/Track $number.mp3") },
        )
        composeTestRule.setContent {
            playerTheme {
                playerHost(
                    controller = controller,
                    feedback = FeedbackHostState(),
                    onChooseFolder = { },
                    firstRunMessage = null,
                    libraryName = libraryDisplayName(null),
                    folderOpen = false,
                )
            }
        }
        // A short window has no deck under the list (D162): its mode control is in the card the button opens. The
        // round button is the one that opens the playback controls; the deck's own transport buttons share its tag.
        val button = composeTestRule.onAllNodes(ROUND_BUTTON).fetchSemanticsNodes()
        if (button.any { node -> node.layoutInfo.isPlaced }) {
            assertFirstFrameOfTheCardIsFinal()
            return
        }
        val first: List<Pair<String, Rect>> = buttons()
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        val settled: List<Pair<String, Rect>> = buttons()
        assertEquals("play-order buttons drawn", MODE_COUNT, settled.size)
        assertEquals(
            "rows in the first frame",
            settled.map { (_, bounds) -> bounds.top }.distinct().size,
            first.map { (_, bounds) -> bounds.top }.distinct().size,
        )
        assertEquals("buttons in the first frame", settled, first)
    }

    /**
     * The card travels while it opens, so the buttons are compared with each other: their places relative to the
     * first one, in the first frame the card shows and after it arrived.
     */
    private fun assertFirstFrameOfTheCardIsFinal() {
        fun relative(): List<Pair<String, Rect>> {
            val found: List<Pair<String, Rect>> = buttons()
            val origin = found.first().second.topLeft
            return found.map { (name, bounds) -> name to bounds.translate(-origin) }
        }
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        composeTestRule.mainClock.autoAdvance = false
        composeTestRule.onNode(ROUND_BUTTON).performClick()
        // The card comes into the tree a few frames after the press; the first frame that has its buttons is the one meant.
        var framesWaited = 0
        while (buttons().isEmpty() && framesWaited < CARD_FRAMES) {
            composeTestRule.mainClock.advanceTimeByFrame()
            framesWaited += 1
        }
        val first: List<Pair<String, Rect>> = relative()
        composeTestRule.mainClock.autoAdvance = true
        composeTestRule.waitForIdle()
        assertEquals("play-order buttons drawn", MODE_COUNT, first.size)
        assertEquals("buttons in the first frame of the card", relative(), first)
    }

    private fun atLargestText() {
        RuntimeEnvironment.setFontScale(LARGEST_TEXT)
        assertFirstFrameIsFinal()
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun onTheCover() = assertFirstFrameIsFinal()

    @Test(timeout = CASE_LIMIT_MS)
    fun onTheCoverAtLargestText() = atLargestText()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SMALL_WINDOW)
    fun onASmallCover() = assertFirstFrameIsFinal()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SMALL_WINDOW)
    fun onASmallCoverAtLargestText() = atLargestText()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED_WINDOW)
    fun unfolded() = assertFirstFrameIsFinal()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = UNFOLDED_WINDOW)
    fun unfoldedAtLargestText() = atLargestText()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SIDEWAYS_WINDOW)
    fun sideways() = assertFirstFrameIsFinal()

    @Test(timeout = CASE_LIMIT_MS)
    @Config(qualifiers = SIDEWAYS_WINDOW)
    fun sidewaysAtLargestText() = atLargestText()
}

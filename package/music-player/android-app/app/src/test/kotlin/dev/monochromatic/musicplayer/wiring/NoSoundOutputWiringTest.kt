package dev.monochromatic.musicplayer.wiring

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.unit.DpRect
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.TransportDeckActions
import dev.monochromatic.musicplayer.TransportDeckModel
import dev.monochromatic.musicplayer.core.NO_SOUND_OUTPUT_TEXT
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.transportDeck
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** D150: a missing output is said under the title, and the deck keeps its height. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class NoSoundOutputWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** The words appear beside the track's place while the output is missing, and only then, moving nothing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLineUnderTheTitleSaysTheOutputIsMissing() {
        /** Whether the output is missing, which the case changes. */
        var missing: Boolean by mutableStateOf(false)
        composeTestRule.setContent {
            playerTheme {
                transportDeck(
                    model = TransportDeckModel(
                        title = "Track 01",
                        subtitle = "1 of 3",
                        positionSec = 1.0,
                        durationSec = 10.0,
                        playing = false,
                        mode = PlaybackMode.IN_ORDER,
                        shuffleFolderLabel = "Alpha",
                        folderLabel = "Alpha",
                        outputMissing = missing,
                    ),
                    actions = TransportDeckActions(
                        onPrevious = { },
                        onTogglePlay = { },
                        onNext = { },
                        onSeek = { },
                        onSelectMode = { },
                        onRevealFolder = { },
                        onRevealPlaying = { },
                    ),
                )
            }
        }
        composeTestRule.onNodeWithText(NO_SOUND_OUTPUT_TEXT).assertDoesNotExist()
        /** Bounds of the deck with an output. */
        val before: DpRect = composeTestRule.onNodeWithTag(TRANSPORT_DECK_TAG).getUnclippedBoundsInRoot()
        missing = true
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText(NO_SOUND_OUTPUT_TEXT).assertExists()
        composeTestRule.onNodeWithTag("place-text").assertExists()
        assertEquals(before, composeTestRule.onNodeWithTag(TRANSPORT_DECK_TAG).getUnclippedBoundsInRoot())
    }
}

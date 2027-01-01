// With Shuffle the folder on, the next song comes from the folder on screen even after the listener opened another
// folder while the queued pick was already drawn ahead.
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.folderTriggerContentDescription
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The folder shown decides which folder a shuffle pick comes from after the listener switches folders. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class ShuffleFolderNextWiringTest {
    /** Compose test rule that hosts the screen. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Records every load the controller asks for. */
    private val engine = ReportingAudioEngine()

    /** The controller the screen draws and drives. */
    private val controller = PlayerController(engine)

    /** A row tap only selects, and no sweep is reported. */
    @Before
    fun resetProcessState() {
        /** The application whose settings are kept. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** Connects a load to the folder its invented display path names. */
    private fun folderOf(uri: String?): String? = uri?.let { address ->
        when {
            address.contains("/alpha/") -> "Alpha"
            address.contains("/beta/") -> "Beta"
            else -> null
        }
    }

    /** Switches to Shuffle the folder, plays a song of Alpha and shows the screen. */
    private fun showPlayerInShuffleOfAlpha() {
        controller.openLibrary(
            listOf(
                Track(uri = "content://invented/alpha/first", displayPath = "Alpha/First.mp3"),
                Track(uri = "content://invented/alpha/second", displayPath = "Alpha/Second.mp3"),
                Track(uri = "content://invented/beta/first", displayPath = "Beta/First.mp3"),
                Track(uri = "content://invented/beta/second", displayPath = "Beta/Second.mp3"),
            ),
        )
        controller.setPlaybackMode(PlaybackMode.SHUFFLE_PAGE)
        controller.playIndex(0)
        composeTestRule.setContent {
            MaterialTheme {
                playerHost(controller = controller, feedback = FeedbackHostState(), onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
    }

    /** Clicks the folder trigger, chooses Beta, and then clicks Next. */
    @Test(timeout = CASE_LIMIT_MS)
    fun nextAfterOpeningAnotherFolderPlaysFromTheFolderShown() {
        showPlayerInShuffleOfAlpha()
        composeTestRule.onNodeWithContentDescription(folderTriggerContentDescription("Alpha")).performClick()
        composeTestRule.waitForIdle()
        composeTestRule.onNodeWithText("Beta").performClick()
        composeTestRule.waitForIdle()
        assertEquals("the listener opened Beta", 1, controller.uiState.selectedPage)
        composeTestRule.onAllNodesWithContentDescription("Next track").onFirst().performClick()
        composeTestRule.waitForIdle()
        assertTrue(
            "Next played ${engine.loadedUri} after Beta was opened",
            folderOf(engine.loadedUri) == "Beta",
        )
    }
}

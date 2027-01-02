package dev.monochromatic.musicplayer.wiring

// D150: a missing output is said under the title, and the panel keeps its height.

import android.content.Context
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.Modifier
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.DpRect
import androidx.compose.ui.unit.dp
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LoadFailure
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.SweepProgress
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.NO_SOUND_OUTPUT_TEXT
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerHost
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Height in dp of the tall phone on which the player panel always stands. */
private const val TALL_PHONE_HEIGHT_DP: Int = 891

/** Length of the invented song in seconds, so the panel shows a known total time. */
private const val SONG_SEC: Double = 10.0

@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
@GraphicsMode(GraphicsMode.Mode.NATIVE)
class NoSoundOutputWiringTest {
    /** Compose test rule that hosts each case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Engine double that reports the sounding track's output failure on demand. */
    private val engine = ReportingAudioEngine()

    /** Controller over the engine, whose library holds three invented tracks. */
    private val controller = PlayerController(engine)

    /** Puts the process's saved settings into the shape every case expects. */
    @Before
    fun resetProcessState() {
        /** Application context whose saved template the host reads. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, "\$mi(ext)\$")
        SessionStore.saveAutoPlayOnSelect(context, enabled = false)
        SweepProgress.reset()
    }

    /** The words appear beside the track's place while the output is missing, and only then, moving nothing. */
    @Test(timeout = CASE_LIMIT_MS)
    fun theLineUnderTheTitleSaysTheOutputIsMissing() {
        engine.durationSecValue = SONG_SEC
        controller.openLibrary(
            (0 until 3).map { track ->
                Track(uri = "content://invented/alpha/no-sound-output/$track", displayPath = "Alpha/${titleOf(track)}.mp3")
            },
        )
        controller.playIndex(0)
        composeTestRule.setContent {
            MaterialTheme {
                Box(modifier = Modifier.requiredSize(width = 411.dp, height = TALL_PHONE_HEIGHT_DP.dp)) {
                    playerHost(
                        controller = controller,
                        feedback = FeedbackHostState(),
                        onChooseFolder = { },
                    )
                }
            }
        }
        composeTestRule.waitForIdle()
        assertTrue(
            "no missing-output words with an output",
            composeTestRule.onAllNodes(hasText(NO_SOUND_OUTPUT_TEXT), useUnmergedTree = true)
                .fetchSemanticsNodes().isEmpty(),
        )
        /** Bounds of the panel before the output leaves. */
        val before: DpRect = composeTestRule.firstOnScreen(hasOneTagOf(DECK_TAGS))
            ?.getUnclippedBoundsInRoot() ?: error("no player panel stands on the screen")
        engine.reportFailure(LoadFailure.OUTPUT_LOST)
        composeTestRule.waitForIdle()
        composeTestRule.onNode(hasText(NO_SOUND_OUTPUT_TEXT), useUnmergedTree = true).assertExists()
        composeTestRule.onNodeWithTag("place-text", useUnmergedTree = true).assertExists()
        /** Bounds of the panel after the output left. */
        val after: DpRect = composeTestRule.firstOnScreen(hasOneTagOf(DECK_TAGS))
            ?.getUnclippedBoundsInRoot() ?: error("no player panel stands on the screen")
        assertEquals(before, after)
    }
}

// The deck after a start shows the restored song's real length and its saved place before Play: from the list measure
// when the engine has not reported a length yet, and from nothing wrong while no length is known.
package dev.monochromatic.musicplayer.wiring

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.TRANSPORT_DECK_TAG
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.libraryDisplayName
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

/** Address of the restored invented song. */
private const val RESTORED_URI: String = "content://invented/restore/one"

/** Display path of the restored invented song. */
private const val RESTORED_PATH: String = "Dune River/008 Harbour Lantern.flac"

/** Saved second the restore stands at. */
private const val SAVED_SECOND: Double = 36.0

/** Length the list measure knows for the restored song. */
private const val SONG_LENGTH_SEC: Double = 90.0

/** Slider fraction at the saved place once the length is known. */
private const val SAVED_PLACE_FRACTION: Float = (SAVED_SECOND / SONG_LENGTH_SEC).toFloat()

@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = COVER_LIGHT)
class RestoredSongLengthWiringTest {
    @get:Rule
    val composeTestRule = createComposeRule()

    private val engine = ReportingAudioEngine()
    private val controller = PlayerController(engine)
    private val track = Track(uri = RESTORED_URI, displayPath = RESTORED_PATH)

    private fun showRestoredHost() {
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
        composeTestRule.waitForIdle()
    }

    private fun restorePaused() {
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(track))
            controller.resumeTrack(uri = RESTORED_URI, positionSecs = SAVED_SECOND)
        }
        composeTestRule.waitForIdle()
    }

    private fun shownInDeck(text: String): Int = composeTestRule
        .onAllNodes(hasText(text) and hasAnyAncestor(hasTestTag(TRANSPORT_DECK_TAG)), useUnmergedTree = true)
        .fetchSemanticsNodes()
        .count { node -> node.layoutInfo.isPlaced }

    private fun sliderFraction(): Float = composeTestRule
        .onAllNodesWithContentDescription("Track position", useUnmergedTree = true)
        .fetchSemanticsNodes()
        .single { node -> node.layoutInfo.isPlaced }
        .config[SemanticsProperties.ProgressBarRangeInfo]
        .current

    private fun sliderSpeech(): String? = composeTestRule
        .onAllNodesWithContentDescription("Track position", useUnmergedTree = true)
        .fetchSemanticsNodes()
        .single { node -> node.layoutInfo.isPlaced }
        .config[SemanticsProperties.StateDescription]

    @Test(timeout = CASE_LIMIT_MS)
    fun aRestoredSongShowsTheListsLengthAndPlaceBeforePlay() {
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(track))
            controller.mergeMeasures(mapOf(RESTORED_URI to TrackMeasure(durationSec = SONG_LENGTH_SEC)))
            controller.resumeTrack(uri = RESTORED_URI, positionSecs = SAVED_SECOND)
        }
        showRestoredHost()
        assertEquals("elapsed clock", 1, shownInDeck("0:36"))
        assertEquals("total clock from the list", 1, shownInDeck("1:30"))
        assertEquals("handle at the saved place", SAVED_PLACE_FRACTION, sliderFraction(), 0.0001f)
        assertEquals("TalkBack time", "0:36 of 1:30", sliderSpeech())
    }

    @Test(timeout = CASE_LIMIT_MS)
    fun aRestoredSongOfUnknownLengthShowsAnEmptyTotalUntilTheListKnowsIt() {
        restorePaused()
        showRestoredHost()
        assertEquals("elapsed clock", 1, shownInDeck("0:36"))
        assertEquals("no 0:00 total while the length is unknown", 0, shownInDeck("0:00"))
        assertEquals("handle at the start while the length is unknown", 0f, sliderFraction(), 0.01f)
        assertEquals("TalkBack says only the elapsed time", "0:36", sliderSpeech())
        composeTestRule.runOnIdle {
            controller.mergeMeasures(mapOf(RESTORED_URI to TrackMeasure(durationSec = SONG_LENGTH_SEC)))
        }
        composeTestRule.waitForIdle()
        assertEquals("total clock once the list knows", 1, shownInDeck("1:30"))
        assertEquals(
            "handle at the saved place once both numbers are known",
            SAVED_PLACE_FRACTION,
            sliderFraction(),
            0.0001f,
        )
        assertEquals("TalkBack time once both numbers are known", "0:36 of 1:30", sliderSpeech())
    }
}

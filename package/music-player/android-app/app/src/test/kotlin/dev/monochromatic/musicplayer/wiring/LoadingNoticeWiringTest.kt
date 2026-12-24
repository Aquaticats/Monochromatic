// Wiring cases of the loading notice: a library read that answers before the delay never shows "Loading your
// library…", so a launch whose media index answer arrives first shows no loading screen, while a slow folder walk
// still shows it. Invented tracks and names only.

// What:     `package dev.monochromatic.musicplayer.wiring` groups the Robolectric Compose tests.
// Why:      The cases render `playerScreen` under Robolectric over a controller with a fake engine.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

import android.content.Context
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.test.core.app.ApplicationProvider
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.LOADING_NOTICE_DELAY_MS
import dev.monochromatic.musicplayer.LOADING_NOTICE_TEXT
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.SessionStore
import dev.monochromatic.musicplayer.Track
import dev.monochromatic.musicplayer.core.TemplateKind
import dev.monochromatic.musicplayer.playerScreen
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Template the track rows use, whose extension placeholder needs no saved preference. */
private const val EXTENSION_TEMPLATE: String = "\$mi(ext)\$"

/** A time shorter than the loading notice's delay, so a read that finishes then shows nothing. */
private const val SHORT_LOAD_MS: Long = LOADING_NOTICE_DELAY_MS / 5L

// What:     `class LoadingNoticeWiringTest` holds the two loading-notice cases.
// Why:      Only a rendered frame proves the text does or does not reach the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("loading notice wiring", () => { /* cases */ });
// ```
/** Renders the real player screen and checks when "Loading your library…" appears. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class LoadingNoticeWiringTest {
    /** Compose test rule that hosts each case's content. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Test engine, so no native library or audio device is involved. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], whose first snapshot is the loading state. */
    private val controller = PlayerController(engine)

    /** Saves the track-row template the host reads rows through. */
    @Before
    fun resetProcessState() {
        /** Application context that the host reads the saved templates through. */
        val context: Context = ApplicationProvider.getApplicationContext()
        SessionStore.saveTemplate(context, TemplateKind.TRACK_ROWS, EXTENSION_TEMPLATE)
    }

    /** Renders the player screen with a held folder name, as a normal launch with a chosen folder does. */
    private fun showScreen() {
        composeTestRule.setContent {
            MaterialTheme {
                playerScreen(
                    controller = controller,
                    onChooseFolder = { },
                    feedback = FeedbackHostState(),
                    firstRunContent = null,
                    libraryName = "Test Library",
                )
            }
        }
    }

    /** Counts the composed nodes that show the loading notice text. */
    private fun loadingNoticeNodes(): Int =
        composeTestRule.onAllNodesWithText(LOADING_NOTICE_TEXT).fetchSemanticsNodes().size

    /** A read that answers inside the delay never shows the loading notice. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aFastLoadNeverShowsTheLoadingNotice() {
        composeTestRule.mainClock.autoAdvance = false
        showScreen()
        composeTestRule.mainClock.advanceTimeBy(SHORT_LOAD_MS)
        assertFalse("no loading notice shows while the index answer is on its way", loadingNoticeNodes() > 0)
        composeTestRule.runOnIdle {
            controller.openLibrary(listOf(Track(uri = "content://invented/a", displayPath = "Alpha/Track 01.mp3")))
        }
        composeTestRule.mainClock.advanceTimeBy(LOADING_NOTICE_DELAY_MS * 4L)
        assertFalse("the loading notice text is not on screen", loadingNoticeNodes() > 0)
    }

    /** A read still running past the delay shows the loading notice, as a folder walk does today. */
    @Test(timeout = CASE_LIMIT_MS)
    fun aSlowLoadShowsTheLoadingNotice() {
        composeTestRule.mainClock.autoAdvance = false
        showScreen()
        composeTestRule.mainClock.advanceTimeBy(LOADING_NOTICE_DELAY_MS * 2L)
        assertTrue("the loading notice text is on screen", loadingNoticeNodes() > 0)
    }
}

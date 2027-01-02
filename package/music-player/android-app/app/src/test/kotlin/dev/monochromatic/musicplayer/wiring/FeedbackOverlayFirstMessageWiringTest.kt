// What:     `package ...wiring` places this case beside the other cases that render the real player host.
// Why:      Whether the generated overlay classes are untouched before the first message is decided by the real
//           player host on a fresh Robolectric sandbox class loader.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.wiring

// What:     `androidx.compose.ui.test.junit4.v2.createComposeRule` gives the case an empty activity to render in.
// Why:      The case renders the real player host in the Compose test harness, which owns the activity.
//
// In TS you'd write (pseudocode):
// ```ts
// import { render } from "@testing-library/react";
// ```
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onAllNodesWithTag

// What:     `dev.monochromatic.musicplayer.*` brings in the host, the queue and the theme the app draws with.
// Why:      The case drives the production host, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, PlayerController, ReportingAudioEngine, playerTheme } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.TRACK_LIST_TAG
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `org.junit.*` brings in the assertions, the rule and the test annotations.
// Why:      One case renders the host once, checks the class loader and concludes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `class FeedbackOverlayFirstMessageWiringTest` groups the case of what the player draws before a message.
// Why:      The window draws its overlay as part of the window, so before a message none stands and the first song
//           list is already on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("the first feedback message", () => { /* one case rendered with a test renderer */ });
// ```
/** Renders [playerHost] and checks that the first song list shows before any message, and the card after one. */
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FeedbackOverlayFirstMessageWiringTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    /** Test engine, so no native library or audio device is involved. */
    private val engine = ReportingAudioEngine()

    /** Controller over [engine], which owns the library the host draws. */
    private val controller = PlayerController(engine)

    /** Feedback queue the host draws, timed by a fixed clock so the message stays. */
    private val feedback = FeedbackHostState(clockMs = { 0L })

    // What:     `@Test fun theFirstMessageCardDrawsOnlyAfterTheMessage()` renders the player host with no
    //           message, checks no card stands, then shows a message and checks the card arrives.
    // Why:      The window draws its overlay as part of the window, so its cost is the rows it draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no message card is drawn before the first message", () => {
    //   render(host); expect(cards()).toBe(0);
    //   show(error); expect(cards()).toBe(1);
    // });
    // ```
    /** Confirms the first message's card stands only after the message appears. */
    @Test
    fun theFirstMessageCardDrawsOnlyAfterTheMessage() {
        // Open a library so the first song list is on screen while no message stands.
        controller.openLibrary(alpha(count = 8))
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        // The window draws its overlay as part of the window, so before a message none stands and the first song
        // list is already on screen.
        assertTrue(
            "the first song list is drawn before any message",
            composeTestRule.onAllNodesWithTag(TRACK_LIST_TAG, useUnmergedTree = true)
                .fetchSemanticsNodes().isNotEmpty(),
        )
        assertEquals(
            "the window draws no message card before the first message",
            0,
            composeTestRule.onAllNodesWithTag(
                dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG,
                useUnmergedTree = true,
            ).fetchSemanticsNodes().size,
        )
        composeTestRule.runOnIdle { feedback.showFeedback(feedbackFolderOpenFailed()) }
        composeTestRule.waitForIdle()
        // The message the first frame drew is now on screen.
        assertEquals(
            "the first message's card is drawn after it appears",
            1,
            composeTestRule.onAllNodesWithTag(
                dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG,
                useUnmergedTree = true,
            ).fetchSemanticsNodes().size,
        )
    }
}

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
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme
import dev.monochromatic.musicplayer.wholeWindowFromSlintIsOn

// What:     `org.junit.*` brings in the assertions, the rule and the test annotations.
// Why:      One case renders the host once, checks the class loader and concludes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

// What:     `PRIVATE_GENERATED_OVERLAY_CLASSES` names the generated overlay classes that must stay unloaded before a
//           message appears.
// Why:      The wrapper creates the generated state only after the first visible message, so none of these is needed
//           on the player's first frame.
//
// In TS you'd write (pseudocode):
// ```ts
// const PRIVATE_GENERATED_OVERLAY_CLASSES = [
//   "dev.monochromatic.musicplayer.generated.FeedbackOverlayKt",
//   "dev.monochromatic.musicplayer.generated.FeedbackOverlayState",
//   "dev.monochromatic.musicplayer.generated.S_FeedbackItem",
// ];
// ```
private val PRIVATE_GENERATED_OVERLAY_CLASSES: List<String> = listOf(
    "dev.monochromatic.musicplayer.generated.FeedbackOverlayKt",
    "dev.monochromatic.musicplayer.generated.FeedbackOverlayState",
    "dev.monochromatic.musicplayer.generated.S_FeedbackItem",
)

// What:     `WINDOW_OVERLAY_CARD_CLASS` names the generated class of one message card row in the whole window.
// Why:      the window always constructs its overlay shell with the window, so the per-message card row is what must
//           wait for the first message and not cost the player's first frame.
//
// In TS you'd write (pseudocode):
// ```ts
// const WINDOW_OVERLAY_CARD_CLASS = "dev.monochromatic.musicplayer.generated.Scope_FeedbackOverlay_cardState";
// ```
private const val WINDOW_OVERLAY_CARD_CLASS: String =
    "dev.monochromatic.musicplayer.generated.Scope_FeedbackOverlay_cardState"

// What:     `class FeedbackOverlayFirstMessageWiringTest` groups the case of what the first message loads.
// Why:      The generated overlay's startup cost belongs to the first message, never to opening the player.
//
// In TS you'd write (pseudocode):
// ```ts
// describe("the first feedback message", () => { /* one case rendered with a test renderer */ });
// ```
/**
 * Renders [playerHost] on a sandbox class loader of its own through [Config.instrumentedPackages] and checks that no
 * generated overlay class is loaded until the first message appears.
 */
@RunWith(RobolectricTestRunner::class)
@Config(
    qualifiers = "w411dp-h891dp-xxhdpi",
    instrumentedPackages = ["dev.monochromatic.musicplayer.generated.firstmessageprobe"],
)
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

    // What:     `private fun isLoaded(className)` asks the sandbox class loader whether it loaded one class.
    // Why:      `findLoadedClass` reports only classes already loaded, without loading the requested one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const isLoaded = (className: string): boolean =>
    //   ClassLoader.class.getDeclaredMethod("findLoadedClass", String.class).invoke(loader, className) != null;
    // ```
    /** True when the test sandbox class loader has already loaded [className]. */
    private fun isLoaded(className: String): Boolean {
        /** The sandbox class loader that loaded this test and the app classes. */
        val loader: ClassLoader = FeedbackOverlayFirstMessageWiringTest::class.java.classLoader
        /** The protected class loader lookup, opened to unnamed modules by the test task's JVM flags. */
        val findLoaded = ClassLoader::class.java.getDeclaredMethod("findLoadedClass", String::class.java)
        findLoaded.isAccessible = true
        return findLoaded.invoke(loader, className) != null
    }

    // What:     `@Test fun noGeneratedOverlayClassIsLoadedBeforeTheFirstMessage()` renders the player host with no
    //           message, checks the overlay classes are absent, then shows a message and checks they arrive.
    // Why:      The generated state is remembered only while a message is visible, so opening the player must not
    //           load or initialize any generated overlay class.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no generated overlay class is loaded before the first message", () => {
    //   render(host); expect(isLoaded(overlayClass)).toBe(false);
    //   show(error); expect(isLoaded(overlayStateClass)).toBe(true);
    // });
    // ```
    /** Confirms the generated overlay classes load only when the first message is shown. */
    @Test
    fun noGeneratedOverlayClassIsLoadedBeforeTheFirstMessage() {
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        // The window always builds its overlay component, so what must wait for the first message there is the card
        // row class each message gets; the hand-written overlay creates no generated class at all until then.
        /** Generated classes that must wait for the first message in the frame on screen. */
        val waitingClasses: List<String> = if (wholeWindowFromSlintIsOn) {
            listOf(WINDOW_OVERLAY_CARD_CLASS)
        } else {
            PRIVATE_GENERATED_OVERLAY_CLASSES
        }
        for (className in waitingClasses) {
            assertFalse("$className is not loaded before the first message", isLoaded(className))
        }
        composeTestRule.runOnIdle { feedback.showFeedback(feedbackFolderOpenFailed()) }
        composeTestRule.waitForIdle()
        if (wholeWindowFromSlintIsOn) {
            assertTrue(
                "the generated card row loads when the first message appears",
                isLoaded(WINDOW_OVERLAY_CARD_CLASS),
            )
        } else {
            assertTrue(
                "the generated overlay state loads when the first message appears",
                isLoaded("dev.monochromatic.musicplayer.generated.FeedbackOverlayState"),
            )
        }
        // The message the first frame drew is now on screen in both frames.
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

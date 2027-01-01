// Temporary timing of feedback messages, skipped unless MUSIC_PLAYER_FEEDBACK_TIMING names the file the samples go
// to. The same file runs against the hand-written overlay and the generated one so both arms are measured alike:
// eight rounds in one host drawing, the first message of the process apart from the later ones.

// What:     `package ...wiring` places this timing case beside the other cases that render the real player host.
// Why:      The time until a message stands is measured on the real host and queue.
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

// What:     `androidx.compose.ui.test.onAllNodesWithTag` finds the drawn message card by its test tag.
// Why:      The sample ends when the card stands in the semantics tree.
//
// In TS you'd write (pseudocode):
// ```ts
// // document.querySelectorAll(`[data-testid="feedback-message"]`).
// ```
import androidx.compose.ui.test.onAllNodesWithTag

// What:     `dev.monochromatic.musicplayer.*` brings in the host, the queue and the theme the app draws with.
// Why:      The case drives the production host, so it names its own declarations.
//
// In TS you'd write (pseudocode):
// ```ts
// import { playerHost, FeedbackHostState, PlayerController, ReportingAudioEngine, playerTheme, FEEDBACK_MESSAGE_TAG } from "dev.monochromatic.musicplayer";
// ```
import dev.monochromatic.musicplayer.FEEDBACK_MESSAGE_TAG
import dev.monochromatic.musicplayer.FeedbackHostState
import dev.monochromatic.musicplayer.PlayerController
import dev.monochromatic.musicplayer.ReportingAudioEngine
import dev.monochromatic.musicplayer.feedbackFolderOpenFailed
import dev.monochromatic.musicplayer.playerHost
import dev.monochromatic.musicplayer.playerTheme

// What:     `org.junit.*` brings in the assertions, the rule and the test annotations.
// Why:      Each round renders the host once, shows a message and records the elapsed time.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test, Rule } from "test";
// ```
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode

// What:     `import java.io.File` appends the sample lines to the timing file.
// Why:      The runner reads the samples after the test module exits.
//
// In TS you'd write (pseudocode):
// ```ts
// import { appendFileSync } from 'node:fs';
// ```
import java.io.File

/** Environment variable naming the file the timing samples are appended to. */
private const val TIMING_FILE_VARIABLE: String = "MUSIC_PLAYER_FEEDBACK_TIMING"

/** Environment variable naming the arm, "old" or "new". */
private const val TIMING_ARM_VARIABLE: String = "MUSIC_PLAYER_FEEDBACK_ARM"

/** Environment variable naming the round of this whole test run. */
private const val TIMING_ROUND_VARIABLE: String = "MUSIC_PLAYER_FEEDBACK_ROUND"

/** Rounds of messages this one case shows on one idle host drawing. */
private const val ROUNDS: Int = 8

// What:     `class FeedbackOverlayFirstMessageTimingTest` groups the rounds of message timing.
// Why:      Old and new arms run the same test body in turns on one machine.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('feedback message timing', () => { /* eight rounds */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FeedbackOverlayFirstMessageTimingTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    // What:     `@Test fun measureEightRounds()` renders the idle host once, then shows eight messages in turn on a
    //           fresh queue each time and records how long each takes to stand.
    // Why:      The first round of the process carries any class loading the first message needs, and the later
    //           rounds measure the steady message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("message timing", () => {
    //   const feedback = new FeedbackHostState(() => 0);
    //   render(<PlayerHost feedback={feedback} />); waitForIdle();
    //   for (round of 1..8) {
    //     const start = performance.now(); feedback.show(error); waitForIdle();
    //     record(performance.now() - start); render(<span />); waitForIdle();
    //   }
    // ```
    /** Records eight message rounds: the first message of the process and seven later ones on the same host. */
    @Test
    fun measureEightRounds() {
        /** Test engine, so no native library or audio device is involved. */
        val engine = ReportingAudioEngine()
        /** Controller over [engine], which owns the library the host draws. */
        val controller = PlayerController(engine)
        /** Feedback queue of the process, timed by a fixed clock so each message stays. */
        val feedback = FeedbackHostState(clockMs = { 0L })
        /** Arm this run measures, "old" or "new". */
        val arm: String = System.getenv(TIMING_ARM_VARIABLE) ?: "unknown"
        /** Round of this whole test run on the same machine. */
        val round: String = System.getenv(TIMING_ROUND_VARIABLE) ?: "0"
        /** File the sample lines go to, or null when timing is not asked. */
        val target: File? = System.getenv(TIMING_FILE_VARIABLE)?.let { name -> File(name) }
        /** The message each round shows after the queue is empty again. */
        val error = feedbackFolderOpenFailed()
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        for (index in 1..ROUNDS) {
            /** Nanosecond reading before this round's message is shown. */
            val start = System.nanoTime()
            composeTestRule.runOnIdle { feedback.showFeedback(error) }
            composeTestRule.waitForIdle()
            /** Nanoseconds until this round's card stands in the tree. */
            val elapsed = System.nanoTime() - start
            assertTrue(
                "round $index message card stands",
                composeTestRule.onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
                    .fetchSemanticsNodes()
                    .isNotEmpty(),
            )
            /** One sample line for the runner: arm, machine round, message round, nanoseconds. */
            val line = "$arm,$round,$index,$elapsed"
            target?.appendText("$line\n")
            println("TIMING $line")
            composeTestRule.runOnIdle { feedback.dismiss(error.id) }
            composeTestRule.waitForIdle()
        }
    }
}

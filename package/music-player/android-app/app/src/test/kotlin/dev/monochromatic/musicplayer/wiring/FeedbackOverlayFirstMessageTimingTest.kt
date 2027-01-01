// Temporary timing of the first feedback message, writing one sample line to the file MUSIC_PLAYER_FEEDBACK_TIMING
// names. The same file runs against the hand-written overlay and the generated one so both arms are measured alike.

// What:     `package ...wiring` places this timing case beside the other cases that render the real player host.
// Why:      The time until the first message stands is measured on the real host and queue.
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
// Why:      Each sample renders the host once, shows the first message and records the elapsed time.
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

// What:     `import java.io.File` appends the sample line to the timing file.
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

// What:     `class FeedbackOverlayFirstMessageTimingTest` groups the first-message timing samples.
// Why:      Old and new arms run the same test body in turns on one machine.
//
// In TS you'd write (pseudocode):
// ```ts
// describe('first feedback message timing', () => { /* ten samples */ });
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class FeedbackOverlayFirstMessageTimingTest {
    /** Compose test rule that hosts the case's content in an empty activity. */
    @get:Rule
    val composeTestRule = createComposeRule()

    // What:     `private fun measure(sample)` renders the idle host, shows the first message and records elapsed time.
    // Why:      The measured stretch covers the queue write, composition, layout and the first frame the card stands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const measure = (sample: number) => { render(host); const start = performance.now(); show(error); waitForIdle(); append(`${arm},${sample},${performance.now() - start}`); };
    // ```
    /** Records one first-message sample in nanoseconds. */
    private fun measure(sample: Int) {
        /** Test engine, so no native library or audio device is involved. */
        val engine = ReportingAudioEngine()
        /** Controller over [engine], which owns the library the host draws. */
        val controller = PlayerController(engine)
        /** Feedback queue drawing its message from a fixed clock. */
        val feedback = FeedbackHostState(clockMs = { 0L })
        composeTestRule.setContent {
            playerTheme {
                playerHost(controller = controller, feedback = feedback, onChooseFolder = { })
            }
        }
        composeTestRule.waitForIdle()
        /** Nanosecond reading before the first message is shown. */
        val start = System.nanoTime()
        composeTestRule.runOnIdle { feedback.showFeedback(feedbackFolderOpenFailed()) }
        composeTestRule.waitForIdle()
        /** Nanoseconds until the first card stands in the tree. */
        val elapsed = System.nanoTime() - start
        assertTrue(
            "the first message card stands",
            composeTestRule.onAllNodesWithTag(FEEDBACK_MESSAGE_TAG, useUnmergedTree = true)
                .fetchSemanticsNodes()
                .isNotEmpty(),
        )
        /** Arm this run measures, "old" or "new". */
        val arm = System.getenv(TIMING_ARM_VARIABLE) ?: "unknown"
        /** File the sample line goes to. */
        val target = System.getenv(TIMING_FILE_VARIABLE)?.let { File(it) }
        /** One sample line for the runner. */
        val line = "$arm,$sample,$elapsed"
        target?.appendText("$line\n")
        println("TIMING $line")
    }

    /** First timing sample. */
    @Test
    fun sample01() = measure(1)

    /** Second timing sample. */
    @Test
    fun sample02() = measure(2)

    /** Third timing sample. */
    @Test
    fun sample03() = measure(3)

    /** Fourth timing sample. */
    @Test
    fun sample04() = measure(4)

    /** Fifth timing sample. */
    @Test
    fun sample05() = measure(5)

    /** Sixth timing sample. */
    @Test
    fun sample06() = measure(6)

    /** Seventh timing sample. */
    @Test
    fun sample07() = measure(7)

    /** Eighth timing sample. */
    @Test
    fun sample08() = measure(8)

    /** Ninth timing sample. */
    @Test
    fun sample09() = measure(9)

    /** Tenth timing sample. */
    @Test
    fun sample10() = measure(10)
}

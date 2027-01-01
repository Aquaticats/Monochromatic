// What: Robolectric tests of the generated Motion, StatesAndTimer and TimerRestart screens.
// Why: the generator and the runtime must together give Slint's values at Slint's times, and timer controls
// reached by a real screen-reader click must restart, stop and start the timer as written.
package dev.monochromatic.composeslints

// What: Compose test rule, finders, assertions and click action drive the generated screens.
// Why: the test clicks the real buttons TalkBack finds and advances the real Compose clock.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createComposeRule, onNodeWithContentDescription, performClick } from '@compose/ui/test';
// ```
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.hasClickAction
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performSemanticsAction
import androidx.compose.ui.semantics.SemanticsActions
import dev.monochromatic.composeslints.screens.Motion
import dev.monochromatic.composeslints.screens.MotionState
import dev.monochromatic.composeslints.screens.StatesAndTimer
import dev.monochromatic.composeslints.screens.StatesAndTimerState
import dev.monochromatic.composeslints.screens.TimerRestart
import dev.monochromatic.composeslints.screens.TimerRestartState
import androidx.compose.runtime.CompositionLocalProvider
import dev.monochromatic.composeslints.screens.support.HostAnswers
import dev.monochromatic.composeslints.screens.support.LocalSlintContext
import dev.monochromatic.composeslints.screens.support.SlintContext
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import java.io.File
import kotlin.math.abs

// What: `fun motionJson()` loads the frame-aligned Slint measurement file from the checkout.
// Why: the generated screen is compared with Slint's own clock values at the moments Compose frames land, not
// copied numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function motionJson(): unknown { return JSON.parse(readFileSync(...)); }
// ```
private fun motionJson(): JSONObject {
    val root = File(System.getProperty("composeFromSlint.repoRoot") ?: error("composeFromSlint.repoRoot is unset"))
    return JSONObject(
        File(root, "package/compose-from-slint/compose-support/fixtures/slint_motion_frame_measurements.json").readText()
    )
}

// What: `fun floatsOf(text)` parses a quoted comma-separated decimal list.
// Why: the measurement file stores sampled values compactly.
//
// In TS you'd write (pseudocode):
// ```ts
// function floatsOf(text: string): number[] { return text.split(',').map(Number); }
// ```
private fun floatsOf(text: String): List<Float> = text.split(',').map { it.toFloat() }

// What: `fun intsOf(text)` parses a quoted comma-separated integer list.
// Why: sample times and timer counts are whole numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function intsOf(text: string): number[] { return text.split(',').map(Number); }
// ```
private fun intsOf(text: String): List<Int> = text.split(',').map { it.toInt() }

// What: `fun assertMatching(label, actual, expected)` fails when a value differs from Slint's by more than a small
// drawing tolerance.
// Why: the listener must see the same value at the same time.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertMatching(label: string, actual: number, expected: number): void { ... }
// ```
private fun assertMatching(
    label: String,
    actual: Float,
    expected: Float,
) {
    if (abs(actual - expected) > 0.5f) {
        throw AssertionError("$label: expected $expected from Slint, got $actual")
    }
}

// What: `class GeneratedMotionTest` drives the generated animation, state and timer screens under Robolectric.
// Why: it proves both halves, the generator's Kotlin and the support runtime, agree with Slint.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class GeneratedMotionTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@Config(qualifiers = "w411dp-h891dp-xxhdpi")
class GeneratedMotionTest {
    // What: `rule` hosts one generated screen per test with a manual Compose clock.
    // Why: values are sampled at exact times and clicks happen at exact frames.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `generatedMotionRunsAtSlintsTimes` animates the generated Motion screen and samples it like Slint.
    // Why: the written duration, delay, easing, iterations and direction must reach Compose unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('generated motion runs at Slint times', () => { ... });
    // ```
    @Test
    fun generatedMotionRunsAtSlintsTimes() {
        val state = MotionState()
        rule.mainClock.autoAdvance = false
        rule.setContent { Motion(state) }
        rule.waitForIdle()
        val json = motionJson().getJSONObject("motion_example.slint")
        // Start from a fresh animation target and read at Slint's times.
        rule.runOnIdle { state.moved.set(true) }
        rule.waitForIdle()
        val times = intsOf(json.getString("times"))
        val expected = floatsOf(json.getString("forward"))
        var current = 0
        for (index in times.indices) {
            if (times[index] > current) {
                rule.mainClock.advanceTimeBy((times[index] - current).toLong(), ignoreFrameDuration = true)
                current = times[index]
                rule.waitForIdle()
            }
            val actual = rule.runOnIdle { return@runOnIdle state.value.value }
            assertMatching("motion ${times[index]}ms", actual, expected[index])
        }
    }

    // What: `generatedStatesAnimateInAndOut` checks the generated state selection and its in/out transitions.
    // Why: the state machine and transition specs must use the current and previous states as Slint does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('generated states animate in and out', () => { ... });
    // ```
    @Test
    fun generatedStatesAnimateInAndOut() {
        val state = StatesAndTimerState()
        rule.mainClock.autoAdvance = false
        rule.setContent { StatesAndTimer(state) }
        rule.waitForIdle()
        val json = motionJson().getJSONObject("state_transitions.slint")
        rule.runOnIdle { state.on.set(true) }
        rule.waitForIdle()
        val inTimes = intsOf(json.getString("in_times"))
        val inExpected = floatsOf(json.getString("in_values"))
        var current = 0
        for (index in inTimes.indices) {
            if (inTimes[index] > current) {
                rule.mainClock.advanceTimeBy((inTimes[index] - current).toLong(), ignoreFrameDuration = true)
                current = inTimes[index]
                rule.waitForIdle()
            }
            val actual = rule.runOnIdle { return@runOnIdle state.value.value }
            assertMatching("state in ${inTimes[index]}ms", actual, inExpected[index])
        }
        rule.runOnIdle { state.on.set(false) }
        rule.waitForIdle()
        val outTimes = intsOf(json.getString("out_times"))
        val outExpected = floatsOf(json.getString("out_values"))
        var outCurrent = 0
        for (index in outTimes.indices) {
            if (outTimes[index] > outCurrent) {
                rule.mainClock.advanceTimeBy((outTimes[index] - outCurrent).toLong(), ignoreFrameDuration = true)
                outCurrent = outTimes[index]
                rule.waitForIdle()
            }
            val actual = rule.runOnIdle { return@runOnIdle state.value.value }
            assertMatching("state out ${outTimes[index]}ms", actual, outExpected[index])
        }
    }

    // What: `generatedTimerTicksAtSlintsTimes` checks the generated Timer's ticks on each frame.
    // Why: a timer's interval and initial running state must reach the frame-clock loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('generated timer ticks at Slint times', () => { ... });
    // ```
    @Test
    fun generatedTimerTicksAtSlintsTimes() {
        val state = StatesAndTimerState()
        rule.mainClock.autoAdvance = false
        rule.setContent { StatesAndTimer(state) }
        rule.waitForIdle()
        val json = motionJson().getJSONObject("timer_interval.slint")
        val times = intsOf(json.getString("times"))
        val expected = intsOf(json.getString("counts"))
        var current = 0
        for (index in times.indices) {
            rule.mainClock.advanceTimeBy((times[index] - current).toLong(), ignoreFrameDuration = true)
            current = times[index]
            rule.waitForIdle()
            val actual = rule.runOnIdle { return@runOnIdle state.ticks.value }
            if (actual != expected[index]) {
                throw AssertionError("timer at ${times[index]}ms expected ${expected[index]}, got $actual")
            }
        }
    }

    // What: `generatedTimerRestartsStopsAndStartsFromRealClicks` presses the three generated buttons.
    // Why: a listener restarts, stops and starts the timer through the controls the screen file writes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('generated timer controls from clicks', () => { ... });
    // ```
    @Test
    fun generatedTimerRestartsStopsAndStartsFromRealClicks() {
        val state = TimerRestartState()
        rule.mainClock.autoAdvance = false
        rule.setContent { TimerRestart(state) }
        rule.waitForIdle()
        val json = motionJson().getJSONObject("timer_restart.slint")
        val times = intsOf(json.getString("times"))
        val expected = intsOf(json.getString("counts"))
        var current = 0
        for (frame in 1..times.size) {
            rule.mainClock.advanceTimeBy((times[frame - 1] - current).toLong(), ignoreFrameDuration = true)
            current = times[frame - 1]
            rule.waitForIdle()
            if (frame == 4) {
                rule.onNodeWithContentDescription("Restart timer").assert(hasClickAction())
                    .performSemanticsAction(SemanticsActions.OnClick)
                rule.waitForIdle()
                rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
            }
            if (frame == 14) {
                rule.onNodeWithContentDescription("Stop timer").assert(hasClickAction())
                    .performSemanticsAction(SemanticsActions.OnClick)
                rule.waitForIdle()
                rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
            }
            if (frame == 15) {
                rule.onNodeWithContentDescription("Start timer").assert(hasClickAction())
                    .performSemanticsAction(SemanticsActions.OnClick)
                rule.waitForIdle()
                rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
            }
            val actual = rule.runOnIdle { return@runOnIdle state.count.value }
            if (actual != expected[frame - 1]) {
                throw AssertionError("timer frame $frame expected ${expected[frame - 1]}, got $actual")
            }
        }
    }

    // What: `generatedMotionStandsStillWithReducedMotion` checks the generated animation jumps in less motion.
    // Why: the system's less-motion setting must reach the runtime's animation spec.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('generated motion stands still with reduced motion', () => { ... });
    // ```
    @Test
    fun generatedMotionStandsStillWithReducedMotion() {
        val state = MotionState()
        rule.mainClock.autoAdvance = false
        rule.setContent {
            CompositionLocalProvider(
                LocalSlintContext provides SlintContext(object : HostAnswers {
                    override val reducedMotion: Boolean get() = true
                })
            ) {
                Motion(state)
            }
        }
        rule.waitForIdle()
        rule.runOnIdle { state.moved.set(true) }
        rule.waitForIdle()
        val actual = rule.runOnIdle { return@runOnIdle state.value.value }
        assertMatching("reduced motion", actual, 100f)
    }
}

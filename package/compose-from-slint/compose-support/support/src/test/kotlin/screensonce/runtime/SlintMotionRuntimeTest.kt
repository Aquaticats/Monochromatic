// What: Robolectric tests that compare the animation, state and timer runtime with Slint's measured clock values.
// Why: the runtime must show the same numbers at the same times under Compose's test clock and show a listener
// that an animation frame recomposes nothing.
package screensonce.runtime

// What: `androidx.compose.foundation.layout.Box`, `offset` and `requiredSize` draw the test screens.
// Why: placement reads an animated value in the layout phase without recomposing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, offset, requiredSize } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.layout.requiredSize
// What: `androidx.compose.runtime` holds Compose state, composition and frame clocks.
// Why: the tests drive targets and visibility with Compose state under the test rule.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf, remember } from '@compose/runtime';
// ```
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
// What: `androidx.compose.ui.Modifier`, `IntOffset`, `dp` and `testTag` build and inspect test nodes.
// Why: the recomposition test reads a drawn offset and counts its composable lambda.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, IntOffset, dp, testTag } from '@compose/ui';
// ```
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
// What: `kotlin.math.roundToInt` converts the animated offset to whole pixels.
// Why: Compose's placement lambda returns integer pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.round
// ```
import kotlin.math.roundToInt
// What: JUnit and Robolectric annotations run the tests under native graphics.
// Why: the numeric values and frame counts come from the real Compose renderer.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4 with Robolectric native graphics
// ```
import org.json.JSONObject
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.annotation.GraphicsMode
import java.io.File
import kotlin.math.abs

// What: `fun motionMeasurements()` reads the Slint measurement file.
// Why: every expected number and time comes from Slint's testing backend, never a copy in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// function motionMeasurements(): unknown { return JSON.parse(readFileSync(...)); }
// ```
private fun motionMeasurements(): JSONObject {
    // The checkout path passed by Gradle plus the package's fixture path.
    val root = File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))
    val file = File(
        root,
        "package/compose-from-slint/compose-support/fixtures/slint_motion_measurements.json",
    )
    return JSONObject(file.readText())
}

// What: `fun csvFloats(text)` parses a quoted comma-separated number list.
// Why: the measurement file stores each sampled series as one compact string.
//
// In TS you'd write (pseudocode):
// ```ts
// function csvFloats(text: string): number[] { return text.split(',').map(Number); }
// ```
private fun csvFloats(text: String): List<Float> = text.split(',').map { return it.toFloat() }

// What: `fun csvInts(text)` parses a quoted comma-separated integer list.
// Why: timer counts and frame times are stored as whole numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function csvInts(text: string): number[] { return text.split(',').map(Number); }
// ```
private fun csvInts(text: String): List<Int> = text.split(',').map { return it.toInt() }

// What: `fun assertClose(label, actual, expected)` compares one measured value with a small tolerance.
// Why: easing arithmetic may differ by a thousandth while the listener sees the same frame.
//
// In TS you'd write (pseudocode):
// ```ts
// function assertClose(label: string, actual: number, expected: number): void { if (Math.abs(actual - expected) > 0.05) throw new Error(label); }
// ```
private fun assertClose(
    label: String,
    actual: Float,
    expected: Float,
) {
    if (abs(actual - expected) > 0.05f) {
        throw AssertionError("$label: expected $expected from Slint, got $actual")
    }
}

// What: `fun newTrack<T>(initial, spec)` builds a runtime animation track whose compute reads a test state.
// Why: each numeric case drives the same runtime class generated screens use.
//
// In TS you'd write (pseudocode):
// ```ts
// function newTrack<T>(compute: () => T, spec: () => SlintAnimationSpec): SlintAnimatedValue<T> { ... }
// ```
private fun <T> newTrack(
    compute: () -> T,
    spec: () -> SlintAnimationSpec,
): SlintAnimatedValue<T> {
    return SlintAnimatedValue(
        trackCompute = { computation -> return SlintTrackedValue(computation(), emptySet()) },
        spec = spec,
        registerDependencies = { },
    )
}

// What: `class SlintMotionRuntimeTest` holds the numeric and recomposition checks for motion and timers.
// Why: each case uses the Compose test activity with a manual frame clock, like a listener's screen.
//
// In TS you'd write (pseudocode):
// ```ts
// @RunWith(RobolectricTestRunner) class SlintMotionRuntimeTest { ... }
// ```
@RunWith(RobolectricTestRunner::class)
@GraphicsMode(GraphicsMode.Mode.NATIVE)
@Config(qualifiers = "w600dp-h600dp-mdpi")
class SlintMotionRuntimeTest {
    // What: `rule` hosts the Compose screen whose frame clock the test advances by hand.
    // Why: the test samples values at Slint's times deterministically.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rule = createComposeRule();
    // ```
    @get:Rule
    val rule = createComposeRule()

    // What: `fun hostScreen(content)` sets a screen content inside SlintMotionHost with a manual test clock.
    // Why: every case needs the shared frame loop and exact clock control.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function hostScreen(content: () => void): void { rule.mainClock.autoAdvance = false; rule.setContent(() => SlintMotionHost(content)); }
    // ```
    private fun hostScreen(
        reducedMotion: Boolean = false,
        content: @androidx.compose.runtime.Composable () -> Unit,
    ) {
        rule.mainClock.autoAdvance = false
        rule.setContent {
            SlintMotionHost(reducedMotion = reducedMotion) {
                Box(Modifier.requiredSize(300.dp, 200.dp)) {
                    content()
                }
            }
        }
        rule.waitForIdle()
    }

    // What: `fun sampleSeries` advances the test clock through times and reads one track at each.
    // Why: the same sample times as Slint's measurement file make the comparison exact.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function sampleSeries(times: number[], read: () => number): number[] { ... }
    // ```
    private fun sampleSeries(
        times: List<Int>,
        read: () -> Float,
    ): List<Float> {
        val values = ArrayList<Float>()
        var current = 0
        for (time in times) {
            if (time > current) {
                rule.mainClock.advanceTimeBy((time - current).toLong())
                current = time
            }
            rule.waitForIdle()
            values.add(read())
        }
        return values
    }

    // What: `animationsMatchSlintsValuesAtTheSameTimes` checks linear, delayed, iteration, reverse and easing cases.
    // Why: duration, delay, easing, iteration-count and direction must all produce Slint's numbers at Slint's times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('animations match Slint', () => { ... });
    // ```
    @Test
    fun animationsMatchSlintsValuesAtTheSameTimes() {
        // Parse the expected numbers once.
        val json = motionMeasurements()
        // Linear: moved 0 -> 100 over 1000 ms.
        val linearTarget = mutableStateOf(0f)
        val linear = newTrack(
            compute = { return linearTarget.value },
            spec = { return SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear) },
        )
        linear.initialize { return linearTarget.value }
        hostScreen {
            // Nothing is drawn; the test reads the track at the test clock's times.
        }
        linearTarget.value = 100f
        val forward = rule.runOnIdle { return@runOnIdle linear.read() }
        assertClose("linear start", forward, 0f)
        val linearJson = json.getJSONObject("motion_linear.slint")
        val forwardValues = sampleSeries(csvInts(linearJson.getString("times")), { return linear.read() })
        val expectedForward = csvFloats(linearJson.getString("forward"))
        for (index in forwardValues.indices) {
            assertClose("linear forward ${index}", forwardValues[index], expectedForward[index])
        }
        // Back: 100 -> 0 over the same 1000 ms.
        linearTarget.value = 0f
        rule.runOnIdle { linear.read() }
        val backValues = sampleSeries(csvInts(linearJson.getString("back_times")), { return linear.read() })
        val expectedBack = csvFloats(linearJson.getString("back"))
        for (index in backValues.indices) {
            assertClose("linear back ${index}", backValues[index], expectedBack[index])
        }

        // Delayed, graduated and reversed animations use the same track class with different specs.
        val delayedTarget = mutableStateOf(0f)
        val delayed = newTrack(
            compute = { return delayedTarget.value },
            spec = { return SlintAnimationSpec(duration = 400f, delay = 100f, easing = SlintEasing.Linear) },
        )
        delayed.initialize { return delayedTarget.value }
        delayedTarget.value = 100f
        run {
            rule.runOnIdle { delayed.read() }
            val expected = csvFloats(json.getJSONObject("motion_delayed.slint").getString("values"))
            val times = csvInts(json.getJSONObject("motion_delayed.slint").getString("times"))
            val actual = sampleSeries(times, { return delayed.read() })
            for (index in actual.indices) assertClose("delayed $index", actual[index], expected[index])
        }

        val iterTarget = mutableStateOf(0f)
        val iterations = newTrack(
            compute = { return iterTarget.value },
            spec = {
                return SlintAnimationSpec(
                    duration = 200f,
                    easing = SlintEasing.Linear,
                    iterationCount = 3f,
                    direction = AnimationDirection.Alternate,
                )
            },
        )
        iterations.initialize { return iterTarget.value }
        iterTarget.value = 100f
        rule.runOnIdle { iterations.read() }
        val iterExpected = csvFloats(json.getJSONObject("motion_iterations.slint").getString("values"))
        val iterTimes = csvInts(json.getJSONObject("motion_iterations.slint").getString("times"))
        val iterActual = sampleSeries(iterTimes, { return iterations.read() })
        for (index in iterActual.indices) assertClose("iterations $index", iterActual[index], iterExpected[index])

        val reverseTarget = mutableStateOf(0f)
        val reverse = newTrack(
            compute = { return reverseTarget.value },
            spec = {
                return SlintAnimationSpec(
                    duration = 400f,
                    delay = 100f,
                    easing = SlintEasing.Linear,
                    direction = AnimationDirection.Reverse,
                )
            },
        )
        reverse.initialize { return reverseTarget.value }
        reverseTarget.value = 100f
        rule.runOnIdle { reverse.read() }
        val reverseExpected = csvFloats(json.getJSONObject("motion_reverse.slint").getString("values"))
        val reverseTimes = csvInts(json.getJSONObject("motion_reverse.slint").getString("times"))
        val reverseActual = sampleSeries(reverseTimes, { return reverse.read() })
        for (index in reverseActual.indices) assertClose("reverse $index", reverseActual[index], reverseExpected[index])

        val easingTarget = mutableStateOf(1f)
        val easing = newTrack(
            compute = { return easingTarget.value },
            spec = { return SlintAnimationSpec(duration = 1000f, easing = SlintEasing.EaseOut) },
        )
        easing.initialize { return easingTarget.value }
        easingTarget.value = 0f
        rule.runOnIdle { easing.read() }
        val easingExpected = csvFloats(json.getJSONObject("motion_easing.slint").getString("values"))
        val easingTimes = csvInts(json.getJSONObject("motion_easing.slint").getString("times"))
        val easingActual = sampleSeries(easingTimes, { return easing.read() })
        for (index in easingActual.indices) assertClose("easing $index", easingActual[index], easingExpected[index])

        // Colour channels interpolate in Slint's 8-bit steps.
        val colorTarget = mutableStateOf(Color.Blue)
        val color = newTrack(
            compute = { return colorTarget.value },
            spec = { return SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear) },
        )
        color.initialize { return colorTarget.value }
        colorTarget.value = Color.Red
        rule.runOnIdle { color.read() }
        val colorTimes = csvInts(json.getJSONObject("motion_color.slint").getString("times"))
        val rgbaText = json.getJSONObject("motion_color.slint").getString("rgbas")
        val expectedChannels = rgbaText.split("],[")
            .map { return it.trim('[', ']').split(',').map { value -> return value.toInt() } }
        val colorActual = sampleSeries(colorTimes, { return color.read() })
        for (index in colorTimes.indices) {
            val colorValue = colorActual[index] as Color
            val expected = expectedChannels[index]
            assertClose("color $index red", colorValue.red * 255f, expected[0].toFloat())
            assertClose("color $index green", colorValue.green * 255f, expected[1].toFloat())
            assertClose("color $index blue", colorValue.blue * 255f, expected[2].toFloat())
            assertClose("color $index alpha", colorValue.alpha * 255f, expected[3].toFloat())
        }
    }

    // What: `reducedMotionShowsTheTargetAtOnce` checks that an animation stands still in its end state.
    // Why: Slint's motion preference jumps to the target immediately; Compose must match.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('reduced motion jumps to target', () => { ... });
    // ```
    @Test
    fun reducedMotionShowsTheTargetAtOnce() {
        val target = mutableStateOf(0f)
        val track = newTrack(
            compute = { return target.value },
            spec = {
                return SlintAnimationSpec(
                    duration = 1000f,
                    easing = SlintEasing.Linear,
                    enabled = !SlintMotionRuntime.reducedMotion,
                )
            },
        )
        track.initialize { return target.value }
        hostScreen(reducedMotion = true) {}
        target.value = 100f
        rule.runOnIdle { track.read() }
        val actual = rule.runOnIdle { return@runOnIdle track.read() }
        val expected = motionMeasurements().getJSONObject("reduced_motion.slint").getString("values").toFloat()
        assertClose("reduced motion", actual, expected)
    }

    // What: `statesSelectAndAnimateByPreviousAndCurrentState` checks the state machine's transition timing.
    // Why: an in transition uses the new state and an out transition uses the previous one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('state transitions', () => { ... });
    // ```
    @Test
    fun statesSelectAndAnimateByPreviousAndCurrentState() {
        val json = motionMeasurements().getJSONObject("state_transitions.slint")
        val machine = SlintStateMachine()
        val on = mutableStateOf(false)
        val target = newTrack(
            compute = { return if (machine.currentState == 1) 100f else 0f },
            spec = {
                return when {
                    machine.currentState == 1 -> SlintAnimationSpec(duration = 400f, easing = SlintEasing.Linear)
                    machine.previousState == 1 -> SlintAnimationSpec(duration = 200f, easing = SlintEasing.Linear)
                    else -> SlintAnimationSpec()
                }
            },
        )
        target.initialize { return if (machine.currentState == 1) 100f else 0f }
        hostScreen {}
        // Turn the state on at time zero and let the transition run.
        on.value = true
        rule.runOnIdle {
            machine.updateSelection(1, SlintMotionRuntime.nowNanos)
            target.dependencyChanged(SlintMotionRuntime.nowNanos)
        }
        rule.runOnIdle { target.read() }
        val inTimes = csvInts(json.getString("in_times"))
        val inExpected = csvFloats(json.getString("in_values"))
        val inActual = sampleSeries(inTimes, { return target.read() })
        for (index in inActual.indices) assertClose("state in $index", inActual[index], inExpected[index])
        // Turn the state off and let the out transition run.
        on.value = false
        rule.runOnIdle {
            machine.updateSelection(0, SlintMotionRuntime.nowNanos)
            target.dependencyChanged(SlintMotionRuntime.nowNanos)
        }
        rule.runOnIdle { target.read() }
        val outTimes = csvInts(json.getString("out_times"))
        val outExpected = csvFloats(json.getString("out_values"))
        val outActual = sampleSeries(outTimes, { return target.read() })
        for (index in outActual.indices) assertClose("state out $index", outActual[index], outExpected[index])
    }

    // What: `timersTickAtIntervalsAndStopOnLeaveOrPause` compares timer ticks with Slint and checks disposal.
    // Why: a timer stops when its screen is gone and does not wake a phone with the screen off.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('timers tick and stop', () => { ... });
    // ```
    @Test
    fun timersTickAtIntervalsAndStopOnLeaveOrPause() {
        val intervalJson = motionMeasurements().getJSONObject("timer_interval.slint")
        val times = csvInts(intervalJson.getString("times"))
        val expectedCounts = csvInts(intervalJson.getString("counts"))
        var count = 0
        val running = mutableStateOf(true)
        val shown = mutableStateOf(true)
        val controller = SlintTimerController()
        rule.mainClock.autoAdvance = false
        rule.setContent {
            SlintMotionHost {
                if (shown.value) {
                    SlintTimerEffect(
                        intervalMs = { return 20f },
                        running = { return running.value },
                        controller = controller,
                        onTriggered = { count += 1 },
                    )
                }
            }
        }
        rule.waitForIdle()
        var current = 0
        for (index in times.indices) {
            // Wall time passing without frames must not fire a timer (screen off).
            if (index == 0) {
                Thread.sleep(60)
                if (count != 0) throw AssertionError("a timer fired without a frame: $count")
            }
            rule.mainClock.advanceTimeBy((times[index] - current).toLong())
            current = times[index]
            rule.waitForIdle()
            if (count != expectedCounts[index]) {
                throw AssertionError("timer at ${times[index]}ms expected ${expectedCounts[index]}, got $count")
            }
        }
        // Leaving composition stops the timer: further frames do not fire it.
        val stoppedAt = count
        rule.runOnIdle { shown.value = false }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(300)
        rule.waitForIdle()
        if (count != stoppedAt) throw AssertionError("a disposed timer fired: $count after $stoppedAt")
    }

    // What: `timerRestartAndStopMatchSlint` checks restart, stop and start imposed by the host.
    // Why: the player restarts timers from callbacks and expects the same firing times as Slint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('timer restart and stop', () => { ... });
    // ```
    @Test
    fun timerRestartAndStopMatchSlint() {
        val json = motionMeasurements().getJSONObject("timer_restart.slint")
        val times = csvInts(json.getString("times"))
        val expectedCounts = csvInts(json.getString("counts"))
        var count = 0
        val running = mutableStateOf(true)
        val controller = SlintTimerController()
        rule.mainClock.autoAdvance = false
        rule.setContent {
            SlintMotionHost {
                SlintTimerEffect(
                    intervalMs = { return 100f },
                    running = { return running.value },
                    controller = controller,
                    onTriggered = { count += 1 },
                )
            }
        }
        rule.waitForIdle()
        var current = 0
        for (frame in 1..times.size) {
            rule.mainClock.advanceTimeBy((times[frame - 1] - current).toLong())
            current = times[frame - 1]
            rule.waitForIdle()
            if (frame == 4) rule.runOnIdle { controller.restart() }
            if (frame == 14) rule.runOnIdle { running.value = false }
            if (frame == 15) rule.runOnIdle { running.value = true }
            if (frame == 4 || frame == 14 || frame == 15) rule.waitForIdle()
            if (count != expectedCounts[frame - 1]) {
                throw AssertionError("restart timer frame $frame expected ${expectedCounts[frame - 1]}, got $count")
            }
        }
    }

    // What: `animationTickFollowsTheFrameClock` checks the animation-tick builtin's elapsed milliseconds.
    // Why: a value drawn from animation-tick must advance with frames like Slint's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('animation tick follows the frame clock', () => { ... });
    // ```
    @Test
    fun animationTickFollowsTheFrameClock() {
        hostScreen {}
        val baseline = rule.runOnIdle { return@runOnIdle SlintMotionRuntime.animationTickMs() }
        rule.mainClock.advanceTimeBy(16)
        rule.waitForIdle()
        val after16 = rule.runOnIdle { return@runOnIdle SlintMotionRuntime.animationTickMs() }
        rule.mainClock.advanceTimeBy(100)
        rule.waitForIdle()
        val after116 = rule.runOnIdle { return@runOnIdle SlintMotionRuntime.animationTickMs() }
        val json = motionMeasurements().getJSONObject("animation_tick.slint")
        val expected = csvFloats(json.getString("tick_milliseconds"))
        assertClose("tick 0", baseline - baseline, expected[0])
        assertClose("tick 16", after16 - baseline, expected[1])
        assertClose("tick 116", after116 - baseline, expected[2])
    }

    // What: `runningAnimationRecomposesNothing` counts composable calls while a rectangle moves.
    // Why: an animated value read where it is placed must invalidate layout only, never recompose.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('running animation recomposes nothing', () => { ... });
    // ```
    @Test
    fun runningAnimationRecomposesNothing() {
        val target = mutableStateOf(0f)
        val track = newTrack(
            compute = { return target.value },
            spec = { return SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear) },
        )
        track.initialize { return target.value }
        var compositions = 0
        rule.mainClock.autoAdvance = false
        rule.setContent {
            SlintMotionHost {
                compositions += 1
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .offset {
                            val x = track.read()
                            return@offset IntOffset(x.roundToInt(), 0)
                        }
                        .testTag("moving"),
                )
            }
        }
        rule.waitForIdle()
        target.value = 100f
        rule.runOnIdle { track.read() }
        rule.waitForIdle()
        // Advance one frame so the loop is running, then reset the count.
        rule.mainClock.advanceTimeBy(16)
        rule.waitForIdle()
        val before = rule.onNodeWithTag("moving", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot.left
        compositions = 0
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        val after = rule.onNodeWithTag("moving", useUnmergedTree = true).fetchSemanticsNode().boundsInRoot.left
        if (after <= before) throw AssertionError("the animated rectangle did not move: $before -> $after")
        if (compositions != 0) throw AssertionError("a running animation recomposed $compositions times")
    }
}

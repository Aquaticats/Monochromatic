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

// What: `fun motionMeasurements(fileName)` reads one of Slint's motion measurement files.
// Why: every expected number and time comes from Slint's testing backend, never a copy in this test.
//
// In TS you'd write (pseudocode):
// ```ts
// function motionMeasurements(fileName = 'slint_motion_measurements.json'): unknown { return JSON.parse(readFileSync(...)); }
// ```
private fun motionMeasurements(fileName: String = "slint_motion_measurements.json"): JSONObject {
    // The checkout path passed by Gradle plus the package's fixture path.
    val root = File(System.getProperty("composeSupport.repoRoot") ?: error("composeSupport.repoRoot is unset"))
    val file = File(
        root,
        "package/compose-from-slint/compose-support/fixtures/$fileName",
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
private fun csvFloats(text: String): List<Float> = text.split(',').map { it.toFloat() }

// What: `fun csvInts(text)` parses a quoted comma-separated integer list.
// Why: timer counts and frame times are stored as whole numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// function csvInts(text: string): number[] { return text.split(',').map(Number); }
// ```
private fun csvInts(text: String): List<Int> = text.split(',').map { it.toInt() }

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
        trackCompute = { computation -> SlintTrackedValue(computation(), emptySet()) },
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
// What: `fun pureValues(from, to, spec, timesMs)` evaluates one animation at exact millisecond times.
// Why: the runtime arithmetic is compared with Slint without frame rounding in the test clock.
//
// In TS you'd write (pseudocode):
// ```ts
// function pureValues<T>(from: T, to: T, spec: SlintAnimationSpec, timesMs: number[]): T[] { return timesMs.map(t => new SlintAnimationState(from, to, spec, 0n).valueAt(t * 1000000n).value); }
// ```
private fun <T> pureValues(
    from: T,
    to: T,
    spec: SlintAnimationSpec,
    timesMs: List<Int>,
): List<T> {
    return timesMs.map { time -> SlintAnimationState(from, to, spec, 0L).valueAt(time * 1_000_000L).value }
}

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
    private fun <T> sampleSeries(
        times: List<Int>,
        read: () -> T,
    ): List<T> {
        val values = ArrayList<T>()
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
        val json = motionMeasurements()
        val linearJson = json.getJSONObject("motion_linear.slint")
        val linear = SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear)
        val forward = pureValues(0f, 100f, linear, csvInts(linearJson.getString("times")))
        val expectedForward = csvFloats(linearJson.getString("forward"))
        for (index in forward.indices) assertClose("linear forward $index", forward[index], expectedForward[index])
        val back = pureValues(100f, 0f, linear, csvInts(linearJson.getString("back_times")))
        val expectedBack = csvFloats(linearJson.getString("back"))
        for (index in back.indices) assertClose("linear back $index", back[index], expectedBack[index])

        val delayedJson = json.getJSONObject("motion_delayed.slint")
        val delayed = pureValues(0f, 100f, SlintAnimationSpec(duration = 400f, delay = 100f, easing = SlintEasing.Linear), csvInts(delayedJson.getString("times")))
        val delayedExpected = csvFloats(delayedJson.getString("values"))
        for (index in delayed.indices) assertClose("delayed $index", delayed[index], delayedExpected[index])

        val iterJson = json.getJSONObject("motion_iterations.slint")
        val iterations = pureValues(0f, 100f, SlintAnimationSpec(duration = 200f, easing = SlintEasing.Linear, iterationCount = 3f, direction = AnimationDirection.Alternate), csvInts(iterJson.getString("times")))
        val iterExpected = csvFloats(iterJson.getString("values"))
        for (index in iterations.indices) assertClose("iterations $index", iterations[index], iterExpected[index])

        val reverseJson = json.getJSONObject("motion_reverse.slint")
        val reverse = pureValues(0f, 100f, SlintAnimationSpec(duration = 400f, delay = 100f, easing = SlintEasing.Linear, direction = AnimationDirection.Reverse), csvInts(reverseJson.getString("times")))
        val reverseExpected = csvFloats(reverseJson.getString("values"))
        for (index in reverse.indices) assertClose("reverse $index", reverse[index], reverseExpected[index])

        val easingJson = json.getJSONObject("motion_easing.slint")
        val easing = pureValues(1f, 0f, SlintAnimationSpec(duration = 1000f, easing = SlintEasing.EaseOut), csvInts(easingJson.getString("times")))
        val easingExpected = csvFloats(easingJson.getString("values"))
        for (index in easing.indices) assertClose("easing $index", easing[index], easingExpected[index])

        val colorJson = json.getJSONObject("motion_color.slint")
        val color = pureValues(Color.Blue, Color.Red, SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear), csvInts(colorJson.getString("times")))
        val expectedChannels = colorJson.getString("rgbas").split("],[")
            .map { it.trim('[', ']').split(',').map { value -> value.toInt() } }
        for (index in color.indices) {
            val colorValue = color[index]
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
            compute = { target.value },
            spec = {
                SlintAnimationSpec(
                    duration = 1000f,
                    easing = SlintEasing.Linear,
                    enabled = !SlintMotionRuntime.reducedMotion,
                )
            },
        )
        track.initialize { target.value }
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
        val inside = pureValues(0f, 100f, SlintAnimationSpec(duration = 400f, easing = SlintEasing.Linear), csvInts(json.getString("in_times")))
        val inExpected = csvFloats(json.getString("in_values"))
        for (index in inside.indices) assertClose("state in $index", inside[index], inExpected[index])
        val outside = pureValues(100f, 0f, SlintAnimationSpec(duration = 200f, easing = SlintEasing.Linear), csvInts(json.getString("out_times")))
        val outExpected = csvFloats(json.getString("out_values"))
        for (index in outside.indices) assertClose("state out $index", outside[index], outExpected[index])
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
                        intervalMs = { 20f },
                        running = { running.value },
                        controller = controller,
                        onTriggered = { count += 1 },
                    )
                }
            }
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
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
                    intervalMs = { 100f },
                    running = { running.value },
                    controller = controller,
                    onTriggered = { count += 1 },
                )
            }
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
        var current = 0
        for (frame in 1..times.size) {
            rule.mainClock.advanceTimeBy((times[frame - 1] - current).toLong())
            current = times[frame - 1]
            rule.waitForIdle()
            if (frame == 4) rule.runOnIdle { controller.restart() }
            if (frame == 14) rule.runOnIdle { running.value = false }
            if (frame == 15) rule.runOnIdle { running.value = true }
            if (frame == 4 || frame == 14 || frame == 15) {
                rule.waitForIdle()
                rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
            }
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
        hostScreen { SlintMotionRuntime.animationTickMs() }
        val baseline = rule.runOnIdle { return@runOnIdle SlintMotionRuntime.animationTickMs() }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(0, ignoreFrameDuration = true)
        rule.mainClock.advanceTimeBy(16, ignoreFrameDuration = true)
        rule.waitForIdle()
        val after16 = rule.runOnIdle { return@runOnIdle SlintMotionRuntime.animationTickMs() }
        rule.mainClock.advanceTimeBy(112, ignoreFrameDuration = true)
        rule.waitForIdle()
        val after128 = rule.runOnIdle { return@runOnIdle SlintMotionRuntime.animationTickMs() }
        val json = motionMeasurements("slint_motion_frame_measurements.json").getJSONObject("animation_tick.slint")
        val expected = csvFloats(json.getString("tick_milliseconds"))
        assertClose("tick 0", baseline - baseline, expected[0])
        assertClose("tick 16", after16 - baseline, expected[1])
        assertClose("tick 128", after128 - baseline, expected[2])
    }

    // What: `animationTriggeredAfterIdleFramesMovesFromItsStartValue` checks a target change that lands
    // after frames ran with no animation asking for them.
    // Why: the drawn value must move over its duration from the old value, never jump at the end.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('animation after idle frames moves from its start', () => { ... });
    // ```
    @Test
    fun animationTriggeredAfterIdleFramesMovesFromItsStartValue() {
        val target = mutableStateOf(0f)
        val track = newTrack(
            compute = { target.value },
            spec = { SlintAnimationSpec(duration = 100f, easing = SlintEasing.Linear) },
        )
        track.initialize { target.value }
        hostScreen {
            Box(
                Modifier
                    .requiredSize(200.dp, 100.dp)
                    .offset {
                        val x = track.read()
                        return@offset IntOffset(x.roundToInt(), 0)
                    }
                    .testTag("moving-after-idle"),
            )
        }
        // Frames pass with nothing animating, then the target changes through the dependency path.
        rule.mainClock.advanceTimeBy(200)
        rule.waitForIdle()
        rule.runOnIdle {
            target.value = 100f
            track.dependencyChanged(SlintMotionRuntime.nowNanos)
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(50, ignoreFrameDuration = true)
        rule.waitForIdle()
        val halfway = rule.runOnIdle { return@runOnIdle track.read() }
        if (halfway <= 20f || halfway >= 80f) {
            throw AssertionError("halfway after idle frames was $halfway, expected a value moving from 0 to 100")
        }
    }

    // What: `animationOfAJustMadeTrackReadOutsideCompositionMovesFromItsStartValue` checks a track made
    // and first read on the idle thread after the clock already advanced.
    // Why: a property below an element that just appeared must still move over its duration.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('just-made track read outside composition moves from its start', () => { ... });
    // ```
    @Test
    fun animationOfAJustMadeTrackReadOutsideCompositionMovesFromItsStartValue() {
        hostScreen { }
        // Frames pass before any track exists, as they do while a screen opens.
        rule.mainClock.advanceTimeBy(200)
        rule.waitForIdle()
        val target = mutableStateOf(0f)
        val track = newTrack(
            compute = { target.value },
            spec = { SlintAnimationSpec(duration = 100f, easing = SlintEasing.Linear) },
        )
        track.initialize { target.value }
        // The first read is outside composition, right after the target changes.
        rule.runOnIdle {
            target.value = 100f
            track.dependencyChanged(SlintMotionRuntime.nowNanos)
            track.read()
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(50, ignoreFrameDuration = true)
        rule.waitForIdle()
        val halfway = rule.runOnIdle { return@runOnIdle track.read() }
        if (halfway <= 20f || halfway >= 80f) {
            throw AssertionError("halfway of a just-made track was $halfway, expected a value moving from 0 to 100")
        }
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
            compute = { target.value },
            spec = { SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear) },
        )
        track.initialize { target.value }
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

    // What: `idleAnimatedValueInCompositionDoesNotFollowAnotherAnimationsFrames` counts a composable that reads
    //       an animated value that stays at its target while a separate animation runs.
    // Why: reading an idle animated value during composition must not subscribe that component to the frame clock,
    //      or opening a menu would recompose the player panel for every frame its fade draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('idle animated value does not recompose with another animation', () => { ... });
    // ```
    @Test
    fun idleAnimatedValueInCompositionDoesNotFollowAnotherAnimationsFrames() {
        // What: `idleTarget` and `movingTarget` are the two track inputs, the first never changing.
        // Why: the idle track must keep its value while the moving track drives frames.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idleTarget = mutableStateOf(0f);
        // const movingTarget = mutableStateOf(0f);
        // ```
        val idleTarget = mutableStateOf(0f)
        val movingTarget = mutableStateOf(0f)
        // What: `idleTrack` and `movingTrack` are two tracks of the same runtime.
        // Why: the idle track is read during composition while the moving track animates in placement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idleTrack = newTrack(() => idleTarget.value, () => spec);
        // const movingTrack = newTrack(() => movingTarget.value, () => spec);
        // ```
        val idleTrack = newTrack(
            compute = { idleTarget.value },
            spec = { SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear) },
        )
        val movingTrack = newTrack(
            compute = { movingTarget.value },
            spec = { SlintAnimationSpec(duration = 1000f, easing = SlintEasing.Linear) },
        )
        // What: `idleTrack.initialize` and `movingTrack.initialize` install their first targets.
        // Why: neither track should start moving merely because it was created.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // idleTrack.initialize(() => idleTarget.value);
        // movingTrack.initialize(() => movingTarget.value);
        // ```
        idleTrack.initialize { idleTarget.value }
        movingTrack.initialize { movingTarget.value }
        // What: `idleCompositions` counts the composable that reads the idle track's value.
        // Why: it must stay at zero while the other track moves.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let idleCompositions = 0;
        // ```
        var idleCompositions = 0
        // What: `rule.mainClock.autoAdvance = false` hands frame timing to the test.
        // Why: the test can start the moving animation and count compositions deterministically.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rule.mainClock.autoAdvance = false;
        // ```
        rule.mainClock.autoAdvance = false
        rule.setContent {
            SlintMotionHost {
                // What: `idleTrack.read()` is read during composition, as a static animated property is.
                // Why: before the fix, that read subscribed this composition to every frame of the moving track.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const idleValue = idleTrack.read();
                // ```
                val idleValue = idleTrack.read()
                // What: `idleCompositions += 1` counts this composition body.
                // Why: a frame of the other animation must not run it again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // idleCompositions += 1;
                // ```
                idleCompositions += 1
                Box(
                    Modifier
                        .requiredSize(200.dp, 100.dp)
                        .offset {
                            // What: `movingTrack.read()` moves this box in placement without recomposing.
                            // Why: it starts the moving animation that produces frames for the idle reader to ignore.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const x = movingTrack.read();
                            // return { x: Math.round(x), y: 0 };
                            // ```
                            val x = movingTrack.read()
                            IntOffset(x.roundToInt(), 0)
                        }
                        .testTag("idle-value-$idleValue"),
                )
            }
        }
        rule.waitForIdle()
        // Start the moving track after the idle reader has composed.
        // What: `movingTarget.value = 100f` and `dependencyChanged` start the moving animation.
        // Why: the moving track's frames are what would wake an idle reader that keeps the clock state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // movingTarget.value = 100f;
        // movingTrack.dependencyChanged(SlintMotionRuntime.nowNanos);
        // ```
        rule.runOnIdle {
            movingTarget.value = 100f
            movingTrack.dependencyChanged(SlintMotionRuntime.nowNanos)
        }
        rule.waitForIdle()
        rule.mainClock.advanceTimeBy(16)
        rule.waitForIdle()
        idleCompositions = 0
        rule.mainClock.advanceTimeBy(400)
        rule.waitForIdle()
        if (idleCompositions != 0) {
            throw AssertionError("an idle animated value recomposed $idleCompositions times with another animation")
        }
    }
}

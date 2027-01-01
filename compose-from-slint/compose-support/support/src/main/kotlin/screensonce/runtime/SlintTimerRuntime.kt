// What: the Compose runtime for Slint's `Timer` element: an interval, a running switch, `restart()`, and a
// `triggered` callback that fires only while the screen is drawn.
// Why: a timer must stop when its screen leaves composition and must not wake a phone whose screen is off;
// driving it from `withFrameNanos` uses the display frame clock, which pauses with the screen and cancels with
// composition.
package screensonce.runtime

// What: `Composable`, `LaunchedEffect` and `rememberUpdatedState` attach the timer loop to composition.
// Why: the loop's lifetime is the timer element's presence on screen, and its callback stays current.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect, useRef } from '@compose/runtime';
// ```
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameNanos

// What: `class SlintTimerController` carries a timer's restart requests from generated code to its runtime loop.
// Why: `restart()` must reset the next firing time from the instant it was called, not from the next frame.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintTimerController { restartGeneration = 0; pendingRestartAtNanos: number | null = null; restart() { ... } }
// ```
class SlintTimerController {
    // Incremented on each `restart()` so the running effect restarts.
    var restartGeneration: Int by mutableStateOf(0)

    // Frame time when `restart()` was called, consumed by the next effect launch.
    internal var pendingRestartAtNanos: Long? = null

    // Whether the timer's first composition has happened, so the initial running state starts at zero.
    internal var firstComposition: Boolean = true

    // What: `fun restart()` asks the timer loop to restart now.
    // Why: generated `timer.restart()` lands here and keeps the next deadline anchored to the call instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // restart(): void { pendingRestartAtNanos = SlintMotionRuntime.nowNanos; restartGeneration += 1; }
    // ```
    fun restart() {
        pendingRestartAtNanos = SlintMotionRuntime.nowNanos
        restartGeneration += 1
    }
}

// What: `@Composable fun SlintTimerEffect(intervalMs, running, controller, onTriggered)` runs one Slint timer.
// Why: the timer element draws nothing; this effect is its whole behaviour while on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// function SlintTimerEffect(props: { intervalMs: () => number; running: () => boolean; controller: SlintTimerController; onTriggered: () => void }) { ... }
// ```
@Composable
fun SlintTimerEffect(
    // The timer's interval in milliseconds.
    intervalMs: () -> Float,
    // Whether the timer is running.
    running: () -> Boolean,
    // Holds restart requests.
    controller: SlintTimerController,
    // Called each time the interval elapses.
    onTriggered: () -> Unit,
) {
    // Keep the latest callback without restarting the timer whenever the lambda captures new state.
    val currentOnTriggered by rememberUpdatedState(onTriggered)
    // Read the timer switches in composition so changes restart the effect.
    val runningNow = running()
    val intervalNow = intervalMs()
    val generation = controller.restartGeneration
    // Only the first composition starts an already-running timer at time zero, as Slint's init does.
    val isFirstComposition = controller.firstComposition
    controller.firstComposition = false
    LaunchedEffect(runningNow, intervalNow, generation) {
        // A stopped timer does nothing until its running switch changes.
        if (!runningNow) return@LaunchedEffect
        // Convert the interval to frame nanoseconds.
        val intervalNanos = (intervalNow.coerceAtLeast(0f) * 1_000_000f).toLong()
        // A restart anchors the next fire at the call instant; a running switch waits for the next frame as Slint's
        // change handler does. A timer running at composition anchors at its init instant.
        val pendingRestart = controller.pendingRestartAtNanos
        controller.pendingRestartAtNanos = null
        val previousNow = SlintMotionRuntime.nowNanos
        val previousFrameStep = SlintMotionRuntime.lastFrameIntervalNanos
        val startNanos = when {
            generation > 0 && pendingRestart != null -> pendingRestart
            isFirstComposition -> SlintMotionRuntime.nowNanos
            else -> {
                val firstFrame = withFrameNanos { nanos ->
                    SlintMotionRuntime.observeFrame(nanos)
                    nanos
                }
                if (previousFrameStep > 0L) {
                    maxOf(previousNow + previousFrameStep, firstFrame - previousFrameStep)
                } else {
                    firstFrame
                }
            }
        }
        // Next deadline in frame nanoseconds.
        var nextFireNanos = startNanos + intervalNanos
        // Wait for frames while composition stays alive; screen off or disposal delivers none.
        while (true) {
            val now = withFrameNanos { nanos ->
                SlintMotionRuntime.observeFrame(nanos)
                nanos
            }
            if (now < nextFireNanos) continue
            // Slint fires a delayed timer once per frame update, then schedules the next interval from now.
            currentOnTriggered()
            nextFireNanos = now + intervalNanos
        }
    }
}

package screensonce.runtime

// What: `Composable` marks the timer effect wrapper called from generated trees.
// Why: the wrapper owns the state adapter while the compose-support runtime owns the timing loop.
//
// In TS you'd write (pseudocode):
// ```ts
// // @Composable decorator
// ```
import androidx.compose.runtime.Composable

// What: `open class TimerState : ItemState()` holds one written `Timer` element's properties and controls.
// Why: generated code binds `interval`, `running` and `triggered` on a field and calls `start()`, `stop()` and `restart()`.
//
// In TS you'd write (pseudocode):
// ```ts
// class TimerState extends ItemState { interval = new Prop(0); running = new Prop(true); triggered = new Cb(); }
// ```
open class TimerState : ItemState() {
    // Milliseconds between firings.
    val interval = Prop(0f)
    // Whether the timer currently fires; start and stop write it after the screen reads it.
    val running = Prop(true, true)
    // Fires whenever `interval` elapses while running.
    val triggered = Cb<() -> Unit>()
    // Carries `restart()` requests to the frame-clock loop.
    private val controller = SlintTimerController()

    // What: `fun start()` sets the timer running, as Slint's `timer.start()` does.
    // Why: a player long-press timer starts when the pointer goes down.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // start(): void { this.running.set(true); }
    // ```
    fun start() {
        running.set(true)
    }

    // What: `fun stop()` stops the timer, as Slint's `timer.stop()` does.
    // Why: releasing a pointer or finishing a one-shot action stops its timer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // stop(): void { this.running.set(false); }
    // ```
    fun stop() {
        running.set(false)
    }

    // What: `fun restart()` restarts a running timer from now.
    // Why: Slint's `timer.restart()` postpones the next firing by a full interval.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // restart(): void { if (this.running.value) this.controller.restart(); }
    // ```
    fun restart() {
        if (!running.value) return
        controller.restart()
    }

    // What: `internal fun timerController()` exposes the controller to the wrapper composable.
    // Why: the compose-support effect needs the restart requests without generated code knowing it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // timerController(): SlintTimerController { return this.controller; }
    // ```
    internal fun timerController(): SlintTimerController {
        return controller
    }
}

// What: `@Composable fun TimerEffect(state)` draws nothing and runs one generated `Timer` element.
// Why: a timer has no picture or place; its `LaunchedEffect` in the runtime is its whole presence on screen.
//
// In TS you'd write (pseudocode):
// ```ts
// @Composable function TimerEffect(state: TimerState) { SlintTimerEffect(() => state.interval.value, () => state.running.value, state.controller, () => state.triggered.f?.invoke()); }
// ```
@Composable
fun TimerEffect(state: TimerState) {
    SlintTimerEffect(
        intervalMs = { state.interval.value },
        running = { state.running.value },
        controller = state.timerController(),
        onTriggered = { state.triggered.f?.invoke() },
    )
}

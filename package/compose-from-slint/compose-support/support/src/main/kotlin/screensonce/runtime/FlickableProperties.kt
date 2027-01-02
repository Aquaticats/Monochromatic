package screensonce.runtime

// What: the property types and bar geometry shared by Slint's Flickable and ScrollView support.
// Why: generated bindings read and write these properties as Compose state while scroll state and bars read one shape.
//
// In TS you'd write (pseudocode):
// ```ts
// // Kotlin support file: FlickableProperty, FlickableLiveProperty, ScrollBarPolicy, FlickableScrollbarGeometry
// ```

// What: `androidx.compose.runtime.getValue` brings the `by` delegate operator for Compose state reads.
// Why: stored property values live in Compose state so readers recompose when they change.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.State` is the type of a value that Compose watches and that can only be read.
// Why: a written binding is kept as such a value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { State } from '@compose/runtime';
// ```
import androidx.compose.runtime.State
// What: `mutableStateOf` creates Compose state cells.
// Why: a changed Flickable property notifies only what reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf
// What: `setValue` brings the write delegate operator for Compose state.
// Why: property setters store new values in Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.setValue
// What: `max`, `min` and `roundToInt` compute bar range and thumb numbers.
// Why: Slint's scrollbar formula clamps and rounds to whole pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// import { max, min, roundToInt } from 'kotlin.math';
// ```
import kotlin.math.max
import kotlin.math.min
import kotlin.math.roundToInt

// What: `enum class ScrollBarPolicy` is Slint's ScrollBarPolicy of ScrollView.
// Why: a ScrollView's two bars show as needed, always or never.
//
// In TS you'd write (pseudocode):
// ```ts
// enum ScrollBarPolicy { AsNeeded, AlwaysOn, AlwaysOff }
// ```
enum class ScrollBarPolicy {
    // Show the bar only while the content is larger than the viewport.
    AsNeeded,
    // Show the bar even when the content fits.
    AlwaysOn,
    // Never draw the bar.
    AlwaysOff,
}

// What: `class FlickableCallback` holds one no-argument callback's handler.
// Why: Flickable's `flicked` and ScrollView's `scrolled` callbacks are optional functions.
//
// In TS you'd write (pseudocode):
// ```ts
// class FlickableCallback { f?: () => void = undefined; }
// ```
class FlickableCallback(
    // The installed handler, or null when nothing listens.
    var f: (() -> Unit)? = null,
)

// What: `class FlickableProperty<T>` is one writable Flickable property with a value, a binding and a setter.
// Why: interactive, mouse-drag-pan-enabled and ScrollView policies are read and written by generated code.
//
// In TS you'd write (pseudocode):
// ```ts
// class FlickableProperty<T> {
//   private stored: T; private binding?: () => T;
//   get value(): T { return this.binding ? this.binding() : this.stored; }
//   set value(v: T) { this.binding = undefined; this.stored = v; }
//   bind(f: () => T) { this.binding = f; }
//   set(v: T) { this.binding = undefined; this.stored = v; }
// }
// ```
class FlickableProperty<T>(
    // Initial value before any binding or write.
    initial: T,
) {
    // The value stored in Compose state.
    private var stored: T by mutableStateOf(initial)
    // The recomputing expression, or null when the value is stored.
    private var binding: (() -> T)? by mutableStateOf(null)
    // The changed callback handler, or null when the source writes none.
    private var changeHandler: (() -> Unit)? = null
    // The value the changed handler last ran with.
    private var lastChangeValue: T? = null
    // Whether a changed handler baseline exists.
    private var hasChangeBaseline: Boolean = false
    // Whether one changed check is already queued.
    private var changePending: Boolean = false

    // Reads the binding's value or the stored value.
    var value: T
        get() = binding?.invoke() ?: stored
        set(newValue) {
            binding = null
            stored = newValue
            scheduleChangeIfNeeded()
        }

    // Whether a generated binding currently supplies the value.
    fun hasBinding(): Boolean = binding != null

    // Installs a recomputing binding.
    fun bind(compute: () -> T) {
        binding = compute
    }

    // Writes a value, clearing any binding as Slint does.
    fun set(newValue: T) {
        binding = null
        stored = newValue
        scheduleChangeIfNeeded()
    }

    // Registers the written changed callback and takes the current value as its baseline.
    fun onChanged(handler: () -> Unit) {
        changeHandler = handler
        lastChangeValue = value
        hasChangeBaseline = true
    }

    // Reads a bound property with a changed callback during composition so its change is seen.
    fun observe() {
        if (!hasChangeBaseline || changeHandler == null) return
        if (value != lastChangeValue) scheduleChange()
    }

    // Queues the changed callback when a write differs from its baseline.
    private fun scheduleChangeIfNeeded() {
        if (changeHandler == null || !hasChangeBaseline) return
        if (value == lastChangeValue) return
        scheduleChange()
    }

    // Queues one later check of this property's changed callback.
    private fun scheduleChange() {
        if (changePending) return
        changePending = true
        SlintChangeQueue.schedule {
            changePending = false
            val current = value
            if (current != lastChangeValue) {
                lastChangeValue = current
                changeHandler?.invoke()
            }
        }
    }
}

// What: `class FlickableLiveProperty<T>` is a property whose value is a live runtime projection with optional binding and observers.
// Why: content-x, content-y, content-width and content-height read the live scroll state, follow written bindings,
// and tell `changed` handlers when the value moves.
//
// In TS you'd write (pseudocode):
// ```ts
// class FlickableLiveProperty<T> {
//   private binding?: () => T; private observers: (() => void)[] = [];
//   get value(): T { return this.binding ? this.binding() : this.read(); }
//   set value(v: T) { this.binding = undefined; this.write(v); }
//   observe(f: () => void) { this.observers.push(f); }
// }
// ```
class FlickableLiveProperty<T>(
    // Reads the live value when no binding is installed.
    private val read: () -> T,
    // Writes the value to the live runtime or stored fallback.
    private val write: (T) -> Unit,
    // Writes one animation frame straight into the live runtime without launching a coroutine.
    private val snapWrite: (T) -> Unit = write,
) {
    // The value of a written binding, or null when the live runtime supplies it. It is kept, because the height of a page's
    // content asks every element of the page.
    private var binding: State<T>? = null

    // The written expression behind `binding`, for the one reader that must not ask the kept value.
    private var workOut: (() -> T)? = null
    // The changed callback handler, or null when the source writes none.
    private var changeHandler: (() -> Unit)? = null
    // The value the changed handler last ran with.
    private var lastChangeValue: T? = null
    // Whether a changed handler baseline exists.
    private var hasChangeBaseline: Boolean = false
    // Whether one changed check is already queued.
    private var changePending: Boolean = false
    // The animation block written without a base binding, or null when assignments jump.
    private var animationSpec: (() -> SlintAnimationSpec)? = null
    // The running animation, or null when the live runtime supplies the value.
    private var animation: SlintAnimationState<T>? = null
    // The target a running animation moves to.
    private var animationTarget: T? = null
    // Whether the running animation was started while no frame loop read the clock, so it anchors on its first frame.
    private var anchorsOnFirstFrame: Boolean = false
    // The value the pending animation starts from.
    private var pendingFrom: T? = null
    // The animation settings evaluated when the value was assigned.
    private var pendingSpec: SlintAnimationSpec? = null
    // The clock time held when the pending animation started: no start time can precede it.
    private var pendingEarliestNanos: Long = 0L
    // The frame spacing held when the pending animation started, before the next tick replaces it.
    private var pendingFrameStepNanos: Long = 0L
    // The frame listener object kept private so the public property exposes no internal type.
    private val animationListener = object : SlintFrameListener {
        override fun onFrame(nowNanos: Long) {
            onAnimationFrame(nowNanos)
        }
    }

    // Reads the binding or the live runtime value, re-registering a running animation whose host left earlier.
    var value: T
        get() {
            if (animation != null && SlintMotionRuntime.hasHosts()) acquireAnimation()
            return binding?.value ?: read()
        }
        set(newValue) {
            binding = null
            assign(newValue)
        }

    // Whether a generated binding currently supplies the value.
    fun hasBinding(): Boolean = binding != null

    // Installs a written binding expression.
    fun bind(compute: () -> T) {
        binding = keptForEverybody(compute)
        workOut = compute
    }

    // What: `fun workedOutAnew()` answers the value without the one Compose keeps.
    // Why: the layout of the content reads the height and measures the content right after, which then takes its sizes. Compose
    // forgets a layout that reads a kept value while it changes: Settings kept a height without its last row, which nobody
    // could scroll to. Looking at the kept value again afterwards left a heading at its old place instead.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // workedOutAnew(): T { return this.binding ? this.workOut!() : this.value; }
    // ```
    fun workedOutAnew(): T = if (binding != null) workOut?.invoke() ?: value else value

    // Installs an animation block that animates assignments without pinning a binding.
    fun animate(spec: () -> SlintAnimationSpec) {
        animationSpec = spec
    }

    // Removes a written binding when a user action moves the property, as Slint does.
    fun clearBinding() {
        binding = null
        stopAnimation()
    }

    // Writes the value, clearing any binding.
    fun set(newValue: T) {
        binding = null
        assign(newValue)
    }

    // Stores or animates one written value when the source wrote an animate block.
    private fun assign(newValue: T) {
        val specFor = animationSpec
        if (specFor == null) {
            write(newValue)
            scheduleChangeIfNeeded()
            return
        }
        val spec = specFor()
        val from = value
        if (!spec.enabled || spec.duration <= 0f || spec.iterationCount == 0f) {
            animationTarget = newValue
            stopAnimation()
            snapWrite(newValue)
            scheduleChangeIfNeeded()
            return
        }
        animationTarget = newValue
        // When no frame loop was reading the clock, it holds an old frame time: anchor on the first frame instead.
        if (!SlintMotionRuntime.active) {
            anchorsOnFirstFrame = true
            pendingFrom = from
            pendingSpec = spec
            pendingEarliestNanos = SlintMotionRuntime.nowNanos
            pendingFrameStepNanos = SlintMotionRuntime.lastFrameIntervalNanos
            animation = null
            acquireAnimation()
            scheduleChangeIfNeeded()
            return
        }
        anchorsOnFirstFrame = false
        animation = SlintAnimationState(from, newValue, spec, SlintMotionRuntime.nowNanos)
        acquireAnimation()
        scheduleChangeIfNeeded()
    }

    // What: `fun acquireAnimation()` registers the frame listener when it is not already registered.
    // Why: a reset clears the runtime's registry, so a retained Flickable animation must register again when shown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // acquireAnimation(): void { if (SlintMotionRuntime.listensTo(animationListener)) return; SlintMotionRuntime.acquire(animationListener); }
    // ```
    private fun acquireAnimation() {
        if (SlintMotionRuntime.listensTo(animationListener)) return
        SlintMotionRuntime.acquire(animationListener)
    }

    // Moves the live value one animation frame and stops the clock when the target is reached.
    private fun onAnimationFrame(nowNanos: Long) {
        // Give a pending animation the start time its first frame implies.
        if (anchorsOnFirstFrame) {
            anchorsOnFirstFrame = false
            val from = pendingFrom
            val target = animationTarget
            val spec = pendingSpec
            if (from != null && target != null && spec != null) {
                val frameStep = if (pendingFrameStepNanos > 0L) pendingFrameStepNanos else SlintMotionRuntime.NOMINAL_FRAME_NANOS
                val startNanos = maxOf(pendingEarliestNanos, nowNanos - frameStep * SlintMotionRuntime.FRAME_REGISTRATION_LAG_FRAMES)
                animation = SlintAnimationState(from, target, spec, startNanos)
                pendingFrom = null
                pendingSpec = null
            }
        }
        val current = animation ?: return
        val sample = current.valueAt(nowNanos)
        snapWrite(sample.value)
        if (sample.finished) {
            val target = animationTarget
            stopAnimation()
            if (target != null) snapWrite(target)
            scheduleChangeIfNeeded()
        }
    }

    // Releases the frame clock when no animation is running.
    private fun stopAnimation() {
        animation = null
        anchorsOnFirstFrame = false
        pendingFrom = null
        pendingSpec = null
        if (!SlintMotionRuntime.listensTo(animationListener)) return
        SlintMotionRuntime.release(animationListener)
    }

    // Registers the written changed callback and takes the current value as its baseline.
    fun onChanged(handler: () -> Unit) {
        changeHandler = handler
        lastChangeValue = value
        hasChangeBaseline = true
    }

    // Reads a bound live property with a changed callback during composition so its change is seen.
    fun observe() {
        if (!hasChangeBaseline || changeHandler == null) return
        if (binding != null && value != lastChangeValue) scheduleChange()
    }

    // Runs the changed callback check after the runtime value moved.
    fun notifyChanged() {
        scheduleChangeIfNeeded()
    }

    // Queues the changed callback when the value differs from its baseline.
    private fun scheduleChangeIfNeeded() {
        if (changeHandler == null || !hasChangeBaseline) return
        if (value == lastChangeValue) return
        scheduleChange()
    }

    // Queues one later check of this property's changed callback.
    private fun scheduleChange() {
        if (changePending) return
        changePending = true
        SlintChangeQueue.schedule {
            changePending = false
            val current = value
            if (current != lastChangeValue) {
                lastChangeValue = current
                changeHandler?.invoke()
            }
        }
    }
}

// What: `data class FlickableScrollbarGeometry` holds one bar's range, thumb size and position.
// Why: drawing, dragging and hit testing of a ScrollView bar read the same numbers.
//
// In TS you'd write (pseudocode):
// ```ts
// type FlickableScrollbarGeometry = { range: number; scrollable: boolean; thumbLength: number; travel: number; fraction: number; thumbStart: number };
// ```
data class FlickableScrollbarGeometry(
    // How far the content can move in logical pixels.
    val range: Float,
    // Whether the content is larger than the viewport.
    val scrollable: Boolean,
    // Length of the drawn thumb in logical pixels.
    val thumbLength: Float,
    // Room the thumb can travel in logical pixels.
    val travel: Float,
    // How far down or right the content is, from 0 to 1.
    val fraction: Float,
    // Start of the thumb along its axis in logical pixels.
    val thumbStart: Float,
)

// What: `computeFlickableScrollbarGeometry` derives one bar's numbers from offset, content size and viewport.
// Why: Slint's scrollbar formula and the Compose bar must use the same range and thumb length.
//
// In TS you'd write (pseudocode):
// ```ts
// function computeFlickableScrollbarGeometry(offset: number, content: number, viewport: number, minThumb: number): FlickableScrollbarGeometry
// ```
internal fun computeFlickableScrollbarGeometry(
    offset: Float,
    content: Float,
    viewport: Float,
    minThumb: Float,
): FlickableScrollbarGeometry {
    // What: `finiteOffset`, `finiteContent` and `finiteViewport` turn an unmeasured length into zero.
    // Why: a content size or viewport bound to an assigned width or height before the first measure is not a number,
    // and the division, comparisons and rounding below fail on it.
    val finiteOffset = if (offset.isFinite()) offset else 0f
    val finiteContent = if (content.isFinite()) content else 0f
    val finiteViewport = if (viewport.isFinite()) viewport else 0f
    // How far the content can move, never negative.
    val range = max(0f, finiteContent - finiteViewport)
    // A bar is scrollable only when the range is visible.
    val scrollable = range > 0.5f && finiteViewport > 0f
    // The proportional thumb length, at least the minimum and at most the track.
    val measured = if (finiteContent > 0f) {
        min(finiteViewport, max(minThumb, (finiteViewport * finiteViewport / finiteContent).roundToInt() * 1f))
    } else {
        0f
    }
    // Hidden when not scrollable.
    val thumbLength = if (scrollable) measured else 0f
    // Room the thumb can travel.
    val travel = max(0f, finiteViewport - thumbLength)
    // Fraction of the range currently scrolled.
    val fraction = if (range > 0f) (-finiteOffset / range).coerceIn(0f, 1f) else 0f
    // Start of the thumb on its axis.
    val thumbStart = (travel * fraction).roundToInt() * 1f
    return FlickableScrollbarGeometry(range, scrollable, thumbLength, travel, fraction, thumbStart)
}

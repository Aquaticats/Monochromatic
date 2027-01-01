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
) {
    // A written binding expression, or null when the live runtime supplies the value.
    private var binding: (() -> T)? = null
    // The changed callback handler, or null when the source writes none.
    private var changeHandler: (() -> Unit)? = null
    // The value the changed handler last ran with.
    private var lastChangeValue: T? = null
    // Whether a changed handler baseline exists.
    private var hasChangeBaseline: Boolean = false
    // Whether one changed check is already queued.
    private var changePending: Boolean = false

    // Reads the binding or the live runtime value.
    var value: T
        get() = binding?.invoke() ?: read()
        set(newValue) {
            binding = null
            write(newValue)
            scheduleChangeIfNeeded()
        }

    // Whether a generated binding currently supplies the value.
    fun hasBinding(): Boolean = binding != null

    // Installs a written binding expression.
    fun bind(compute: () -> T) {
        binding = compute
    }

    // Removes a written binding when a user action moves the property, as Slint does.
    fun clearBinding() {
        binding = null
    }

    // Writes the value, clearing any binding.
    fun set(newValue: T) {
        binding = null
        write(newValue)
        scheduleChangeIfNeeded()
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
    // How far the content can move, never negative.
    val range = max(0f, content - viewport)
    // A bar is scrollable only when the range is visible.
    val scrollable = range > 0.5f && viewport > 0f
    // The proportional thumb length, at least the minimum and at most the track.
    val measured = if (content > 0f) {
        min(viewport, max(minThumb, (viewport * viewport / content).roundToInt() * 1f))
    } else {
        0f
    }
    // Hidden when not scrollable.
    val thumbLength = if (scrollable) measured else 0f
    // Room the thumb can travel.
    val travel = max(0f, viewport - thumbLength)
    // Fraction of the range currently scrolled.
    val fraction = if (range > 0f) (-offset / range).coerceIn(0f, 1f) else 0f
    // Start of the thumb on its axis.
    val thumbStart = (travel * fraction).roundToInt() * 1f
    return FlickableScrollbarGeometry(range, scrollable, thumbLength, travel, fraction, thumbStart)
}

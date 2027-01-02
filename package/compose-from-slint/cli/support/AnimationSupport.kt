package screensonce.runtime

// What: `java.lang.ref.WeakReference` lets the dependency registry point at a listener without keeping a whole
// generated state object alive after its screen leaves composition.
// Why: screens and tests create state objects freely, and a strong global listener list would leak them.
//
// In TS you'd write (pseudocode):
// ```ts
// // WeakRef is built in.
// ```
import java.lang.ref.WeakReference

// What: `java.util.WeakHashMap` is a map whose keys the garbage collector may remove while no one else holds them.
// Why: the dependency registry can key listeners by props that screens discard, without keeping those props alive.
//
// In TS you'd write (pseudocode):
// ```ts
// // WeakMap is built in.
// ```
import java.util.WeakHashMap

// What: `Box` and `layout` build a place whose bounds are read in the layout phase.
// Why: an animated x, y, width or height must not recompose the element that draws it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Box, layout } from '@compose/foundation/layout';
// ```
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.layout
import androidx.compose.ui.unit.Constraints
// What: `roundToInt` converts the scaled logical pixels of a deferred place to whole device pixels.
// Why: Compose's placement and measurement phases take integer pixels.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.round
// ```
import kotlin.math.roundToInt

// What: `interface SlintDependencyListener` is one generated binding or state selector that reacts when a prop it
// read changes.
// Why: an animation must start at the instant its target changes, even before the next frame reads the property.
//
// In TS you'd write (pseudocode):
// ```ts
// interface SlintDependencyListener { priority: number; dependencies: Set<unknown>; changed(nowNanos: number): void }
// ```
internal interface SlintDependencyListener {
    // State selectors run before animated bindings so transition specs see the new selected state.
    val slintListenerPriority: Int
    // The runtime objects this listener last read.
    var slintDependencies: Set<Any>
    // Called when one of those objects changed.
    fun slintDependencyChanged(nowNanos: Long)
}

// What: `object SlintPropTracking` records which generated props one binding reads and notifies its listeners on
// a prop write.
// Why: generated `Prop` values are Compose state, whose reads do not call back eagerly on a write.
//
// In TS you'd write (pseudocode):
// ```ts
// const propTracking = { track, register, recordRead, notifyChanged };
// ```
internal object SlintPropTracking {
    // The dependencies of the computation running on this thread, or null outside a tracked read.
    private var currentDependencies: MutableSet<Any>? = null

    // Listeners registered per dependency, held weakly.
    private val listenersByDependency: WeakHashMap<Any, MutableList<WeakReference<SlintDependencyListener>>> =
        WeakHashMap()

    // What: `fun recordRead(dependency)` adds one prop read during a tracked computation.
    // Why: a prop write can then notify the binding immediately.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordRead(dependency: unknown): void { currentDependencies?.add(dependency); }
    // ```
    fun recordRead(dependency: Any) {
        currentDependencies?.add(dependency)
    }

    // What: `fun track(compute)` runs a computation and returns its value with every prop it read.
    // Why: one wrapper records both direct and derived prop reads without the caller listing them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function track<T>(compute: () => T): SlintTrackedValue<T> { ... }
    // ```
    fun <T> track(compute: () -> T): SlintTrackedValue<T> {
        // Save an outer recorder so nested tracked reads merge into the outer result.
        val previous = currentDependencies
        val dependencies: MutableSet<Any> = LinkedHashSet()
        currentDependencies = dependencies
        try {
            // The reads are noted for the one who tracks, so neither an outer pass nor a kept value may answer here.
            val value = SlintLayoutReads.whileReading(compute)
            return SlintTrackedValue(value, dependencies)
        } finally {
            currentDependencies = previous
            previous?.addAll(dependencies)
        }
    }

    // What: `fun register(listener, dependencies)` attaches a weak listener reference to each dependency.
    // Why: later writes reach every animated binding and state selector that read the prop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function register(listener: SlintDependencyListener, dependencies: Set<unknown>): void { ... }
    // ```
    fun register(
        listener: SlintDependencyListener,
        dependencies: Set<Any>,
    ) {
        listener.slintDependencies = dependencies
        for (dependency in dependencies) {
            val list = listenersByDependency.getOrPut(dependency) { ArrayList() }
            if (list.none { it.get() === listener }) list.add(WeakReference(listener))
        }
    }

    // What: `fun notifyChanged(dependency)` tells listeners that read a prop that it changed.
    // Why: a target change starts its animation at the write instant rather than the next frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function notifyChanged(dependency: unknown): void { ... }
    // ```
    fun notifyChanged(dependency: Any) {
        // Every write of a property comes by here, so this is where a pass over the sizes learns of it.
        SlintLayoutReads.aValueWasWritten()
        val list = listenersByDependency[dependency] ?: return
        // Drop dead weak references and sort state selectors before animations.
        val snapshot = list.mapNotNull { it.get() }
            .filter { it.slintDependencies.contains(dependency) }
            .sortedBy { it.slintListenerPriority }
        val now = SlintMotionRuntime.nowNanos
        for (listener in snapshot) listener.slintDependencyChanged(now)
    }
}

// What: `class SlintAnimatedProp<T>` adapts one generated `Prop<T>` binding to the runtime animation engine.
// Why: `Prop` stays a small Compose state holder while animation tracks register for dependency changes.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintAnimatedProp<T> { constructor(compute: () => T, spec: () => SlintAnimationSpec) { ... } read(): T { ... } }
// ```
internal class SlintAnimatedProp<T>(
    // Computes the binding's target value.
    private val compute: () -> T,
    // Evaluates the `animate` settings when the target changes.
    spec: () -> SlintAnimationSpec,
) : SlintDependencyListener {
    // Animated bindings follow state selectors in notification order.
    override val slintListenerPriority: Int = 1

    // Dependencies recorded by the last evaluation.
    override var slintDependencies: Set<Any> = emptySet()

    // The pure animation track that computes values at frame times.
    private val engine: SlintAnimatedValue<T>

    // What:     `private var initialized` says whether the first target has been read.
    // Why:      the component's caller installs its input properties before the first drawing, and Slint takes the
    //           initial target from them without playing an animation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let initialized = false;
    // ```
    private var initialized: Boolean = false

    init {
        // The engine asks back into this listener when it learns which props its computation read.
        engine = SlintAnimatedValue(
            trackCompute = { computation -> SlintPropTracking.track(computation) },
            spec = spec,
            registerDependencies = { dependencies ->
                SlintPropTracking.register(this, dependencies)
            },
        )
    }

    // What:     `private fun initializeBeforeFirstRead()` installs the binding's first target on first use.
    // Why:      evaluating while the state is still being built would take default inputs and animate to the real ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function initializeBeforeFirstRead(): void {
    //   if (initialized) return;
    //   initialized = true;
    //   engine.initialize(compute);
    // }
    // ```
    private fun initializeBeforeFirstRead() {
        if (initialized) return
        initialized = true
        engine.initialize(compute)
    }

    // What: `fun read()` returns the value to show at the current frame.
    // Why: generated property reads call this instead of the plain binding lambda.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // read(): T { this.initializeBeforeFirstRead(); return this.engine.read(); }
    // ```
    fun read(): T {
        initializeBeforeFirstRead()
        return engine.read()
    }

    // What: `fun setConstantValue(newValue)` starts the written animation toward an assigned value.
    // Why: assigning a property with an `animate` block animates to the new value instead of jumping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setConstantValue(newValue: T): void { this.initializeBeforeFirstRead(); this.engine.setConstantValue(newValue); }
    // ```
    fun setConstantValue(newValue: T) {
        initializeBeforeFirstRead()
        engine.setConstantValue(newValue)
    }

    // What: `override fun slintDependencyChanged(nowNanos)` forwards a prop write to the track.
    // Why: the animation starts at the write instant with the new target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slintDependencyChanged(nowNanos: number): void { this.initializeBeforeFirstRead(); this.engine.dependencyChanged(nowNanos); }
    // ```
    override fun slintDependencyChanged(nowNanos: Long) {
        initializeBeforeFirstRead()
        engine.dependencyChanged(nowNanos)
    }
}

// What: `class SlintStateSelectionBinding` keeps one element state machine's selected state up to date.
// Why: state conditions are generated prop expressions, and transitions need the selected and previous state at
// the instant a condition changes.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintStateSelectionBinding { constructor(machine, selection) { ... } }
// ```
internal class SlintStateSelectionBinding(
    // The element's state machine updated by this binding.
    private val machine: SlintStateMachine,
    // Computes the selected state number from the written `when` conditions.
    private val selection: () -> Int,
) : SlintDependencyListener {
    // State selectors update before animated bindings so transition specs see the new state.
    override val slintListenerPriority: Int = 0

    // Dependencies recorded by the last evaluation.
    override var slintDependencies: Set<Any> = emptySet()

    init {
        // Install the initial selected state without treating it as a transition.
        val tracked = SlintPropTracking.track(selection)
        SlintPropTracking.register(this, tracked.dependencies)
        machine.updateSelection(tracked.value, SlintMotionRuntime.nowNanos)
    }

    // What: `override fun slintDependencyChanged(nowNanos)` re-evaluates the state conditions.
    // Why: one condition turning true or false selects another state at that instant.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // slintDependencyChanged(nowNanos: number): void { const tracked = track(this.selection); register(this, tracked.dependencies); this.machine.updateSelection(tracked.value, nowNanos); }
    // ```
    override fun slintDependencyChanged(nowNanos: Long) {
        val tracked = SlintPropTracking.track(selection)
        SlintPropTracking.register(this, tracked.dependencies)
        machine.updateSelection(tracked.value, nowNanos)
    }
}

// What: `@Composable fun SlintPlaced(x, y, width, height, content)` places an element whose bounds may animate.
// Why: reading its bounds inside `offset` and `layout` lambdas redraws or lays out only, never recomposes.
//
// In TS you'd write (pseudocode):
// ```ts
// function SlintPlaced(props: { x: () => number; y: () => number; width: () => number; height: () => number; children: any }) { ... }
// ```
@Composable
fun SlintPlaced(
    x: () -> Float,
    y: () -> Float,
    width: () -> Float,
    height: () -> Float,
    content: @Composable () -> Unit,
) {
    // Size and offset are read during layout, so a moving element redraws without recomposing the screen.
    val placeModifier = Modifier.layout { measurable, constraints ->
        // Both are read in one pass, so what they share is worked out once, and again when measuring changed something.
        readSizesThenMeasure(read = { width() to height() }) { (logicalWidth, logicalHeight) ->
            // What: a width or height that is not a number keeps the parent's constraints, while a finite one fixes that
            // axis to its written length no smaller than zero, so a written zero draws nothing.
            // Why: a placed element sized from an assigned width or height before the first measure is not a number, and
            // rounding that size would stop the layout; Slint draws nothing for a zero width or height.
            val minWidth = if (logicalWidth.isFinite()) (logicalWidth * density).roundToInt().coerceAtLeast(0) else constraints.minWidth
            val maxWidth = if (logicalWidth.isFinite()) minWidth else constraints.maxWidth
            val minHeight = if (logicalHeight.isFinite()) (logicalHeight * density).roundToInt().coerceAtLeast(0) else constraints.minHeight
            val maxHeight = if (logicalHeight.isFinite()) minHeight else constraints.maxHeight
            val placeable = measurable.measure(
                Constraints(minWidth = minWidth, maxWidth = maxWidth, minHeight = minHeight, maxHeight = maxHeight)
            )
            // Report a size inside the parent's bounds while the element keeps its written size and overflows as Slint does;
            // a placed node wider than its parent is otherwise shifted by half its overflow.
            layout(
                placeable.width.coerceIn(constraints.minWidth, constraints.maxWidth),
                placeable.height.coerceIn(constraints.minHeight, constraints.maxHeight),
            ) {
                // What: `logicalX` and `logicalY` are the placed coordinates, or zero when a coordinate is not a number.
                // Why: a place computed from an assigned width or height before the first measure is not a number, and
                // rounding it for the placement would stop the layout.
                var logicalX = Float.NaN
                var logicalY = Float.NaN
                SlintLayoutReads.whileReading {
                    logicalX = x()
                    logicalY = y()
                }
                val placedX = if (logicalX.isFinite()) (logicalX * density).roundToInt() else 0
                val placedY = if (logicalY.isFinite()) (logicalY * density).roundToInt() else 0
                placeable.place(placedX, placedY)
            }
        }
    }
    Box(modifier = placeModifier) {
        content()
    }
}

// What: `fun SlintStateMachineOf(machine)` reads an element's initialized state machine.
// Why: generated transition expressions address the nullable `stateInfo` field after its init assigns it.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintStateMachineOf(machine: SlintStateMachine | null): SlintStateMachine { if (machine == null) throw new Error('state machine used before init'); return machine; }
// ```
fun SlintStateMachineOf(machine: SlintStateMachine?): SlintStateMachine {
    // The state class init assigns the machine before any binding reads it.
    return machine ?: error("a state machine is initialized before its bindings")
}

// What: `fun SlintStateSelection(selection)` builds one element's state machine and its selection binding.
// Why: generated state classes assign the returned machine to `stateInfo` and keep the binding alive inside it.
//
// In TS you'd write (pseudocode):
// ```ts
// function SlintStateSelection(selection: () => number): SlintStateMachine { ... }
// ```
fun SlintStateSelection(selection: () -> Int): SlintStateMachine {
    val machine = SlintStateMachine()
    machine.selectionBinding = SlintStateSelectionBinding(machine, selection)
    return machine
}

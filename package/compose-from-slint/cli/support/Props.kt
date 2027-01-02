package screensonce.runtime

// What: `import androidx.compose.runtime.getValue` brings the `by` delegate operator for Compose state reads.
// Why: `Prop` stores its value in Compose state, so `by` needs this extension.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.getValue

// What: `import androidx.compose.runtime.compositionLocalOf` builds the composition local that carries SlintContext.
// Why: the host answers reach every generated component through one local without changing every composable signature.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createContext } from '@compose/runtime';
// ```
// What: `import androidx.compose.runtime.MutableState` names Compose's readable state-holder type.
// Why: a live `Prop` holds one state cell whose reads a composition observes, and a plain `Prop` holds none.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MutableState } from '@compose/runtime';
// ```
import androidx.compose.runtime.MutableState
// What: `import androidx.compose.runtime.State` names Compose's read-only state-holder type.
// Why: a cached binding holds the derived state whose reads a composition observes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { State } from '@compose/runtime';
// ```
import androidx.compose.runtime.State
import androidx.compose.runtime.compositionLocalOf

// What: `import androidx.compose.runtime.mutableStateOf` creates a Compose state cell whose reads are tracked.
// Why: a changed property recomposes only what reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `import androidx.compose.runtime.setValue` brings the `by` delegate operator for Compose state writes.
// Why: `Prop.value = x` must write through Compose state so readers are notified.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: Kotlin property delegation
// ```
import androidx.compose.runtime.setValue

// What: `import androidx.compose.ui.graphics.Color` is the colour type of the host's accent answer.
// Why: `AccentColor` reads a Slint colour and the support compares it with transparent.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import androidx.compose.ui.graphics.ImageBitmap` is a decoded picture Compose can draw.
// Why: the host's picture loader answers one, or null when it has none.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ImageBitmap } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.ImageBitmap

// What: `interface HostAnswers` holds what the device running the screen offers, filled in by each app.
// Why: a shared screen asks what the device offers and never which system it runs on; an answer of "not here"
// is the default, leaving the rest of the screen whole.
//
// In TS you'd write (pseudocode):
// ```ts
// interface HostAnswers { readonly textScale?: number; readonly rightToLeft?: boolean; readonly reducedMotion?: boolean; }
// ```
interface HostAnswers {
    // What: `val textScale: Float` is the system's text-size multiplier, 1 for the default size.
    // Why: texts follow the system size (D205), so support text multiplies font sizes by it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly textScale?: number;
    // ```
    val textScale: Float get() = 1f

    // What: `val rightToLeft: Boolean` is true when the device reads right to left.
    // Why: the plan mirrors layouts for right-to-left languages from the device answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly rightToLeft?: boolean;
    // ```
    val rightToLeft: Boolean get() = false

    // What: `val reducedMotion: Boolean` is true when the system asks for less motion.
    // Why: animations can then show their end state at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly reducedMotion?: boolean;
    // ```
    val reducedMotion: Boolean get() = false

    // What: `val accentColor: Color` is the system accent, or transparent where the device offers none.
    // Why: Slint's `SlintInternal.accent-color` reports the platform accent and transparent without one (D108, A3);
    // the host backs this answer with Compose state when the system accent can change while a screen runs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly accentColor?: Color;
    // ```
    val accentColor: Color get() = Color.Transparent

    // What: `val windowWidth: Float` is the window width in logical pixels, or NaN when the device does not say.
    // Why: a popup is clamped inside the window and a tooltip stays inside it; NaN leaves the authored place unclamped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly windowWidth?: number;
    // ```
    val windowWidth: Float get() = Float.NaN

    // What: `val windowHeight: Float` is the window height in logical pixels, or NaN when the device does not say.
    // Why: a popup is clamped inside the window and a tooltip stays inside it; NaN leaves the authored place unclamped.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly windowHeight?: number;
    // ```
    val windowHeight: Float get() = Float.NaN

    // What: `val hasHover: Boolean` is true when the device offers a pointer that can hover and rest.
    // Why: a device without a hovering pointer draws no tooltip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly hasHover?: boolean;
    // ```
    val hasHover: Boolean get() = false

    // What: `val insetLeft: Float` is the left system or gesture inset in logical pixels.
    // Why: a popup stays inside the safe area the system bars leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly insetLeft?: number;
    // ```
    val insetLeft: Float get() = 0f

    // What: `val insetRight: Float` is the right system or gesture inset in logical pixels.
    // Why: a popup stays inside the safe area the system bars leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly insetRight?: number;
    // ```
    val insetRight: Float get() = 0f

    // What: `val insetTop: Float` is the top system inset in logical pixels.
    // Why: a popup stays inside the safe area the system bars leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly insetTop?: number;
    // ```
    val insetTop: Float get() = 0f

    // What: `val insetBottom: Float` is the bottom system or keyboard inset in logical pixels.
    // Why: a popup stays inside the safe area the system bars and keyboard leave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly insetBottom?: number;
    // ```
    val insetBottom: Float get() = 0f

    // What: `val foldTop: Float` is the top of a lying fold band in window logical pixels, or NaN when none.
    // Why: a popup stays on the side of a lying fold it opened on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly foldTop?: number;
    // ```
    val foldTop: Float get() = Float.NaN

    // What: `val foldBottom: Float` is the bottom of a lying fold band in window logical pixels, or NaN when none.
    // Why: a popup stays on the side of a lying fold it opened on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly foldBottom?: number;
    // ```
    val foldBottom: Float get() = Float.NaN

    // What: `val foldLeft: Float` is the left of an upright fold band in window logical pixels, or NaN when none.
    // Why: a popup stays on the side of an upright fold it opened on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly foldLeft?: number;
    // ```
    val foldLeft: Float get() = Float.NaN

    // What: `val foldRight: Float` is the right of an upright fold band in window logical pixels, or NaN when none.
    // Why: a popup stays on the side of an upright fold it opened on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly foldRight?: number;
    // ```
    val foldRight: Float get() = Float.NaN

    // What: `val image: (String) -> ImageBitmap?` loads a picture file by name, or answers null.
    // Why: the host app knows where its pictures live; a screen with no loader still draws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly image?: (name: string) => ImageBitmap | undefined;
    // ```
    val image: (String) -> ImageBitmap? get() = { null }
}

// What: `class SlintContext` is the one value every generated composable receives: the platform answers.
// Why: a generated screen takes the device's answers from one place, so a test can pass made-up answers.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintContext { constructor(public host: HostAnswers = {}) {} }
// ```
class SlintContext(
    // What: `val host: HostAnswers = object : HostAnswers {}` is the device's answers, defaulting to all "not here".
    // Why: a screen with no host given still draws, with the plain defaults.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly host: HostAnswers = {};
    // ```
    val host: HostAnswers = object : HostAnswers {},
)

// What: `val LocalSlintContext` is the composition local carrying the device's answers to generated screens.
// Why: a test or app provides one `SlintContext` and every generated component reads host answers and reduced motion from it.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalSlintContext = createContext(new SlintContext());
// ```
val LocalSlintContext = compositionLocalOf { SlintContext() }

// What: `fun slintMutableStateOf(value)` creates one Compose state cell and counts it while measuring.
// Why: all generated support state cells pass one place so a measurement sees every cell it creates.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintMutableStateOf<T>(value: T) { SlintMeasurement.recordMutableState(); SlintLayoutReads.aStateWasMade(); return mutableStateOf(value); }
// ```
internal fun <T> slintMutableStateOf(value: T) = run {
    SlintMeasurement.recordMutableState()
    SlintLayoutReads.aStateWasMade()
    mutableStateOf(value)
}

// What: `object SlintPropEvaluations` counts binding lambda runs for a test while enabled.
// Why: a scroll must evaluate no binding whose inputs did not change, and a test needs that count.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintPropEvaluations = { enabled: false, counts: new Map<object, number>(), reset() {}, stop() {}, total() {}, of(prop) {} };
// ```
object SlintPropEvaluations {
    // What: `var enabled: Boolean = false` turns counting on only while one measured move runs.
    // Why: a disabled counter leaves ordinary screens with one branch per binding evaluation.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let enabled = false;
    // ```
    var enabled: Boolean = false

    // What: `var keepsLayoutInfo: Boolean` says whether an element keeps its layout info until an input changes.
    // Why: a test turns it off once to work out every size anew, and the kept sizes must be exactly those.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let keepsLayoutInfo = true;
    // ```
    var keepsLayoutInfo: Boolean = true

    // What: `private val counts = IdentityHashMap<Any, Long>()` counts evaluations per owning property.
    // Why: one test reads a chosen binding's count by its property object.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const counts = new Map<object, number>();
    // ```
    private val counts = java.util.IdentityHashMap<Any, Long>()

    // What: `private val observeCounts = IdentityHashMap<Any, Long>()` counts composition observes per property.
    // Why: an observe in the scroll measure shows how often a changed-callback property recomposes its scope.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const observeCounts = new Map<object, number>();
    // ```
    private val observeCounts = java.util.IdentityHashMap<Any, Long>()

    // What: `private val layoutHorizontalCounts = IdentityHashMap<Any, Long>()` counts horizontal layout-info runs per element.
    // Why: one first drawing's layout work is measured per element and pass.
    private val layoutHorizontalCounts = java.util.IdentityHashMap<Any, Long>()

    // What: `private val layoutVerticalCounts = IdentityHashMap<Any, Long>()` counts vertical layout-info runs per element.
    // Why: a height-for-width layout walks the tree vertically many times without a cache.
    private val layoutVerticalCounts = java.util.IdentityHashMap<Any, Long>()

    // What: `fun reset()` clears old counts and starts counting.
    // Why: each measured move starts from zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function reset() { counts.clear(); enabled = true; }
    // ```
    fun reset() {
        counts.clear()
        observeCounts.clear()
        layoutHorizontalCounts.clear()
        layoutVerticalCounts.clear()
        enabled = true
    }

    // What: `fun stop()` stops counting after one measured move.
    // Why: the test harness's own probes after the move must not add to the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function stop() { enabled = false; }
    // ```
    fun stop() {
        enabled = false
    }

    // What: `fun total()` returns the binding evaluations counted since `reset`.
    // Why: the test prints one total as well as per-property counts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function total() { return [...counts.values()].reduce((a, b) => a + b, 0); }
    // ```
    fun total(): Long = counts.values.sum()

    // What: `fun observed(owner)` returns one property's counted composition observes.
    // Why: its count shows how many times the property's observing scope composed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function observed(owner) { return observeCounts.get(owner) ?? 0; }
    // ```
    fun observed(owner: Any?): Long = observeCounts[owner] ?: 0L

    // What: `internal fun recordObserve(owner)` adds one composition observe to its owner's count.
    // Why: every property's `observe()` calls this while enabled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordObserve(owner) { observeCounts.set(owner, (observeCounts.get(owner) ?? 0) + 1); }
    // ```
    internal fun recordObserve(owner: Any) {
        observeCounts[owner] = (observeCounts[owner] ?: 0L) + 1L
    }

    // What: `fun layoutHorizontal(owner)` returns one element's horizontal layout-info runs.
    // Why: the test reports how many times each element worked out its horizontal budget.
    fun layoutHorizontal(owner: Any?): Long = layoutHorizontalCounts[owner] ?: 0L

    // What: `fun layoutVertical(owner)` returns one element's vertical layout-info runs.
    // Why: the test reports how many times each element worked out its vertical budget.
    fun layoutVertical(owner: Any?): Long = layoutVerticalCounts[owner] ?: 0L

    // What: `fun totalLayoutHorizontal()` returns every element's horizontal layout-info runs.
    // Why: the report shows the whole first drawing's horizontal work beside its worst elements.
    fun totalLayoutHorizontal(): Long = layoutHorizontalCounts.values.sum()

    // What: `fun totalLayoutVertical()` returns every element's vertical layout-info runs.
    // Why: the report shows the whole first drawing's vertical work beside its worst elements.
    fun totalLayoutVertical(): Long = layoutVerticalCounts.values.sum()

    // What: `fun countedLayoutOwners()` lists every element whose layout info ran during the measurement.
    // Why: the whole window's test prints the worst elements beside their horizontal and vertical run counts.
    fun countedLayoutOwners(): List<Any> {
        val owners = java.util.LinkedHashSet<Any>()
        owners.addAll(layoutHorizontalCounts.keys)
        owners.addAll(layoutVerticalCounts.keys)
        return owners.toList()
    }

    // What: `internal fun recordLayoutHorizontal(owner)` adds one horizontal layout-info run.
    // Why: every layout info computation calls it while a measurement is active.
    internal fun recordLayoutHorizontal(owner: Any) {
        layoutHorizontalCounts[owner] = (layoutHorizontalCounts[owner] ?: 0L) + 1L
    }

    // What: `internal fun recordLayoutVertical(owner)` adds one vertical layout-info run.
    // Why: every layout info computation calls it while a measurement is active.
    internal fun recordLayoutVertical(owner: Any) {
        layoutVerticalCounts[owner] = (layoutVerticalCounts[owner] ?: 0L) + 1L
    }

    // What: `fun of(owner)` returns one property's counted binding evaluations.
    // Why: a binding whose inputs stay still must show zero evaluations.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function of(owner) { return counts.get(owner) ?? 0; }
    // ```
    fun of(owner: Any?): Long = counts[owner] ?: 0L

    // What: `internal fun record(owner)` adds one evaluation to its owner's count.
    // Why: every binding runs through `Prop.value`, which calls this while enabled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function record(owner) { counts.set(owner, (counts.get(owner) ?? 0) + 1); }
    // ```
    internal fun record(owner: Any) {
        counts[owner] = (counts[owner] ?: 0L) + 1L
    }
}

// What: `object SlintLaterParts` says whether the state being built belongs to a part that is made while its window already
//       stands: an `if`, a row of a `for`, a popup or a tip.
// Why: a property of such a part starts with the value that holds when the part appears. A property of the window itself
//      starts with its written default, because the window is made before the app hands it anything.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintLaterParts = { depth: 0, get isMakingOne() { return this.depth > 0; }, begins() { this.depth++; }, ends() { this.depth--; } };
// ```
object SlintLaterParts {
    // How many such parts are being made, one inside the other.
    private var depth: Int = 0

    // True while the state of a later part is built.
    internal val isMakingOne: Boolean
        get() = depth > 0

    // Called as the first step of such a part's state.
    fun begins() {
        depth += 1
    }

    // Called as the last step of such a part's state.
    fun ends() {
        depth -= 1
    }
}

// What: `object SlintInitCode` keeps the `init =>` code of a part until the whole part is made, and runs it then.
// Why: in Slint such code sees the values its part gets from around it. A generated part makes the parts inside it first
//      and hands them their values and links afterwards, so code that ran at once saw only written defaults: Settings,
//      opened by going back from Licenses, never learned that the keyboard belongs on the Licenses row.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintInitCode = { making: 0, waiting: [] as (() => void)[], begins() {}, ends() {}, later(code) {}, afterMaking(make) {} };
// ```
object SlintInitCode {
    // How many parts are being made, one inside the other.
    private var partsBeingMade: Int = 0

    // Code of finished inner parts that waits for the outermost one, in the order Slint runs it: inner parts first.
    private var waiting: ArrayDeque<() -> Unit> = ArrayDeque()

    // Called as the first step of a state that makes other parts.
    fun begins() {
        partsBeingMade += 1
    }

    // Called as the last step of such a state. The outermost one runs everything that waited.
    fun ends() {
        partsBeingMade -= 1
        if (partsBeingMade == 0) runWaiting()
    }

    // Takes the `init =>` code of one element. Outside of any part being made, nothing is left to wait for.
    fun later(code: () -> Unit) {
        waiting.addLast(code)
        if (partsBeingMade == 0) runWaiting()
    }

    // Makes a part behind an `if`, a row of a `for` or the content of a popup. Its class extends the class of the part it
    // shows, and Kotlin finishes that class first, so only the place that makes the part knows when it is whole.
    fun <T> afterMaking(make: () -> T): T {
        // The count to return to when making the part fails.
        val before = partsBeingMade
        begins()
        // The finished part, with its values and links in place.
        val made = try {
            make()
        } catch (failure: Throwable) {
            partsBeingMade = before
            if (before == 0) waiting.clear()
            throw failure
        }
        ends()
        return made
    }

    // Runs what waited. Code that makes a part of its own fills a new queue, which that part empties itself.
    private fun runWaiting() {
        // The code to run now.
        val now = waiting
        waiting = ArrayDeque()
        for (code in now) code()
    }
}

// What: `object SlintLateWrites` wakes generated screens when a property without its own Compose state is written.
// Why: a property that no written code binds or changes keeps no state cell, and an unexpected later write still
// reaches the screen that read it.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintLateWrites = { version: state(0), bump() { version += 1; } };
// ```
object SlintLateWrites {
    // What: `var version: Int by slintMutableStateOf(0)` changes on each late write of a plain property.
    // Why: every read of a plain property reads it, so a late write reaches every reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let version = state(0);
    // ```
    var version: Int by slintMutableStateOf(0)
        // Only `bump` changes the version.
        private set

    // Number of the pass over the sizes that has read the version already.
    private var heededInPass: Int = 0

    // What: `fun heed()` reads the version for whoever reads a property, once for each pass over the sizes.
    // Why: Compose notes every read for its reader, and one pass reads some thousand properties for one and the same
    // layout. A part being composed is in no pass and reads the version each time.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // heed(): void { const pass = SlintLayoutReads.currentPass; if (pass !== 0 && pass === this.#heededInPass) return; this.#heededInPass = pass; this.version; }
    // ```
    fun heed() {
        val pass = SlintLayoutReads.currentPass
        if (pass != 0 && pass == heededInPass) return
        heededInPass = pass
        check(version >= 0) { "The version only grows." }
    }

    // What: `fun bump()` tells every reader of a plain property that a late write changed what it shows.
    // Why: a reader of a plain property subscribed to this one shared version instead of a per-property cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function bump() { SlintMeasurement.recordLateWrite(); version += 1; }
    // ```
    fun bump() {
        SlintMeasurement.recordLateWrite()
        version += 1
    }
}

// What: `class Prop<T>(initial: T, live: Boolean = false)` is one Slint property: a plain value, a live Compose
// state value, or a binding recomputed from what it reads.
// Why: every written property has one Kotlin type, while only a property the host can write or a dynamic value
// allocates a Compose state cell; a plain constant costs no cell and records no state read.
//
// In TS you'd write (pseudocode):
// ```ts
// class Prop<T> {
//   private stored: T; private storedState?: MutableState<T>; private binding?: () => T;
//   constructor(initial: T, live = false) { this.stored = initial; if (live) this.storedState = state(initial); }
//   get value(): T { return this.binding ? this.binding() : (this.storedState ? this.storedState.value : this.stored); }
//   set value(v: T) { this.binding = undefined; this.store(v); }
//   init(v: T) { this.binding = undefined; this.store(v); }
//   bind(compute: () => T) { this.binding = compute; }
//   set(v: T) { this.binding = undefined; this.store(v); }
// }
// ```
class Prop<T>(
    // What: `initial: T` is the value the property has before any binding or write.
    // Why: Slint properties always have a default, so a reader never sees an unset property.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // initial: T
    // ```
    initial: T,
    // What: `live: Boolean = false` says whether this property allocates its own Compose state cell now.
    // Why: a declared component or global property can be written at runtime, while a built-in element's constant
    // property needs no cell until something writes it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // live = false
    // ```
    live: Boolean = false,
    // What: `cachedBinding: Boolean = false` says whether a binding's value is kept in a Compose derived state.
    // Why: a scope reading an element's bound `visible` watches that derived state, so a sibling's change to the group tree cannot drop its wake-up.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // cachedBinding = false
    // ```
    private val cachedBinding: Boolean = false,
) {
    // What: `private var delegate: Prop<T>? = null` points this property to another property it is linked with.
    // Why: a two-way link makes two properties one; writes and reads follow the delegate chain to the property that
    // owns their shared value and binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private delegate: Prop<T> | undefined = undefined;
    // ```
    private var delegate: Prop<T>? = null

    // What: `private var externalRead` reads a linked property outside Prop, such as a list's content-y.
    // Why: a two-way link to a list's scroll offset must read the live list value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private externalRead: (() => T) | undefined = undefined;
    // ```
    private var externalRead: (() -> T)? = null

    // What: `private var externalWrite` sends a write to a linked property outside Prop.
    // Why: a two-way link to a list's scroll offset must move the list when the property is set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private externalWrite: ((v: T) => void) | undefined = undefined;
    // ```
    private var externalWrite: ((T) -> Unit)? = null

    // What: `private fun root(): Prop<T>` follows delegate links to the property that owns the shared state.
    // Why: every read and write of a linked property must reach the one side that keeps the value and binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private root(): Prop<T> { return this.delegate ? this.delegate.root() : this; }
    // ```
    private fun root(): Prop<T> {
        // Walk the link chain until a property with no delegate owns the state.
        var current = this
        // The next property in the link chain, or null at its end.
        var next = current.delegate
        while (next != null) {
            current = next
            next = current.delegate
        }
        // Hand back the property that owns the shared value and binding.
        return current
    }

    // What: `private var storedValue: T = initial` holds the plain value before any state cell exists.
    // Why: a property nobody binds or writes pays no Compose state cell at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private storedValue: T = initial;
    // ```
    private var storedValue: T = initial

    // What: `private var storedState: MutableState<T>?` holds the Compose state cell when this property is live.
    // Why: a live property needs a cell so a write after a read recomposes its readers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private storedState: MutableState<T> | undefined = live ? state(initial) : undefined;
    // ```
    private var storedState: MutableState<T>? = if (live) slintMutableStateOf(initial) else null

    // What: `private var binding: (() -> T)? = null` holds the recomputing expression, or null when the value is stored.
    // Why: a binding reruns whenever a property it reads changes; the inputs it reads carry the Compose state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private binding: (() -> T) | undefined = undefined;
    // ```
    private var binding: (() -> T)? = null

    // What: `private var bindingDerived: State<T>? = null` holds the derived state of a cached binding.
    // Why: a scope that reads the property observes one derived state instead of the states its binding reads directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private bindingDerived: State<T> | undefined = undefined;
    // ```
    private var bindingDerived: State<T>? = null

    // What: `private var workedOutInPass` is the number of the pass over the sizes in which `workedOutValue` was worked out.
    // Why: a property asks the one it is bound to, that one asks the next, and an expression may name one property twice. A
    // chain of ten such properties then asks a thousand times. Choosing a folder read 800,000 properties for 138 layouts.
    // One pass has one reader, and Compose has noted for it what the first answer rests on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // #workedOutInPass = 0;
    // ```
    private var workedOutInPass: Int = 0

    // The answer of the binding in that pass.
    private var workedOutValue: T = initial

    // What: `private var hasBinding: Boolean = false` says whether a binding is installed.
    // Why: every read of a plain stored property otherwise paid a state read to learn it has no binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hasBinding = false;
    // ```
    private var hasBinding: Boolean = false

    // What: `private var animatedTrack: SlintAnimatedProp<T>? = null` holds the running animation track.
    // Why: a `Prop` with an animation still holds its written binding in the track; a plain assignment clears it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private animatedTrack: SlintAnimatedProp<T> | undefined = undefined;
    // ```
    private var animatedTrack: SlintAnimatedProp<T>? = null

    // What: `private var hasAnimatedTrack: Boolean = false` says whether an animation track is installed.
    // Why: a plain stored property must not read an animation state on every access.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hasAnimatedTrack = false;
    // ```
    private var hasAnimatedTrack: Boolean = false

    // What: `private var animationVersionValue: Int = 0` counts binding and write changes for animated props.
    // Why: an animated or linked property needs a readable changed marker without paying for every plain prop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let animationVersionValue = 0;
    // ```
    private var animationVersionValue: Int = 0

    // What: `private var animationVersionState: MutableState<Int>? = null` is the Compose cell of that marker.
    // Why: only an animated or external-linked property subscribes readers to its version change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let animationVersionState: MutableState<number> | undefined = undefined;
    // ```
    private var animationVersionState: MutableState<Int>? = null

    // What: `private var hasBeenRead: Boolean = false` says whether any reader has read this property yet.
    // Why: a write before the first read needs no screen wake, and a later write bumps the late-write version.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let hasBeenRead = false;
    // ```
    private var hasBeenRead: Boolean = false

    // What: `private var changeHandler: (() -> Unit)? = null` holds the handler of a `changed` callback.
    // Why: Slint queues a property's changed callback for the next event-loop turn and runs it only if the value differs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private changeHandler?: () => void = undefined;
    // ```
    private var changeHandler: (() -> Unit)? = null

    // What: `private var lastChangeValue: T = initial` is the value at the last changed callback run.
    // Why: a value that returns to this value before the callback runs produces no callback, as Slint specifies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private lastChangeValue: T = initial;
    // ```
    private var lastChangeValue: T = initial

    // What: `private var hasChangeBaseline: Boolean = false` says whether a changed callback installed its baseline.
    // Why: the initial value of a property never triggers its changed callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private hasChangeBaseline = false;
    // ```
    private var hasChangeBaseline: Boolean = false

    // What: `private var changeBaselinePending: Boolean = false` says a binding or link replaced the value before any reader saw it.
    // Why: a child component registers its changed callback before its parent binds the property, so the first bound value must become the baseline without firing the callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private changeBaselinePending = false;
    // ```
    private var changeBaselinePending: Boolean = false

    // What: `private fun startWithFirstValueInALaterPart()` makes the first value read the baseline of the changed callback,
    //       when this property belongs to a part that is made while its window already stands.
    // Why: a page that opens takes the values that hold then, and none of them is a change. The window itself is made
    //      before the app hands it anything, so there the first value from the app is a change, as on the desktop:
    //      the seek row takes the time of a song that is already chosen from its changed callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private startWithFirstValueInALaterPart() { if (this.hasChangeBaseline && !this.hasBeenRead && SlintLaterParts.isMakingOne) this.changeBaselinePending = true; }
    // ```
    private fun startWithFirstValueInALaterPart() {
        if (hasChangeBaseline && !hasBeenRead && SlintLaterParts.isMakingOne) {
            changeBaselinePending = true
        }
    }

    // What: `private var changePending: Boolean = false` says whether a queued change check still waits.
    // Why: several assignments before the queued run collapse into one callback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private changePending = false;
    // ```
    private var changePending: Boolean = false

    // What: `fun makeLive()` gives a plain property its own Compose state cell.
    // Why: an element that records its window place or a support-written result needs its readers notified.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function makeLive() { const owner = root(); if (!owner.storedState) { owner.storedState = state(owner.storedValue); if (owner.hasBeenRead) SlintLateWrites.bump(); } }
    // ```
    fun makeLive() {
        // Give the property that owns the shared value its cell once.
        val owner = root()
        if (owner.storedState != null) {
            return
        }
        owner.storedState = slintMutableStateOf(owner.storedValue)
        // Readers that read the plain value before the cell existed must be told to read the cell.
        if (owner.hasBeenRead) {
            SlintLateWrites.bump()
        }
    }

    // What: `fun isConstantValue(expected)` says whether this plain property holds one constant value with no cell.
    // Why: an element whose opacity is the untouched default 1 needs no draw layer and no state read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function isConstantValue(expected: T): boolean { const o = root(); return !o.hasBinding && !o.hasAnimatedTrack && o.externalRead == null && o.storedState == null && o.storedValue == expected; }
    // ```
    fun isConstantValue(expected: T): Boolean {
        // The property that owns the shared value, binding and cell.
        val owner = root()
        return !owner.hasBinding && !owner.hasAnimatedTrack && owner.externalRead == null &&
            owner.storedState == null && owner.storedValue == expected
    }

    // What: `private fun readStored()` reads this property's stored value and records one state read when live.
    // Why: a plain stored property records no state read while a live property subscribes its reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function readStored(): T { const s = storedState; if (s) { recordStateRead(); return s.value; } return storedValue; }
    // ```
    private fun readStored(): T {
        // The Compose state cell, when this property is live.
        val state = storedState
        if (state != null) {
            // Count and read the live cell so its readers follow a later write.
            SlintMeasurement.recordStateRead()
            return state.value
        }
        return storedValue
    }

    // What: `private fun peekValue()` reads this property's current value without subscribing a reader.
    // Why: a changed callback's baseline and a support comparison read a value before any screen reader does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function peekValue(): T { const o = root(); if (!o.hasBinding && !o.hasAnimatedTrack && o.externalRead == null) return o.storedState ? o.storedState.value : o.storedValue; if (o.externalRead) return o.externalRead(); if (o.animatedTrack) return o.animatedTrack.read(); if (o.binding) return o.binding(); return o.storedState ? o.storedState.value : o.storedValue; }
    // ```
    private fun peekValue(): T {
        // Follow a two-way link only when this side has one.
        val owner = if (delegate == null) this else root()
        // A plain stored property needs no external, animation or binding lookup.
        if (!owner.hasBinding && !owner.hasAnimatedTrack && owner.externalRead == null) {
            val state = owner.storedState
            if (state != null) {
                return state.value
            }
            return owner.storedValue
        }
        // A link to a property outside Prop reads that property's live value.
        val externalRead = owner.externalRead
        if (externalRead != null) {
            return externalRead.invoke()
        }
        // An animated binding reads through its track.
        if (owner.hasAnimatedTrack) {
            val animated = owner.animatedTrack
            if (animated != null) {
                return animated.read()
            }
        }
        // A binding evaluates its expression without subscribing this read.
        if (owner.hasBinding) {
            val bound = owner.binding
            if (bound != null) {
                return bound.invoke()
            }
        }
        val state = owner.storedState
        if (state != null) {
            return state.value
        }
        return owner.storedValue
    }

    // What: `private fun storeValue(newValue, forceLate)` stores one value and says whether the shared late-write state must wake readers.
    // Why: a live property writes only its own Compose state, while a plain property written after a read needs a cell and one shared wake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function storeValue(newValue: T, forceLate: boolean): boolean {
    //   const s = storedState; if (s) { s.value = newValue; return forceLate && hasBeenRead; }
    //   const changed = storedValue !== newValue; storedValue = newValue;
    //   if (!hasBeenRead || (!changed && !forceLate)) return false;
    //   storedState = state(newValue); return true;
    // }
    // ```
    private fun storeValue(
        newValue: T,
        forceLate: Boolean,
    ): Boolean {
        // A live property notifies its own cell readers when the value changes.
        val state = storedState
        if (state != null) {
            state.value = newValue
            return forceLate && hasBeenRead
        }
        // Remember the plain value, so a later live upgrade starts from it.
        val changed = storedValue != newValue
        storedValue = newValue
        // A change nobody read yet keeps the plain field with no cell and no shared wake.
        if (!hasBeenRead || (!changed && !forceLate)) {
            return false
        }
        // The first late write gives the property its own cell, so later writes wake only its readers.
        storedState = slintMutableStateOf(newValue)
        return true
    }

    // What: `private fun storeForAnimation(newValue)` keeps the stored value current for an animated property without waking plain readers.
    // Why: an animated property's readers follow the animation version cell, not its stored value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function storeForAnimation(newValue: T) { storedValue = newValue; const s = storedState; if (s) s.value = newValue; }
    // ```
    private fun storeForAnimation(newValue: T) {
        // Keep the fallback value that a later removed animation or binding starts from.
        storedValue = newValue
        // Update the live cell when one exists, without a shared late-write wake.
        val state = storedState
        if (state != null) {
            state.value = newValue
        }
    }

    // What: `private fun bumpAnimationVersion()` advances the changed marker an animated or linked property reads.
    // Why: only an animated or external-linked property has that marker, and a write must reach its reader.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function bumpAnimationVersion() { animationVersionValue += 1; if (animationVersionState) animationVersionState.value = animationVersionValue; }
    // ```
    private fun bumpAnimationVersion() {
        animationVersionValue += 1
        val state = animationVersionState
        if (state != null) {
            state.value = animationVersionValue
        }
    }

    // What: `private fun ensureAnimationVersionState()` creates the changed-marker cell for an animated property.
    // Why: an animated or external-linked property reads the marker so its readers follow a changed binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function ensureAnimationVersionState() { if (!animationVersionState) animationVersionState = state(animationVersionValue); }
    // ```
    private fun ensureAnimationVersionState() {
        if (animationVersionState == null) {
            animationVersionState = slintMutableStateOf(animationVersionValue)
        }
    }

    // What: `private fun writeValue(newValue)` stores a new value, clears a binding and wakes readers.
    // Why: assigning `.value` and calling `.set(...)` follow the same Slint rules.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function writeValue(newValue: T) { clear binding; store newValue; notify; scheduleChangeIfNeeded(); }
    // ```
    private fun writeValue(newValue: T) {
        // Write through any two-way link to the property that owns the value.
        val owner = root()
        // A value replaced while its change baseline waited to be read keeps that previous value as the baseline.
        if (owner.changeBaselinePending) {
            owner.lastChangeValue = owner.peekValue()
            owner.changeBaselinePending = false
        }
        // A link to a property outside Prop sends the write there.
        val externalWrite = owner.externalWrite
        if (externalWrite != null) {
            externalWrite.invoke(newValue)
            owner.bumpAnimationVersion()
            SlintPropTracking.notifyChanged(owner)
            scheduleChangeIfNeeded()
            return
        }
        // An animated property animates to an assigned value with its written animation, as Slint does.
        val animated = owner.animatedTrack
        if (animated != null) {
            owner.storeForAnimation(newValue)
            owner.bumpAnimationVersion()
            animated.setConstantValue(newValue)
            SlintPropTracking.notifyChanged(owner)
            scheduleChangeIfNeeded()
            return
        }
        // Remember whether a binding or animation is being removed before clearing them.
        val wasBoundOrAnimated = owner.hasBinding || owner.hasAnimatedTrack
        // `binding = null` removes the recomputing expression.
        owner.binding = null
        // A new value discards the derived state of the old binding.
        owner.bindingDerived = null
        // The fast lookup now sees no binding or animation track.
        owner.hasBinding = false
        owner.animatedTrack = null
        owner.hasAnimatedTrack = false
        // The new value goes into the stored state or plain value.
        if (owner.storeValue(newValue, wasBoundOrAnimated)) {
            SlintLateWrites.bump()
        }
        if (owner.animationVersionState != null) {
            owner.bumpAnimationVersion()
        }
        // Tell animated bindings and state selectors that read this prop that it changed.
        SlintPropTracking.notifyChanged(owner)
        // A written value schedules its changed callback for later.
        scheduleChangeIfNeeded()
    }

    // What: `var value: T` reads the binding or the stored value, and writing it clears the binding.
    // Why: generated expressions read `prop.value`; writing a property in a callback stores the new value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get value(): T { return this.binding ? this.binding() : this.readStored(); }
    // set value(newValue: T) { this.binding = undefined; this.storeValue(newValue); }
    // ```
    var value: T
        // `get()` runs on every read, inside whatever Compose phase is reading.
        get() {
            // Follow a two-way link only when this side has one.
            val owner = if (delegate == null) this else root()
            // Remember that a later plain write must wake this property's readers.
            owner.hasBeenRead = true
            // A read during an animated or state-selection evaluation records the owner as a dependency.
            SlintPropTracking.recordRead(owner)
            // Every read subscribes to one shared state so every later write that lacks a cell of its own wakes it.
            SlintMeasurement.recordStateRead()
            SlintLateWrites.heed()
            // A plain stored property needs no external, animation or binding lookup.
            if (!owner.hasBinding && !owner.hasAnimatedTrack && owner.externalRead == null) {
                return owner.readStored()
            }
            // A link to a property outside Prop reads that property's live value.
            val externalRead = owner.externalRead
            if (externalRead != null) {
                // Subscribe to target assignments without reading a stale stored value.
                val version = owner.animationVersionState
                if (version != null) {
                    SlintMeasurement.recordStateRead()
                    check(version.value >= 0)
                }
                return externalRead.invoke()
            }
            // An animated binding reads through its track so the value moves at frame times.
            if (owner.hasAnimatedTrack) {
                val animated = owner.animatedTrack
                if (animated != null) {
                    // Subscribe to target assignments without reading the stored value on each frame.
                    val version = owner.animationVersionState
                    if (version != null) {
                        SlintMeasurement.recordStateRead()
                        check(version.value >= 0)
                    }
                    return animated.read()
                }
            }
            // Run a binding and count it while a measurement is active.
            if (owner.hasBinding) {
                val bound = owner.binding
                if (bound != null) {
                    val pass = SlintLayoutReads.currentPass
                    if (pass != 0 && pass == owner.workedOutInPass) {
                        return owner.workedOutValue
                    }
                    if (SlintPropEvaluations.enabled) SlintPropEvaluations.record(owner)
                    // A cached binding reads through one derived state, so its reader follows that state.
                    if (owner.cachedBinding) {
                        val derived = owner.bindingDerived ?: keptDerivedState(bound).also { owner.bindingDerived = it }
                        return derived.value
                    }
                    // A part being composed asks outside of any pass, so its question is a pass of its own.
                    if (pass == 0) {
                        return SlintLayoutReads.inItsOwnPass(bound)
                    }
                    val answer = bound.invoke()
                    owner.workedOutValue = answer
                    // The number is read again: a binding that wrote something has ended the pass it began in.
                    owner.workedOutInPass = SlintLayoutReads.currentPass
                    return answer
                }
            }
            return owner.readStored()
        }
        // `set(newValue)` stores the value and ends any binding, as writing a bound Slint property does.
        set(newValue) {
            writeValue(newValue)
        }

    // What: `fun init(initial: T)` installs a constant value written in the `.slint` file.
    // Why: a constant binding is evaluated once, not recomputed on every read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // init(initial: T) { this.binding = undefined; this.stored = initial; }
    // ```
    fun init(initial: T) {
        // Write through any two-way link to the property that owns the value.
        val owner = root()
        // A value replaced while its change baseline waited to be read keeps that previous value as the baseline.
        if (owner.changeBaselinePending) {
            owner.lastChangeValue = owner.peekValue()
            owner.changeBaselinePending = false
        }
        // Remember whether a binding or animation is being replaced.
        val wasBoundOrAnimated = owner.hasBinding || owner.hasAnimatedTrack
        // A constant replaces any binding.
        owner.binding = null
        // A constant discards the derived state of the old binding.
        owner.bindingDerived = null
        owner.hasBinding = false
        // A constant also replaces any animation track.
        owner.animatedTrack = null
        owner.hasAnimatedTrack = false
        // The constant becomes the stored value.
        if (owner.storeValue(initial, wasBoundOrAnimated)) {
            SlintLateWrites.bump()
        }
        if (owner.animationVersionState != null) {
            owner.bumpAnimationVersion()
        }
        // Notify anything that read this prop before the constant was installed.
        SlintPropTracking.notifyChanged(owner)
    }

    // What: `fun bind(compute: () -> T)` installs an expression the property recomputes when read.
    // Why: a binding such as `width: root.w * 2` follows `root.w`; Compose tracks reads inside `compute`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bind(compute: () => T) { this.binding = compute; }
    // ```
    fun bind(compute: () -> T) {
        // Install it on the property that owns the value, through any two-way link.
        val owner = root()
        // A plain binding replaces any animation track.
        owner.animatedTrack = null
        owner.hasAnimatedTrack = false
        // The closure becomes the source of this property's value.
        owner.binding = compute
        // A new binding discards the derived state of the old binding.
        owner.bindingDerived = null
        owner.hasBinding = true
        // A binding installed on an unread property with a changed callback makes its first bound value the baseline.
        owner.startWithFirstValueInALaterPart()
        if (owner.animationVersionState != null) {
            owner.bumpAnimationVersion()
        }
        // A live property carries its own cell, so syncing that cell wakes only this property's readers.
        val state = owner.storedState
        if (state != null) {
            if (owner.hasBeenRead) {
                state.value = compute.invoke()
            }
        } else if (owner.hasBeenRead) {
            // A binding installed after a read of a plain property wakes its readers through the shared state.
            SlintLateWrites.bump()
        }
        // A later binding can change what dependents evaluate to.
        SlintPropTracking.notifyChanged(owner)
    }

    // What: `fun linkTwoWay(other: Prop<T>)` makes this property and another one one shared property.
    // Why: Slint's `a <=> b` keeps `b`'s value and binding at the start and sends every later write to either side
    // to the same value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkTwoWay(other: Prop<T>) { const left = this.root(); const right = other.root(); if (left !== right) left.delegate = right; }
    // ```
    fun linkTwoWay(other: Prop<T>) {
        // Find the owning property on each side of the link.
        val left = root()
        // The right-hand property is the side whose value and binding Slint keeps.
        val right = other.root()
        // Linking an already shared property to itself changes nothing.
        if (left === right) {
            return
        }
        // A left side already linked to a list or field hands that link to the right side, so the chain stays one value.
        val externalRead = left.externalRead
        val externalWrite = left.externalWrite
        if (externalRead != null && externalWrite != null) {
            // The right side's current value wins at the start of the new link.
            val rightValue = right.value
            left.externalRead = null
            left.externalWrite = null
            right.externalRead = externalRead
            right.externalWrite = externalWrite
            externalWrite.invoke(rightValue)
        }
        // Point the left side at the right side, so every property linked to either shares the right side's state.
        left.delegate = right
        // A link installed on an unread property with a changed callback makes the linked value its baseline.
        left.startWithFirstValueInALaterPart()
        // A link installed after a read wakes the readers of the left side. Those of the right side keep their value, unless
        // the right side has just taken over the left side's list or field.
        if (left.hasBeenRead || (externalRead != null && right.hasBeenRead)) {
            SlintLateWrites.bump()
        }
        // Whoever read the left side before reads the right side's value from now on.
        SlintPropTracking.notifyChanged(left)
    }

    // What: `fun linkTwoWay(other: ListViewProperty<T>)` links this property with a list's live scroll property.
    // Why: Slint's `scroll-y <=> results.content-y` keeps the list offset and the page property one value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // linkTwoWay(other: ListViewProperty<T>) { const owner = this.root(); owner.externalRead = () => other.value; owner.externalWrite = (v) => other.set(v); }
    // ```
    fun linkTwoWay(other: ListViewProperty<T>) {
        // The property that owns this link's stored value and binding.
        val owner = root()
        // The marker readers read to follow a changed link.
        owner.ensureAnimationVersionState()
        // Reads follow the list's live offset.
        owner.externalRead = { other.value }
        // Writes move the list.
        owner.externalWrite = { value -> other.set(value) }
        // A link replaces any stored binding or animation on the left side.
        owner.binding = null
        owner.hasBinding = false
        owner.animatedTrack = null
        owner.hasAnimatedTrack = false
        owner.delegate = null
        owner.bumpAnimationVersion()
        // A link installed on an unread property with a changed callback makes the list's value its baseline.
        owner.startWithFirstValueInALaterPart()
        // Readers of the plain property before the link must follow the list's version cell from now on.
        if (owner.hasBeenRead) {
            SlintLateWrites.bump()
        }
        // Whoever read this property before follows the list from now on.
        SlintPropTracking.notifyChanged(owner)
    }

    // What: `fun bindAnimated(spec, compute)` installs a binding whose changes animate between values.
    // Why: a Slint property with an `animate` block binds an expression and starts an animation when its target changes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // bindAnimated(spec: () => SlintAnimationSpec, compute: () => T): void {
    //   this.binding = undefined;
    //   this.animatedTrack = new SlintAnimatedProp(compute, spec);
    // }
    // ```
    fun bindAnimated(
        spec: () -> SlintAnimationSpec,
        compute: () -> T,
    ) {
        // Install it on the property that owns the value, through any two-way link.
        val owner = root()
        // The marker readers read to follow a changed animation target.
        owner.ensureAnimationVersionState()
        // Remove the plain binding; the animation track holds the computation now.
        owner.binding = null
        owner.hasBinding = false
        // Build the track with the current value as its starting point.
        owner.animatedTrack = SlintAnimatedProp(compute, spec)
        owner.hasAnimatedTrack = true
        // An animation installed on an unread property with a changed callback makes its first value the baseline.
        owner.startWithFirstValueInALaterPart()
        owner.bumpAnimationVersion()
        // Readers of the plain or bound value before the animation must follow the version cell from now on.
        if (owner.hasBeenRead) {
            SlintLateWrites.bump()
        }
        // Tell anything that read this prop before the binding was installed that it changed.
        SlintPropTracking.notifyChanged(owner)
    }

    // What: `fun set(newValue: T)` writes a property from a callback or a state change.
    // Why: Slint's `something = value` assignment becomes `.set(...)` and drops any binding.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // set(newValue: T) { this.binding = undefined; this.stored = newValue; }
    // ```
    fun set(newValue: T) {
        // Store the value through the same path as assigning `.value`.
        writeValue(newValue)
    }

    // What: `fun onChanged(handler: () -> Unit)` installs a written `changed` callback on this property.
    // Why: the callback runs later, only when the value differs from the value at its last run.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onChanged(handler: () => void) { this.changeHandler = handler; this.lastChangeValue = this.value; this.hasChangeBaseline = true; }
    // ```
    fun onChanged(handler: () -> Unit) {
        // The written handler becomes the property's one changed callback.
        changeHandler = handler
        // The initial bound value is the baseline, so installing the callback fires nothing.
        lastChangeValue = peekValue()
        // The baseline now exists for later comparisons.
        hasChangeBaseline = true
    }

    // What: `fun observe()` reads a property with a changed callback so composition tracks its changes.
    // Why: a changed callback forces eager evaluation; reading it in composition re-evaluates a binding after a change.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // observe() { if (!this.hasChangeBaseline) return; if (this.value !== this.lastChangeValue) this.scheduleChange(); }
    // ```
    fun observe() {
        // Without a callback there is nothing to notify.
        if (!hasChangeBaseline || changeHandler == null) {
            return
        }
        // Count this composition's observe while a measurement is active.
        if (SlintPropEvaluations.enabled) SlintPropEvaluations.recordObserve(this)
        // A value from a binding installed before the first read becomes the baseline, not a change.
        if (changeBaselinePending) {
            lastChangeValue = value
            changeBaselinePending = false
            return
        }
        // A value different from the last run value queues the callback.
        if (value != lastChangeValue) {
            scheduleChange()
        }
    }

    // What: `private fun scheduleChangeIfNeeded()` queues the changed callback when a write differs from its baseline.
    // Why: a write inside a handler must be seen at once, while the changed callback runs in a later turn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scheduleChangeIfNeeded() { if (this.changeHandler !== undefined && this.hasChangeBaseline && this.value !== this.lastChangeValue) this.scheduleChange(); }
    // ```
    private fun scheduleChangeIfNeeded() {
        // Without a handler or baseline there is nothing to queue.
        if (changeHandler == null || !hasChangeBaseline) {
            return
        }
        // A value equal to the last run value needs no callback.
        if (value == lastChangeValue) {
            return
        }
        // Queue one check for this property.
        scheduleChange()
    }

    // What: `private fun scheduleChange()` queues one later check of this property's changed callback.
    // Why: multiple writes collapse to one run, and a run compares the latest value with the last run value.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // scheduleChange() { if (this.changePending) return; this.changePending = true; SlintChangeQueue.schedule(() => { this.changePending = false; const current = this.value; if (current !== this.lastChangeValue) { this.lastChangeValue = current; this.changeHandler?.(); } }); }
    // ```
    private fun scheduleChange() {
        // A queued check already covers this property.
        if (changePending) {
            return
        }
        // Mark the property as having one queued check.
        changePending = true
        // Give the queue a check that reads the latest value and runs the handler only when it differs.
        SlintChangeQueue.schedule {
            // The queued check has now run.
            changePending = false
            // Read the property's current value.
            val current = value
            // A reverted value produces no callback.
            if (current != lastChangeValue) {
                // Remember the value this run saw.
                lastChangeValue = current
                // Invoke the written handler.
                changeHandler?.invoke()
            }
        }
    }
}

// What: `class Cb<F>(var f: F? = null)` holds one Slint callback's handler.
// Why: a callback may be unset; generated code calls `cb.f?.invoke(...)` and the host app fills `f` in.
//
// In TS you'd write (pseudocode):
// ```ts
// class Cb<F extends Function> { f?: F; constructor(f?: F) { this.f = f; } }
// ```
class Cb<F>(
    // What: `var f: F? = null` is the installed handler, or null when nothing listens.
    // Why: a callback with no handler does nothing, as in Slint.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // f?: F = undefined;
    // ```
    var f: F? = null,
)

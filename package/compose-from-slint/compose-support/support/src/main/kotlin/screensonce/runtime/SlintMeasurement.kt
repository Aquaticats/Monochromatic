// What: the counters one measured opening of a generated screen records.
// Why: the tests count the work an opening creates without charging normal screens for counting.
package screensonce.runtime

// What: `object SlintMeasurement` counts objects and state reads for an opening measurement while enabled.
// Why: a test needs the work one opening creates and records, without charging normal screens for counting.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintMeasurement = { enabled: false, mutableStates: 0, derivedStates: 0, stateReads: 0, compositionLocals: 0, reset() {}, stop() {} };
// ```
// What: `data class TextLayoutRecord` is one text layout request with the characters, logical width and caller.
// Why: a measured scroll table names each row text, how often it was laid out and at which width.
//
// In TS you'd write (pseudocode):
// ```ts
// type TextLayoutRecord = { text: string; width: number; origin: string };
// ```
data class TextLayoutRecord(
    // The characters that were laid out.
    val text: String,
    // The logical width the text was offered, or positive infinity when unbounded.
    val width: Float,
    // The step that asked for the layout, such as a natural width, a height or the drawing.
    val origin: String,
)

object SlintMeasurement {
    // What: `var enabled: Boolean = false` turns counting on only while one measured opening runs.
    // Why: a disabled counter costs one branch and leaves every ordinary screen unchanged.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let enabled = false;
    // ```
    var enabled: Boolean = false

    // What: `var mutableStates: Long = 0` counts the Compose state cells created during the measured opening.
    // Why: one cell per Slint property was the main cost of a generated page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let mutableStates = 0;
    // ```
    var mutableStates: Long = 0

    // What: `var derivedStates: Long = 0` counts the derived state objects created during the measured opening.
    // Why: an element's layout info paid one derived state even when it was read only inside a measure pass.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let derivedStates = 0;
    // ```
    var derivedStates: Long = 0

    // What: `var stateReads: Long = 0` counts the Compose state reads recorded during the measured opening.
    // Why: a read of a property that never changes still subscribes its composition scope to a state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let stateReads = 0;
    // ```
    var stateReads: Long = 0

    // What: `var compositionLocals: Long = 0` counts the composition local values provided during the measured opening.
    // Why: a nested component provided values its parent had already supplied.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let compositionLocals = 0;
    // ```
    var compositionLocals: Long = 0

    // What: `var lateWrites: Long = 0` counts writes that had to wake the shared late-write state.
    // Why: a rare late write costs one shared wake, while frequent ones would wake every reader again and again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let lateWrites = 0;
    // ```
    var lateWrites: Long = 0

    // What: `lateWritePlaces` counts late writes by the line of code that made them.
    // Why: one late write wakes every reader of every property, so a test that finds one has to name where it comes from.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lateWritePlaces = new Map<string, number>();
    // ```
    private val lateWritePlaces: MutableMap<String, Long> = LinkedHashMap()

    // How many times a generated layout measured its children.
    var layoutsMeasured: Long = 0

    // How many times a layout read the sizes of its cells again after measuring.
    var sizesReadAgain: Long = 0

    // How many times such a second reading differed and asked for another measurement.
    var measuredAgain: Long = 0

    // What: `val compositions: MutableMap<String, Long>` counts compositions of each generated component while enabled.
    // Why: a scroll step must compose no part whose inputs stayed still, and a test reads the count by component name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const compositions = new Map<string, number>();
    // ```
    private val compositions: MutableMap<String, Long> = LinkedHashMap()

    // What: `val textLayoutRecords: MutableList<TextLayoutRecord>` keeps each text layout request made while enabled.
    // Why: a scroll test prints the per-text layout table and checks how many a new row asked for.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const textLayoutRecords: TextLayoutRecord[] = [];
    // ```
    private val textLayoutRecords: MutableList<TextLayoutRecord> = ArrayList()

    // What: `fun reset()` clears the counts and starts counting.
    // Why: each measured opening starts from zero.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function reset() { mutableStates = 0; derivedStates = 0; stateReads = 0; compositionLocals = 0; lateWrites = 0; enabled = true; }
    // ```
    fun reset() {
        mutableStates = 0
        derivedStates = 0
        stateReads = 0
        compositionLocals = 0
        lateWrites = 0
        lateWritePlaces.clear()
        layoutsMeasured = 0
        sizesReadAgain = 0
        measuredAgain = 0
        compositions.clear()
        compositionsInsideMeasuring = 0L
        textLayoutRecords.clear()
        enabled = true
    }

    // What: `fun stop()` stops counting after one measured opening.
    // Why: the test's own assertions must not add to the count.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function stop() { enabled = false; }
    // ```
    fun stop() {
        enabled = false
    }

    // What: `fun recordMutableState()` adds one created Compose state cell.
    // Why: the property and assigned-size holders call it when they allocate their cells.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordMutableState() { if (enabled) mutableStates += 1; }
    // ```
    fun recordMutableState() {
        if (enabled) mutableStates += 1
    }

    // What: `fun recordDerivedState()` adds one created derived state object.
    // Why: the layout-info holders call it when they allocate a derived state.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordDerivedState() { if (enabled) derivedStates += 1; }
    // ```
    fun recordDerivedState() {
        if (enabled) derivedStates += 1
    }

    // What: `fun recordStateRead()` adds one recorded Compose state read.
    // Why: every property read that subscribes a composition scope calls it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordStateRead() { if (enabled) stateReads += 1; }
    // ```
    fun recordStateRead() {
        if (enabled) stateReads += 1
    }

    // What: `fun recordCompositionLocals(count)` adds composition local values provided.
    // Why: each CompositionLocalProvider call states how many locals it supplies.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordCompositionLocals(count: number) { if (enabled) compositionLocals += count; }
    // ```
    fun recordCompositionLocals(count: Int) {
        if (enabled) compositionLocals += count
    }

    // What: `fun recordLateWrite()` adds one wake of the shared late-write state.
    // Why: the count shows whether normal screens and scrolling keep late writes rare.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordLateWrite() { if (enabled) lateWrites += 1; }
    // ```
    fun recordLateWrite() {
        if (!enabled) return
        lateWrites += 1
        // The first line that is not the property's own code.
        val place = Throwable().stackTrace.firstOrNull { line ->
            val name = line.className.substringAfterLast('.')
            !name.startsWith("Prop") && !name.startsWith("SlintLateWrites") && !name.startsWith("SlintMeasurement")
        }
        val named = if (place == null) "unknown" else "${place.className.substringAfterLast('.')}.${place.methodName}:${place.lineNumber}"
        lateWritePlaces[named] = (lateWritePlaces[named] ?: 0L) + 1L
    }

    // Answers where the late writes came from, with the count of each place.
    fun lateWritesByPlace(): Map<String, Long> = lateWritePlaces.toMap()

    // Counts one measurement of a generated layout.
    fun recordLayoutMeasured() {
        if (enabled) layoutsMeasured += 1
    }

    // Counts one second reading of the sizes, and whether it asked for another measurement.
    fun recordSizesReadAgain(differed: Boolean) {
        if (!enabled) return
        sizesReadAgain += 1
        if (differed) measuredAgain += 1
    }

    // What: `fun recordComposition(state)` adds one composition body run for the component whose state this is.
    // Why: every generated component calls it from its root wrapper, so it takes the state as it is
    //      and makes the component's name only while a measurement is active.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordComposition(state: object) {
    //   if (!enabled) return;
    //   const name = state.constructor.name.replace(/State$/, '');
    //   compositions.set(name, (compositions.get(name) ?? 0) + 1);
    // }
    // ```
    fun recordComposition(state: Any) {
        if (!enabled) {
            return
        }
        // Name of the component: its state class without the ending the generator gives it.
        val name = state.javaClass.simpleName.removeSuffix("State")
        compositions[name] = (compositions[name] ?: 0L) + 1L
    }

    // What: `var compositionsInsideMeasuring: Long` counts the components whose children were composed while measuring.
    // Why: each one costs a composition of its own, so a list row may have no more of them than it needs.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let compositionsInsideMeasuring = 0;
    // ```
    var compositionsInsideMeasuring: Long = 0L
        private set

    // What: `fun recordCompositionInsideMeasuring()` adds one such component.
    // Why: a generated component calls it where its container composes the children under the parent's bounds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordCompositionInsideMeasuring() { if (enabled) compositionsInsideMeasuring++; }
    // ```
    fun recordCompositionInsideMeasuring() {
        if (enabled) compositionsInsideMeasuring++
    }

    // What: `fun recordTextLayout(text, width, origin)` keeps one text layout request.
    // Why: a text laid out twice for one width costs a second StaticLayout, and a test counts those requests.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function recordTextLayout(text: string, width: number, origin: string) {
    //   if (enabled) textLayoutRecords.push({ text, width, origin });
    // }
    // ```
    fun recordTextLayout(text: String, width: Float, origin: String) {
        if (enabled) {
            textLayoutRecords.add(TextLayoutRecord(text = text, width = width, origin = origin))
        }
    }

    // What: `fun textLayouts()` returns every text layout request of the measured run.
    // Why: the scroll test prints the table and asserts a new row lays each text out once for its width.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function textLayouts(): TextLayoutRecord[] { return [...textLayoutRecords]; }
    // ```
    fun textLayouts(): List<TextLayoutRecord> = textLayoutRecords.toList()

    // What: `fun compositionCount(name)` returns one generated component's composition count.
    // Why: the scroll test asserts that a step within one row composes no component at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function compositionCount(name: string) { return compositions.get(name) ?? 0; }
    // ```
    fun compositionCount(name: String): Long = compositions[name] ?: 0L

    // What: `fun compositionCounts()` returns the generated components composed in the measured run.
    // Why: the test prints the whole table and checks that only new rows composed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function compositionCounts() { return Object.fromEntries(compositions); }
    // ```
    fun compositionCounts(): Map<String, Long> = compositions.toMap()
}

// What: lets a layout read the sizes of its cells, measure its children, and still be told when such a size changes later.
// Why: Compose 1.13.1 forgets the reader of a kept value (`derivedStateOf`) when a state is written during the same
// measurement, and a forgotten layout keeps the old sizes for good
// (`doc/troubleshooting/compose-1-13-1-forgets-a-layout-that-reads-a-derived-state-while-states-are-written.md`).
package screensonce.runtime

// What: `androidx.compose.runtime.snapshots.Snapshot` is one consistent view of every value Compose watches.
// Why: its number tells whether Compose has moved on since the sizes were read.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Snapshot } from '@compose/runtime';
// ```
import androidx.compose.runtime.snapshots.Snapshot

// What: `androidx.compose.runtime.mutableStateOf` holds a value Compose watches.
// Why: a layout that was made with an old size asks for a new measurement by changing such a value.
//
// In TS you'd write (pseudocode):
// ```ts
// import { mutableStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.mutableStateOf

// What: `object SlintLayoutReads` says whether a layout is reading sizes at this moment.
// Why: a kept size that comes out equal is no change for a layout, but counts as one for a part being composed. The kept
// value has to know which of the two is asking. Measuring and composing happen on one thread, so a counter is enough.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintLayoutReads = { depth: 0, get isReading() { return this.depth > 0; }, whileReading<R>(block: () => R): R { ... } };
// ```
object SlintLayoutReads {
    // How many such readings are going on, one inside the other.
    private var depth: Int = 0

    // Number of the pass over the sizes that goes on now, and 0 when none does.
    private var pass: Int = 0

    // How many passes there have been, which gives each its own number.
    private var passesBegun: Int = 0

    // How many values of elements have been written, which tells a pass that something changed inside it.
    private var valuesWritten: Int = 0

    // What: `var statesMade` counts the values Compose watches that our elements have made. `private set` lets only this
    // object change it.
    // Why: Compose reports no change of a value that is written in the same snapshot it was made in. A layout that made one
    // while reading has to look again itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // #statesMade = 0; get statesMade(): number { return this.#statesMade; }
    // ```
    var statesMade: Int = 0
        private set

    // True while a layout reads the sizes of its cells.
    val isReading: Boolean
        get() = depth > 0

    // Number of the pass that goes on now, and 0 when none does.
    val currentPass: Int
        get() = pass

    // Counts one value made by an element.
    fun aStateWasMade() {
        statesMade += 1
    }

    // What: `fun <R> inItsOwnPass(block)` runs `block` as one pass over the sizes and answers what it answers.
    // Why: an element remembers its size for the pass in which it was worked out. Compose notes what each reader has read,
    // so a size remembered for one reader would hide from the next what it depends on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // inItsOwnPass<R>(block: () => R): R { const outer = this.pass, before = this.valuesWritten; this.pass = this.#nextPass(); try { return block(); } finally { this.pass = outer === 0 || this.valuesWritten === before ? outer : this.#nextPass(); } }
    // ```
    fun <R> inItsOwnPass(block: () -> R): R {
        val outer = pass
        val writtenBefore = valuesWritten
        pass = nextPass()
        try {
            return block()
        } finally {
            // What was written in here may have changed what the outer pass remembers, so that one goes on under a new number.
            pass = if (outer == 0 || valuesWritten == writtenBefore) outer else nextPass()
        }
    }

    // Answers a number no pass has had.
    private fun nextPass(): Int {
        passesBegun += 1
        return passesBegun
    }

    // What: `fun aValueWasWritten()` makes the pass that goes on forget what it has worked out, by giving it a new number.
    // Why: a layout makes the rows of a repeated part while it reads, and that writes values another answer may rest on.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // aValueWasWritten(): void { this.valuesWritten++; if (this.pass !== 0) this.pass = this.#nextPass(); }
    // ```
    fun aValueWasWritten() {
        valuesWritten += 1
        if (pass != 0) pass = nextPass()
    }

    // What: `fun <R> whileReading(block)` runs `block` as a layout's reading and answers what it answers.
    // Why: `finally` takes the mark back also when a size cannot be worked out and throws.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // whileReading<R>(block: () => R): R { this.depth++; try { return block(); } finally { this.depth--; } }
    // ```
    fun <R> whileReading(block: () -> R): R {
        depth += 1
        try {
            return inItsOwnPass(block)
        } finally {
            depth -= 1
        }
    }
}

// What: `class SlintSizesOfOnePass` remembers the sizes one element has worked out in the pass that goes on, one for each
// width or height it was offered.
// Why: the elements around it ask for the same size several times in a pass, and each answer asks everything inside.
// A value kept by Compose (`derivedStateOf`) did this before. Compose walks its whole table of readers for each of those,
// so a page of some hundred elements took a second to open on a Snapdragon 835.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintSizesOfOnePass { #pass = 0; #infos = new Map<number, LayoutInfo>(); find(offered: number): LayoutInfo | undefined; keep(offered: number, info: LayoutInfo): void; }
// ```
class SlintSizesOfOnePass {
    // Number of the pass the sizes belong to.
    private var pass: Int = 0

    // How many sizes are remembered.
    private var count: Int = 0

    // What was offered each time, as raw bits, because `NaN` stands for "nothing offered" and is not equal to itself.
    private var offers: IntArray = IntArray(USUAL_OFFERS)

    // The size worked out for the offer at the same position.
    private var infos: Array<LayoutInfo?> = arrayOfNulls(USUAL_OFFERS)

    // Answers the size worked out for `offered` in this pass, or null when there is none.
    fun find(offered: Float): LayoutInfo? {
        if (pass != SlintLayoutReads.currentPass) return null
        val bits = offered.toRawBits()
        for (position in 0 until count) {
            if (offers[position] == bits) return infos[position]
        }
        return null
    }

    // Remembers `info` as the size for `offered`, and forgets the sizes of an earlier pass.
    fun keep(offered: Float, info: LayoutInfo) {
        if (pass != SlintLayoutReads.currentPass) {
            pass = SlintLayoutReads.currentPass
            count = 0
        }
        if (count == offers.size) {
            offers = offers.copyOf(count * 2)
            infos = infos.copyOf(count * 2)
        }
        offers[count] = offered.toRawBits()
        infos[count] = info
        count += 1
    }

    private companion object {
        // An element is offered nothing first and its real width or height after that.
        const val USUAL_OFFERS: Int = 2
    }
}

// What: `internal data class SlintSolvedCells` holds a layout's own size and the place of each of its cells, in logical
// pixels. `data` makes two of them equal when their contents are.
// Why: reading the sizes gives these three together, and measuring the children needs them together.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintSolvedCells = { width: number; height: number; placements: CellPlacement[] };
// ```
internal data class SlintSolvedCells(
    // Width of the layout itself.
    val width: Float,
    // Height of the layout itself.
    val height: Float,
    // Place and size of each cell, in the order of the children.
    val placements: List<CellPlacement>,
)

// What: `internal fun measureAgain()` makes a value, reads it for the layout that is measuring now, and changes it.
// Why: Compose measures a layout again when a value it read has changed, and a layout cannot measure its children twice in
// one go. The value is made on the spot, because hardly any measurement needs it.
// Gotcha: Compose reports no change of a value made in the same snapshot, as nobody else can have seen the old one.
// `Snapshot.notifyObjectsInitialized()` says that the value is finished, and what comes after it counts as a change.
//
// In TS you'd write (pseudocode):
// ```ts
// function measureAgain(): void {
//   const asked = mutableStateOf(false);
//   if (!asked.value) { Snapshot.notifyObjectsInitialized(); asked.value = true; }
// }
// ```
internal fun measureAgain() {
    val asked = mutableStateOf(false)
    if (!asked.value) {
        Snapshot.notifyObjectsInitialized()
        asked.value = true
    }
}

// What: `internal inline fun <R> readSizesThenMeasure(read, measure)` runs `read`, hands its answer to `measure`, and runs
// `read` once more when Compose started a new snapshot in between, or when reading made a value of its own. `inline` copies
// `measure` into the caller, so the children are measured there, where Compose allows it.
// Why: the height of a page's content is a kept value (`derivedStateOf`), and layouts read it. While children are measured
// they write their new sizes. Compose then asks every kept value whether it changed, and
// notes an unchanged one again for its reader, under the number of the new snapshot. At the end of the measurement it
// drops each note that does not carry the number the measurement began with (`clearObsoleteStateReads` in
// `SnapshotStateObserver.kt`). Reading again puts the right number back.
// Gotcha: the second reading also notes a size that changed while the children were measured, as a heading that learns
// only then that it needs two lines. Nobody would tell the layout afterwards, so a different answer asks for a new
// measurement here.
//
// In TS you'd write (pseudocode):
// ```ts
// function readSizesThenMeasure<R>(read: () => SlintSolvedCells, measure: (solved: SlintSolvedCells) => R): R {
//   const before = Snapshot.current.snapshotId, madeBefore = SlintLayoutReads.statesMade;
//   const solved = SlintLayoutReads.whileReading(read);
//   const madeOne = SlintLayoutReads.statesMade !== madeBefore;
//   const result = measure(solved);
//   const mayMiss = madeOne || Snapshot.current.snapshotId !== before;
//   if (mayMiss && !equals(SlintLayoutReads.whileReading(read), solved)) measureAgain();
//   return result;
// }
// ```
internal inline fun <R> readSizesThenMeasure(
    // Reads the sizes of the cells and works out every place. It is handed on as an object, so it is not copied in.
    noinline read: () -> SlintSolvedCells,
    // Measures the children at these places.
    measure: (SlintSolvedCells) -> R,
): R {
    SlintMeasurement.recordLayoutMeasured()
    // Number of the snapshot the sizes are read in.
    val before = Snapshot.current.snapshotId
    val madeBefore = SlintLayoutReads.statesMade
    val solved = SlintLayoutReads.whileReading(read)
    // A value made while reading and written by a child goes unreported in the same snapshot.
    val madeOne = SlintLayoutReads.statesMade != madeBefore
    val result = measure(solved)
    val mayMissAChange = madeOne || Snapshot.current.snapshotId != before
    if (mayMissAChange) {
        val differs = SlintLayoutReads.whileReading(read) != solved
        SlintMeasurement.recordSizesReadAgain(differs)
        if (differs) measureAgain()
    }
    return result
}

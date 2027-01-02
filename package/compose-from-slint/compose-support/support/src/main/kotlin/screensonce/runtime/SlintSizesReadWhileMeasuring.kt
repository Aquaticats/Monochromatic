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

    // True while a layout reads the sizes of its cells.
    val isReading: Boolean
        get() = depth > 0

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
            return block()
        } finally {
            depth -= 1
        }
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
// `read` once more when Compose started a new snapshot in between. `inline` copies `measure` into the caller,
// so the children are measured there, where Compose allows it.
// Why: while children are measured they write their new sizes. Compose then asks every kept value whether it changed, and
// notes an unchanged one again for its reader, under the number of the new snapshot. At the end of the measurement it
// drops each note that does not carry the number the measurement began with (`clearObsoleteStateReads` in
// `SnapshotStateObserver.kt`). Reading again puts the right number back. It works nothing out again: the sizes are kept.
// Gotcha: the second reading also notes a size that changed while the children were measured, as a heading that learns
// only then that it needs two lines. Nobody would tell the layout afterwards, so a different answer asks for a new
// measurement here.
//
// In TS you'd write (pseudocode):
// ```ts
// function readSizesThenMeasure<R>(read: () => SlintSolvedCells, measure: (solved: SlintSolvedCells) => R): R {
//   const before = Snapshot.current.snapshotId;
//   const solved = SlintLayoutReads.whileReading(read);
//   const result = measure(solved);
//   if (Snapshot.current.snapshotId !== before && !equals(SlintLayoutReads.whileReading(read), solved)) measureAgain();
//   return result;
// }
// ```
internal inline fun <R> readSizesThenMeasure(
    // Reads the sizes of the cells and works out every place. It is handed on as an object, so it is not copied in.
    noinline read: () -> SlintSolvedCells,
    // Measures the children at these places.
    measure: (SlintSolvedCells) -> R,
): R {
    // Number of the snapshot the sizes are read in.
    val before = Snapshot.current.snapshotId
    val solved = SlintLayoutReads.whileReading(read)
    val result = measure(solved)
    if (Snapshot.current.snapshotId != before && SlintLayoutReads.whileReading(read) != solved) {
        measureAgain()
    }
    return result
}

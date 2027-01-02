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

// What: `internal class SlintSolvedCells` holds a layout's own size and the place of each of its cells, in logical pixels.
// Why: reading the sizes gives these three together, and measuring the children needs them together.
//
// In TS you'd write (pseudocode):
// ```ts
// type SlintSolvedCells = { width: number; height: number; placements: CellPlacement[] };
// ```
internal class SlintSolvedCells(
    // Width of the layout itself.
    val width: Float,
    // Height of the layout itself.
    val height: Float,
    // Place and size of each cell, in the order of the children.
    val placements: List<CellPlacement>,
)

// What: `internal inline fun <R> readSizesThenMeasure(read, measure)` runs `read`, hands its answer to `measure`, and runs
// `read` once more when Compose started a new snapshot in between. `inline` copies both blocks into the caller, so no
// function object is made for each measurement.
// Why: while children are measured they write their new sizes. Compose then asks every kept value whether it changed, and
// notes an unchanged one again for its reader, under the number of the new snapshot. At the end of the measurement it
// drops each note that does not carry the number the measurement began with (`clearObsoleteStateReads` in
// `SnapshotStateObserver.kt`). Reading again puts the right number back. It works nothing out again: the sizes are kept.
// Gotcha: the second answer is not used. A size that did change has asked for a new measurement already.
//
// In TS you'd write (pseudocode):
// ```ts
// function readSizesThenMeasure<R>(read: () => SlintSolvedCells, measure: (solved: SlintSolvedCells) => R): R {
//   const before = Snapshot.current.snapshotId;
//   const result = measure(read());
//   if (Snapshot.current.snapshotId !== before) read();
//   return result;
// }
// ```
internal inline fun <R> readSizesThenMeasure(
    // Reads the sizes of the cells and works out every place.
    read: () -> SlintSolvedCells,
    // Measures the children at these places.
    measure: (SlintSolvedCells) -> R,
): R {
    // Number of the snapshot the sizes are read in.
    val before = Snapshot.current.snapshotId
    val result = measure(read())
    if (Snapshot.current.snapshotId != before) {
        read()
    }
    return result
}

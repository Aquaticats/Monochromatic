package screensonce.runtime

// What: `import androidx.compose.runtime.State` names the read-only holder of a value Compose readers observe.
// Why: callers keep the value this file makes and read it like any other Compose value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { State } from '@compose/runtime';
// ```
import androidx.compose.runtime.State

// What: `import androidx.compose.runtime.derivedStateOf` builds a value that is worked out again only when what it read changes.
// Why: this is the value that is kept.
//
// In TS you'd write (pseudocode):
// ```ts
// import { derivedStateOf } from '@compose/runtime';
// ```
import androidx.compose.runtime.derivedStateOf

// What: `import androidx.compose.runtime.neverEqualPolicy` is a rule by which two values never count as the same.
// Why: a part that is composed has to hear of each change of what a kept value was worked out from.
//
// In TS you'd write (pseudocode):
// ```ts
// import { neverEqualPolicy } from '@compose/runtime';
// ```
import androidx.compose.runtime.neverEqualPolicy

// What: `import androidx.compose.runtime.snapshots.Snapshot` is one consistent view of every value Compose watches.
// Why: its `PreexistingSnapshotId` marks a record that every view may read, however old the view is.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Snapshot } from '@compose/runtime';
// ```
import androidx.compose.runtime.snapshots.Snapshot

// What: `import androidx.compose.runtime.snapshots.StateObject` is the list of records behind a value Compose watches.
// Why: the record every view may read is put into that list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { StateObject } from '@compose/runtime';
// ```
import androidx.compose.runtime.snapshots.StateObject

// What: `private fun <T> derivedStateOfAnyAge(compute)` makes a value that is worked out again only when something it read has
// changed, and that every snapshot can read, also one that started before the value was made.
// Why: Compose numbers a new snapshot before it tells its observers what changed. An observer may ask for a value at that
// moment, and the composition that starts in the snapshot then meets a value it must not see: reading it throws.
// `mutableStateOf` avoids this with a first record under `Snapshot.PreexistingSnapshotId`, which every snapshot can see;
// `derivedStateOf` has no such record, so it gets one here, before anybody has read it.
//
// In TS you'd write (pseudocode):
// ```ts
// function derivedStateOfAnyAge<T>(compute: () => T): State<T> {
//   const state = derivedStateOf(neverEqualPolicy(), compute);
//   state.firstRecord = state.firstRecord.copyFor(Snapshot.PreexistingSnapshotId);
//   return state;
// }
// ```
private fun <T> derivedStateOfAnyAge(
    // Works the value out from the properties it reads.
    compute: () -> T,
): State<T> {
    val state = derivedStateOf(neverEqualPolicy(), compute)
    val records = state as StateObject
    records.prependStateRecord(records.firstStateRecord.create(Snapshot.PreexistingSnapshotId.toLong()))
    return state
}

// What: `private class KeptValue<T>(compute) : State<T>` keeps one value for the parts being composed, and works it out on the
// spot for a layout that measures.
// Why: a layout must not read a value Compose keeps. Compose 1.13.1 forgets a layout that read one while states are written
// (`doc/troubleshooting/compose-1-13-1-forgets-a-layout-that-reads-a-derived-state-while-states-are-written.md`), and it
// walks its whole table of readers for each. A part being composed is told of every change, also when the value comes out
// equal: Compose 1.13.1 otherwise drops the part's other reasons to compose again
// (`doc/troubleshooting/compose-1-13-1-loses-a-change-for-a-part-that-reads-plain-and-derived-states.md`).
//
// In TS you'd write (pseudocode):
// ```ts
// class KeptValue<T> implements State<T> {
//   constructor(private compute: () => T) {}
//   get value(): T { return isMeasuring() ? this.compute() : this.forComposing.value; }
// }
// ```
private class KeptValue<T>(
    // Works the value out from the properties it reads.
    private val compute: () -> T,
) : State<T> {
    // The value kept for parts being composed, made when the first one asks.
    private var forComposing: State<T>? = null

    // What: `override val value: T` answers each kind of reader in its own way.
    // Why: callers read one property and need not know who they are. Inside the kept value everything is read as a layout
    // reads it, so no kept value stands inside another.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get value(): T { ... }
    // ```
    override val value: T
        get() {
            if (SlintLayoutReads.isReading) {
                return compute()
            }
            val state = forComposing ?: derivedStateOfAnyAge { SlintLayoutReads.whileReading(compute) }.also {
                forComposing = it
            }
            return state.value
        }
}

// What: `internal fun <T> keptDerivedState(compute)` makes a kept value: see `KeptValue` for who sees which change.
// Why: sizes and visibility are kept, and both are read by layouts and by parts being composed.
//
// In TS you'd write (pseudocode):
// ```ts
// function keptDerivedState<T>(compute: () => T): State<T> { return new KeptValue(compute); }
// ```
internal fun <T> keptDerivedState(
    // Works the value out from the properties it reads.
    compute: () -> T,
): State<T> = KeptValue(compute)

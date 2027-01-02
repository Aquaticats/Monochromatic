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

// What: `internal fun <T> keptDerivedState(compute)` makes a value that is worked out again only when something it read has
// changed, and that every snapshot can read, also one that started before the value was made.
// Why: Compose numbers a new snapshot before it tells its observers what changed. An observer may ask for a value at that
// moment, and the composition that starts in the snapshot then meets a value it must not see: reading it throws.
// `mutableStateOf` avoids this with a first record under `Snapshot.PreexistingSnapshotId`, which every snapshot can see;
// `derivedStateOf` has no such record, so it gets one here, before anybody has read it.
//
// In TS you'd write (pseudocode):
// ```ts
// function keptDerivedState<T>(compute: () => T): State<T> {
//   const state = derivedStateOf(compute);
//   state.firstRecord = state.firstRecord.copyFor(Snapshot.PreexistingSnapshotId);
//   return state;
// }
// ```
internal fun <T> keptDerivedState(
    // Works the value out from the properties it reads.
    compute: () -> T,
): State<T> {
    val state = derivedStateOf(compute)
    val records = state as StateObject
    records.prependStateRecord(records.firstStateRecord.create(Snapshot.PreexistingSnapshotId.toLong()))
    return state
}

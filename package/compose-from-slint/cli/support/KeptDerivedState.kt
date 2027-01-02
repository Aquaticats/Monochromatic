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

// What: `import androidx.compose.runtime.structuralEqualityPolicy` is the usual rule: equal content is the same value.
// Why: a layout is measured again only when a size really differs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { structuralEqualityPolicy } from '@compose/runtime';
// ```
import androidx.compose.runtime.structuralEqualityPolicy

// What: `import androidx.compose.runtime.SnapshotMutationPolicy` is the type of such a rule.
// Why: the function that makes a kept value takes the rule as an argument.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SnapshotMutationPolicy } from '@compose/runtime';
// ```
import androidx.compose.runtime.SnapshotMutationPolicy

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

// What: `private fun <T> derivedStateOfAnyAge(policy, compute)` makes a value that is worked out again only when something it read has
// changed, and that every snapshot can read, also one that started before the value was made.
// Why: Compose numbers a new snapshot before it tells its observers what changed. An observer may ask for a value at that
// moment, and the composition that starts in the snapshot then meets a value it must not see: reading it throws.
// `mutableStateOf` avoids this with a first record under `Snapshot.PreexistingSnapshotId`, which every snapshot can see;
// `derivedStateOf` has no such record, so it gets one here, before anybody has read it.
//
// In TS you'd write (pseudocode):
// ```ts
// function derivedStateOfAnyAge<T>(policy: SnapshotMutationPolicy<T>, compute: () => T): State<T> {
//   const state = derivedStateOf(policy, compute);
//   state.firstRecord = state.firstRecord.copyFor(Snapshot.PreexistingSnapshotId);
//   return state;
// }
// ```
private fun <T> derivedStateOfAnyAge(
    // Says whether a value worked out anew counts as the old one.
    policy: SnapshotMutationPolicy<T>,
    // Works the value out from the properties it reads.
    compute: () -> T,
): State<T> {
    val state = derivedStateOf(policy, compute)
    val records = state as StateObject
    records.prependStateRecord(records.firstStateRecord.create(Snapshot.PreexistingSnapshotId.toLong()))
    return state
}

// What: `private class KeptValue<T>(compute) : State<T>` keeps one value and shows it with two faces: to a layout that
// measures, and to everybody else, which is a part being composed.
// Why: for a layout, a value that comes out equal is no change, which saves most of the measuring. A part being composed
// must not be told "no change": Compose 1.13.1 then drops its other reasons to compose again with it
// (`doc/troubleshooting/compose-1-13-1-loses-a-change-for-a-part-that-reads-plain-and-derived-states.md`). The label on
// the template field stayed on the wrong side, and the field stayed too low for its text, because of that (2027-01-02).
//
// In TS you'd write (pseudocode):
// ```ts
// class KeptValue<T> implements State<T> {
//   constructor(private compute: () => T) {}
//   get value(): T { return isMeasuring() ? this.forLayouts.value : this.forComposing.value; }
// }
// ```
private class KeptValue<T>(
    // Works the value out from the properties it reads.
    compute: () -> T,
) : State<T> {
    // The kept value itself. Whatever it reads in turn, it reads as a layout does, so one size is worked out once for both.
    private val forLayouts: State<T> = derivedStateOfAnyAge(structuralEqualityPolicy()) {
        SlintLayoutReads.whileReading(compute)
    }

    // The same value for a part being composed, made when the first one asks.
    private var forComposing: State<T>? = null

    // What: `override val value: T` hands out the face that fits the reader.
    // Why: callers read one property and need not know who they are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get value(): T { ... }
    // ```
    override val value: T
        get() {
            if (SlintLayoutReads.isReading) {
                return forLayouts.value
            }
            val state = forComposing ?: derivedStateOfAnyAge(neverEqualPolicy<T>()) { forLayouts.value }.also {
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

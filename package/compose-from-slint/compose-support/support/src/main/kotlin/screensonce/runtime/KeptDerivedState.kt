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

// What: `import androidx.compose.runtime.SnapshotMutationPolicy` is the type of such a rule, and `structuralEqualityPolicy` the
// one by which equal contents count as the same.
// Why: a layout is not to measure again for a height that came out equal.
//
// In TS you'd write (pseudocode):
// ```ts
// import { type SnapshotMutationPolicy, structuralEqualityPolicy } from '@compose/runtime';
// ```
import androidx.compose.runtime.SnapshotMutationPolicy
import androidx.compose.runtime.structuralEqualityPolicy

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
// function derivedStateOfAnyAge<T>(policy = neverEqualPolicy(), compute: () => T): State<T> {
//   const state = derivedStateOf(policy, compute);
//   state.firstRecord = state.firstRecord.copyFor(Snapshot.PreexistingSnapshotId);
//   return state;
// }
// ```
private fun <T> derivedStateOfAnyAge(
    // Says whether a value worked out anew counts as the old one. Parts being composed must hear of each.
    policy: SnapshotMutationPolicy<T> = neverEqualPolicy(),
    // Works the value out from the properties it reads.
    compute: () -> T,
): State<T> {
    val state = derivedStateOf(policy, compute)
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
            val state = forComposing ?: derivedStateOfAnyAge { SlintLayoutReads.whileReadingForAKeptState(compute) }.also {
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

// What: `private class ValueKeptForEverybody<T>(compute) : State<T>` keeps one value for layouts and for parts being composed.
// Why: working out how tall the content of a page is asks every element of the page, and the scrollbar asks for it in each
// frame of a scroll, for its place, its length and whether it shows. A layout that reads a value Compose keeps has to read it
// again at the end of its measuring, which `readSizesThenMeasure` does for every generated layout.
//
// In TS you'd write (pseudocode):
// ```ts
// class ValueKeptForEverybody<T> implements State<T> {
//   constructor(private compute: () => T) {}
//   get value(): T { return isMeasuring() ? this.forLayouts.value : this.forComposing.value; }
// }
// ```
private class ValueKeptForEverybody<T>(
    // Works the value out from the properties it reads.
    compute: () -> T,
) : State<T> {
    // The kept value itself, for which an equal result is no change.
    private val forLayouts: State<T> = derivedStateOfAnyAge(structuralEqualityPolicy()) { SlintLayoutReads.whileReadingForAKeptState(compute) }

    // The same value for parts being composed, which hear of every change.
    private val forComposing: State<T> = derivedStateOfAnyAge { forLayouts.value }

    // Hands out the face that fits the reader.
    override val value: T
        get() = if (SlintLayoutReads.isReading) forLayouts.value else forComposing.value
}

// What: `internal fun <T> keptForEverybody(compute)` makes such a value: see `ValueKeptForEverybody`.
// Why: it is for the few values that many ask for and that are dear to work out, as the height of a page's content.
//
// In TS you'd write (pseudocode):
// ```ts
// function keptForEverybody<T>(compute: () => T): State<T> { return new ValueKeptForEverybody(compute); }
// ```
internal fun <T> keptForEverybody(
    // Works the value out from the properties it reads.
    compute: () -> T,
): State<T> = ValueKeptForEverybody(compute)

// What: `class SlintSizesKeptForComposing(workOut)` keeps the sizes of one element for the parts being composed, one for each of
// the last few widths or heights offered.
// Why: several parts ask for the same size while they are composed, and each answer asks every element inside. They share
// one kept value here, and inside it everything is worked out as a layout does, so no kept value stands inside another.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintSizesKeptForComposing { constructor(private workOut: (offered: number) => LayoutInfo) {} of(offered: number): LayoutInfo; }
// ```
class SlintSizesKeptForComposing(
    // Works the size out for one width or height offered.
    private val workOut: (Float) -> LayoutInfo,
) {
    // What was offered, as raw bits, because `NaN` stands for "nothing offered" and is not equal to itself.
    private val offers: IntArray = IntArray(OFFERS_KEPT)

    // The kept size for the offer at the same position.
    private val sizes: Array<State<LayoutInfo>?> = arrayOfNulls(OFFERS_KEPT)

    // Position of the size that is given up next.
    private var oldest: Int = 0

    // Answers the size for `offered`.
    fun of(offered: Float): LayoutInfo {
        val bits = offered.toRawBits()
        for (position in sizes.indices) {
            val kept = sizes[position]
            if (kept != null && offers[position] == bits) return kept.value
        }
        val made = derivedStateOfAnyAge { SlintLayoutReads.whileReadingForAKeptState { workOut(offered) } }
        offers[oldest] = bits
        sizes[oldest] = made
        oldest = (oldest + 1) % OFFERS_KEPT
        return made.value
    }

    private companion object {
        // While a window changes its size, each frame offers another width; only the last few are worth keeping.
        const val OFFERS_KEPT: Int = 4
    }
}

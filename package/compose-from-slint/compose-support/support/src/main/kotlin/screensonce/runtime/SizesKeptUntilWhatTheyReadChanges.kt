// What: remembers sizes together with the states they were worked out from.
// Why: every layout of a page asks for the sizes of everything inside it. Compose wakes a layout only for what that layout
//      has read itself, so a size worked out for the page could not serve the group inside it, and each level worked all of
//      them out anew: opening Settings read four hundred thousand properties. Now the next level reads the states of a
//      remembered size again, which wakes it as before, and works nothing out while they are the same.
package screensonce.runtime

// What: `State` is anything of Compose with a value that can change. `Snapshot.observe` tells which of them a block reads.
// Why: both together say what a size depends on, without any part of it having to list that.
//
// In TS you'd write (pseudocode):
// ```ts
// import { State, Snapshot } from '@compose/runtime';
// ```
import androidx.compose.runtime.State
import androidx.compose.runtime.snapshots.Snapshot
import java.util.Collections
import java.util.IdentityHashMap

// What: `object SlintReadsNoted` lists the states read by the working out that goes on now, oldest first.
// Why: a size takes the part of the list that was written while it was worked out. One list for all avoids an observer of
//      its own for every element.
//
// In TS you'd write (pseudocode):
// ```ts
// const SlintReadsNoted = { states: [] as unknown[], noting(block) {}, since(start: number) {}, apart(block) {} };
// ```
internal object SlintReadsNoted {
    // The states read so far; only the first `count` places are in use.
    private var states: Array<Any?> = arrayOfNulls(STATES_AT_FIRST)

    // How many states are noted.
    private var count: Int = 0

    // How many were ever noted since the list was last emptied, so nothing stays held for longer.
    private var highest: Int = 0

    // Whether somebody notes what is read now.
    private var noting: Boolean = false

    // States met already while a long part of the list is made free of repetitions.
    private val met: MutableSet<Any> = Collections.newSetFromMap(IdentityHashMap())

    // Told of each state that is read.
    private val note: (Any) -> Unit = { state -> add(state) }

    // The place where the next state will be noted.
    val place: Int
        get() = count

    // Notes one state.
    private fun add(state: Any) {
        if (count == states.size) states = states.copyOf(count * 2)
        states[count] = state
        count += 1
        if (count > highest) highest = count
    }

    // Notes the states of a size that was asked again and found unchanged.
    fun addAll(read: Array<Any?>) {
        for (state in read) add(state ?: continue)
    }

    // Notes what [block] reads. Inside another such block its reads belong to that one too.
    fun <R> noting(block: () -> R): R = if (noting) block() else apart(block)

    // Notes what the working out of a state that Compose keeps reads. Whoever reads that state depends on it alone, so what
    // it reads in turn is taken off the list again.
    fun <R> apart(block: () -> R): R {
        val start = count
        val outside = noting
        noting = true
        try {
            return Snapshot.observe(readObserver = note, block = block)
        } finally {
            noting = outside
            count = start
            if (!outside) {
                states.fill(null, 0, highest)
                highest = 0
            }
        }
    }

    // The states noted from [start] on, each once, or null when one of them has no value that can be compared later. The
    // list keeps them in this short form.
    fun since(start: Int): Array<Any?>? {
        var kept = start
        val long = count - start > FEW_STATES
        for (position in start until count) {
            val state = states[position] ?: continue
            if (state !is State<*>) {
                met.clear()
                return null
            }
            val isNew = if (long) met.add(state) else isMissingBetween(start, kept, state)
            if (isNew) {
                states[kept] = state
                kept += 1
            }
        }
        met.clear()
        count = kept
        return states.copyOfRange(start, kept)
    }

    // Whether [state] is not among the noted ones from [start] to before [end].
    private fun isMissingBetween(start: Int, end: Int, state: Any): Boolean {
        for (position in start until end) {
            if (states[position] === state) return false
        }
        return true
    }

    // Room for the states of a usual page; the list grows when a page has more.
    private const val STATES_AT_FIRST: Int = 1024

    // Up to this many states, looking through them is quicker than a set.
    private const val FEW_STATES: Int = 24
}

// What: `class SlintKeptSizes` remembers the last sizes of one element, each with the states it was worked out from and
//       the values these had.
// Why: the size still holds exactly while all of them have the same values.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintKeptSizes { constructor(private workOut: (offered: number) => LayoutInfo) {} of(offered: number): LayoutInfo { /* kept and still true, or worked out */ } }
// ```
class SlintKeptSizes(
    // Works out the size for what the element is offered.
    private val workOut: (Float) -> LayoutInfo,
) {
    // One remembered size.
    private class Kept(
        // The bits of the width or height it was asked for.
        val offered: Int,
        // The size.
        val info: LayoutInfo,
        // What was read for it, each state once.
        val states: Array<Any?>,
        // The value each of these states had.
        val values: Array<Any?>,
        // The reading in which it was last found to hold.
        var provenIn: Int,
    )

    // The sizes of the offers made last.
    private val sizes: Array<Kept?> = arrayOfNulls(OFFERS_KEPT)

    // The place the next new offer takes.
    private var oldest: Int = 0

    // Returns the size for [offered], working it out when it is new or when something it depends on has changed.
    fun of(offered: Float): LayoutInfo {
        val bits = offered.toRawBits()
        var position = sizes.indexOfFirst { kept -> kept != null && kept.offered == bits }
        val known = if (position < 0) null else sizes[position]
        if (known != null) {
            if (known.provenIn == SlintLayoutReads.currentReading) {
                SlintReadsNoted.addAll(known.states)
                return known.info
            }
            if (stillHolds(known)) {
                known.provenIn = SlintLayoutReads.currentReading
                return known.info
            }
        }
        val start = SlintReadsNoted.place
        val writtenBefore = SlintLayoutReads.valuesWritten
        val info = SlintLayoutReads.onItsOwn { workOut(offered) }
        val states = SlintReadsNoted.since(start)
        if (position < 0) {
            position = oldest
            oldest = (oldest + 1) % OFFERS_KEPT
        }
        // A size during whose working out a value was written may rest on the value before.
        sizes[position] = if (states == null || SlintLayoutReads.valuesWritten != writtenBefore) {
            null
        } else {
            Kept(bits, info, states, Array(states.size) { at -> (states[at] as State<*>).value }, SlintLayoutReads.currentReading)
        }
        return info
    }

    // Reads every state again, as the reader that asks now has to, and compares the values.
    private fun stillHolds(kept: Kept): Boolean {
        for (at in kept.states.indices) {
            SlintMeasurement.recordStateRead()
            if ((kept.states[at] as State<*>).value != kept.values[at]) return false
        }
        return true
    }

    private companion object {
        // A layout asks without an offer, with the room it has and with the room it gives; the fourth is for a neighbour.
        const val OFFERS_KEPT: Int = 4
    }
}

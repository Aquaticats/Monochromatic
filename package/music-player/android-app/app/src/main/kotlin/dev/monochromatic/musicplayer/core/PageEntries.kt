// The entries of one page, held as the positions of its tracks: an entry is made when its row is asked for.
// A library under one top folder has one page of every track, so an object for each entry is an object for each track.
package dev.monochromatic.musicplayer.core

/**
 * What:     a read-only `List<PageEntry>` (Kotlin's `AbstractList` supplies iteration and the rest from `size` and
 *           `get`). `IntArray` is `Int32Array`: four bytes a position and no object for each. [indices] are the tracks'
 *           load-order indices in page order, which is ascending, and [names] the display path of every track
 *           of the library.
 * Why:      a page costs four bytes a track. Every call of [get] makes a new [PageEntry], equal to the one before.
 *           Neither argument may change afterwards.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PageEntries implements ReadonlyArray<PageEntry> {
 *   constructor(private readonly indices: Int32Array, private readonly names: readonly string[]) {}
 *   at(position: number): PageEntry {
 *     const index = this.indices[position];
 *     return { index, name: this.names[index] };
 *   }
 * }
 * ```
 */
internal class PageEntries(private val indices: IntArray, private val names: List<String>) : AbstractList<PageEntry>() {
    /**
     * Where the page's rows and headings stand. `buildLibrary` asks for it on its worker, so opening the page finds it
     * made. `PUBLICATION` takes no lock: two threads that ask at once both work it out and one answer is kept.
     */
    val layout: PageLayout by lazy(LazyThreadSafetyMode.PUBLICATION) { pageLayoutOf(indices, names) }

    /** The page's load-order indices as the queue holds them, sharing this page's array. */
    fun loadOrderIndices(): LoadOrderIndices = LoadOrderIndices(indices)

    /** Display path of the track with this load-order index, on this page or not. */
    fun pathOfTrack(trackIndex: Int): String = names[trackIndex]

    /** Number among the page's track rows of the track with this load-order index, or -1. */
    fun rowOfTrack(trackIndex: Int): Int = layout.rowOf(trackIndex)

    /** Whether [other] reads the very same arrays, which is told without looking into them. */
    fun sharesDataWith(other: PageEntries): Boolean = indices === other.indices && names === other.names

    /** How many tracks the page holds. */
    override val size: Int get() = indices.size

    /** A new entry of the track at position [index] of the page. */
    override fun get(index: Int): PageEntry = PageEntry(index = indices[index], name = names[indices[index]])

    /** The load-order index of the track at [position], without making its entry. */
    fun trackIndexAt(position: Int): Int = indices[position]

    /** The place of the track with this load-order index on the page, or -1, without making an entry. */
    fun positionOfTrack(trackIndex: Int): Int = indices.binarySearch(trackIndex).coerceAtLeast(-1)

    // What:     `equals` is what `==` calls. `is PageEntries` tests the class and narrows the type, like TS
    //           `instanceof`. `===` is TS's `===` on objects: the very same one. `contentEquals` compares
    //           two arrays element by element.
    // Why:      the screen's state is compared with the one before it. Two pages compare by their numbers and
    //           names, without an entry made for every row of both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (other instanceof PageEntries) return sameNumbers && sameNames;
    // return super.equals(other);
    // ```
    /** Whether [other] is a list of the same entries. */
    override fun equals(other: Any?): Boolean {
        if (other === this) {
            return true
        }
        if (other !is PageEntries) {
            return super.equals(other)
        }
        return indices.contentEquals(other.indices) &&
            (names === other.names || indices.all { index -> names[index] == other.names[index] })
    }

    /** The hash of any list of the same entries, as a list equal to this one must give. */
    override fun hashCode(): Int = super.hashCode()
}

// What:     `fun List<PageEntry>.sharesDataWith(other)` tells whether two lists are views of the same rows.
// Why:      two page lists that stand on the same rows need no entry-by-entry comparison, and one over another
//           page's rows is a different list without reading any.
//
// In TS you'd write (pseudocode):
// ```ts
// function sharesDataWith(a: readonly PageEntry[], b: readonly PageEntry[]): boolean
// ```
/** Whether [other] reads the same rows as this list, told without looking at an entry. */
internal fun List<PageEntry>.sharesDataWith(other: List<PageEntry>): Boolean =
    if (this is PageEntries && other is PageEntries) sharesDataWith(other) else this === other

// What:     `fun List<PageEntry>.name()` adds a method to a type from outside (an extension); inside it `this` is the
//           list. TS would write a plain function taking the list.
// Why:      callers hold a `List<PageEntry>`, which a test may make with `listOf`. These two ask a page about its
//           tracks' numbers without making entries when the list is a [PageEntries].
//
// In TS you'd write (pseudocode):
// ```ts
// function trackIndexAt(entries: readonly PageEntry[], position: number): number
// ```
/** The load-order index of the entry at [position]. */
internal fun List<PageEntry>.trackIndexAt(position: Int): Int =
    if (this is PageEntries) trackIndexAt(position) else this[position].index

/** The place of the track with this load-order index in the list, or -1. */
internal fun List<PageEntry>.positionOfTrack(trackIndex: Int): Int =
    if (this is PageEntries) positionOfTrack(trackIndex) else indexOfFirst { entry -> entry.index == trackIndex }

// The songs at some places of a list, read in place.
//
// A sweep's plan at a first measuring names every song. Held as strings or records it is an object for every song,
// about 200 MB at a million, so it is held as places, 4 bytes each, and a song is made when it is asked for.

// What:     `package ...core` is the folder-like namespace of the types that need no Android.
// Why:      The plan of a sweep is one of them.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer.core

// What:     `AbstractList<T>` is the standard base of a read-only list: give it `size` and `get` and it has the rest.
//           Its sibling `MutableList<T>` can also be written to.
// Why:      Callers already take a `List`, so they read this one without a change, and nothing is copied.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ReadonlyArray } from 'typescript';
// ```
// (built in, so there is nothing to import)

/**
 * The entries of [all] at [places], in the order of [places]. Nothing is copied: an entry is asked of [all] each time.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const atPlaces = <T>(all: readonly T[], places: Int32Array) => ({ at: (i: number) => all[places[i]] });
 * ```
 */
internal class AtPlaces<T>(
    /** The list the places point into. */
    private val all: List<T>,
    /** A place in [all] for each entry; `IntArray` is a `Int32Array`, 4 bytes a number. */
    val places: IntArray,
) : AbstractList<T>() {
    /** As many entries as places. */
    override val size: Int get() = places.size

    /** The entry at the place kept for [index]. */
    override fun get(index: Int): T = all[places[index]]
}

/**
 * Places gathered one at a time, 4 bytes each. A `List<Int>` would hold a boxed number, an object, for each.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const places: number[] = [];
 * ```
 */
internal class Places {
    /** The numbers so far, with room to grow. */
    private var held = IntArray(FIRST_ROOM)

    /** How many of [held] are places. */
    var size: Int = 0
        private set

    /** Adds one place, doubling the room when it is full. */
    fun add(place: Int) {
        if (size == held.size) {
            held = held.copyOf(size * 2)
        }
        held[size] = place
        size += 1
    }

    /** The places and no spare room. */
    fun toArray(): IntArray = held.copyOf(size)
}

/** Room a new [Places] starts with; it doubles as needed. */
private const val FIRST_ROOM: Int = 16

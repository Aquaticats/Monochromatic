// The playback order and a page's load-order indices held in an `IntArray`, four bytes a number,
// and read as a list without copying it. A list of boxed numbers takes about twenty bytes a number.

// What:     puts this file in the core package.
// Why:      page entries and the controller's cached playback order hold these.
//
// In TS you'd write (pseudocode):
// ```ts
// // the folder is the module
// ```
package dev.monochromatic.musicplayer.core

/**
 * What:     `class LoadOrderIndices(val numbers: IntArray) : AbstractList<Int>(), RandomAccess` is a
 *           read-only list whose elements sit in [numbers]. `IntArray` is an array of plain 32-bit numbers
 *           (TS's `Int32Array`); its siblings are `List<Int>` and `Array<Int>`, which hold one object per
 *           number. `AbstractList` supplies every list method, equality included, from `size` and `get`.
 *           `RandomAccess` is a marker saying that `get` costs the same at every position.
 * Why:      callers keep reading a `List<Int>`, and the controller stores a fifth of the bytes. The list object
 *           is what the controller caches, so an order that did not change is handed out as the same object,
 *           which `SnapshotItemCache` relies on.
 * Gotcha:   [numbers] is shared, never copied: nobody writes into it after this list is made. A longer or
 *           shorter order is a new array in a new list.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type LoadOrderIndices = Readonly<Int32Array>;
 * ```
 */
internal class LoadOrderIndices(val numbers: IntArray) : AbstractList<Int>(), RandomAccess {
    /**
     * What:     `override val size: Int get() = ...` is a getter the base list asks for.
     * Why:      the list is as long as its array.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * get length() { return this.numbers.length; }
     * ```
     */
    override val size: Int
        get() = numbers.size

    /**
     * What:     `override fun get(index: Int): Int` is what `list[index]` calls.
     * Why:      the other method the base list asks for.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * at(index: number): number { return this.numbers[index]; }
     * ```
     */
    override fun get(index: Int): Int = numbers[index]

    /**
     * What:     `override fun indexOf` and `contains` replace the base list's searches with the array's own.
     * Why:      the base list's walk would wrap every number it compares in an object.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * indexOf(element: number) { return this.numbers.indexOf(element); }
     * includes(element: number) { return this.numbers.includes(element); }
     * ```
     */
    override fun indexOf(element: Int): Int = numbers.indexOf(element)

    /** The array's own search, as for [indexOf]. */
    override fun contains(element: Int): Boolean = numbers.contains(element)

    /**
     * What:     `companion object` holds what belongs to the class, not to one list: `static` in TS.
     * Why:      one empty list serves every empty order, so emptying twice hands out the same object.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * static readonly NONE = new LoadOrderIndices(new Int32Array(0));
     * ```
     */
    companion object {
        /** No numbers. */
        val NONE: LoadOrderIndices = LoadOrderIndices(IntArray(0))
    }
}

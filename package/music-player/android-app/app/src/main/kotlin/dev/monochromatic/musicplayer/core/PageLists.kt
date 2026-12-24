// Two small things the host needs to open a page without looking at each of its tracks.
package dev.monochromatic.musicplayer.core

/**
 * What:     a `remember` key that is equal only for the very same list. `===` is TS's `===` on objects.
 * Why:      comparing two pages reads their tracks, and a value kept because a page of a newer library reads the same
 *           would keep the older library alive. What is kept under this key costs nothing to make again.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * useMemo(() => build(page), [page]); // by reference, which TypeScript does already
 * ```
 */
internal class SameList(private val list: List<*>) {
    override fun equals(other: Any?): Boolean = other is SameList && other.list === list

    override fun hashCode(): Int = System.identityHashCode(list)
}

/**
 * The measures of a page's tracks in page order, each looked up when it is asked for, so that a reader which stops at
 * the first unmeasured track looks no further.
 */
internal fun measuresOfPage(
    items: List<PageEntry>,
    uris: List<String>,
    measures: Map<String, TrackMeasure>,
): List<TrackMeasure?> = object : AbstractList<TrackMeasure?>() {
    override val size: Int get() = items.size

    override fun get(index: Int): TrackMeasure? = uris.getOrNull(items.trackIndexAt(index))?.let { uri -> measures[uri] }
}

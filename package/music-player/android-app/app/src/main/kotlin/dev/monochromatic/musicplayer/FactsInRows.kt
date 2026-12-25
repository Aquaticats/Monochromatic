// Sizes and times by path, read out of a packed list only when somebody asks.
//
// What:     `package ...` is this folder's namespace.
// Why:      The folder's list carries each file's size and time in its rows; a map of them beside the list would hold
//           the same again for every song.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

/** The facts of [rows] by path; a row without size and time has none. Built at the first read, if there is one. */
internal class FactsInRows(private val rows: PackedTracks) : AbstractMap<String, FileFacts>() {
    // What:     `by lazy { ... }` runs the block at the first read and keeps its result.
    // Why:      A list whose rows already carry the facts never reads this map.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get made() { return this.#made ??= build(); }
    // ```
    /** The whole map, made at the first read that needs one. */
    private val made: Map<String, FileFacts> by lazy {
        rows.indices
            .filter { at -> rows.sizeBytesAt(at) != 0L || rows.modifiedMsAt(at) != 0L }
            .associate { at -> rows.pathAt(at) to FileFacts(rows.sizeBytesAt(at), rows.modifiedMsAt(at)) }
    }

    /** Every path with its facts; reading it makes the map. */
    override val entries: Set<Map.Entry<String, FileFacts>> get() = made.entries

    /**
     * What:     the facts of the file at [key], found by binary search of the rows' path order.
     * Why:      one lookup needs no map with an entry for every song.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * get(key: string): FileFacts | undefined {
     *   const at = this.rows.positionOfPath(key);
     *   if (at < 0) return undefined;
     *   const size = this.rows.sizeBytesAt(at), time = this.rows.modifiedMsAt(at);
     *   return size === 0n && time === 0n ? undefined : { size, time };
     * }
     * ```
     */
    override fun get(key: String): FileFacts? {
        /** Where the rows hold the path, or -1. */
        val at: Int = rows.positionOfPath(key)
        if (at < 0) {
            return null
        }
        /** Size the row carries for its file. */
        val size: Long = rows.sizeBytesAt(at)
        /** Time the row carries for its file. */
        val time: Long = rows.modifiedMsAt(at)
        return if (size == 0L && time == 0L) null else FileFacts(size, time)
    }

    /**
     * What:     whether no row carries a size or time.
     * Why:      asking whether the map is empty must not build the map for every song.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * isEmpty(): boolean {
     *   return !this.rows.indices.some((at) => this.rows.sizeBytesAt(at) !== 0n || this.rows.modifiedMsAt(at) !== 0n);
     * }
     * ```
     */
    override fun isEmpty(): Boolean =
        rows.indices.none { at -> rows.sizeBytesAt(at) != 0L || rows.modifiedMsAt(at) != 0L }

    /**
     * What:     writes the facts into [target]'s rows where the same path stands, in one walk over both sorted lists.
     * Why:      a kept list takes the folder file's sizes and times in place, so no second list or map is made.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * fillInto(target: PackedTracks, unit: string): boolean {
     *   const number = target.rows.units.indexOf(unit);
     *   if (number < 0) return false;
     *   let left = 0, right = 0;
     *   while (left < this.rows.size && right < target.size) { /* merge by path, setFirstFacts on equal paths */ }
     *   return true;
     * }
     * ```
     */
    fun fillInto(target: PackedTracks, unit: String): Boolean {
        /** Number the target rows hold for the storage unit, or a negative one when they know no such unit. */
        val number: Int = target.rows.units.indexOf(unit)
        if (number < 0) {
            return false
        }
        /** The path being looked at in these facts' rows. */
        val source = PackedPathSpan()
        /** The path being looked at in the target's rows. */
        val here = PackedPathSpan()
        /** Next position of these facts' rows. */
        var left: Int = 0
        /** Next position of the target's rows. */
        var right: Int = 0
        while (left < rows.size && right < target.size) {
            rows.rows.fill(source, rows.order[left])
            target.rows.fill(here, target.order[right])
            /** Which path comes first; equal ones give zero. */
            val order: Int = source.compareTo(here)
            if (order == 0 && target.isNotKnownYet(right)) {
                /** Size these rows hold for the file. */
                val size: Long = rows.sizeBytesAt(left)
                /** Time these rows hold for the file. */
                val time: Long = rows.modifiedMsAt(left)
                if (size != 0L || time != 0L) {
                    target.rows.setFirstFacts(target.order[right], number, size, time)
                }
            }
            // The list whose path comes first goes on; at equal paths both do.
            if (order <= 0) {
                left += 1
            }
            if (order >= 0) {
                right += 1
            }
        }
        return true
    }
}

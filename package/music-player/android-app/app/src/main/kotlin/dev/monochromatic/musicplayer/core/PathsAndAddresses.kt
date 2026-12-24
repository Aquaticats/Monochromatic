// What the Search intake reads a list of tracks through: a display path and an address by position. Each class here
// is a view over lists somebody else holds, so none of them makes a list of all paths or all addresses.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the service and the feed beside them use them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import` makes the app's track record usable here under its short name.
// Why:      a scan's batches are lists of it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "../Track";
// ```
import dev.monochromatic.musicplayer.Track

// What:     `interface` lists members a class promises, as in TS. `val size: Int` is a read-only property.
// Why:      today's lists and the packed list answer the same two questions, so the intake needs no copy of either.
//
// In TS you'd write (pseudocode):
// ```ts
// interface PathsAndAddresses { readonly size: number; pathAt(i: number): string; uriAt(i: number): string }
// ```
/**
 * A list of tracks read by position. What stands at a position must not change while the Search service holds the
 * object, because a Search hit is such a position.
 */
interface PathsAndAddresses {
    /** How many tracks there are. */
    val size: Int

    /** The display path of the track at [position]. */
    fun pathAt(position: Int): String

    /** The address of the track at [position]. */
    fun uriAt(position: Int): String
}

// What:     `class X(private val a: ...) : PathsAndAddresses` declares a class that implements the interface;
//           `override` marks each member that fulfils it, and `get() = ...` is a getter.
// Why:      the app's library holds paths and addresses as two lists of equal length.
//
// In TS you'd write (pseudocode):
// ```ts
// class SideBySide implements PathsAndAddresses { constructor(private paths: string[], private uris: string[]) {} }
// ```
/** Two lists the app already holds, position for position. */
class SideBySidePathsAndAddresses(
    /** Display path of each track. */
    private val paths: List<String>,
    /** Address of each track. */
    private val uris: List<String>,
) : PathsAndAddresses {
    // What:     `init` runs when the object is made; `require` throws when its condition is false.
    // Why:      lists of two lengths would pair a track with another track's address.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (paths.length !== uris.length) throw new Error("...");
    // ```
    init {
        require(paths.size == uris.size) { "${paths.size} paths for ${uris.size} addresses" }
    }

    /** See [PathsAndAddresses.size]. */
    override val size: Int get() = paths.size

    /** See [PathsAndAddresses.pathAt]. */
    override fun pathAt(position: Int): String = paths[position]

    /** See [PathsAndAddresses.uriAt]. */
    override fun uriAt(position: Int): String = uris[position]
}

// Why:      a scan's batch holds raw paths, and Search shows them without the folders that every track shares.
//
// In TS you'd write (pseudocode):
// ```ts
// const pathAt = (i: number) => relativeOf(tracks[i].displayPath, strip);
// ```
/** One batch of a scan, its paths shown without their first [strip] folders. */
class CutPathsAndAddresses(
    /** The batch, which must not be changed afterwards. */
    private val tracks: List<Track>,
    /** Number of leading folders cut from each path. */
    private val strip: Int,
) : PathsAndAddresses {
    /** See [PathsAndAddresses.size]. */
    override val size: Int get() = tracks.size

    /** See [PathsAndAddresses.pathAt]. */
    override fun pathAt(position: Int): String = relativeOf(tracks[position].displayPath, strip)

    /** See [PathsAndAddresses.uriAt]. */
    override fun uriAt(position: Int): String = tracks[position].uri
}

// What:     `IntArray` is a fixed array of 32-bit numbers, TS's `Int32Array`.
// Why:      a library grows batch by batch; where each batch ends says which batch holds a position.
//
// In TS you'd write (pseudocode):
// ```ts
// class Appended { constructor(private batches: PathsAndAddresses[] = [], private ends: Int32Array) {} }
// ```
/** Batches one after another, each held as it was given. An append makes a new object and leaves this one. */
class AppendedPathsAndAddresses(
    /** The batches in order, none of them empty. */
    private val batches: List<PathsAndAddresses> = emptyList(),
    /** Number of tracks up to and including each batch. */
    private val ends: IntArray = IntArray(0),
) : PathsAndAddresses {
    // What:     `lastOrNull() ?: 0` is `ends.at(-1) ?? 0`.
    // Why:      the last batch ends where the list ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get size() { return this.ends.at(-1) ?? 0; }
    // ```
    /** See [PathsAndAddresses.size]. */
    override val size: Int get() = ends.lastOrNull() ?: 0

    /** These batches and then [more]. The cost is the number of batches, not of tracks. */
    fun followedBy(more: PathsAndAddresses): AppendedPathsAndAddresses =
        if (more.size == 0) this else AppendedPathsAndAddresses(batches + more, ends + (size + more.size))

    /** See [PathsAndAddresses.pathAt]. */
    override fun pathAt(position: Int): String {
        /** Which batch holds the position. */
        val batch: Int = batchOf(position)
        return batches[batch].pathAt(position - startOf(batch))
    }

    /** See [PathsAndAddresses.uriAt]. */
    override fun uriAt(position: Int): String {
        /** Which batch holds the position. */
        val batch: Int = batchOf(position)
        return batches[batch].uriAt(position - startOf(batch))
    }

    // What:     `binarySearch` returns the index of a value found, else `-(insertion point) - 1`.
    // Why:      the batch holding a position is the first that ends after it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const batch = ends.findIndex((end) => end > position);
    // ```
    /** The first batch that ends after [position]. */
    private fun batchOf(position: Int): Int {
        /** Where the position itself stands among the ends. */
        val found: Int = ends.binarySearch(position)
        return if (found >= 0) found + 1 else -found - 1
    }

    /** The position of the first track of [batch]. */
    private fun startOf(batch: Int): Int = if (batch == 0) 0 else ends[batch - 1]
}

// Why:      after a scan the player holds its library sorted, while the index numbers tracks in the order found.
//
// In TS you'd write (pseudocode):
// ```ts
// const uriAt = (i: number) => sorted.uriAt(places[i]);
// ```
/** A list read in another order: position `i` here is position `places[i]` of [list]. */
class ReorderedPathsAndAddresses(
    /** The list read. */
    private val list: PathsAndAddresses,
    /** For each position here, the position in [list]. */
    private val places: IntArray,
) : PathsAndAddresses {
    /** See [PathsAndAddresses.size]. */
    override val size: Int get() = places.size

    /** See [PathsAndAddresses.pathAt]. */
    override fun pathAt(position: Int): String = list.pathAt(places[position])

    /** See [PathsAndAddresses.uriAt]. */
    override fun uriAt(position: Int): String = list.uriAt(places[position])
}

// What:     `internal` keeps the function inside this app module. `IntArray(n) { i -> ... }` fills an array by
//           calling the lambda for each index in turn.
// Why:      the ingest's sorted list is the order found, sorted by path with equal paths left in the order found
//           (`mergeSortedTracks`), so the n-th track found with a path is the n-th of that path in the sorted list.
//           Four bytes a track, where keeping the batches would keep every track's record.
//
// In TS you'd write (pseudocode):
// ```ts
// const placesInPathOrder = (found: Track[], sorted: Track[]): Int32Array => { /* binary search each */ };
// ```
/** For each track of [found], its position in [sorted], which holds the same tracks ordered by display path. */
internal fun placesInPathOrder(found: List<Track>, sorted: List<Track>): IntArray {
    require(found.size == sorted.size) { "${found.size} tracks found, ${sorted.size} sorted" }
    /** How many tracks of one path are placed, counted at the path's first position. */
    val taken = IntArray(sorted.size)
    return IntArray(found.size) { index ->
        /** The path to place. */
        val path: String = found[index].displayPath
        /** Lowest position that may be the first of this path. */
        var low = 0
        /** One past the highest such position. */
        var high: Int = sorted.size
        while (low < high) {
            /** Middle of the remaining range; `ushr 1` halves. */
            val middle: Int = (low + high) ushr 1
            if (compareByCodePoint(sorted[middle].displayPath, path) < 0) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        /** This track's position. */
        val place: Int = low + taken[low]
        taken[low] += 1
        place
    }
}

// The lists through which the app reads a packed track list: the rows of one batch of a scan, the library's
// tracks, its addresses and its paths. Each makes its `Track` or string only when a position is asked for, so
// holding one of them holds no row.

// What:     `package dev.monochromatic.musicplayer` names the folder of code this file belongs to.
// Why:      these views sit beside the packed list they read.
//
// In TS you'd write (pseudocode):
// ```ts
// // A module's path is its identity; no statement is needed.
// ```
package dev.monochromatic.musicplayer

// What:     each `import` makes one name of another package usable here without its full path.
// Why:      the views share held address strings and answer Search through its interface.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PathsAndAddresses, TrackSignatures } from "./core";
// ```
import dev.monochromatic.musicplayer.core.PathsAndAddresses
import dev.monochromatic.musicplayer.core.TrackSignatures

// What:     `interface` names a shape other classes promise to have. `internal` shows it to this module only.
// Why:      the library build recognises a list that is backed by packed rows and reads the columns directly.
//
// In TS you'd write (pseudocode):
// ```ts
// interface PackedBacked { packed: PackedTracks }
// ```
/** A list of tracks that is a view of one packed list, in the same order. */
internal interface PackedBacked {
    /** The packed list, in path order. */
    val packed: PackedTracks
}

/** A batch of a scan as rows of the scan's list: the places from [from] up to but not including [to]. */
internal interface RowBatch : List<Track> {
    /** The scan's rows, in the order they were added. */
    val rows: PackedRows

    /** Place of the batch's first row. */
    val from: Int

    /** Place after the batch's last row. */
    val to: Int
}

// What:     `AbstractList<Track>()` is the standard library's base for a read-only list: given `size` and
//           `get`, it supplies iteration, equality and the rest.
// Why:      a source that only speaks in lists of tracks can carry rows, and nothing is made until asked.
//
// In TS you'd write (pseudocode):
// ```ts
// class AddedRows implements ReadonlyArray<Track> { get(index) { return rowAt(from + index); } }
// ```
/** One batch of rows, as the folder walk hands it on. */
internal class AddedRows(
    /** undefined */
    override val rows: PackedRows,
    /** undefined */
    override val from: Int,
    /** undefined */
    override val to: Int,
) : AbstractList<Track>(), RowBatch {
    /** Number of positions. */
    override val size: Int get() = to - from

    /** The value at one position. */
    override fun get(index: Int): Track {
        // `!in from until to` tests that a number lies outside a half-open range.
        if (index !in 0 until size) {
            throw IndexOutOfBoundsException("row $index of a batch of $size")
        }
        /** Place of the row in the scan's list. */
        val place: Int = from + index
        return Track(uri = TrackSignatures.heldUri(rows.uri(place)), displayPath = rows.path(place))
    }
}

/** The paths and addresses of the rows from [from] up to [to], in the order found, as Search takes them. */
internal class FoundPaths(
    private val rows: PackedRows,
    private val from: Int,
    private val to: Int,
) : PathsAndAddresses {
    /** Number of positions. */
    override val size: Int get() = to - from

    /** Path of one position. */
    override fun pathAt(position: Int): String = rows.path(from + position)

    /** Address of one position. */
    override fun uriAt(position: Int): String = rows.uri(from + position)
}

// What:     `Lazy<PackedTracks>` holds a value that is computed the first time `.value` is read, once.
// Why:      a walk whose batches the ingest already took need not sort its answer unless somebody reads it.
//
// In TS you'd write (pseudocode):
// ```ts
// let sorted: PackedTracks | undefined; const read = () => (sorted ??= sort());
// ```
/** The tracks of a packed list, one made whenever a position is asked for, under the address string already held. */
internal class LibraryRows(override val size: Int, private val sorted: Lazy<PackedTracks>) :
    AbstractList<Track>(),
    PackedBacked {
    /** The view of a list that is sorted already. */
    constructor(packed: PackedTracks) : this(packed.size, lazyOf(packed))

    /** The packed list, sorted when first read. */
    override val packed: PackedTracks get() = sorted.value

    /** Whether the list has been sorted, so that reading a row costs no sort. */
    val isSorted: Boolean get() = sorted.isInitialized()

    /** The value at one position. */
    override fun get(index: Int): Track {
        /** The sorted list. */
        val list: PackedTracks = sorted.value
        return Track(uri = TrackSignatures.heldUri(list.uriAt(index)), displayPath = list.pathAt(index))
    }
}

/**
 * The addresses of a packed list. Finding one goes through the list's own search, which makes no string for a
 * row it passes over.
 */
internal class PackedUris(private val packed: PackedTracks) : AbstractList<String>() {
    /** Number of positions. */
    override val size: Int get() = packed.size

    /** The value at one position. */
    override fun get(index: Int): String = TrackSignatures.heldUri(packed.uriAt(index))

    /** Position of an address, or -1, found by the list's own search. */
    override fun indexOf(element: String): Int = packed.positionOfUri(element)

    /** Whether the list holds an address. */
    override fun contains(element: String): Boolean = indexOf(element) >= 0
}

/** The paths of a packed list, as the source gave them. */
internal class PackedPaths(private val packed: PackedTracks) : AbstractList<String>() {
    /** Number of positions. */
    override val size: Int get() = packed.size

    /** The value at one position. */
    override fun get(index: Int): String = packed.pathAt(index)
}

/** The tracks behind two lists of one library, one made whenever a position is asked for. */
internal class TracksAskedFor(private val uris: List<String>, private val paths: List<String>) : AbstractList<Track>() {
    /** Number of positions. */
    override val size: Int get() = uris.size

    /** The value at one position. */
    override fun get(index: Int): Track = Track(uri = uris[index], displayPath = paths[index])
}

// The measured levels of one packed list, asked and set by track address.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

/**
 * What:     Finds the row of an address in one [PackedTracks] and reads or sets the levels in its columns.
 *           `(val list: PackedTracks)` declares the constructor's parameter and a read-only field at once.
 * Why:      the folder's file and the measuring name tracks by address, and the columns are read by position. An
 *           address made from its path is found by the list's own binary search and costs no memory here; any other
 *           (another provider's document id or row number) is looked up in an index of eight bytes a row.
 *
 * Making one reads every row, so it is done away from the main thread. Like the columns, it has no lock.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class LevelsOfPackedList { constructor(readonly list: PackedTracks) {} positionOf(uri: string): number }
 * ```
 */
internal class LevelsOfPackedList(val list: PackedTracks) {
    // What:     `LongArray` is a block of 64-bit whole numbers (`IntArray` holds 32-bit ones, which would not take
    //           the pair). Each element is the address's hash in the upper half and the position in the lower.
    // Why:      sorted, equal hashes lie together and are found by binary search, with no object for a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly byHash: BigInt64Array = indexOfOtherAddresses(list);
    // ```
    /** The rows whose address no path gives, as hash and position. */
    private val byHash: LongArray = indexOfOtherAddresses(list)

    // What:     `list.songLookedUp()` notes one lookup before either search runs.
    // Why:      a lookup by address decodes the address and searches rows, so the scroll's test counts each one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // this.list.songLookedUp(); const byPath = this.list.positionOfPathUri(uri);
    // return byPath >= 0 ? byPath : this.positionByHash(uri);
    // ```
    /** The position of the track with the address [uri], or -1. */
    fun positionOf(uri: String): Int {
        list.songLookedUp()
        /** Found by its path. */
        val byPath: Int = list.positionOfPathUri(uri)
        return if (byPath >= 0) byPath else positionByHash(uri)
    }

    /** The position of [uri] among the rows of [byHash], or -1. */
    private fun positionByHash(uri: String): Int {
        // What:     `hashCode()` is the string's 32-bit fingerprint; `toLong() shl 32` moves it to the upper half
        //           of a 64-bit number (`shl` is TS's `<<`).
        // Why:      the smallest element this hash can have, where the search starts.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const first = BigInt(hash(uri)) << 32n;
        // ```
        /** The smallest element with this address's hash. */
        val first: Long = uri.hashCode().toLong() shl HASH_SHIFT
        // What:     `binarySearch` answers the element's index, or `-(where it would go) - 1` when it is not there.
        // Why:      either way the walk starts at the first element not below `first`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let at = lowerBound(this.byHash, first);
        // ```
        /** What the search answered. */
        val found: Int = byHash.binarySearch(first)
        /** The element being looked at. */
        var at: Int = if (found >= 0) found else -found - 1
        // What:     `shr 32` takes the upper half back, `toInt()` the lower 32 bits.
        // Why:      several addresses may share a hash; each is compared whole.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // while (at < byHash.length && byHash[at] >> 32n === hash) { ... }
        // ```
        while (at < byHash.size && byHash[at] shr HASH_SHIFT == first shr HASH_SHIFT) {
            /** The row's position. */
            val position: Int = byHash[at].toInt()
            list.comparedRow()
            if (list.uriAt(position) == uri) {
                return position
            }
            at += 1
        }
        return -1
    }
}

/** Bits the hash is moved up by, above the position. */
private const val HASH_SHIFT: Int = 32

/** All bits of the position's half, so that a position does not spill into the hash's. */
private const val POSITION_BITS: Long = 0xFFFF_FFFFL

/** The sorted index of the rows of [list] whose address no path gives. */
private fun indexOfOtherAddresses(list: PackedTracks): LongArray {
    /** How many there are, so that the array is made once. */
    var count = 0
    for (position in 0 until list.size) {
        if (!list.isAddressedByPathAt(position)) {
            count += 1
        }
    }
    /** The index being filled. */
    val index = LongArray(count)
    /** Next free element. */
    var next = 0
    for (position in 0 until list.size) {
        if (!list.isAddressedByPathAt(position)) {
            // What:     `and` keeps the lower 32 bits, `or` puts the two halves together: TS's `&` and `|`.
            // Why:      hash above, position below.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // index[next] = (BigInt(hash) << 32n) | BigInt(position);
            // ```
            index[next] = (list.uriAt(position).hashCode().toLong() shl HASH_SHIFT) or
                (position.toLong() and POSITION_BITS)
            next += 1
        }
    }
    index.sort()
    return index
}

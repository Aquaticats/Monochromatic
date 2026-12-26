// A list of tracks held as a few large arrays, in path order. A [Track] is made only when somebody asks for one.
// Steps 2 and 11 of package/music-player/design/plan-a-million-tracks-on-android.md.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Android's address type, used for its percent-decoding and encoding.
// Why:      an address looked for is taken apart the way rows were.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: decodeURIComponent(tail)
// ```
import android.net.Uri
// What:     `BitSet` is a growable set of small whole numbers, one bit each.
// Why:      the rows already matched by the opening or the walk are named by number.
//
// In TS you'd write (pseudocode):
// ```ts
// const taken = new Set<number>();
// ```
import java.util.BitSet
// What:     the two-question view of a list that the Search intake reads.
// Why:      this list answers both without making a row.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { PathsAndAddresses } from "./core/PathsAndAddresses";
// ```
import dev.monochromatic.musicplayer.core.PathsAndAddresses

/**
 * What:     `: AbstractList<Track>()` makes this class a read-only `List<Track>`: Kotlin's base class supplies
 *           iteration, `indexOf` and equality from `size` and `get`. Positions are the path order.
 * Why:      code that reads a `List<Track>` keeps compiling and can move to the cheap calls one step at a time.
 *           `indexOf`, `contains` and iteration make a `Track` for every row they pass: use [positionOfUri],
 *           [pathAt] and [uriAt] instead.
 *           Made by [PackedTracksBuilder]. Rows never change; only measured levels are set, through [setKnown].
 *           The levels are plain arrays with no lock of their own: whoever sets and reads them does both under one
 *           lock, which for the app's list is that of [MusicFolderKnownLevels].
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedTracks implements ReadonlyArray<Track> { at(index: number): Track; }
 * ```
 */
internal class PackedTracks(
    /** The columns, in the order the rows were added. */
    val rows: PackedRows,
    /** The places of those rows in path order. */
    val order: IntArray,
) :
    AbstractList<Track>(),
    PathsAndAddresses {
    // What:     `override val size` supplies the member the base class asks for; `get() = ...` is a getter.
    // Why:      one order entry per row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get length() { return this.order.length; }
    // ```
    /** How many tracks the list holds. */
    override val size: Int get() = order.size

    /**
     * This list's one way to find the row of any address without going through all of them; see
     * [LevelsOfPackedList]. Made when first asked for, which reads every row, and kept as long as the list.
     */
    val byAddress: LevelsOfPackedList by lazy { LevelsOfPackedList(this) }

    /** The record of the row at [index]; two new strings and one object at each call. */
    override fun get(index: Int): Track = Track(uri = uriAt(index), displayPath = pathAt(index))

    /** The display path at [position], without making the address. */
    override fun pathAt(position: Int): String = rows.path(order[position])

    /** The address at [position]. */
    override fun uriAt(position: Int): String = rows.uri(order[position])

    /** The provider's document id at [position], which the kept list stores in place of the whole address. */
    fun documentIdAt(position: Int): String = rows.documentId(order[position])

    /** The file's own name at [position], as the provider gave it. */
    fun nameAt(position: Int): String = rows.name(order[position])

    /** The storage unit at [position]: a media volume name or a picked tree, as added. */
    fun unitAt(position: Int): String = rows.unit(order[position])

    // What:     `order[position]` is the row's place in the columns; `% ROWS_PER_BLOCK` its element in the block.
    // Why:      the size the listing gave.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // sizeBytesAt(position: number): bigint
    // ```
    /** File size in bytes at [position]. */
    fun sizeBytesAt(position: Int): Long = rows.block(order[position]).sizeBytes[order[position] % ROWS_PER_BLOCK]

    /** Modification time in milliseconds at [position]. */
    fun modifiedMsAt(position: Int): Long = rows.block(order[position]).modifiedMs[order[position] % ROWS_PER_BLOCK]

    // What:     `KnownTrack?` is that record or `null`, TS's `| undefined`.
    // Why:      what measuring knows of the row, or null when nothing was set.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // knownAt(position: number): KnownTrack | undefined
    // ```
    /** The number of the row at [position] in the order the rows were added. */
    fun placeAt(position: Int): Int = order[position]

    // What:     `==` compares the two bytes; `ADDRESS_FROM_PATH` is the constant for "nothing is stored".
    // Why:      an address of any other shape is not found by path and needs an index of its own.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return this.rows.addressForm(this.order[position]) === ADDRESS_FROM_PATH;
    // ```
    /** Whether the address at [position] is made from its path, so that [positionOfPathUri] finds it. */
    fun isAddressedByPathAt(position: Int): Boolean = rows.addressForm(order[position]) == ADDRESS_FROM_PATH

    // What:     `/` of two whole numbers drops the remainder; `===` asks whether both are the very same object, as
    //           TS's `===` on objects.
    // Why:      lists of one builder share their blocks of rows, and a list a rescan made holds a copy of the block
    //           it went on writing in. Only in a shared block is a level set through one list seen through the other.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const block = Math.floor(place / 1024); return this.blocks[block] === other.blocks[block];
    // ```
    /** Whether [other] holds the very block of rows that holds [place] of this list. */
    fun sharesBlockAt(other: PackedTracks, place: Int): Boolean {
        /** Number of the block. */
        val block: Int = place / ROWS_PER_BLOCK
        return block < other.rows.blocks.size && rows.blocks[block] === other.rows.blocks[block]
    }

    // What:     `for (block in rows.blocks)` walks the blocks; `fill(0)` sets every element of the array, as TS's
    //           `array.fill(0)`.
    // Why:      every row, also one the list no longer names.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const block of this.blocks) block.known.fill(0);
    // ```
    /** Forgets the levels of every row. */
    fun forgetAllKnown() {
        for (block in rows.blocks) {
            block.known.fill(0)
        }
    }

    // What:     `PackedTracks?` is a list or `null`; `rows.blocks.getOrNull(n)` is that block or `null` past the end.
    // Why:      a block the other list holds too keeps what was set through it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // this.blocks.forEach((block, n) => { if (block !== other?.blocks[n]) block.known.fill(0); });
    // ```
    /** Forgets the levels of every block of rows that [other] does not hold as well. */
    fun forgetKnownNotSharedWith(other: PackedTracks?) {
        for (number in rows.blocks.indices) {
            if (rows.blocks[number] !== other?.rows?.blocks?.getOrNull(number)) {
                rows.blocks[number].known.fill(0)
            }
        }
    }

    /** The measured levels at [position]. */
    fun knownAt(position: Int): KnownTrack? {
        /** The row's place. */
        val place: Int = order[position]
        /** Its block. */
        val block: PackedRowBlock = rows.block(place)
        /** Its element. */
        val row: Int = place % ROWS_PER_BLOCK
        // What:     `.toInt()` widens the byte; `null` is "nothing".
        // Why:      a row nobody set levels for has none.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!block.known[row]) return undefined;
        // ```
        if (block.known[row].toInt() == 0) {
            return null
        }
        // What:     `takeUnless { it.isNaN() }` gives the number, or null when it is not-a-number.
        // Why:      the record's way of saying a level is not known.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // gain: Number.isNaN(gain) ? undefined : gain
        // ```
        return KnownTrack(
            gain = block.gain[row].takeUnless { it.isNaN() },
            kind = block.kind[row],
            peak = block.peak[row].takeUnless { it.isNaN() },
            seconds = block.seconds[row].takeUnless { it.isNaN() },
        )
    }

    /**
     * Sets or, with null, forgets the levels at [position]. A list made before or after this one by the same
     * builder sees them too. No two calls, and no call beside a [knownAt], may run at once.
     */
    fun setKnown(position: Int, known: KnownTrack?) {
        /** The row's place. */
        val place: Int = order[position]
        rows.block(place).setKnown(place % ROWS_PER_BLOCK, known)
    }

    /**
     * The first position with [path] and [uri] that [taken] does not hold, or -1. The rows are read in place and no
     * address is made for a row that does not match.
     */
    fun unseenPositionOf(path: String, uri: String, taken: BitSet): Int {
        /** The path looked for. */
        val wanted = PackedPathSpan()
        wanted.whole(packText(path))
        /** The path being compared with it. */
        val here = PackedPathSpan()
        /** Start of the part still searched. */
        var low = 0
        /** End of the part still searched. */
        var high: Int = size
        while (low < high) {
            /** Halfway. */
            val middle: Int = (low + high) ushr 1
            rows.fill(here, order[middle])
            if (here.compareTo(wanted) < 0) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        /** Where the songs of the path are read from, one after another. */
        var position: Int = low
        while (position < size) {
            rows.fill(here, order[position])
            if (here.compareTo(wanted) != 0) {
                break
            }
            if (!taken.get(position) && rowHoldsAddress(order[position], path, uri)) {
                return position
            }
            position += 1
        }
        return -1
    }

    /** Whether the row at [place], whose path is [path], has the address [uri], without making its address. */
    private fun rowHoldsAddress(place: Int, path: String, uri: String): Boolean {
        /** How the row's address is made. */
        val form: Byte = rows.addressForm(place)
        if (form == ADDRESS_FROM_PATH) {
            /** The row's address stem. */
            val stem: AddressStem = rows.stem(place)
            if (!uri.startsWith(stem.base)) {
                return false
            }
            /** Where the address goes on after the stem's id prefix. */
            val afterPrefix: Int = encodedEnd(uri, stem.base.length, stem.idPrefix)
            return afterPrefix >= 0 && encodedEnd(uri, afterPrefix, path) == uri.length
        }
        /** Where the last part of the address begins. */
        val cut: Int = uri.lastIndexOf('/') + 1
        /** What the address begins with. */
        val base: String = uri.substring(0, cut)
        /** Its last part. */
        val tail: String = uri.substring(cut)
        if (form == ADDRESS_HELD_WHOLE) {
            return rows.holds(place, packText(uri))
        }
        /** The decoded document id, when the address has that shape. */
        val documentId: String? = documentIdIn(base, tail)
        if (form == ADDRESS_FROM_NUMBER) {
            /** The number a row would hold, and what stands before it in the id. */
            val numbered: NumberedId = numberedIdIn(documentId ?: tail) ?: return false
            /** The row's address stem. */
            val stem: AddressStem = rows.stem(place)
            return stem.base == base && stem.idPrefix == numbered.idPrefix &&
                rows.addressValue(place) == numbered.number
        }
        if (form == ADDRESS_FROM_DOCUMENT_ID) {
            if (documentId == null) {
                return false
            }
            /** The row's address stem. */
            val stem: AddressStem = rows.stem(place)
            return stem.base == base && rows.holds(place, packText(documentId))
        }
        return false
    }

    /**
     * The position of the track with this address, or -1. An address made from its path is found by binary
     * search; any other is compared with what each row holds, making no row and no string.
     */
    fun positionOfUri(uri: String): Int {
        /** Found by its path, which is the quick way. */
        val byPath: Int = positionOfPathUri(uri)
        if (byPath >= 0) {
            return byPath
        }
        /** Where the last part of the address begins. */
        val cut: Int = uri.lastIndexOf('/') + 1
        /** Its last part. */
        val tail: String = uri.substring(cut)
        /** What the address begins with. */
        val base: String = uri.substring(0, cut)
        return heldPosition(uri, base, tail, documentIdIn(base, tail))
    }

    /**
     * The position of the track with this address when the address can be made from its path, or -1. Costs a binary
     * search whatever the answer, where [positionOfUri] goes on to compare every row.
     */
    fun positionOfPathUri(uri: String): Int {
        // What:     `lastIndexOf('/') + 1` is where the last part begins; `substring` cuts as in TS.
        // Why:      rows were taken apart at the same place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const cut = uri.lastIndexOf("/") + 1;
        // ```
        /** Where the last part of the address begins. */
        val cut: Int = uri.lastIndexOf('/') + 1
        /** What the address begins with. */
        val base: String = uri.substring(0, cut)
        /** Its last part. */
        val tail: String = uri.substring(cut)
        // What:     `documentIdIn` returns `String?`, null when the address is not of the document shape.
        // Why:      the id is what a path is found in.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const documentId: string | undefined = documentIdIn(base, tail);
        // ```
        /** The decoded document id, when the address has that shape. */
        val documentId: String? = documentIdIn(base, tail)
        if (documentId != null) {
            for (stem in rows.allStems()) {
                if (stem.base == base && documentId.startsWith(stem.idPrefix)) {
                    /** Where a row made from its path would stand. */
                    val found: Int = derivedPosition(uri, documentId.substring(stem.idPrefix.length))
                    if (found >= 0) {
                        return found
                    }
                }
            }
        }
        return -1
    }

    /** The position of the first row whose display path is [path], or -1: a binary search of the order. */
    fun positionOfPath(path: String): Int {
        /** The path looked for. */
        val wanted = PackedPathSpan()
        wanted.whole(packText(path))
        /** The path of the row being looked at. */
        val here = PackedPathSpan()
        /** Where it would stand. */
        val at: Int = firstNotBefore(wanted, here)
        if (at == order.size) {
            return -1
        }
        rows.fill(here, order[at])
        return if (here.compareTo(wanted) == 0) at else -1
    }

    /** The position of the first row whose path does not come before [wanted]; [here] is scratch for a row's path. */
    private fun firstNotBefore(wanted: PackedPathSpan, here: PackedPathSpan): Int {
        /** Binary search for the first row not before the path. */
        var low = 0
        /** End of the part still searched. */
        var high: Int = order.size
        while (low < high) {
            /** Halfway; `ushr 1` halves. */
            val middle: Int = (low + high) ushr 1
            rows.fill(here, order[middle])
            if (here.compareTo(wanted) < 0) {
                low = middle + 1
            } else {
                high = middle
            }
        }
        return low
    }

    /** The position of the row at [path] with this address, or -1. */
    private fun derivedPosition(uri: String, path: String): Int {
        /** The path looked for. */
        val wanted = PackedPathSpan()
        wanted.whole(packText(path))
        /** The path of the row being looked at. */
        val here = PackedPathSpan()
        // Several rows may share a display path; each is asked for its address.
        /** The row being asked. */
        var position: Int = firstNotBefore(wanted, here)
        while (position < order.size) {
            rows.fill(here, order[position])
            if (here.compareTo(wanted) != 0) {
                break
            }
            if (uriAt(position) == uri) {
                return position
            }
            position += 1
        }
        return -1
    }

    /**
     * The position of the first row holding this address as an id, a number or text, or -1. Rows are read in the
     * order they were added, which is the order they lie in memory.
     */
    private fun heldPosition(uri: String, base: String, tail: String, documentId: String?): Int {
        // What:     `?.let { ... }` runs the block only when the value is not null, the block's `it` being that value.
        // Why:      the bytes a row holding this document id would have.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const idBytes = documentId === undefined ? undefined : packText(documentId);
        // ```
        /** The bytes a row holding this document id would have. */
        val idBytes: ByteArray? = documentId?.let { packText(it) }
        /** The number a row would hold, and what stands before it in the id; a media row has nothing there. */
        val numbered: NumberedId? = numberedIdIn(documentId ?: tail)
        /** The bytes a row holding the whole address would have. */
        val uriBytes: ByteArray = packText(uri)
        // What:     `ArrayList<Int>()` is a growable list of numbers.
        // Why:      the places holding the address; normally one.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const matches: number[] = [];
        // ```
        /** Places holding the address. */
        val matches = ArrayList<Int>()
        // An order that lost songs holds places beyond its size, and places below it that are no song of it.
        for (place in order) {
            /** How its address is made. */
            val form: Byte = rows.addressForm(place)
            /** Whether this row's address is the one looked for. */
            val same: Boolean = if (form == ADDRESS_HELD_WHOLE) {
                rows.holds(place, uriBytes)
            } else if (form == ADDRESS_FROM_NUMBER && numbered != null) {
                rows.addressValue(place) == numbered.number && rows.stem(place).base == base &&
                    rows.stem(place).idPrefix == numbered.idPrefix
            } else if (form == ADDRESS_FROM_DOCUMENT_ID && idBytes != null) {
                rows.holds(place, idBytes) && rows.stem(place).base == base
            } else {
                false
            }
            if (same) {
                matches.add(place)
            }
        }
        if (matches.isEmpty()) {
            return -1
        }
        if (matches.size == 1) {
            // What:     `indexOf` on an `IntArray` compares plain numbers.
            // Why:      asking a list whether it holds each number would make an object for every row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return order.indexOf(matches[0]);
            // ```
            return order.indexOf(matches[0])
        }
        // What:     `indexOfFirst { ... }` is `findIndex` with an arrow function; `it` is the element.
        // Why:      several rows with one address: the first of them in the list's order, as `indexOf` would answer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return order.findIndex((place) => matches.includes(place));
        // ```
        return order.indexOfFirst { it in matches }
    }
}

/** What the address of one document of a provider ends its base with. */
private const val DOCUMENT_SEGMENT: String = "/document/"

/**
 * What:     the document id of an address of the document shape, or null. `Uri.decode` undoes the percent-encoding.
 * Why:      only an id that encodes back to the very same text may be stored decoded or derived; any other
 *           address is held whole.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function documentIdIn(base: string, tail: string): string | undefined
 * ```
 */
internal fun documentIdIn(base: String, tail: String): String? {
    if (!base.endsWith(DOCUMENT_SEGMENT)) {
        return null
    }
    /** The decoded last part. */
    val documentId: String = Uri.decode(tail)
    return if (Uri.encode(documentId) == tail) documentId else null
}

/** A document id or row id that is a number behind a fixed beginning. */
internal data class NumberedId(val idPrefix: String, val number: Int)

/**
 * What:     splits an id at its last `:` into what stands before and a number written the plain way, or gives null.
 *           `toIntOrNull()` parses a 32-bit number or gives null.
 * Why:      such an id costs a row four bytes and no text. `007` or `+7` would parse but not be written back the
 *           same, so they are not numbers here.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function numberedIdIn(id: string): { idPrefix: string; number: number } | undefined
 * ```
 */
internal fun numberedIdIn(id: String): NumberedId? {
    /** Where the digits begin. */
    val cut: Int = id.lastIndexOf(':') + 1
    /** What should be a number. */
    val digits: String = id.substring(cut)
    // What:     `?: return null` leaves the function when the left side is null.
    // Why:      not a number at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (Number.isNaN(Number(digits))) return undefined;
    // ```
    /** The number an id ends in. */
    val number: Int = digits.toIntOrNull() ?: return null
    return if (number >= 0 && number.toString() == digits) NumberedId(id.substring(0, cut), number) else null
}

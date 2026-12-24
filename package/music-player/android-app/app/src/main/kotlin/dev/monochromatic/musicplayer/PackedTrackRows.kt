// The facts of a packed track list, one array for each fact, and how a track's path, name and address are read
// back from them.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Android's address type. `Uri.encode` is its percent-encoding of one path segment.
//           It is Android's own, beside Java's `URI` and `URLEncoder`, which encode differently.
// Why:      `DocumentsContract` builds a document's address with it, so an address derived with it is equal
//           to the one the listing gave.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: encodeURIComponent(id)
// ```
import android.net.Uri

/**
 * What:     `const val` is a constant; `Int` a 32-bit whole number.
 * Why:      how many rows one [PackedRowBlock] holds. Rows are added a block at a time, so no array of the list
 *           is ever copied to grow it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const ROWS_PER_BLOCK = 1024;
 * ```
 */
internal const val ROWS_PER_BLOCK: Int = 1024

/** Address: the stem's base, then the encoded stem id prefix and display path. Nothing is stored for it. */
internal const val ADDRESS_FROM_PATH: Byte = 0

/** Address: the stem's base, then the encoded document id held as text. */
internal const val ADDRESS_FROM_DOCUMENT_ID: Byte = 1

/**
 * Address: the stem's base, then the encoded stem id prefix and a number: the media library's row id, or a
 * document id that is a number behind a fixed beginning (`msf:1234`, `audio:56`).
 */
internal const val ADDRESS_FROM_NUMBER: Byte = 2

/** Address: held whole as text, for any address of no other shape. */
internal const val ADDRESS_HELD_WHOLE: Byte = 3

/** Set in [PackedRowBlock.form] when the name entry is the path's last part, a slash, and the file's own name. */
internal const val NAME_DIFFERS: Int = 4

/** The bits of [PackedRowBlock.form] that say how the address is made. */
private const val ADDRESS_BITS: Int = 3

/** The separator of path parts, as a byte. */
internal const val SLASH_BYTE: Byte = 47

/** All bits of one byte, to read a `Byte` as 0 to 255. */
private const val UNSIGNED: Int = 0xFF

/**
 * What:     a record of arrays, one per fact; row `i` of the block is element `i` of each. `IntArray`,
 *           `LongArray`, `FloatArray`, `DoubleArray` and `ByteArray` hold numbers with no object for each, unlike
 *           `List<Int>` and its siblings. `Long` is 64 bits.
 * Why:      a million tracks become a few thousand arrays instead of millions of objects. The first columns are
 *           written once, when a row is added. The last four hold measured levels and are written later.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedRowBlock { folder = new Int32Array(1024); name = new Int32Array(1024); }
 * ```
 */
internal class PackedRowBlock {
    /** Number of the row's folder. */
    val folder = IntArray(ROWS_PER_BLOCK)

    /** Handle of the file name's text. */
    val name = IntArray(ROWS_PER_BLOCK)

    /** How the address is made, plus [NAME_DIFFERS]. */
    val form = ByteArray(ROWS_PER_BLOCK)

    /** Number of the address's stem. */
    val stem = ByteArray(ROWS_PER_BLOCK)

    /** The media row id, or the handle of the held text; unused for [ADDRESS_FROM_PATH]. */
    val address = IntArray(ROWS_PER_BLOCK)

    /** Number of the storage unit. */
    val unit = ByteArray(ROWS_PER_BLOCK)

    /** File size in bytes. */
    val sizeBytes = LongArray(ROWS_PER_BLOCK)

    /** Modification time in milliseconds, as exact as the listing gave it. */
    val modifiedMs = LongArray(ROWS_PER_BLOCK)

    /** 1 when levels were set for the row. */
    val known = ByteArray(ROWS_PER_BLOCK)

    /** Which kind of measurement the levels are. */
    val kind = ByteArray(ROWS_PER_BLOCK)

    /** Gain; not-a-number when not known. */
    val gain = FloatArray(ROWS_PER_BLOCK)

    /** Peak; not-a-number when not known. */
    val peak = FloatArray(ROWS_PER_BLOCK)

    /** Length in seconds; not-a-number when not known. */
    val seconds = DoubleArray(ROWS_PER_BLOCK)
}

/**
 * What:     `data class` is a record with equality by value, so it can be a map key.
 * Why:      what many addresses begin with: the part up to the last slash, and for a document id that ends in the
 *           display path, what stands before the path (`primary:Music/`). Held once for all such rows.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type AddressStem = { base: string; idPrefix: string };
 * ```
 */
internal data class AddressStem(val base: String, val idPrefix: String)

/**
 * The bytes of one path as two pieces, folder and file name, so that two paths are compared without joining them.
 * Refilled for each use, so a sort makes no object per comparison.
 */
internal class PackedPathSpan {
    // What:     `var` members may be assigned again, like `let`. `ByteArray(0)` is an empty byte block.
    // Why:      the block and place of the folder's bytes, then of the name's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // folderBlock = new Uint8Array(0); folderStart = 0; folderLength = 0;
    // ```
    /** Block holding the folder's bytes. */
    var folderBlock: ByteArray = ByteArray(0)
    /** Where they begin in it. */
    var folderStart: Int = 0
    /** How many there are. */
    var folderLength: Int = 0
    /** Block holding the name's bytes. */
    var nameBlock: ByteArray = ByteArray(0)
    /** Where they begin in it. */
    var nameStart: Int = 0
    /** How many there are. */
    var nameLength: Int = 0

    /** Makes this span the bytes of one array, for a path being looked for. */
    fun whole(path: ByteArray) {
        folderBlock = path
        folderStart = 0
        folderLength = path.size
        nameLength = 0
    }

    // What:     negative, zero or positive, like a JS sort callback.
    // Why:      unsigned byte order of this encoding is code point order. Written out because Java's
    //           `Arrays.compareUnsigned` is missing before Android 13, and the app runs on Android 8.
    //           The two paths are walked stretch by stretch, so each step inside one reads two bytes and no more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // compareTo(other: PackedPathSpan): number
    // ```
    /** Orders two paths. */
    fun compareTo(other: PackedPathSpan): Int {
        /** Bytes of this path. */
        val length: Int = folderLength + nameLength
        /** Bytes of the other. */
        val otherLength: Int = other.folderLength + other.nameLength
        /** Bytes both have. */
        val shared: Int = minOf(length, otherLength)
        /** Next byte of the joined paths to compare. */
        var at = 0
        while (at < shared) {
            /** Whether this path is still inside its folder. */
            val inFolder: Boolean = at < folderLength
            /** Whether the other path is still inside its folder. */
            val otherInFolder: Boolean = at < other.folderLength
            /** The block this path is read from now, and what to add to `at` to find the byte there. */
            val block: ByteArray = if (inFolder) folderBlock else nameBlock
            /** What to add to `at` in this path's block. */
            val shift: Int = if (inFolder) folderStart else nameStart - folderLength
            /** The block the other path is read from now. */
            val otherBlock: ByteArray = if (otherInFolder) other.folderBlock else other.nameBlock
            /** What to add to `at` in the other block. */
            val otherShift: Int = if (otherInFolder) other.folderStart else other.nameStart - other.folderLength
            /** Where one of the two leaves its folder, or both end. */
            val stop: Int = minOf(
                shared,
                if (inFolder) folderLength else shared,
                if (otherInFolder) other.folderLength else shared,
            )
            while (at < stop) {
                if (block[shift + at] != otherBlock[otherShift + at]) {
                    // What:     `and UNSIGNED` reads a byte as 0 to 255; Kotlin's `Byte` is -128 to 127.
                    // Why:      UTF-8 bytes of letters above ASCII must come after ASCII.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // return block[shift + at] - otherBlock[otherShift + at];
                    // ```
                    return (block[shift + at].toInt() and UNSIGNED) - (otherBlock[otherShift + at].toInt() and UNSIGNED)
                }
                at += 1
            }
        }
        return length - otherLength
    }
}

/**
 * What:     the read side of the columns as they stood at one moment. A "place" is a row's number in the order it
 *           was added. `Array<...>` is a fixed-length list.
 * Why:      rows added later never change what these arrays say about earlier places, so a list made from them
 *           stays right while a scan adds more.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedRows { constructor(blocks, text, folders, stems, units) {} }
 * ```
 */
internal class PackedRows(
    private val blocks: Array<PackedRowBlock>,
    private val text: PackedText,
    private val folders: IntArray,
    private val stems: Array<AddressStem>,
    private val units: Array<String>,
) {
    /** The block holding [place]. `/` of two whole numbers drops the remainder. */
    fun block(place: Int): PackedRowBlock = blocks[place / ROWS_PER_BLOCK]

    /** Fills [span] with the path of [place]. */
    fun fill(span: PackedPathSpan, place: Int) {
        /** The block holding the row. */
        val block: PackedRowBlock = block(place)
        // What:     `%` is the remainder.
        // Why:      the row's element in the block's arrays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const row = place % 1024;
        // ```
        /** The row's element in the block's arrays. */
        val row: Int = place % ROWS_PER_BLOCK
        /** The folder's text. */
        val folder: Int = folders[block.folder[row]]
        /** The name's text. */
        val name: Int = block.name[row]
        span.folderBlock = text.block(folder)
        span.folderStart = text.start(folder)
        span.folderLength = text.length(folder)
        span.nameBlock = text.block(name)
        span.nameStart = text.start(name)
        span.nameLength = leafLength(block, row, name)
    }

    /** The display path of [place]: its folder, which ends in a slash unless empty, then its last part. */
    fun path(place: Int): String {
        /** The row's two pieces. */
        val span = PackedPathSpan()
        fill(span, place)
        // What:     `+` on two strings joins them.
        // Why:      folder and name were cut apart at a slash, between two whole characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return folder + name;
        // ```
        return unpackText(span.folderBlock, span.folderStart, span.folderStart + span.folderLength) +
            unpackText(span.nameBlock, span.nameStart, span.nameStart + span.nameLength)
    }

    /** The file's own name, which differs from the path's last part when that had to be changed for display. */
    fun name(place: Int): String {
        /** The block holding the row. */
        val block: PackedRowBlock = block(place)
        /** The row in the block. */
        val row: Int = place % ROWS_PER_BLOCK
        /** The name's text. */
        val name: Int = block.name[row]
        /** First byte of the entry. */
        val start: Int = text.start(name)
        /** Bytes of the path's last part. */
        val leaf: Int = leafLength(block, row, name)
        /** Where the own name begins: after the slash when there is one. */
        val from: Int = if (leaf == text.length(name)) start else start + leaf + 1
        return unpackText(text.block(name), from, start + text.length(name))
    }

    /** The address of [place], equal to the one it was added with. */
    fun uri(place: Int): String {
        /** The block holding the row. */
        val block: PackedRowBlock = block(place)
        /** The row in the block. */
        val row: Int = place % ROWS_PER_BLOCK
        /** How the address is made. */
        val form: Byte = addressForm(place)
        if (form == ADDRESS_HELD_WHOLE) {
            return held(block.address[row])
        }
        /** What the address begins with. */
        val stem: AddressStem = stem(place)
        /** The provider's document id, or the media library's row id. */
        val documentId: String = if (form == ADDRESS_FROM_PATH) {
            stem.idPrefix + path(place)
        } else if (form == ADDRESS_FROM_NUMBER) {
            // What:     `+` of a string and an `Int` writes the number out.
            // Why:      the media library's prefix is empty, and digits encode to themselves.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return stem.idPrefix + String(id);
            // ```
            stem.idPrefix + block.address[row]
        } else {
            held(block.address[row])
        }
        return stem.base + Uri.encode(documentId)
    }

    /** One of the `ADDRESS_` constants: how the address of [place] is made. */
    fun addressForm(place: Int): Byte =
        (block(place).form[place % ROWS_PER_BLOCK].toInt() and ADDRESS_BITS).toByte()

    /** The stem of [place]; meaningless for an address held whole. `and` reads the byte as 0 to 255. */
    fun stem(place: Int): AddressStem = stems[block(place).stem[place % ROWS_PER_BLOCK].toInt() and UNSIGNED]

    // What:     `asList()` views the array as a read-only list without copying.
    // Why:      a lookup by address asks which stems there are.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // allStems(): readonly AddressStem[] { return this.stems; }
    // ```
    /** Every stem of the list. */
    fun allStems(): List<AddressStem> = stems.asList()

    /** The number held in the address column of [place]. */
    fun addressValue(place: Int): Int = block(place).address[place % ROWS_PER_BLOCK]

    /** Whether the text held for the address of [place] has exactly these bytes. */
    fun holds(place: Int, bytes: ByteArray): Boolean {
        /** The held text. */
        val handle: Int = addressValue(place)
        if (text.length(handle) != bytes.size) {
            return false
        }
        /** Its block. */
        val block: ByteArray = text.block(handle)
        /** Its first byte. */
        val start: Int = text.start(handle)
        // What:     `bytes.indices` is every index; `.all { i -> ... }` is `every` with a lambda, TS's arrow function.
        // Why:      compare in place, copying nothing: this runs once per row in a search by address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return bytes.every((byte, i) => block[start + i] === byte);
        // ```
        return bytes.indices.all { at -> block[start + at] == bytes[at] }
    }

    /** The storage unit of [place], as it was added. */
    fun unit(place: Int): String = units[block(place).unit[place % ROWS_PER_BLOCK].toInt() and UNSIGNED]

    /** A held text as a string. */
    private fun held(handle: Int): String {
        /** First byte of the entry. */
        val start: Int = text.start(handle)
        return unpackText(text.block(handle), start, start + text.length(handle))
    }

    /** Bytes of the name entry that are the path's last part. */
    private fun leafLength(block: PackedRowBlock, row: Int, name: Int): Int {
        /** Bytes of the whole entry. */
        val length: Int = text.length(name)
        if ((block.form[row].toInt() and NAME_DIFFERS) == 0) {
            return length
        }
        /** The entry's block. */
        val bytes: ByteArray = text.block(name)
        /** First byte of the entry. */
        val start: Int = text.start(name)
        // What:     `var` counter walked forward with `while`.
        // Why:      the last part never holds a slash, so the first slash ends it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return entry.indexOf("/");
        // ```
        /** Bytes passed before the slash. */
        var leaf = 0
        while (bytes[start + leaf] != SLASH_BYTE) {
            leaf += 1
        }
        return leaf
    }
}

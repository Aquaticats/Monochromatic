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
// What:     `DocumentsContract` takes the document id out of an address held whole.
// Why:      every stored address but a held whole one already says its id in parts.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: an Android API
// ```
import android.provider.DocumentsContract
// What:     the function that cuts a time in milliseconds down to its whole second.
// Why:      a time the media index gave is compared with one a walk gave.
//
// In TS you'd write (pseudocode):
// ```ts
// import { wholeSecondMillis } from "./core/FolderIndexPath";
// ```
import dev.monochromatic.musicplayer.core.wholeSecondMillis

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

    /** Writes the size and time of the row at element [row], as [PackedRows.setFacts] says. */
    fun setFacts(row: Int, sizeBytes: Long, modifiedMs: Long) {
        /** The time held for the row until now. */
        val held: Long = this.modifiedMs[row]
        // What:     `wholeSecondMillis` cuts a time down to its second; `&&` and `||` are TS's. A time that equals
        //           its own cut is one in whole seconds.
        // Why:      the media index gives whole seconds and a folder walk milliseconds, so within one second such a
        //           pair is one time. Two times that both say milliseconds are compared to the millisecond.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = held === now || (cut(held) === cut(now) && (held === cut(held) || now === cut(now)));
        // ```
        /** Whether both say the same time. */
        val sameTime: Boolean = held == modifiedMs || (
            wholeSecondMillis(held) == wholeSecondMillis(modifiedMs) &&
                (held == wholeSecondMillis(held) || modifiedMs == wholeSecondMillis(modifiedMs))
            )
        if (this.sizeBytes[row] == sizeBytes && sameTime) {
            // The time with milliseconds stays, so that a later change within that second is still seen.
            if (held == wholeSecondMillis(held)) {
                this.modifiedMs[row] = modifiedMs
            }
            return
        }
        if (this.sizeBytes[row] != 0L || this.modifiedMs[row] != 0L) {
            known[row] = 0
        }
        this.sizeBytes[row] = sizeBytes
        this.modifiedMs[row] = modifiedMs
    }

    /** Writes what is known about the song of [row], or forgets it when [known] is null. */
    fun setKnown(row: Int, known: KnownTrack?) {
        if (known == null) {
            this.known[row] = 0
            return
        }
        // What:     `?:` gives the right side when the left is null, TS's `??`. `Float.NaN` is not-a-number.
        // Why:      the columns hold numbers only.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // block.gain[row] = known.gain ?? NaN;
        // ```
        gain[row] = known.gain ?: Float.NaN
        peak[row] = known.peak ?: Float.NaN
        seconds[row] = known.seconds ?: Double.NaN
        kind[row] = known.kind
        this.known[row] = 1
    }

    /**
     * Gives a row no listing had said anything about its size, time and unit. A level held for it stays: nothing was
     * known that the new facts could contradict.
     */
    fun setFirstFacts(row: Int, unit: Int, sizeBytes: Long, modifiedMs: Long) {
        this.sizeBytes[row] = sizeBytes
        this.modifiedMs[row] = modifiedMs
        this.unit[row] = unit.toByte()
    }

    /** A block with the same rows, which can be written without changing this one. */
    fun copy(): PackedRowBlock {
        /** The block to fill. */
        val other = PackedRowBlock()
        folder.copyInto(other.folder)
        name.copyInto(other.name)
        form.copyInto(other.form)
        stem.copyInto(other.stem)
        address.copyInto(other.address)
        unit.copyInto(other.unit)
        sizeBytes.copyInto(other.sizeBytes)
        modifiedMs.copyInto(other.modifiedMs)
        known.copyInto(other.known)
        kind.copyInto(other.kind)
        gain.copyInto(other.gain)
        peak.copyInto(other.peak)
        seconds.copyInto(other.seconds)
        return other
    }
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
 * class PackedRows { constructor(blocks, text, folders, knownFolders, stems, units, count) {} }
 * ```
 */
internal class PackedRows(
    /** The blocks of rows; a full one is shared by every list that goes on from these rows. */
    val blocks: Array<PackedRowBlock>,
    /** Folder paths, names and held addresses. */
    val text: PackedText,
    /** Handle of each folder's path, by folder number; it may have spare room after the [knownFolders] folders. */
    val folders: IntArray,
    /**
     * What:     `knownFolders: Int` counts the folders these rows know; `Int` is a 32-bit whole number, unlike its
     *           siblings `Long`, `Short` and `Byte`.
     * Why:      the folder table is shared with the builder that goes on adding folders, so it holds spare room
     *           and a list must count and sort only the folders its own rows know.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * knownFolders: number;
     * ```
     */
    val knownFolders: Int,
    /** Address stems, by number. */
    val stems: Array<AddressStem>,
    /** Storage units, by number. */
    val units: Array<String>,
    /** How many rows were added. */
    val count: Int,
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

    /** Whether [left] here has the same folder and leaf bytes as [right] of [other]. */
    fun pathEquals(other: PackedRows, left: Int, right: Int): Boolean {
        /** The block holding the left row. */
        val leftBlock: PackedRowBlock = block(left)
        /** The left row's element in its block. */
        val leftRow: Int = left % ROWS_PER_BLOCK
        /** The block holding the right row. */
        val rightBlock: PackedRowBlock = other.block(right)
        /** The right row's element in its block. */
        val rightRow: Int = right % ROWS_PER_BLOCK
        /** The left folder's text handle. */
        val leftFolder: Int = folders[leftBlock.folder[leftRow]]
        /** The right folder's text handle. */
        val rightFolder: Int = other.folders[rightBlock.folder[rightRow]]
        if (!sameStretch(
                text.block(leftFolder), text.start(leftFolder), text.length(leftFolder),
                other.text.block(rightFolder), other.text.start(rightFolder), other.text.length(rightFolder),
            )
        ) {
            return false
        }
        /** The left name's text handle. */
        val leftName: Int = leftBlock.name[leftRow]
        /** The right name's text handle. */
        val rightName: Int = rightBlock.name[rightRow]
        return sameStretch(
            text.block(leftName), text.start(leftName), leafLength(leftBlock, leftRow, leftName),
            other.text.block(rightName), other.text.start(rightName), other.leafLength(rightBlock, rightRow, rightName),
        )
    }

    /** Whether [left] here has the same address as [right] of [other], without making either address. */
    fun addressEquals(other: PackedRows, left: Int, right: Int): Boolean {
        /** How the left address is made. */
        val leftForm: Byte = addressForm(left)
        /** How the right address is made. */
        val rightForm: Byte = other.addressForm(right)
        if (leftForm == rightForm) {
            return when (leftForm) {
                ADDRESS_FROM_PATH -> stem(left) == other.stem(right) && pathEquals(other, left, right)
                ADDRESS_FROM_NUMBER -> stem(left) == other.stem(right) &&
                    addressValue(left) == other.addressValue(right)
                ADDRESS_FROM_DOCUMENT_ID -> stem(left) == other.stem(right) && heldEquals(other, left, right)
                ADDRESS_HELD_WHOLE -> heldEquals(other, left, right)
                else -> false
            }
        }
        // Two forms of address may still name one address; the rare mixed case is compared as text.
        return uri(left) == other.uri(right)
    }

    /** Whether the text held in the address column of [left] equals the one of [right] of [other]. */
    private fun heldEquals(other: PackedRows, left: Int, right: Int): Boolean {
        /** The left text handle. */
        val leftHandle: Int = addressValue(left)
        /** The right text handle. */
        val rightHandle: Int = other.addressValue(right)
        return sameStretch(
            text.block(leftHandle), text.start(leftHandle), text.length(leftHandle),
            other.text.block(rightHandle), other.text.start(rightHandle), other.text.length(rightHandle),
        )
    }

    /** The path of the folder with [number], ending in its slash unless it is the root. */
    fun folder(number: Int): String = held(folders[number])

    /**
     * Writes the size and time of [place]. A level held for a file that had other ones is no longer of this file;
     * where neither was known before, the level stays. A time in whole seconds and one in milliseconds within that
     * second are one time.
     */
    fun setFacts(place: Int, sizeBytes: Long, modifiedMs: Long) {
        block(place).setFacts(place % ROWS_PER_BLOCK, sizeBytes, modifiedMs)
    }

    /** Gives the row at [place], which no listing had said anything about, its first size, time and unit. */
    fun setFirstFacts(place: Int, unit: Int, sizeBytes: Long, modifiedMs: Long) {
        block(place).setFirstFacts(place % ROWS_PER_BLOCK, unit, sizeBytes, modifiedMs)
    }

    /** The number of the folder of [place]. */
    fun folderNumber(place: Int): Int = block(place).folder[place % ROWS_PER_BLOCK]

    /** How many folders the rows have; their numbers count from 0. */
    fun folderCount(): Int = knownFolders

    /** Orders two folders' paths, as bytes read as 0 to 255: negative, zero or positive. */
    fun compareFolders(left: Int, right: Int): Int {
        /** One folder's text. */
        val first: Int = folders[left]
        /** The other's. */
        val second: Int = folders[right]
        return compareStretches(
            text.block(first), text.start(first), text.length(first),
            text.block(second), text.start(second), text.length(second),
        )
    }

    /** Orders the last parts of the paths of two places. */
    fun compareNames(left: Int, right: Int): Int {
        /** One name's text. */
        val first: Int = block(left).name[left % ROWS_PER_BLOCK]
        /** The other's. */
        val second: Int = block(right).name[right % ROWS_PER_BLOCK]
        return compareStretches(
            text.block(first), text.start(first), leafLength(block(left), left % ROWS_PER_BLOCK, first),
            text.block(second), text.start(second), leafLength(block(right), right % ROWS_PER_BLOCK, second),
        )
    }

    /** Whether the path of the folder [inner] begins with the whole path of the folder [outer]. */
    fun folderHolds(outer: Int, inner: Int): Boolean {
        /** The outer folder's text. */
        val first: Int = folders[outer]
        /** The inner one's. */
        val second: Int = folders[inner]
        /** Bytes of the outer path. */
        val length: Int = text.length(first)
        if (text.length(second) < length) {
            return false
        }
        return compareStretches(
            text.block(first), text.start(first), length,
            text.block(second), text.start(second), length,
        ) == 0
    }

    /**
     * Orders the file at [place], standing in the folder [outer], against everything under the folder [inner] below
     * [outer]. A file name holds no slash and what is left of [inner] ends in one, so the two differ, or the name
     * ends first, before anything below [inner] is looked at.
     */
    fun compareNameWithSubfolder(place: Int, outer: Int, inner: Int): Int {
        /** The name's text. */
        val name: Int = block(place).name[place % ROWS_PER_BLOCK]
        /** The inner folder's text. */
        val folder: Int = folders[inner]
        /** Bytes of the inner path that are the outer one. */
        val skipped: Int = text.length(folders[outer])
        return compareStretches(
            text.block(name), text.start(name), leafLength(block(place), place % ROWS_PER_BLOCK, name),
            text.block(folder), text.start(folder) + skipped, text.length(folder) - skipped,
        )
    }

    /** Orders two stretches of bytes read as 0 to 255; of two that agree the shorter comes first. */
    private fun compareStretches(
        first: ByteArray, firstStart: Int, firstLength: Int,
        second: ByteArray, secondStart: Int, secondLength: Int,
    ): Int {
        /** Bytes both have. */
        val shared: Int = minOf(firstLength, secondLength)
        for (at in 0 until shared) {
            if (first[firstStart + at] != second[secondStart + at]) {
                return (first[firstStart + at].toInt() and UNSIGNED) - (second[secondStart + at].toInt() and UNSIGNED)
            }
        }
        return firstLength - secondLength
    }

    /** Whether two stretches of bytes have the same length and every byte equal. */
    private fun sameStretch(
        first: ByteArray, firstStart: Int, firstLength: Int,
        second: ByteArray, secondStart: Int, secondLength: Int,
    ): Boolean {
        if (firstLength != secondLength) {
            return false
        }
        for (at in 0 until firstLength) {
            if (first[firstStart + at] != second[secondStart + at]) {
                return false
            }
        }
        return true
    }

    /** The display path of [place]: its folder, which ends in a slash unless empty, then its last part. */
    fun path(place: Int): String {
        /** The block holding the row. */
        val block: PackedRowBlock = block(place)
        /** The row's element in the block's arrays. */
        val row: Int = place % ROWS_PER_BLOCK
        /** The folder's text. */
        val folder: Int = folders[block.folder[row]]
        /** The name's text. */
        val name: Int = block.name[row]
        /** Bytes of the folder. */
        val folderLength: Int = text.length(folder)
        /** Bytes of the path's last part. */
        val leaf: Int = leafLength(block, row, name)
        // What:     `CharArray` is a block of 16-bit units; a string is made from it at the end.
        // Why:      both pieces are read into one block, so one string is made and not three. No more units than
        //           bytes can come out.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const out: string[] = [];
        // ```
        /** The units of the path. */
        val out = CharArray(folderLength + leaf)
        /** Where the folder's bytes begin in their block. */
        val folderStart: Int = text.start(folder)
        /** Units the folder gave. */
        val folderUnits: Int = unpackInto(text.block(folder), folderStart, folderStart + folderLength, out, 0)
        /** Where the name's bytes begin in their block. */
        val nameStart: Int = text.start(name)
        /** Units of the whole path. */
        val units: Int = unpackInto(text.block(name), nameStart, nameStart + leaf, out, folderUnits)
        // What:     `String(chars, start, length)` builds a string from part of the block.
        // Why:      the result. Folder and name were cut apart at a slash, between two whole characters.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return out.join("");
        // ```
        return String(out, 0, units)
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

    /** The provider's document id of [place], which the kept list stores in place of the whole address. */
    fun documentId(place: Int): String {
        /** The block holding the row. */
        val block: PackedRowBlock = block(place)
        /** The row in the block. */
        val row: Int = place % ROWS_PER_BLOCK
        // What:     `when` is TS's `switch` that gives a value.
        // Why:      the id follows from the stored parts for every form but one held as a whole address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (form) { case FROM_PATH: return stem.idPrefix + path; ... }
        // ```
        return when (addressForm(place)) {
            ADDRESS_FROM_PATH -> stem(place).idPrefix + path(place)
            ADDRESS_FROM_NUMBER -> stem(place).idPrefix + block.address[row]
            ADDRESS_FROM_DOCUMENT_ID -> held(block.address[row])
            else -> DocumentsContract.getDocumentId(Uri.parse(held(block.address[row])))
        }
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

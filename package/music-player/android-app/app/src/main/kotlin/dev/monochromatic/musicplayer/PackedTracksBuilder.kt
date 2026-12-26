// Takes a listing's tracks one at a time and makes [PackedTracks] of them.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Uri` is Android's parsed address type.
// Why:      a row beyond the stem limit falls back to the whole address encoded once.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `BitSet` is a growable set of small whole numbers, one bit each.
// Why:      it names the rows to take from another list.
//
// In TS you'd write (pseudocode):
// ```ts
// const positions = new Set<number>();
// ```
import java.util.BitSet

/**
 * What:     `const val` is a constant.
 * Why:      a stem or a storage unit is numbered in one byte, so there can be this many of each.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const MOST_NUMBERED = 256;
 * ```
 */
private const val MOST_NUMBERED: Int = 256

/** Room for folders at the start; doubled when full. */
private const val FIRST_FOLDERS: Int = 16

/**
 * What:     the write side of a packed list. `add` appends a row; `snapshot` gives the list of all rows added so
 *           far, in path order. One thread calls both.
 * Why:      a scan publishes in batches. Each snapshot shares the rows with the ones before it, so a batch costs a
 *           new order of four bytes a row and no second copy of the rows.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class PackedTracksBuilder { add(row): void; snapshot(): PackedTracks }
 * ```
 */
internal class PackedTracksBuilder {
    // What:     `ArrayList` is a growable list, `HashMap` a `Map`.
    // Why:      blocks of rows, then each distinct folder, stem and unit once with its number.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private blocks: PackedRowBlock[] = []; private folderNumbers = new Map<string, number>();
    // ```
    /** Every block of rows. */
    private val blocks = ArrayList<PackedRowBlock>()
    /** Folder paths, names and held addresses. */
    private val text = PackedTextWriter()
    /** Handle of each folder's path, by folder number. */
    private var folders = IntArray(FIRST_FOLDERS)
    /** Number of each folder path seen. */
    private val folderNumbers = HashMap<String, Int>()
    /** Every address stem, by number. */
    private val stems = ArrayList<AddressStem>()
    /** Number of each stem seen. */
    private val stemNumbers = HashMap<AddressStem, Int>()
    /** Every storage unit, by number. */
    private val units = ArrayList<String>()

    // What:     `var` may be assigned again.
    // Why:      the rows added, and the order of the last snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private count = 0; private order = new Int32Array(0);
    // ```
    /** Rows added. */
    private var count: Int = 0

    /** Rows added so far, which is the place the next row gets. */
    val size: Int get() = count
    /** Path order of the rows in the last snapshot. */
    private var order = IntArray(0)

    // What:     `AddressStem?` is a stem or `null`, TS's `| undefined`.
    // Why:      a row of a listing mostly begins as the one before it: what was found for that row is tried first,
    //           and only a row it does not fit is taken apart.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private lastFolder = ""; private fromPath?: AddressStem; private fromNumber?: AddressStem;
    // ```
    /** The folder of the last row, ending in its slash unless empty. */
    private var lastFolder: String = ""
    /** That folder's number; -1 before the first row. */
    private var lastFolderNumber: Int = -1
    /** The stem of the last address that was made from its path, and its number. */
    private var fromPath: AddressStem? = null
    /** See [fromPath]. */
    private var fromPathNumber: Int = 0
    // What:     an address and a place in it. `""` with -1 is "none".
    // Why:      an address made from its path begins the same for every row of one folder, so it is checked against
    //           the text once for the folder and then compared as it stands with the address of that first row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private folderAddress = ""; private folderAddressEnd = -1;
    // ```
    /** An address of a row of the folder [folderAddressNumber] that was made from its path. */
    private var folderAddress: String = ""
    /** Where its last part that says the folder ends. */
    private var folderAddressEnd: Int = 0
    /** The folder's number; -1 when there is no such address. */
    private var folderAddressNumber: Int = -1
    /** The stem of the last address that was made from a number, and its number. */
    private var fromNumber: AddressStem? = null
    /** See [fromNumber]. */
    private var fromNumberNumber: Int = 0

    /**
     * Appends one listed track. [name] is the file's own name as the provider gave it, which is the display
     * path's last part unless that had to be changed. [unit] is the media volume or the picked tree.
     */
    fun add(
        uri: String,
        displayPath: String,
        sizeBytes: Long,
        modifiedMs: Long,
        name: String = displayPath.substringAfterLast('/'),
        unit: String = "",
    ) {
        /** The row's element in its block. */
        val row: Int = count % ROWS_PER_BLOCK
        if (row == 0) {
            blocks.add(PackedRowBlock())
        }
        // What:     `last()` is the list's final element.
        // Why:      the block being filled.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const block = blocks.at(-1)!;
        // ```
        /** The block the row goes into. */
        val block: PackedRowBlock = blocks.last()
        /** Where the last part of the path begins. */
        val cut: Int = displayPath.lastIndexOf('/') + 1
        // The folder keeps its slash, so that "/a" (an empty folder name) and "a" stay different.
        block.folder[row] = folderOf(displayPath, cut)
        // What:     `regionMatches(at, other, from, length)` compares two stretches without copying either out.
        // Why:      the file's own name is the path's last part unless that had to be changed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const same = displayPath.slice(cut) === name;
        // ```
        /** Whether the file's own name is the path's last part. */
        val same: Boolean = name.length == displayPath.length - cut &&
            displayPath.regionMatches(cut, name, 0, name.length)
        /** Bit saying the file's own name follows the last part. */
        val differs: Int = if (same) 0 else NAME_DIFFERS
        block.name[row] = if (same) {
            text.addText(displayPath, cut, displayPath.length)
        } else {
            text.add(packText(displayPath.substring(cut) + "/" + name))
        }
        if (!holdAsBefore(block, row, uri, displayPath, differs)) {
            holdAddress(block, row, uri, displayPath, differs)
        }
        block.unit[row] = unitNumber(unit).toByte()
        block.sizeBytes[row] = sizeBytes
        block.modifiedMs[row] = modifiedMs
        count += 1
    }

    // Kotlin's `fun name(): Type = expression` declares a function that answers the expression. The folder table
    // is handed over as it is, with its spare room: a filled slot is never written again, and a grown table is a
    // new array, so an answer keeps reading what it was made over.
    /**
     * The rows added so far, to be read in the order they were added: place zero is the first one added. Nothing is
     * sorted, and rows added later do not change what this answer reads. Only the builder's own thread calls it;
     * another thread may read the answer once it was handed over safely.
     */
    fun rowsAdded(): PackedRows = PackedRows(
        blocks = blocks.toTypedArray(),
        text = text.text(),
        // What:     `folders` is shared as the array it stands in, and `knownFolders` freezes how many entries the
        //           answer reads; a filled slot is never written again, so an answer keeps reading what it was made
        //           over while the builder adds folders past the frozen count.
        // Why:      a batch then costs its own rows, not a copy of the growing folder table.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folders: folders, knownFolders: folderNumbers.size,
        // ```
        folders = folders,
        knownFolders = folderNumbers.size,
        stems = stems.toTypedArray(),
        units = units.toTypedArray(),
        count = count,
    )

    /**
     * Makes this unused builder go on from [rows]: what is added next takes the places from their count on, and
     * the rows that are there stay where they are. Full blocks of rows are shared, the last block of rows and of
     * text is copied, so two builders that go on from the same rows do not write over each other. [snapshot] is
     * not for such a builder: the caller owns the order.
     */
    fun continueFrom(rows: PackedRows) {
        check(count == 0) { "a builder that holds rows already cannot go on from another" }
        blocks.addAll(rows.blocks)
        if (rows.count % ROWS_PER_BLOCK != 0) {
            blocks[blocks.size - 1] = blocks.last().copy()
        }
        text.continueFrom(rows.text)
        // What:     an `IntArray` is a fixed-length array of 32-bit whole numbers, unlike its sibling
        //           `Array<Int>`, which makes one object for each number; this holds the grown folder table with room.
        // Why:      `rows.folders` may carry spare room after the folders its rows know, and only those are copied
        //           and numbered here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folders = new Int32Array(Math.max(rows.knownFolders * 2, FIRST_FOLDERS));
        // rows.folders.copyInto(folders, 0, 0, rows.knownFolders);
        // ```
        folders = IntArray(maxOf(rows.knownFolders * 2, FIRST_FOLDERS))
        rows.folders.copyInto(folders, 0, 0, rows.knownFolders)
        // What:     `0 until rows.knownFolders` counts the folders the rows know, not the spare slots after them.
        // Why:      a spare slot holds 0, which is the first folder's number, and must not be entered into the map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let number = 0; number < rows.knownFolders; number += 1) folderNumbers.set(rows.folder(number), number);
        // ```
        for (number in 0 until rows.knownFolders) {
            folderNumbers[rows.folder(number)] = number
        }
        for (stem in rows.stems) {
            stemNumbers[stem] = stems.size
            stems.add(stem)
        }
        units.addAll(rows.units)
        count = rows.count
    }

    /**
     * Makes [unit] one the rows know before any row is under it, so that a later [PackedRows.setFirstFacts] can put a
     * row under it in place.
     */
    fun knowsUnit(unit: String) {
        unitNumber(unit)
    }

    /** Adds the rows of [rows] at [positions], each as [rows] holds it. */
    fun addFrom(rows: PackedTracks, positions: BitSet) {
        /** Position of the row being added. */
        var position: Int = positions.nextSetBit(0)
        while (position >= 0) {
            add(
                uri = rows.uriAt(position),
                displayPath = rows.pathAt(position),
                sizeBytes = rows.sizeBytesAt(position),
                modifiedMs = rows.modifiedMsAt(position),
                name = rows.nameAt(position),
                unit = rows.unitAt(position),
            )
            position = positions.nextSetBit(position + 1)
        }
    }

    /**
     * Appends one row read from a kept list, from the folder address base, its stored document id and display path.
     *
     * Why:      the file holds the id and path already, so building the whole address and taking it apart again
     *           for the packed columns would only cost time and heap.
     */
    fun addStored(base: String, documentId: String, displayPath: String) {
        /** The row's element in its block. */
        val row: Int = count % ROWS_PER_BLOCK
        if (row == 0) {
            blocks.add(PackedRowBlock())
        }
        /** The block the row goes into. */
        val block: PackedRowBlock = blocks.last()
        /** Where the last part of the path begins. */
        val cut: Int = displayPath.lastIndexOf('/') + 1
        block.folder[row] = folderOf(displayPath, cut)
        block.name[row] = text.addText(displayPath, cut, displayPath.length)
        /** What stands before the display path in the id, when the id ends in it. */
        val idPrefix: String? = if (documentId.endsWith(displayPath)) {
            documentId.substring(0, documentId.length - displayPath.length)
                .takeIf { it.isEmpty() || it.endsWith(':') || it.endsWith('/') }
        } else {
            null
        }
        /** The id as a fixed beginning and a plain number, when it has that form. */
        val numbered: NumberedId? = if (idPrefix == null) numberedIdIn(documentId) else null
        /** How the address will be made. */
        val wanted: Byte = if (idPrefix != null) {
            ADDRESS_FROM_PATH
        } else if (numbered != null) {
            ADDRESS_FROM_NUMBER
        } else {
            ADDRESS_FROM_DOCUMENT_ID
        }
        /** What the stem holds of the id: what stands before the path or the number. */
        val beginning: String = idPrefix ?: numbered?.idPrefix ?: ""
        /** What the address begins with, when it is not held whole. */
        val beginnings = AddressStem(base, beginning)
        /** The stem's number, or -1 when every number is taken. */
        val stem: Int = stemNumber(beginnings)
        /** How the address is made. */
        val form: Byte = if (stem < 0) ADDRESS_HELD_WHOLE else wanted
        block.stem[row] = maxOf(stem, 0).toByte()
        block.form[row] = form
        if (form == ADDRESS_HELD_WHOLE) {
            block.address[row] = text.add(packText(base + Uri.encode(documentId)))
        } else if (form == ADDRESS_FROM_DOCUMENT_ID) {
            block.address[row] = text.add(packText(documentId))
        } else if (form == ADDRESS_FROM_NUMBER) {
            block.address[row] = numbered!!.number
        }
        if (form == ADDRESS_FROM_PATH) {
            folderAddressNumber = -1
            fromPath = beginnings
            fromPathNumber = stem
        } else if (form == ADDRESS_FROM_NUMBER) {
            fromNumber = beginnings
            fromNumberNumber = stem
        }
        block.unit[row] = unitNumber("").toByte()
        block.sizeBytes[row] = 0L
        block.modifiedMs[row] = 0L
        count += 1
    }

    /** Writes what is known about the song at [place] into its row. */
    fun setKnown(place: Int, known: KnownTrack) {
        blocks[place / ROWS_PER_BLOCK].setKnown(place % ROWS_PER_BLOCK, known)
    }

    /** Gives a row this builder holds its first size, time and unit, as [PackedRows.setFirstFacts] does. */
    fun setFirstFacts(place: Int, unit: Int, sizeBytes: Long, modifiedMs: Long) {
        blocks[place / ROWS_PER_BLOCK].setFirstFacts(place % ROWS_PER_BLOCK, unit, sizeBytes, modifiedMs)
    }

    /** Writes the size and time of a row this builder holds, as [PackedRows.setFacts] does. */
    fun setFacts(place: Int, sizeBytes: Long, modifiedMs: Long) {
        blocks[place / ROWS_PER_BLOCK].setFacts(place % ROWS_PER_BLOCK, sizeBytes, modifiedMs)
    }

    /** The list of every row added so far; [comparisons] counts rows a lookup compares, when a test asked for it. */
    fun snapshot(comparisons: RowCompareCounter? = null): PackedTracks {
        // What:     `toTypedArray()` copies the lists of blocks, stems and units, not the rows.
        // Why:      the list given out never sees those lists grow; the folder table is shared with its frozen count,
        //           because a filled slot is never written again.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = new PackedRows([...blocks], text.text(), folders, folderNumbers.size, [...stems], [...units]);
        // ```
        /** The columns as they stand now. */
        val rows = PackedRows(
            blocks = blocks.toTypedArray(),
            text = text.text(),
            folders = folders,
            knownFolders = folderNumbers.size,
            stems = stems.toTypedArray(),
            units = units.toTypedArray(),
            count = count,
        )
        if (order.size != count) {
            order = orderWith(rows, order, count)
        }
        return PackedTracks(rows, order, comparisons)
    }

    /** The number of the folder [displayPath] has up to `cut`; the last row's is not looked up again. */
    private fun folderOf(displayPath: String, cut: Int): Int {
        if (lastFolderNumber >= 0 && cut == lastFolder.length && displayPath.startsWith(lastFolder)) {
            return lastFolderNumber
        }
        lastFolder = displayPath.substring(0, cut)
        lastFolderNumber = folderNumber(lastFolder)
        return lastFolderNumber
    }

    /**
     * Stores the row's address the way the last row of its kind was stored, when it is made the same way, and says
     * whether it did. It answers no whenever it is not sure; [holdAddress] then takes the address apart.
     */
    private fun holdAsBefore(block: PackedRowBlock, row: Int, uri: String, displayPath: String, differs: Int): Boolean {
        /** The stem of the last address made from its path. */
        val path: AddressStem? = fromPath
        if (path != null && goesOnAsPath(uri, displayPath, path)) {
            block.stem[row] = fromPathNumber.toByte()
            block.form[row] = (ADDRESS_FROM_PATH.toInt() or differs).toByte()
            return true
        }
        /** The stem of the last address made from a number. */
        val numbered: AddressStem = fromNumber ?: return false
        // An id that ends in the display path is made from the path, not from its number. Such an id would end in
        // the path's last character, so a path ending in a digit is left to the long way.
        if (!uri.startsWith(numbered.base) || displayPath.isEmpty() || displayPath.last() in '0'..'9') {
            return false
        }
        /** Where the number should begin. */
        val digits: Int = encodedEnd(uri, numbered.base.length, numbered.idPrefix)
        /** The number, or -1. */
        val number: Int = if (digits < 0) -1 else plainNumberFrom(uri, digits)
        if (number < 0) {
            return false
        }
        block.stem[row] = fromNumberNumber.toByte()
        block.form[row] = (ADDRESS_FROM_NUMBER.toInt() or differs).toByte()
        block.address[row] = number
        return true
    }

    // What:     `regionMatches` compares the beginnings of two strings without copying them.
    // Why:      the first row of a folder is read letter by letter up to its name; the rows after it compare that
    //           beginning whole and read only their own name. A match leaves no slash after the stem's base, as
    //           `Uri.encode` writes none, so the address is cut where [holdAddress] would cut it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!uri.startsWith(folderAddress.slice(0, folderAddressEnd))) return false;
    // ```
    /** Whether [uri] is the address made of [stem] and [displayPath], whose folder is the last row's. */
    private fun goesOnAsPath(uri: String, displayPath: String, stem: AddressStem): Boolean {
        /** Bytes of the path that are its folder. */
        val cut: Int = lastFolder.length
        if (folderAddressNumber == lastFolderNumber) {
            return uri.regionMatches(0, folderAddress, 0, folderAddressEnd) &&
                encodedEnd(uri, folderAddressEnd, displayPath, cut) == uri.length
        }
        if (!uri.startsWith(stem.base)) {
            return false
        }
        /** The place after the stem's part of the id. */
        val prefix: Int = encodedEnd(uri, stem.base.length, stem.idPrefix)
        /** The place after the folder. */
        val folder: Int = if (prefix < 0) -1 else encodedEnd(uri, prefix, displayPath, 0, cut)
        if (folder < 0 || encodedEnd(uri, folder, displayPath, cut) != uri.length) {
            return false
        }
        folderAddress = uri
        folderAddressEnd = folder
        folderAddressNumber = lastFolderNumber
        return true
    }

    /** Stores as little of [uri] as gives it back, and how to do that. */
    private fun holdAddress(block: PackedRowBlock, row: Int, uri: String, displayPath: String, differs: Int) {
        /** Where the last part of the address begins. */
        val cut: Int = uri.lastIndexOf('/') + 1
        /** What the address begins with. */
        val base: String = uri.substring(0, cut)
        /** Its last part. */
        val tail: String = uri.substring(cut)
        /** The provider's document id, or null. */
        val documentId: String? = documentIdIn(base, tail)
        // What:     `endsWith` as in TS. Where a volume or a folder ends, a document id has `:` or `/`.
        // Why:      an id that is that beginning plus the display path needs no byte of its own.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const derived = documentId?.endsWith(displayPath) && /[:/]$|^$/.test(idPrefix);
        // ```
        /** What stands before the display path in the document id, when the id ends in it. */
        val idPrefix: String? = if (documentId != null && documentId.endsWith(displayPath)) {
            documentId.substring(0, documentId.length - displayPath.length)
                .takeIf { it.isEmpty() || it.endsWith(':') || it.endsWith('/') }
        } else {
            null
        }
        /** The id, or the media library's last part, as a number behind a fixed beginning. */
        val numbered: NumberedId? = if (idPrefix == null) {
            // Outside a document address the id stands in the address as it is, and [PackedRows.uri] writes an
            // id encoded: only a bare number comes back the same, so anything before the number is held whole.
            numberedIdIn(documentId ?: tail)?.takeIf { documentId != null || it.idPrefix.isEmpty() }
        } else {
            null
        }
        /** How the address will be made, before its stem is known to have room. */
        val wanted: Byte = if (idPrefix != null) {
            ADDRESS_FROM_PATH
        } else if (numbered != null) {
            ADDRESS_FROM_NUMBER
        } else if (documentId != null) {
            ADDRESS_FROM_DOCUMENT_ID
        } else {
            ADDRESS_HELD_WHOLE
        }
        /** What the stem holds of the id: what stands before the path or the number. */
        val beginning: String = idPrefix ?: numbered?.idPrefix ?: ""
        /** What the address begins with, when it is not held whole. */
        val beginnings = AddressStem(base, beginning)
        /** The stem's number, or -1 when none is wanted or all numbers are taken. */
        val stem: Int = if (wanted == ADDRESS_HELD_WHOLE) -1 else stemNumber(beginnings)
        /** How the address is made. */
        val form: Byte = if (stem < 0) ADDRESS_HELD_WHOLE else wanted
        block.stem[row] = maxOf(stem, 0).toByte()
        // `or` joins the two bit fields.
        block.form[row] = (form.toInt() or differs).toByte()
        if (form == ADDRESS_HELD_WHOLE) {
            block.address[row] = text.add(packText(uri))
        } else if (form == ADDRESS_FROM_DOCUMENT_ID) {
            // What:     `!!` asserts a value is not null, TS's postfix `!`.
            // Why:      this form is chosen only with a document id.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // block.address[row] = text.add(packText(documentId!));
            // ```
            block.address[row] = text.add(packText(documentId!!))
        } else if (form == ADDRESS_FROM_NUMBER) {
            block.address[row] = numbered!!.number
        }
        if (form == ADDRESS_FROM_PATH) {
            // Another stem may have begun this row: what was compared for the folder no longer holds.
            folderAddressNumber = -1
            fromPath = beginnings
            fromPathNumber = stem
        } else if (form == ADDRESS_FROM_NUMBER) {
            fromNumber = beginnings
            fromNumberNumber = stem
        }
    }

    /** The number of a folder, storing its text the first time. */
    private fun folderNumber(folder: String): Int {
        // What:     `[key]` on a map gives the value or null.
        // Why:      a folder of twelve files holds its path once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = folderNumbers.get(folder); if (held !== undefined) return held;
        // ```
        /** Number given to this folder before. */
        val held: Int? = folderNumbers[folder]
        if (held != null) {
            return held
        }
        /** The next free number. */
        val number: Int = folderNumbers.size
        if (number == folders.size) {
            folders = folders.copyOf(number * 2)
        }
        folders[number] = text.add(packText(folder))
        folderNumbers[folder] = number
        return number
    }

    /** The number of a stem, or -1 when it is new and every number is taken. */
    private fun stemNumber(stem: AddressStem): Int {
        /** Number given before. */
        val held: Int? = stemNumbers[stem]
        if (held != null) {
            return held
        }
        if (stems.size == MOST_NUMBERED) {
            return -1
        }
        stems.add(stem)
        stemNumbers[stem] = stems.size - 1
        return stems.size - 1
    }

    /** The number of a storage unit. A phone has a few volumes and a list one picked tree. */
    private fun unitNumber(unit: String): Int {
        // What:     `indexOf` gives -1 when absent, as in TS.
        // Why:      a short list is searched faster than a map.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const held = units.indexOf(unit); if (held >= 0) return held;
        // ```
        /** Number given to this unit before. */
        val held: Int = units.indexOf(unit)
        if (held >= 0) {
            return held
        }
        // What:     `check(condition) { message }` throws `IllegalStateException` when false.
        // Why:      a number above a byte's range would name another unit silently.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (units.length >= 256) throw new Error(...);
        // ```
        check(units.size < MOST_NUMBERED) { "a packed track list holds at most $MOST_NUMBERED storage units" }
        units.add(unit)
        return units.size - 1
    }
}

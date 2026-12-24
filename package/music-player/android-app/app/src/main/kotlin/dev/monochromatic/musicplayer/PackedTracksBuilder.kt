// Takes a listing's tracks one at a time and makes [PackedTracks] of them.

// What:     `package` names the folder of names these declarations belong to.
// Why:      the app's other files of this package see them without an import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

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
    /** Path order of the rows in the last snapshot. */
    private var order = IntArray(0)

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
        block.folder[row] = folderNumber(displayPath.substring(0, cut))
        /** The path's last part. */
        val leaf: String = displayPath.substring(cut)
        /** Bit saying the file's own name follows the last part. */
        val differs: Int = if (name == leaf) 0 else NAME_DIFFERS
        block.name[row] = text.add(packText(if (name == leaf) leaf else "$leaf/$name"))
        holdAddress(block, row, uri, displayPath, differs)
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
        folders = folders,
        stems = stems.toTypedArray(),
        units = units.toTypedArray(),
    )

    /** The list of every row added so far. */
    fun snapshot(): PackedTracks {
        // What:     `toTypedArray()` and `copyOf(n)` copy the lists of blocks and folders, not the rows.
        // Why:      the list given out never sees them grow.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rows = new PackedRows([...blocks], text.text(), folders.slice(), [...stems], [...units]);
        // ```
        /** The columns as they stand now. */
        val rows = PackedRows(
            blocks = blocks.toTypedArray(),
            text = text.text(),
            folders = folders.copyOf(folderNumbers.size),
            stems = stems.toTypedArray(),
            units = units.toTypedArray(),
        )
        if (order.size != count) {
            order = orderWith(rows, order, count)
        }
        return PackedTracks(rows, order)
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
        val numbered: NumberedId? = if (idPrefix == null) numberedIdIn(documentId ?: tail) else null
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
        /** The stem's number, or -1 when none is wanted or all numbers are taken. */
        val stem: Int = if (wanted == ADDRESS_HELD_WHOLE) -1 else stemNumber(AddressStem(base, beginning))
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

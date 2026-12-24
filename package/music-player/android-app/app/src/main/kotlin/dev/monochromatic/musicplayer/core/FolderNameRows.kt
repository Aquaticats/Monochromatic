// What:     `package` places this file in the module of the player's pure rules.
// Why:      Line breaking is arithmetic over widths, so it needs no Android and no Compose.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

/** Row number that no row has, which marks the row of a cell's heading where a row's first name is asked for. */
internal const val HEADING_FROM: Int = -1

// What:     `data class` is a record whose equality compares its fields.
// Why:      A place in the names list that survives new rows: the rows change with the width and the library.
//
// In TS you'd write (pseudocode):
// ```ts
// type FolderNamesPlace = { cellKey: string; name: string | null; offsetPx: number };
// ```
/** A place in the folder names list, told by what stands there so that it can be found again in other rows. */
internal data class FolderNamesPlace(
    /** Key of the letter cell at the top of the view. */
    val cellKey: String,
    /** First folder name of the line at the top of the view, or null when the letter's heading stands there. */
    val name: String?,
    /** How far that heading or line is scrolled past the top, in pixels. */
    val offsetPx: Int,
)

// What:     `fun lineStarts(...): IntArray` returns the index of the first name on each line;
//           `IntArray` is an array of unboxed integers, which `List<Int>` is not.
// Why:      A library holds up to a hundred thousand folders, and boxed integers would cost several times the memory.
//
// In TS you'd write (pseudocode):
// ```ts
// function lineStarts(count: number, widthAt: (i: number) => number, available: number, spacing: number): Int32Array;
// ```
/**
 * Breaks targets into lines as a wrapping row does: each goes on the current line while it fits, else starts a line.
 *
 * @param count number of targets
 * @param widthAt width of one target in pixels; a target wider than a line takes a line of its own
 * @param availablePx width of a line in pixels
 * @param spacingPx gap between two targets on a line
 * @return index of the first target of each line, empty when there is no target
 */
internal fun lineStarts(count: Int, widthAt: (Int) -> Int, availablePx: Int, spacingPx: Int): IntArray {
    // What:     `IntArray(count)` allocates one slot per target, the most lines there can be.
    // Why:      Growing a list of unknown length would copy it several times.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const starts = new Int32Array(count);
    // ```
    /** First target of each line, with room for one line a target. */
    val starts = IntArray(count)
    /** Number of lines begun. */
    var lines = 0
    /** Width taken on the current line. */
    var usedPx = 0
    // `for (at in 0 until count)` is TS's `for (let at = 0; at < count; at++)`.
    for (at in 0 until count) {
        // `coerceAtMost` is `Math.min`: a wider target is measured by the line, where its text wraps.
        /** Width of this target, no wider than a line. */
        val widthPx: Int = widthAt(at).coerceAtMost(availablePx)
        if (lines == 0 || usedPx + spacingPx + widthPx > availablePx) {
            starts[lines] = at
            lines += 1
            usedPx = widthPx
        } else {
            usedPx += spacingPx + widthPx
        }
    }
    // `copyOf(n)` is `slice(0, n)`: only the used slots are kept.
    return starts.copyOf(lines)
}

// What:     `fun cellsOfFirstView(...)` returns the cells with their name lists cut down to the names of a first view.
// Why:      A large library takes long to lay out, and the first view needs only the names from the opened letter on.
//
// In TS you'd write (pseudocode):
// ```ts
// function cellsOfFirstView(cells: RailCell[], from: number, most: number): RailCell[];
// ```
/**
 * Returns [cells] holding at most [most] names between them: those of the cell at [from] and after it come first,
 * then those of the cells before it, nearest first, so that a view at the end of the list is filled too.
 *
 * @param cells letter cells in list order
 * @param from position of the cell the view opens at
 * @param most number of names to keep
 */
internal fun cellsOfFirstView(cells: List<RailCell>, from: Int, most: Int): List<RailCell> {
    /** Names kept of each cell. */
    val kept = IntArray(cells.size)
    /** Names still to hand out. */
    var left: Int = most
    // `(from until size) + (from - 1 downTo 0)` is TS's two loops in one: forward from `from`, then backward.
    for (at in (from until cells.size) + (from - 1 downTo 0)) {
        kept[at] = minOf(left, cells[at].names.size)
        left -= kept[at]
    }
    // `subList` is a view of the names, which copies nothing.
    return cells.mapIndexed { at, cell -> cell.copy(names = cell.names.subList(0, kept[at])) }
}

// What:     `class FolderNameRows` is the names list as rows: one row for each letter's heading,
//           then one for each line of names.
// Why:      A lazy list composes only the rows in view, so a letter of a thousand names costs what a screen shows.
//
// In TS you'd write (pseudocode):
// ```ts
// class FolderNameRows { constructor(cells, lineStartsOfCell) {} }
// ```
/**
 * The folder names list laid out as rows: for each cell its heading, then one row per line of names.
 *
 * Rows are held as two arrays of integers, so a hundred thousand folders cost a few hundred thousand bytes.
 */
internal class FolderNameRows(
    /** Letter cells in list order. */
    val cells: List<RailCell>,
    /** For each cell, the index in its names of the first name on each line. */
    lineStartsOfCell: List<IntArray>,
    /** Whether these rows hold only the names of a first view, shown while all are laid out. */
    val standsIn: Boolean = false,
) {
    /** Row of each cell's heading. */
    private val headingRows = IntArray(cells.size)

    /** Cell of each row. */
    private val rowCells: IntArray

    /** Index in its cell's names of each row's first name, or [HEADING_FROM] for a heading. */
    private val rowFroms: IntArray

    /** Number of rows. */
    val size: Int

    // `init` is the body of the constructor.
    init {
        /** Rows counted so far: one heading per cell and one per line. */
        var rows = 0
        for (cell in cells.indices) {
            headingRows[cell] = rows
            rows += 1 + lineStartsOfCell[cell].size
        }
        size = rows
        rowCells = IntArray(rows)
        rowFroms = IntArray(rows)
        for (cell in cells.indices) {
            /** Row of this cell's heading. */
            val heading: Int = headingRows[cell]
            rowCells[heading] = cell
            rowFroms[heading] = HEADING_FROM
            for (line in lineStartsOfCell[cell].indices) {
                rowCells[heading + 1 + line] = cell
                rowFroms[heading + 1 + line] = lineStartsOfCell[cell][line]
            }
        }
    }

    /** Position of the cell that [row] belongs to. */
    fun cellOf(row: Int): Int = rowCells[row]

    /** Row of the heading of the cell at [cell]. */
    fun headingRowOf(cell: Int): Int = headingRows[cell]

    /** Whether [row] is a letter's heading rather than a line of names. */
    fun isHeading(row: Int): Boolean = rowFroms[row] == HEADING_FROM

    /** Whether [row] is the last row of its cell, which carries the gap under the cell's names. */
    fun isLastOfCell(row: Int): Boolean = row == size - 1 || rowCells[row + 1] != rowCells[row]

    /** Index in the cell's names of the first name on the line at [row]. */
    fun fromOf(row: Int): Int = rowFroms[row]

    /** Index in the cell's names just past the last name on the line at [row]. */
    fun untilOf(row: Int): Int = if (isLastOfCell(row)) cells[rowCells[row]].names.size else rowFroms[row + 1]

    /** Names of the cell that stand on the line at [row]; a view, which copies nothing. */
    fun namesOn(row: Int): List<String> = cells[rowCells[row]].names.subList(fromOf(row), untilOf(row))

    /** Row of the line that holds the name at [nameAt] of the cell at [cell]. */
    fun rowOfName(cell: Int, nameAt: Int): Int {
        /** Lowest row the answer can be. */
        var low: Int = headingRows[cell] + 1
        /** Highest row the answer can be. */
        var high: Int = if (cell == cells.size - 1) size - 1 else headingRows[cell + 1] - 1
        // Binary search: the rows of one cell start at rising name indexes.
        while (low < high) {
            /** Upper middle row, so the loop always narrows. */
            val middle: Int = (low + high + 1) / 2
            if (rowFroms[middle] <= nameAt) {
                low = middle
            } else {
                high = middle - 1
            }
        }
        return low
    }

    /** Position of the cell with [key], or null when no cell has it. */
    private fun cellWithKey(key: String): Int? =
        cells.indexOfFirst { cell -> cell.key == key }.takeIf { at -> at >= 0 }

    /** Row where [place] stands now, or null when its letter is gone. A name that is gone leaves the heading. */
    fun rowOf(place: FolderNamesPlace): Int? {
        /** Cell of the place, when the letter is still there. */
        val cell: Int = cellWithKey(place.cellKey) ?: return null
        /** Index of the place's name in the cell, or -1 for a heading or a name that is gone. */
        val nameAt: Int = if (place.name == null) -1 else cells[cell].names.indexOf(place.name)
        return if (nameAt < 0) headingRows[cell] else rowOfName(cell = cell, nameAt = nameAt)
    }

    /** What stands at [row] scrolled by [offsetPx], or null when there is no such row. */
    fun placeAt(row: Int, offsetPx: Int): FolderNamesPlace? {
        if (row !in 0 until size) {
            return null
        }
        /** Cell that the row belongs to. */
        val cell: RailCell = cells[rowCells[row]]
        return FolderNamesPlace(
            cellKey = cell.key,
            name = if (isHeading(row)) null else cell.names[fromOf(row)],
            offsetPx = offsetPx,
        )
    }
}

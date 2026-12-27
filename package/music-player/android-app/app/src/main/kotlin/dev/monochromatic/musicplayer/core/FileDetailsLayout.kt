// Pure row packing for File details cells (D188): columns of equal width, wide values on their own row, chapters as
// a list. The dialog measures the text and passes the widths in, so the rules run in host JVM tests.

// What:     `package dev.monochromatic.musicplayer.core` places the layout rule beside the row messages.
// Why:      The rule depends on the row model only, so tests construct groups without Compose or Android.
package dev.monochromatic.musicplayer.core

/** Gap between equal-width fact cells in dp. */
internal const val FILE_DETAILS_CELL_GAP_DP: Float = 16f

/** Most columns a row of facts may use, chosen by the project. */
internal const val FILE_DETAILS_MAX_COLUMNS: Int = 5

/** Largest width of the File details dialog in dp, chosen by the project. */
internal const val FILE_DETAILS_MAX_WIDTH_DP: Float = 840f

/** Free distance from the dialog to each window or pane edge, in dp. */
internal const val FILE_DETAILS_EDGE_INSET_DP: Float = 16f

/** Minimum width of the chapter time column in dp including its gap, for a very short time text. */
internal const val FILE_DETAILS_MIN_TIME_COLUMN_DP: Float = 48f

/** Labels whose cells always stay cells, so a late measurement moves no other cell. */
internal val CELL_KEEPING_LABELS: Set<String> =
    setOf("Duration", "Bit rate", "Bit rate with the picture", "True peak", "Playback level")

/** Heading the shared package gives the chapter list. */
internal const val CHAPTERS_HEADING: String = "Chapters"

/** One cell: its label and the value right below it. */
internal data class FactCell(
    /** Label of the cell. */
    val label: String,
    /** Value shown below the label and wrapped inside the cell. */
    val value: String,
)

/** One laid-out row of a File details group. */
internal sealed interface FileDetailsRow {
    /** A row of up to [columns] equal cells filled from left to right. */
    data class Cells(val cells: List<FactCell>) : FileDetailsRow

    /** A full-width fact or long text with its label above its wrapped value. */
    data class Wide(
        val label: String,
        val value: String,
        val longText: Boolean = false,
        val continuesAbove: Boolean = false,
    ) : FileDetailsRow

    /** One chapter: its time in the narrow column and its title beside it. */
    data class Chapter(val time: String, val title: String) : FileDetailsRow
}

/** Laid-out rows of one group with its heading. */
internal data class FileDetailsGroupLayout(
    /** Group heading, empty for the recording's own rows. */
    val heading: String,
    /** Packed rows in reading order. */
    val rows: List<FileDetailsRow>,
)

/**
 * How many equal-width cells of the width of [encoderWidthPx] fit in [availableWidthPx] with [gapPx] between them,
 * at least one and at most five.
 */
internal fun fileDetailsColumnCount(
    availableWidthPx: Float,
    encoderWidthPx: Float,
    gapPx: Float,
): Int {
    if (encoderWidthPx <= 0f) {
        return 1
    }
    /** Width of one column when [columns] cells stand side by side. */
    var columns: Int = 1
    while (columns < FILE_DETAILS_MAX_COLUMNS &&
        (columns + 1) * encoderWidthPx + columns * gapPx <= availableWidthPx
    ) {
        columns += 1
    }
    return columns
}

/** Width of one cell when [columns] equal cells and their gaps share [availableWidthPx]. */
internal fun fileDetailsCellWidthPx(
    availableWidthPx: Float,
    columns: Int,
    gapPx: Float,
): Float {
    require(columns >= 1) { "Column count must be at least one, was $columns." }
    return ((availableWidthPx - (columns - 1) * gapPx) / columns).coerceAtLeast(0f)
}

/** Available width inside the dialog when the window has [paneWidthDp] and [startInsetDp] and [endInsetDp] are free. */
internal fun fileDetailsDialogWidthDp(
    paneWidthDp: Float,
    startInsetDp: Float,
    endInsetDp: Float,
): Float {
    /** Width left after both free edges. */
    val contentWidth: Float = paneWidthDp - startInsetDp - endInsetDp
    return minOf(contentWidth.coerceAtLeast(0f), FILE_DETAILS_MAX_WIDTH_DP)
}

/**
 * Packs one group's rows into cell rows, wide rows and chapter rows.
 * A cell value that does not fit [cellWidthPx] on one line becomes a wide row, except the four changing labels.
 */
internal fun layoutFactGroup(
    group: FileFactGroup,
    columns: Int,
    cellWidthPx: Float,
    measureValueWidthPx: (String) -> Float,
): FileDetailsGroupLayout {
    /** Rows packed for this group. */
    val rows: MutableList<FileDetailsRow> = mutableListOf()
    /** Cells waiting for the current row to fill. */
    val pending: MutableList<FactCell> = mutableListOf()
    /** Emits the pending cells as one row and clears them. */
    fun flush() {
        if (pending.isNotEmpty()) {
            rows.add(FileDetailsRow.Cells(pending.toList()))
            pending.clear()
        }
    }
    for (row in group.rows) {
        when {
            row.standsBelowItsLabel -> {
                flush()
                rows.add(
                    FileDetailsRow.Wide(
                        label = row.label,
                        value = row.value,
                        longText = true,
                        continuesAbove = row.continuesAbove,
                    ),
                )
            }
            group.heading == CHAPTERS_HEADING -> {
                flush()
                rows.add(FileDetailsRow.Chapter(time = row.label, title = row.value))
            }
            row.label !in CELL_KEEPING_LABELS && measureValueWidthPx(row.value) > cellWidthPx -> {
                flush()
                rows.add(FileDetailsRow.Wide(label = row.label, value = row.value))
            }
            else -> {
                pending.add(FactCell(label = row.label, value = row.value))
                if (pending.size == columns) {
                    flush()
                }
            }
        }
    }
    flush()
    return FileDetailsGroupLayout(heading = group.heading, rows = rows)
}

/** Packs every group in D188 order, each group beginning a new row. */
internal fun layoutFactGroups(
    groups: List<FileFactGroup>,
    columns: Int,
    cellWidthPx: Float,
    measureValueWidthPx: (String) -> Float,
): List<FileDetailsGroupLayout> = groups.map { group ->
    layoutFactGroup(
        group = group,
        columns = columns,
        cellWidthPx = cellWidthPx,
        measureValueWidthPx = measureValueWidthPx,
    )
}

/** Where the File details dialog sits in its window and how wide it is. */
internal data class FileDetailsPlacement(
    /** Whether the dialog stands whole in the right half, away from a vertical crease. */
    val inRightHalf: Boolean,
    /** Distance kept free at the start edge in dp. */
    val startInsetDp: Float,
    /** Distance kept free at the end edge in dp. */
    val endInsetDp: Float,
    /** Width of the dialog surface in dp. */
    val widthDp: Float,
)

/**
 * Places the File details dialog in a window [windowWidthDp] wide: in the right half with two panes and no horizontal
 * hinge band, in the whole window with a horizontal band, with 16 dp edges and the right pane's crease clearance.
 */
internal fun fileDetailsPlacement(
    windowWidthDp: Float,
    creasePresent: Boolean,
    tabletopBandPresent: Boolean,
    creaseWidthPx: Float?,
    density: Float,
): FileDetailsPlacement {
    /** Whether the dialog stands whole in the right half, replacing the window with half of it. */
    val inRightHalf: Boolean = creasePresent && !tabletopBandPresent
    /** Width of the area the dialog may use before its own edge insets. */
    val paneWidthDp: Float = if (inRightHalf) windowWidthDp / 2f else windowWidthDp
    /** Clearance of the right pane on the side of the crease, zero when there is no vertical crease. */
    val clearance: PaneClearance = rightPaneClearance(
        creaseWidthPx = if (inRightHalf) creaseWidthPx else null,
        density = density,
    )
    /** Distance kept free at the start edge. */
    val startInsetDp: Float = maxOf(FILE_DETAILS_EDGE_INSET_DP, clearance.startDp)
    /** Distance kept free at the end edge. */
    val endInsetDp: Float = maxOf(FILE_DETAILS_EDGE_INSET_DP, clearance.endDp)
    return FileDetailsPlacement(
        inRightHalf = inRightHalf,
        startInsetDp = startInsetDp,
        endInsetDp = endInsetDp,
        widthDp = fileDetailsDialogWidthDp(
            paneWidthDp = paneWidthDp,
            startInsetDp = startInsetDp,
            endInsetDp = endInsetDp,
        ),
    )
}

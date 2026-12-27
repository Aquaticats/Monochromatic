package dev.monochromatic.musicplayer.core

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** D188 column layout rules: equal columns filled left to right then down, wide values on their own row. */
class FileDetailsLayoutTest {
    private fun row(label: String, value: String, below: Boolean = false) =
        FileFactRow(label = label, value = value, standsBelowItsLabel = below)

    private fun group(heading: String, vararg rows: FileFactRow) =
        FileFactGroup(heading = heading, rows = rows.toList())

    /** Fewer columns fit as the text grows, and the count never leaves one to five. */
    @Test
    fun columnCountFollowsTheWidthAndTextSize() {
        assertEquals(1, fileDetailsColumnCount(availableWidthPx = 80f, encoderWidthPx = 100f, gapPx = 16f))
        assertEquals(
            3,
            fileDetailsColumnCount(availableWidthPx = 360f, encoderWidthPx = 100f, gapPx = 16f),
        )
        assertEquals(
            5,
            fileDetailsColumnCount(availableWidthPx = 1000f, encoderWidthPx = 100f, gapPx = 16f),
        )
        assertEquals(
            1,
            fileDetailsColumnCount(availableWidthPx = 360f, encoderWidthPx = 240f, gapPx = 16f),
        )
    }

    /** Short facts stand beside their neighbours in a wide list and below them in a narrow list with large text. */
    @Test
    fun shortFactsShareARowOnlyWhenTheyFitBesideEachOther() {
        val sound = group("Sound", row("Title", "Song"), row("Artist", "Person"))
        val wideColumns = fileDetailsColumnCount(availableWidthPx = 600f, encoderWidthPx = 100f, gapPx = 16f)
        val wide = layoutFactGroup(
            group = sound,
            columns = wideColumns,
            cellWidthPx = fileDetailsCellWidthPx(availableWidthPx = 600f, columns = wideColumns, gapPx = 16f),
            measureValueWidthPx = { value -> value.length * 8f },
        )
        assertEquals(
            listOf(
                FileDetailsRow.Cells(
                    cells = listOf(
                        FactCell(label = "Title", value = "Song"),
                        FactCell(label = "Artist", value = "Person"),
                    ),
                ),
            ),
            wide.rows,
        )

        val narrowColumns = fileDetailsColumnCount(availableWidthPx = 260f, encoderWidthPx = 240f, gapPx = 16f)
        val narrow = layoutFactGroup(
            group = sound,
            columns = narrowColumns,
            cellWidthPx = fileDetailsCellWidthPx(availableWidthPx = 260f, columns = narrowColumns, gapPx = 16f),
            measureValueWidthPx = { value -> value.length * 8f },
        )
        assertEquals(
            listOf(
                FileDetailsRow.Cells(cells = listOf(FactCell(label = "Title", value = "Song"))),
                FileDetailsRow.Cells(cells = listOf(FactCell(label = "Artist", value = "Person"))),
            ),
            narrow.rows,
        )
    }

    /** Cells fill left to right, and the next cells start on the row below. */
    @Test
    fun cellsFillLeftToRightThenDownInD188Order() {
        val group = group(
            "Other tags",
            row("A", "1"),
            row("B", "2"),
            row("C", "3"),
        )
        val layout = layoutFactGroup(
            group = group,
            columns = 2,
            cellWidthPx = 100f,
            measureValueWidthPx = { value -> value.length * 8f },
        )
        assertEquals(
            listOf(
                FileDetailsRow.Cells(
                    cells = listOf(
                        FactCell(label = "A", value = "1"),
                        FactCell(label = "B", value = "2"),
                    ),
                ),
                FileDetailsRow.Cells(cells = listOf(FactCell(label = "C", value = "3"))),
            ),
            layout.rows,
        )
    }

    /** A value too wide for its cell takes a full-width row of its own. */
    @Test
    fun longValueTakesItsOwnFullWidthRow() {
        val group = group(
            "Other tags",
            row("Short", "x"),
            row("Comment", "a long value that cannot fit in one cell"),
            row("Next", "y"),
        )
        val layout = layoutFactGroup(
            group = group,
            columns = 3,
            cellWidthPx = 80f,
            measureValueWidthPx = { value -> value.length * 8f },
        )
        assertEquals(
            listOf(
                FileDetailsRow.Cells(cells = listOf(FactCell(label = "Short", value = "x"))),
                FileDetailsRow.Wide(
                    label = "Comment",
                    value = "a long value that cannot fit in one cell",
                    longText = false,
                ),
                FileDetailsRow.Cells(cells = listOf(FactCell(label = "Next", value = "y"))),
            ),
            layout.rows,
        )
    }

    /** Duration, bit rate, true peak and playback level keep their cell so a late measurement moves nothing. */
    @Test
    fun changingMeasurementsKeepTheirCellAndMoveNoOtherCell() {
        val rowsBefore = arrayOf(
            row("Format", "FLAC"),
            row("Bit rate", "1,012 kbps"),
            row("Sample rate", "96,000 Hz"),
            row("Duration", "Unknown"),
            row("True peak", "Not measured yet"),
            row("Playback level", "Not measured yet"),
        )
        val rowsAfter = arrayOf(
            row("Format", "FLAC"),
            row("Bit rate", "1,012 kbps"),
            row("Sample rate", "96,000 Hz"),
            row("Duration", "3:24"),
            row("True peak", "−0.4 dBTP"),
            row("Playback level", "−0.6 dB"),
        )
        val before = layoutFactGroup(
            group = group("Sound", *rowsBefore),
            columns = 5,
            cellWidthPx = 100f,
            measureValueWidthPx = { value -> value.length * 8f },
        )
        val after = layoutFactGroup(
            group = group("Sound", *rowsAfter),
            columns = 5,
            cellWidthPx = 100f,
            measureValueWidthPx = { value -> value.length * 8f },
        )
        assertEquals(before.rows.size, after.rows.size)
        assertTrue(after.rows.all { it is FileDetailsRow.Cells })
        assertEquals(
            listOf(5, 1),
            before.rows.map { row -> (row as FileDetailsRow.Cells).cells.size },
        )
        assertEquals(
            listOf(5, 1),
            after.rows.map { row -> (row as FileDetailsRow.Cells).cells.size },
        )
        assertEquals(
            before.rows.flatMap { row -> (row as FileDetailsRow.Cells).cells.map { cell -> cell.label } },
            after.rows.flatMap { row -> (row as FileDetailsRow.Cells).cells.map { cell -> cell.label } },
        )
    }

    /** Every group starts a new row, and chapters form a list with time beside title. */
    @Test
    fun groupsStartNewRowsAndChaptersAreAList() {
        val groups = listOf(
            group("Sound", row("Format", "FLAC")),
            group("Chapters", row("0:00", "Opening"), row("1:30", "Second part")),
        )
        val layouts = layoutFactGroups(
            groups = groups,
            columns = 5,
            cellWidthPx = 100f,
            measureValueWidthPx = { value -> value.length * 8f },
        )
        assertEquals(listOf("Sound", "Chapters"), layouts.map { layout -> layout.heading })
        assertEquals(
            listOf(FileDetailsRow.Cells(cells = listOf(FactCell(label = "Format", value = "FLAC")))),
            layouts[0].rows,
        )
        assertEquals(
            listOf(
                FileDetailsRow.Chapter(time = "0:00", title = "Opening"),
                FileDetailsRow.Chapter(time = "1:30", title = "Second part"),
            ),
            layouts[1].rows,
        )
    }

    /** The dialog fills the window or half of it minus 16 dp each side, never wider than 840 dp. */
    @Test
    fun dialogWidthStaysInsideTheWindowAndTheMaximum() {
        assertEquals(368f, fileDetailsDialogWidthDp(paneWidthDp = 400f, startInsetDp = 16f, endInsetDp = 16f))
        assertEquals(840f, fileDetailsDialogWidthDp(paneWidthDp = 1200f, startInsetDp = 16f, endInsetDp = 16f))
        assertEquals(
            300f,
            fileDetailsDialogWidthDp(paneWidthDp = 380f, startInsetDp = 64f, endInsetDp = 16f),
        )
    }

    /** Upright and sideways windows, a vertical fold and a horizontal hinge band place the dialog as D188 asks. */
    @Test
    fun dialogPlacementCoversUprightSidewaysAndBothFolds() {
        val upright = fileDetailsPlacement(
            windowWidthDp = 400f,
            creasePresent = false,
            tabletopBandPresent = false,
            creaseWidthPx = null,
            density = 2f,
        )
        assertFalse(upright.inRightHalf)
        assertEquals(16f, upright.startInsetDp)
        assertEquals(16f, upright.endInsetDp)
        assertEquals(368f, upright.widthDp)

        val sideways = fileDetailsPlacement(
            windowWidthDp = 923f,
            creasePresent = false,
            tabletopBandPresent = false,
            creaseWidthPx = null,
            density = 2f,
        )
        assertFalse(sideways.inRightHalf)
        assertEquals(16f, sideways.startInsetDp)
        assertEquals(16f, sideways.endInsetDp)
        assertEquals(840f, sideways.widthDp)

        val verticalFold = fileDetailsPlacement(
            windowWidthDp = 923f,
            creasePresent = true,
            tabletopBandPresent = false,
            creaseWidthPx = null,
            density = 2f,
        )
        assertTrue(verticalFold.inRightHalf)
        assertEquals(16f, verticalFold.startInsetDp)
        assertEquals(16f, verticalFold.endInsetDp)
        assertEquals(429.5f, verticalFold.widthDp)

        val wideVerticalFold = fileDetailsPlacement(
            windowWidthDp = 800f,
            creasePresent = true,
            tabletopBandPresent = false,
            creaseWidthPx = 400f,
            density = 2f,
        )
        assertTrue(wideVerticalFold.inRightHalf)
        assertEquals(100f, wideVerticalFold.startInsetDp)
        assertEquals(16f, wideVerticalFold.endInsetDp)
        assertEquals(284f, wideVerticalFold.widthDp)

        val horizontalFold = fileDetailsPlacement(
            windowWidthDp = 800f,
            creasePresent = true,
            tabletopBandPresent = true,
            creaseWidthPx = 400f,
            density = 2f,
        )
        assertFalse(horizontalFold.inRightHalf)
        assertEquals(16f, horizontalFold.startInsetDp)
        assertEquals(16f, horizontalFold.endInsetDp)
        assertEquals(768f, horizontalFold.widthDp)
    }
}

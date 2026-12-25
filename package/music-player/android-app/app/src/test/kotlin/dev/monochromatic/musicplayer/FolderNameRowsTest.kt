//! Where the folder picker's lines break, what stands on each row, and how a place is found again
package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.FolderNameRows
import dev.monochromatic.musicplayer.core.FolderNamesPlace
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.cellsOfFirstView
import dev.monochromatic.musicplayer.core.lineStarts
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/** Width of one target in these cases. */
private const val TARGET_PX: Int = 40

/** Gap between targets in these cases. */
private const val SPACING_PX: Int = 10

/** Covers line breaking, the rows made from it, and the scroll that keeps a place. */
class FolderNameRowsTest {
    /** A letter of five names, two to a line, and a letter of one. */
    private val rows = FolderNameRows(
        cells = listOf(
            RailCell(key = "latinA", label = "A", names = listOf("Aa", "Ab", "Ac", "Ad", "Ae")),
            RailCell(key = "latinB", label = "B", names = listOf("Ba")),
        ),
        lineStartsOfCell = listOf(intArrayOf(0, 2, 4), intArrayOf(0)),
    )

    /** A target goes on a line while it fits with the gap, to the pixel. */
    @Test
    fun linesBreakWhereTheNextTargetWouldNotFit() {
        val twoFit: Int = TARGET_PX + SPACING_PX + TARGET_PX
        assertArrayEquals(intArrayOf(0, 2, 4), lineStarts(5, { TARGET_PX }, twoFit, SPACING_PX))
        assertArrayEquals(intArrayOf(0, 1, 2), lineStarts(3, { TARGET_PX }, twoFit - 1, SPACING_PX))
    }

    /** A target wider than a line stands alone, and no target makes no line. */
    @Test
    fun aWideTargetTakesALineAndNoneTakesNone() {
        val widths = intArrayOf(TARGET_PX, TARGET_PX * 5, TARGET_PX)
        assertArrayEquals(intArrayOf(0, 1, 2), lineStarts(widths.size, { at -> widths[at] }, TARGET_PX * 2, SPACING_PX))
        assertArrayEquals(intArrayOf(), lineStarts(0, { TARGET_PX }, TARGET_PX, SPACING_PX))
    }

    /** Each cell has a heading row and a row per line, and each name is found on its line. */
    @Test
    fun rowsAreHeadingsAndLines() {
        assertEquals(6, rows.size)
        assertEquals(listOf("Ac", "Ad"), rows.namesOn(2))
        assertEquals(listOf("Ae"), rows.namesOn(3))
        assertEquals(listOf(1, 1, 2, 2, 3), (0..4).map { at -> rows.rowOfName(cell = 0, nameAt = at) })
        assertEquals(5, rows.rowOfName(cell = 1, nameAt = 0))
    }

    /** A place is told by its letter and first name, and found in other rows; a name that is gone leaves the heading. */
    @Test
    fun aPlaceIsFoundAgain() {
        val place = FolderNamesPlace(cellKey = "latinA", name = "Ac", offsetPx = 3)
        assertEquals(place, rows.placeAt(row = 2, offsetPx = 3))
        assertEquals(2, rows.rowOf(place))
        assertEquals(0, rows.rowOf(place.copy(name = "gone")))
        assertNull(rows.rowOf(place.copy(cellKey = "latinZ")))
        assertNull(rows.placeAt(row = rows.size, offsetPx = 0))
    }

    /** The names of a first view come from the opened letter on, then from the letters before, nearest first. */
    @Test
    fun aFirstViewTakesTheOpenedLetterFirst() {
        fun kept(from: Int, most: Int): List<Int> =
            cellsOfFirstView(cells = rows.cells, from = from, most = most).map { cell -> cell.names.size }
        assertEquals(listOf(3, 0), kept(from = 0, most = 3))
        assertEquals(listOf(2, 1), kept(from = 1, most = 3))
        assertEquals(listOf(5, 1), kept(from = 1, most = 10))
    }

    /** A rail tap made before there are rows is where the list stands once they come. */
    @Test
    fun aTapBeforeTheRowsIsKept() {
        val scroll = FolderNamesScroll()
        runBlocking { scroll.jumpTo("latinB") }
        scroll.show(next = rows, opening = null)
        assertEquals(4, scroll.listState.firstVisibleItemIndex)
    }
}

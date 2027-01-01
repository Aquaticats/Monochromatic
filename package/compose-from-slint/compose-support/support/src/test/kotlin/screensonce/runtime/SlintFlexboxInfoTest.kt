// What: checks the pure layout-info answers of flexboxes without drawing.
// Why: a parent box or flexbox solves a nested flexbox's size from these fields, so they are its contract.
package screensonce.runtime

// What: JUnit annotations run the plain JVM test.
// Why: these checks need no Android framework, only the pure Kotlin info functions.
//
// In TS you'd write (pseudocode):
// ```ts
// // JUnit 4
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

// What: `SlintFlexboxInfoTest` pins an empty flexbox's padding, a wrapping flexbox's square preferred width, a
// no-wrap row's sum and a row's wrapped height.
// Why: these are the values the flexbox numeric fixtures and the nested box case depend on.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintFlexboxInfoTest { ... }
// ```
class SlintFlexboxInfoTest {
    // What: `emptyFlexboxReportsItsPadding` checks the empty flexbox rule on both axes.
    // Why: Slint's empty flexbox reports its padding sum as minimum, preferred and maximum.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('empty flexbox info', () => { ... });
    // ```
    @Test
    fun emptyFlexboxReportsItsPadding() {
        val emptyRow = SlintFlexbox(
            paddingLeft = 4f,
            paddingRight = 6f,
            cells = { emptyList() },
        )
        val horizontal = emptyRow.infoH()
        assertEquals(10f, horizontal.min, 0.001f)
        assertEquals(10f, horizontal.preferred, 0.001f)
        assertEquals(10f, horizontal.max, 0.001f)
        val emptyColumn = SlintFlexbox(
            direction = FlexDirection.Column,
            paddingTop = 3f,
            paddingBottom = 8f,
            cells = { emptyList() },
        )
        val vertical = emptyColumn.infoV(100f)
        assertEquals(11f, vertical.min, 0.001f)
        assertEquals(11f, vertical.preferred, 0.001f)
        assertEquals(11f, vertical.max, 0.001f)
    }

    // What: `wrappingRowUsesSquarePreferredWidth` checks the 106 preferred width the nested box fixture measured.
    // Why: three 50 wide items with gap 6 pick two items' width by the square target.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('wrapping preferred width', () => { ... });
    // ```
    @Test
    fun wrappingRowUsesSquarePreferredWidth() {
        val row = SlintFlexbox(
            direction = FlexDirection.Row,
            wrap = FlexWrap.Wrap,
            spacing = 6f,
            cells = {
                listOf(
                    SlintBoxCell(source = SlintRectangle(width = 50f, height = 20f)),
                    SlintBoxCell(source = SlintRectangle(width = 50f, height = 20f)),
                    SlintBoxCell(source = SlintRectangle(width = 50f, height = 20f)),
                )
            },
        )
        val info = row.infoH()
        assertEquals(50f, info.min, 0.001f)
        assertEquals(106f, info.preferred, 0.001f)
        assertTrue(info.max.isInfinite())
        val vertical = row.infoV(106f)
        assertEquals(46f, vertical.preferred, 0.001f)
    }

    // What: `noWrapRowSumsWidthsAndGaps` checks a no-wrap row's minimum and preferred width and stretch sum.
    // Why: no-wrap sums cells and gaps rather than taking the widest single cell.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('no-wrap sum', () => { ... });
    // ```
    @Test
    fun noWrapRowSumsWidthsAndGaps() {
        val row = SlintFlexbox(
            direction = FlexDirection.Row,
            wrap = FlexWrap.NoWrap,
            spacing = 4f,
            cells = {
                listOf(
                    SlintBoxCell(source = SlintRectangle(width = 20f, height = 10f)),
                    SlintBoxCell(source = SlintRectangle(width = 30f, height = 10f)),
                )
            },
        )
        val info = row.infoH()
        assertEquals(54f, info.min, 0.001f)
        assertEquals(54f, info.preferred, 0.001f)
        assertEquals(2f, info.stretch, 0.001f)
        assertTrue(info.max.isInfinite())
    }

    // What: `columnWrappingInfoCountsColumnsForALiteralHeight` checks a column's width from a settled height.
    // Why: a wrapping column counts the columns that fit its literal height and reports one column when unknown.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('column cross info', () => { ... });
    // ```
    @Test
    fun columnWrappingInfoCountsColumnsForALiteralHeight() {
        val column = SlintFlexbox(
            direction = FlexDirection.Column,
            wrap = FlexWrap.Wrap,
            spacingHorizontal = 10f,
            spacingVertical = 8f,
            cells = {
                listOf(
                    SlintBoxCell(source = SlintRectangle(width = 60f, height = 40f)),
                    SlintBoxCell(source = SlintRectangle(width = 60f, height = 40f)),
                    SlintBoxCell(source = SlintRectangle(width = 60f, height = 40f)),
                )
            },
        )
        val settled = column.infoH(100f)
        assertEquals(130f, settled.preferred, 0.001f)
        val unknown = column.infoH()
        assertEquals(60f, unknown.preferred, 0.001f)
    }
}

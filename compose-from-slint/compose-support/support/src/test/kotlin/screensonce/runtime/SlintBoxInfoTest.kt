// What: checks the pure layout-info answers of texts, rectangles and nested boxes without drawing.
// Why: a parent layout solves sizes from these six fields, so their values are the contract between the boxes.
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

// What: `SlintBoxInfoTest` pins the pure info values of an empty box, a rectangle and a nested column.
// Why: the numeric screen tests show the result; these assertions name the info fields that produced it.
//
// In TS you'd write (pseudocode):
// ```ts
// class SlintBoxInfoTest { ... }
// ```
class SlintBoxInfoTest {
    // What: `emptyBoxMainInfoFollowsAlignment` checks an empty column's preferred padding and its max under stretch
    // or under another alignment.
    // Why: the page's empty-box numeric test states both values.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('empty box info', () => { ... });
    // ```
    @Test
    fun emptyBoxMainInfoFollowsAlignment() {
        // What: `stretched` is an empty column with 4 top and 6 bottom padding under the default stretch alignment.
        // Why: its main axis info must be exactly its 10 pixels of padding with max equal to min.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stretched = SlintBox(false, paddingTop = 4, paddingBottom = 6, cells = () => []);
        // ```
        val stretched = SlintBox(
            horizontal = false,
            paddingTop = 4f,
            paddingBottom = 6f,
            alignment = BoxAlignment.Stretch,
            cells = { emptyList() },
        )
        val stretchedInfo = stretched.infoV(100f)
        assertEquals(10f, stretchedInfo.min, 0.001f)
        assertEquals(10f, stretchedInfo.preferred, 0.001f)
        assertEquals(10f, stretchedInfo.max, 0.001f)
        // What: `started` is the same empty column aligned to the start.
        // Why: non-stretch alignment leaves its max unbounded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const started = SlintBox(false, paddingTop = 4, paddingBottom = 6, alignment = Start, cells = () => []);
        // ```
        val started = SlintBox(
            horizontal = false,
            paddingTop = 4f,
            paddingBottom = 6f,
            alignment = BoxAlignment.Start,
            cells = { emptyList() },
        )
        val startedInfo = started.infoV(100f)
        assertEquals(10f, startedInfo.min, 0.001f)
        assertEquals(10f, startedInfo.preferred, 0.001f)
        assertTrue(startedInfo.max.isInfinite())
    }

    // What: `rectangleInfoUsesItsWrittenConstraints` checks a rectangle's default zero preferred size, a fixed
    // width and a percent width.
    // Why: the cell overrides and the solve rules read these fields.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('rectangle info', () => { ... });
    // ```
    @Test
    fun rectangleInfoUsesItsWrittenConstraints() {
        val plain = SlintRectangle().infoH()
        assertEquals(0f, plain.preferred, 0.001f)
        assertTrue(plain.max.isInfinite())
        val fixed = SlintRectangle(width = 40f).infoH()
        assertEquals(40f, fixed.min, 0.001f)
        assertEquals(40f, fixed.preferred, 0.001f)
        assertEquals(40f, fixed.max, 0.001f)
        val percent = SlintRectangle(widthPercent = 50f).infoH()
        assertEquals(50f, percent.minPercent, 0.001f)
        assertEquals(50f, percent.maxPercent, 0.001f)
        assertEquals(0f, percent.min, 0.001f)
        assertTrue(percent.max.isInfinite())
    }

    // What: `nestedBoxSumsItsCellsAndPadding` checks a column's vertical info from two fixed-height cells.
    // Why: a parent layout uses these sums to place the column's siblings.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test('nested box sums', () => { ... });
    // ```
    @Test
    fun nestedBoxSumsItsCellsAndPadding() {
        val column = SlintBox(
            horizontal = false,
            paddingTop = 5f,
            paddingBottom = 7f,
            spacing = 8f,
            cells = {
                listOf(
                    SlintBoxCell(source = SlintRectangle(height = 20f)),
                    SlintBoxCell(source = SlintRectangle(height = 30f)),
                )
            },
        )
        val info = column.infoV(100f)
        assertEquals(20f + 30f + 8f + 5f + 7f, info.min, 0.001f)
        assertEquals(70f, info.preferred, 0.001f)
    }
}

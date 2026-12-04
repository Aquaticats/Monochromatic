// The measurement that chose E3's placement, kept beside the rule: a page scrolled through the hinge band in the
// Fold's own pixels, with what a reader sees. It shows the two costs the owner accepted for the measured-worst option,
// in numbers: the rows past the hinge hold still for one row of scroll and then jump one row, and the row leaving the
// hinge jumps by the band plus its own text. It also shows what the earlier drawing-offset rule cost instead: a title
// drawn inside the box of the row below it, which reads as that row's second line and takes its taps with it.

// What:     `package dev.monochromatic.musicplayer.core` places the measurement beside the rule it measures.
// Why:      The model is a page of the rule's own blocks, scrolled frame by frame, so the numbers stay in step with it.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     JUnit's value and boolean assertions and its test annotation register each measured claim.
// Why:      The case compares whole-pixel measurements, so the assertions read as numbers a reader can check.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val BAND_TOP_PX: Int = 400` places the band away from the page's ends.
// Why:      A band at the page's edge would clip the crossing rows and hide a mistake between clipping and hopping.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_TOP_PX = 400;
// ```
/** Top edge of the hinge band the page scrolls through, in an invented container's pixels. */
private const val BAND_TOP_PX: Int = 400

// What:     `private const val BAND_HEIGHT_PX: Int = 110` is the crease floor `CREASE_FLOOR_WIDTH_PX`.
// Why:      D110's 7.5 mm floor is 110 px on the Fold's inner display, which is the band the rule acts on (E2, E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_HEIGHT_PX = 110;
// ```
/** Height of the hinge band in the Fold's inner-display pixels, which is the crease floor of D110. */
private const val BAND_HEIGHT_PX: Int = 110

// What:     `private const val PAGE_ROWS: Int = 40` is how many rows the page holds.
// Why:      The page must outlast the scroll, so no case runs off its end and reads the missing rows as a jump.
//
// In TS you'd write (pseudocode):
// ```ts
// const PAGE_ROWS = 40;
// ```
/** Rows of the invented page, which is longer than any scroll a case runs. */
private const val PAGE_ROWS: Int = 40

// What:     `private const val ONE_LINE_PITCH_PX` and its text height are one track row on the Fold.
// Why:      A row with no supporting line is a 48 dp touch target at 2.4375 px/dp, and its title is a 24 sp line.
//
// In TS you'd write (pseudocode):
// ```ts
// const ONE_LINE_PITCH_PX = 117; const ONE_LINE_TEXT_TOP_PX = 29; const ONE_LINE_TEXT_HEIGHT_PX = 59;
// ```
/** Height in pixels of a row with no supporting line, which is a 48 dp touch target on the Fold. */
private const val ONE_LINE_PITCH_PX: Int = 117

/** Inset in pixels of that row's title from the top of its box, which is 12 dp on the Fold. */
private const val ONE_LINE_TEXT_TOP_PX: Int = 29

/** Height in pixels of that row's title, which is a 24 sp `bodyLarge` line on the Fold. */
private const val ONE_LINE_TEXT_HEIGHT_PX: Int = 59

// What:     `private const val TWO_LINE_PITCH_PX` and its text height are one row with a supporting line.
// Why:      That row is a 72 dp touch target, and its text block is the title, the 2 dp gap and the supporting line.
//
// In TS you'd write (pseudocode):
// ```ts
// const TWO_LINE_PITCH_PX = 175; const TWO_LINE_TEXT_TOP_PX = 36; const TWO_LINE_TEXT_HEIGHT_PX = 103;
// ```
/** Height in pixels of a row that shows a supporting line, which is a 72 dp touch target on the Fold. */
private const val TWO_LINE_PITCH_PX: Int = 175

/** Inset in pixels of that row's text block from the top of its box. */
private const val TWO_LINE_TEXT_TOP_PX: Int = 36

/** Height in pixels of that row's whole text block: its title, the 2 dp gap, and its supporting line. */
private const val TWO_LINE_TEXT_HEIGHT_PX: Int = 103

// What:     `private val BAND` is the band every case scrolls through.
// Why:      One band value keeps the cases' numbers in step with the floor they are derived from.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND = { topPx: BAND_TOP_PX, bottomPx: BAND_TOP_PX + BAND_HEIGHT_PX };
// ```
/** The hinge band the cases scroll through: the crease floor's height, starting at [BAND_TOP_PX]. */
private val BAND: TabletopBand = TabletopBand(topPx = BAND_TOP_PX, bottomPx = BAND_TOP_PX + BAND_HEIGHT_PX)

// What:     `private data class PageShape` is one row shape the measurement scrolls.
// Why:      The track list draws one-line rows and rows with a supporting line, and the two leave different room.
//
// In TS you'd write (pseudocode):
// ```ts
// type PageShape = { pitchPx: number; textTopPx: number; textHeightPx: number };
// ```
/** One row shape of the measured page: its pitch, and where its text sits inside it. */
private data class PageShape(
    /** Distance in pixels between the tops of two neighbouring rows. */
    val pitchPx: Int,
    /** Inset in pixels of the row's text from the top of its box. */
    val textTopPx: Int,
    /** Height in pixels of the row's whole text block. */
    val textHeightPx: Int,
)

// What:     `private val ONE_LINE` and `TWO_LINE` are the two row shapes the page is measured in.
// Why:      A measurement of one shape alone would miss the wider-spaced geometry that the supporting line produces.
//
// In TS you'd write (pseudocode):
// ```ts
// const ONE_LINE = { pitchPx: 117, textTopPx: 29, textHeightPx: 59 };
// ```
/** The page of one-line rows, which is the track list's ordinary shape. */
private val ONE_LINE: PageShape = PageShape(
    pitchPx = ONE_LINE_PITCH_PX,
    textTopPx = ONE_LINE_TEXT_TOP_PX,
    textHeightPx = ONE_LINE_TEXT_HEIGHT_PX,
)

/** The page of rows that show a supporting line. */
private val TWO_LINE: PageShape = PageShape(
    pitchPx = TWO_LINE_PITCH_PX,
    textTopPx = TWO_LINE_TEXT_TOP_PX,
    textHeightPx = TWO_LINE_TEXT_HEIGHT_PX,
)

/// Measures E3's placement by scrolling a page of rows through the hinge band, frame by frame (E3, D130).
class TabletopHopMotionTest {
    // What:     `private fun drawnTop(row, scrollPx, shape)` is where a row's box is drawn at one scroll position.
    // Why:      The reader sees the box, not the text's place in the layout, and the box is what the strip moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drawnTop = (row, scroll, shape) => row * shape.pitchPx - scroll + hop(scroll, shape).shiftOf(row);
    // ```
    /**
     * Returns the top edge of [row]'s box as a reader sees it, at scroll position [scrollPx].
     *
     * @param row index of the row on the page.
     * @param scrollPx how far the page has scrolled, in pixels.
     * @param shape the row shape this page is drawn in.
     */
    private fun drawnTop(row: Int, scrollPx: Int, shape: PageShape): Int =
        row * shape.pitchPx - scrollPx + hopAt(scrollPx = scrollPx, shape = shape).shiftOf(child = row)

    // What:     `private fun hopAt(scrollPx, shape)` is the strip the page opens at one scroll position.
    // Why:      The strip is answered from the rows' own unshifted places, which is exactly what the container does
    //           once the rule takes its earlier answer out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const hopAt = (scroll, shape) => tabletopRowHopFor(blocks(scroll, shape), BAND, ABSENT);
    // ```
    /**
     * Returns the strip the measured page opens at [scrollPx], from the text of every row as the scroll leaves it.
     *
     * @param scrollPx how far the page has scrolled, in pixels.
     * @param shape the row shape this page is drawn in.
     * @param band the hinge band the page scrolls through.
     */
    private fun hopAt(scrollPx: Int, shape: PageShape, band: TabletopBand = BAND): TabletopRowHop {
        /** Every row's text box at this scroll position, before any strip moves it. */
        val blocks: List<TabletopTextBlock> = (0 until PAGE_ROWS).map { row ->
            /** Top edge of this row's text at this scroll position. */
            val textTopPx: Int = row * shape.pitchPx + shape.textTopPx - scrollPx
            TabletopTextBlock(
                child = row,
                topPx = textTopPx,
                bottomPx = textTopPx + shape.textHeightPx,
            )
        }
        return tabletopRowHopFor(blocks = blocks, band = band)
    }

    // What:     `private fun jumpsOf(row, shape, frames)` is every move that was neither a hold nor the scroll.
    // Why:      A reader sees a hold as a row that stays still while the finger moves, and a jump as one frame that
    //           moves the row by more than the finger did.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const jumpsOf = (row, shape, frames) => frames.map((s) => drawnTop(row, s, shape)) ... filter non (-1, 0)
    // ```
    /**
     * Returns the scroll position and the distance of every frame in which [row] moved by something other than the
     * finger, over [frames] frames of one pixel each.
     *
     * @param row index of the row the case follows.
     * @param shape the row shape this page is drawn in.
     * @param frames how many pixels of scroll the case runs.
     */
    private fun jumpsOf(row: Int, shape: PageShape, frames: Int): List<Pair<Int, Int>> {
        /** Every jump this row made, as the scroll position it happened at and the distance it moved. */
        val jumps: MutableList<Pair<Int, Int>> = mutableListOf()
        /** Where this row was drawn at the previous frame, or null at the first. */
        var previous: Int? = null
        for (scrollPx in 0 until frames) {
            /** Where this row is drawn at this frame. */
            val drawnPx: Int = drawnTop(row = row, scrollPx = scrollPx, shape = shape)
            previous?.let { last ->
                /** Distance the row moved in this frame, which the finger moved by one pixel. */
                val stepPx: Int = drawnPx - last
                if (stepPx != 0 && stepPx != -1) {
                    jumps.add(scrollPx to stepPx)
                }
            }
            previous = drawnPx
        }
        return jumps
    }

    // What:     `noDrawnTextEverTouchesTheBand` is the requirement the placement has to meet.
    // Why:      The strip exists so a reader never sees a glyph on the hinge, at rest or while the page scrolls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no glyph on the band", () => { for (const s of frames) for (const r of rows)
    //   expect(textTouchesBand(textTop(drawnTop(r, s)), BAND)).toBe(false); });
    // ```
    /** No drawn text reaches the band at any scroll position, on either row shape. */
    @Test
    fun noDrawnTextEverTouchesTheBand() {
        for (shape in listOf(ONE_LINE, TWO_LINE)) {
            for (scrollPx in 0 until 900) {
                /** The strip this scroll position opens. */
                val hop: TabletopRowHop = hopAt(scrollPx = scrollPx, shape = shape)
                for (row in 0 until PAGE_ROWS) {
                    /** Top edge of this row's text as the reader sees it. */
                    val drawnTextTopPx: Int = row * shape.pitchPx + shape.textTopPx - scrollPx +
                        hop.shiftOf(child = row)
                    assertTrue(
                        "row $row of $shape has text on the band at scroll $scrollPx",
                        !textTouchesBand(
                            topPx = drawnTextTopPx,
                            bottomPx = drawnTextTopPx + shape.textHeightPx,
                            band = BAND,
                        ),
                    )
                }
            }
        }
    }

    // What:     `theRowsPastTheHingeHoldForOneRowThenJumpOneRow` is the pause and the jump the owner accepted.
    // Why:      A rigid page cannot keep moving while one row is held at the hinge, so the rows past it wait for one
    //           row of scroll and then move one row at once. The case pins both numbers, so a change is a change of the
    //           cost and not a detail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the tail stutters", () => { const jumps = jumpsOf(tail, shape, frames);
    //   expect(jumps.slice(0, 3).map(([, d]) => d)).toEqual([-pitch, -pitch, -pitch]);
    //   expect(jumps[1][0] - jumps[0][0]).toBe(pitch); });
    // ```
    /** A row past the hinge holds for one row of scroll, then moves up by exactly one row. */
    @Test
    fun theRowsPastTheHingeHoldForOneRowThenJumpOneRow() {
        for (shape in listOf(ONE_LINE, TWO_LINE)) {
            /** Every move of a row that stays past the hinge for the whole measured scroll. */
            val jumps: List<Pair<Int, Int>> = jumpsOf(row = 10, shape = shape, frames = 700)
            assertTrue("the measured row moved by itself nowhere", jumps.size >= 3)
            /** The first jumps, which all happen while the row is past the hinge. */
            val early: List<Int> = jumps.take(3).map { (_, stepPx) -> stepPx }
            assertEquals(
                "a row past the hinge jumps one row",
                listOf(-shape.pitchPx, -shape.pitchPx, -shape.pitchPx),
                early,
            )
            /** Distance between two consecutive jumps, which is the hold the reader sees. */
            val holdPx: Int = jumps[1].first - jumps[0].first
            assertEquals("the hold is one row of scroll", shape.pitchPx, holdPx)
        }
    }

    // What:     `theRowLeavingTheHingeJumpsByTheBandPlusItsText` is the second half of the accepted cost.
    // Why:      The row held at the hinge is released when its own text has passed the band, so it moves by the band
    //           plus its own text in one frame; the case pins that distance on both row shapes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the crossing row's exit", () => { const jumps = jumpsOf(crossing, shape, frames);
    //   expect(jumps.at(-1)[1]).toBe(-(BAND_HEIGHT_PX + shape.textHeightPx)); });
    // ```
    /** The last jump of the followed row is the band's height plus its own text's height. */
    @Test
    fun theRowLeavingTheHingeJumpsByTheBandPlusItsText() {
        for (shape in listOf(ONE_LINE, TWO_LINE)) {
            /** Every move of the row the page follows as it passes the hinge. */
            val jumps: List<Pair<Int, Int>> = jumpsOf(row = 6, shape = shape, frames = 900)
            assertTrue("the followed row never left the hinge", jumps.isNotEmpty())
            assertEquals(
                "the row leaving the hinge jumps by the band plus its text",
                -(BAND_HEIGHT_PX + shape.textHeightPx),
                jumps.last().second,
            )
        }
    }

    // What:     `theEarlierDrawingOffsetPutATitleInItsNeighboursRow` is why the placement changed.
    // Why:      Moving only the drawn text cleared the band but left the title inside the box of the row below it as
    //           the scroll went on, so it read as that row's second line and a tap on those words hit the other row.
    //           The case measures that overlap from the same page, so the claim rests on a run, not on a reading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the old overlap", () => { const worst = maxOverlapOfTheOldRule(ONE_LINE);
    //   expect(worst).toBeGreaterThan(0); expect(overlapOfTheShippedRule(ONE_LINE)).toBe(0); });
    // ```
    /** The earlier rule's pinned title reached into the box of the row below; the shipped rule never does. */
    @Test
    fun theEarlierDrawingOffsetPutATitleInItsNeighboursRow() {
        for (shape in listOf(ONE_LINE, TWO_LINE)) {
            /** Most pixels of the next row's box the earlier rule's pinned title covered, over a whole scroll. */
            val oldPx: Int = worstOverlapPx(shape = shape, wholeRow = false)
            assertTrue("the earlier rule left no title inside its neighbour's row on $shape", oldPx > 0)
            assertEquals(
                "the shipped rule still draws a title inside its neighbour's row on $shape",
                0,
                worstOverlapPx(shape = shape, wholeRow = true),
            )
        }
    }

    // What:     `private fun drawnTextTopPx(row, scrollPx, shape, hop)` is where one row's text is drawn.
    // Why:      The earlier rule moved the drawn text alone, so its text did not follow its own box; the shipped rule
    //           moves both, and one function covers both by asking the strip.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drawnTextTopPx = (row, scroll, shape, hop) => hop.isAbsent
    //   ? (touches ? BAND.bottomPx : natural) : natural + hop.shiftOf(row);
    // ```
    /**
     * Returns the top edge of [row]'s text as a reader sees it.
     *
     * @param row index of the row on the page.
     * @param scrollPx how far the page has scrolled, in pixels.
     * @param shape the row shape this page is drawn in.
     * @param hop the strip the container opens, or the absent strip for the earlier rule that moved only the drawing.
     */
    private fun drawnTextTopPx(row: Int, scrollPx: Int, shape: PageShape, hop: TabletopRowHop): Int {
        /** Top edge of this row's text where the layout put it. */
        val naturalTopPx: Int = row * shape.pitchPx + shape.textTopPx - scrollPx
        if (!hop.isAbsent) {
            return naturalTopPx + hop.shiftOf(child = row)
        }
        if (!textTouchesBand(topPx = naturalTopPx, bottomPx = naturalTopPx + shape.textHeightPx, band = BAND)) {
            return naturalTopPx
        }
        return BAND.bottomPx
    }

    // What:     `private fun worstOverlapPx(shape, wholeRow)` measures one placement against a neighbouring row's box.
    // Why:      The two placements differ only in what they move, so one measurement run against both shows the cost of
    //           moving the drawing alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const worstOverlapPx = (shape, wholeRow) => max over scroll of (drawnTextBottom - nextBoxTop);
    // ```
    /**
     * Returns the most pixels of the next row's box that a title covered over a whole scroll.
     *
     * @param shape the row shape this page is drawn in.
     * @param wholeRow whether the shipped rule is measured, which moves the row's box with its text, instead of the
     *     earlier rule, which moved only the drawn text.
     */
    private fun worstOverlapPx(shape: PageShape, wholeRow: Boolean): Int {
        /** Most pixels of a neighbouring row's box that a pinned title covered. */
        var worst = 0
        for (scrollPx in 0 until 700) {
            /** The strip the shipped rule opens at this scroll position, or the absent one for the earlier rule. */
            val hop: TabletopRowHop = if (wholeRow) {
                hopAt(scrollPx = scrollPx, shape = shape)
            } else {
                TabletopRowHop.ABSENT
            }
            for (row in 0 until PAGE_ROWS - 1) {
                /** Top edge of this row's text as the reader sees it under this placement. */
                val drawnTextTopPx: Int = drawnTextTopPx(
                    row = row,
                    scrollPx = scrollPx,
                    shape = shape,
                    hop = hop,
                )
                /** Top edge of the next row's box as the reader sees it under this placement. */
                val nextBoxTopPx: Int = (row + 1) * shape.pitchPx - scrollPx + hop.shiftOf(child = row + 1)
                /** Pixels of the next row's box this row's text covered. */
                val covered: Int = drawnTextTopPx + shape.textHeightPx - nextBoxTopPx
                if (covered > worst) {
                    worst = covered
                }
            }
        }
        return worst
    }
}

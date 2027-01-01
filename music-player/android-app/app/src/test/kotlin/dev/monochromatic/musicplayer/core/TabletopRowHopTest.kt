// Cases of E3's row hop: a row whose text the hinge band would touch is drawn past the band together with every row
// after it, a row whose text misses the band stays where the layout put it, and no two rows' boxes ever overlap. The
// numbers are the Fold's own inner-display pixels (390 dpi, 2.4375 px/dp), which is where the band was measured.

// What:     `package dev.monochromatic.musicplayer.core` places this test beside the hop rule.
// Why:      The test reaches the internal pure functions in the same package as the code under test.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     JUnit's value and boolean assertions and its test annotation register each case.
// Why:      The cases compare whole-pixel numbers the rule returns, so one assertion kind covers them all.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val BAND_TOP_PX: Int = 400` places the band away from the container's own edges.
// Why:      A band at a container's top would clip half its rows and hide a mistake between clipping and hopping.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_TOP_PX = 400;
// ```
/** Top edge of the hinge band every case works with, in an invented container's pixels. */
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

// What:     `private const val ROW_HEIGHT_PX: Int = 117` is one 48 dp track row on the Fold.
// Why:      A row is at least a 48 dp touch target, and the row is what the strip moves: its box with its text.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_HEIGHT_PX = 117;
// ```
/** Height in pixels of one track row with no supporting line, at the 48 dp touch-target minimum. */
private const val ROW_HEIGHT_PX: Int = 117

// What:     `private const val ROW_TEXT_TOP_PX: Int = 29` is the 12 dp a row keeps above its text.
// Why:      The clearance is measured from the text's edges (E3), so the case needs the inset between box and text.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_TEXT_TOP_PX = 29;
// ```
/** Inset in pixels of a row's text from the top of its box, which is 12 dp on the Fold. */
private const val ROW_TEXT_TOP_PX: Int = 29

// What:     `private val BAND: TabletopBand` is the band every case works with.
// Why:      One band value keeps the cases' numbers in step with the floor they are derived from.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND = { topPx: BAND_TOP_PX, bottomPx: BAND_TOP_PX + BAND_HEIGHT_PX };
// ```
/** The hinge band the cases hand the rule: the crease floor's height, starting at [BAND_TOP_PX]. */
private val BAND: TabletopBand = TabletopBand(topPx = BAND_TOP_PX, bottomPx = BAND_TOP_PX + BAND_HEIGHT_PX)

// What:     `private fun rows(count)` builds a page of equal rows with their text box, in container pixels.
// Why:      Every case talks about rows of one shape, and a helper keeps the page's arithmetic in one place.
//
// In TS you'd write (pseudocode):
// ```ts
// const rows = (count) => [...Array(count).keys()].map((i) => ({ child: i, topPx: i * ROW_HEIGHT_PX,
//   bottomPx: (i + 1) * ROW_HEIGHT_PX }));
// ```
/**
 * Returns the text blocks of [count] equal rows, one per row, at the heights a container would lay them out.
 *
 * @param count how many rows the page holds.
 */
private fun rows(count: Int): List<TabletopTextBlock> = (0 until count).map { row ->
    /** Top edge of this row's box in the container. */
    val boxTopPx: Int = row * ROW_HEIGHT_PX
    TabletopTextBlock(
        child = row,
        topPx = boxTopPx + ROW_TEXT_TOP_PX,
        bottomPx = boxTopPx + ROW_HEIGHT_PX - ROW_TEXT_TOP_PX,
    )
}

/// Verifies where a container opens its strip at the hinge band, and that the strip moves whole rows (E3, D130).
class TabletopRowHopTest {
    /** Without a band, every container opens no strip and nothing moves. */
    @Test
    fun withoutABandNothingMoves() {
        /** The strip a page of rows needs in a window with no band. */
        val hop: TabletopRowHop = tabletopRowHopFor(blocks = rows(count = 8), band = null)
        assertTrue("a window with no band opened a strip", hop.isAbsent)
        for (child in 0 until 8) {
            assertEquals("child $child moved without a band", 0, hop.shiftOf(child = child))
        }
    }

    // What:     `aBandBetweenTwoRowsOpensNoStrip` checks the rule's other half.
    // Why:      A band that falls in the gap between two rows' text touches no glyph, so nothing may move; this is the
    //           case the brief requires for the opened posture and for a band between two rows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a band between rows", () => { expect(tabletopRowHopFor(rows(8), gapBand, ABSENT).isAbsent).toBe(true); });
    // ```
    /** A band that lies between two rows' text opens no strip. */
    @Test
    fun aBandBetweenTwoRowsOpensNoStrip() {
        /** Bottom edge of one row's text, which is where the gap under it starts. */
        val gapStartPx: Int = rows(count = 8)[4].bottomPx
        /** Top edge of the next row's text, which is where that gap ends. */
        val gapEndPx: Int = rows(count = 8)[5].topPx
        assertTrue("the case needs a gap between two rows' text", gapEndPx > gapStartPx)
        /** The strip a band inside that gap needs. */
        val hop: TabletopRowHop = tabletopRowHopFor(
            blocks = rows(count = 8),
            band = TabletopBand(topPx = gapStartPx, bottomPx = gapEndPx),
        )
        assertTrue("a band between two rows' text opened a strip", hop.isAbsent)
    }

    // What:     `theRowWhoseTextTouchesTheBandComesToRestBelowIt` is the rule itself.
    // Why:      The row's whole text is placed on the band's bottom edge, so a reader sees the row just under the
    //           hinge, and the empty strip is as tall as the gap the layout left above that text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the crossing row", () => { const hop = tabletopRowHopFor(rows(8), bandOverRow(4), ABSENT);
    //   expect(hop.insertBefore).toBe(4); expect(rows(8)[4].topPx + hop.heightPx).toBe(BAND.bottomPx); });
    // ```
    /** The crossing row's text comes to rest on the band's bottom edge, and the strip starts above that row. */
    @Test
    fun theRowWhoseTextTouchesTheBandComesToRestBelowIt() {
        /** A band whose top sits inside the third row's text, so that row's text touches it. */
        val band: TabletopBand = TabletopBand(topPx = BAND_TOP_PX, bottomPx = BAND_TOP_PX + BAND_HEIGHT_PX)
        /** The strip this page needs. */
        val hop: TabletopRowHop = tabletopRowHopFor(blocks = rows(count = 8), band = band)
        /** The row whose text the band would cut, which is the first one it overlaps. */
        val crossing: TabletopTextBlock = rows(count = 8)
            .first { block -> textTouchesBand(block.topPx, block.bottomPx, band) }
        assertEquals("the strip starts above the crossing row", crossing.child, hop.insertBefore)
        assertEquals("the crossing row's text rests on the band's bottom", band.bottomPx, crossing.topPx + hop.heightPx)
    }

    // What:     `everyRowAfterTheCrossingOneMovesByTheSameAmount` is what keeps the list continuous.
    // Why:      A row that moved by less would overlap its neighbour's box; a row that moved by more would open a
    //           second gap. Both would show, so the case pins the whole tail to one distance.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the tail follows", () => { const hop = ...;
    //   for (const i of rows) expect(hop.shiftOf(i)).toBe(i < hop.insertBefore ? 0 : hop.heightPx); });
    //   for (i < hop.insertBefore) expect(hop.shiftOf(i)).toBe(0); });
    // ```
    /** Every row before the crossing row stays, and every row from it on moves by exactly the strip's height. */
    @Test
    fun everyRowAfterTheCrossingOneMovesByTheSameAmount() {
        /** The strip a band inside the fourth row's text needs. */
        val hop: TabletopRowHop = tabletopRowHopFor(
            blocks = rows(count = 8),
            band = TabletopBand(topPx = rows(count = 8)[4].topPx + 1, bottomPx = BAND_TOP_PX + BAND_HEIGHT_PX),
        )
        assertFalse("this page needs a strip", hop.isAbsent)
        for (child in 0 until 8) {
            /** Distance this row moves. */
            val expected: Int = if (child < hop.insertBefore) 0 else hop.heightPx
            assertEquals("row $child moved by the wrong distance", expected, hop.shiftOf(child = child))
        }
    }

    // What:     `noTwoRowsOverlapAfterTheHop` is the defect the earlier drawing-offset rule shipped.
    // Why:      When only the drawn text moved, a title sat inside its neighbour's row and read as a second line of it,
    //           and a tap on those words hit the other row. The strip moves boxes, so the case compares boxes; the pair
    //           that the strip separates is the one pair allowed to be further apart than a row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no overlap", () => { const drawn = rows(8).map((r) => r.topPx + hop.shiftOf(r.child));
    //   for (i) expect(drawn[i+1] - drawn[i]).toBeGreaterThanOrEqual(ROW_HEIGHT_PX); });
    // ```
    /** With the strip open, two neighbouring rows' boxes are still a whole row apart. */
    @Test
    fun noTwoRowsOverlapAfterTheHop() {
        /** A band whose top sits inside the fourth row's text. */
        val band: TabletopBand = TabletopBand(topPx = rows(count = 8)[4].topPx + 1, bottomPx = BAND_TOP_PX + 150)
        /** The strip this page needs. */
        val hop: TabletopRowHop = tabletopRowHopFor(blocks = rows(count = 8), band = band)
        assertFalse("this page needs a strip", hop.isAbsent)
        for (row in 0 until 7) {
            /** Distance between the top of this row's box and the top of the next one's, after the strip. */
            val gapPx: Int = (rows(count = 8)[row + 1].topPx + hop.shiftOf(row + 1)) -
                (rows(count = 8)[row].topPx + hop.shiftOf(row))
            assertTrue(
                "rows $row and ${row + 1} overlap: they are $gapPx px apart and a row is $ROW_HEIGHT_PX px tall",
                gapPx >= ROW_HEIGHT_PX,
            )
        }
    }

    // What:     `theRuleReadsOnlyThePlaceTheLayoutGaveTheText` keeps the strip out of its own answer.
    // Why:      The strip is a placement offset, so the layout keeps reporting the text's own place; the case shows the
    //           rule gives one answer from that place, whatever offset the container has already drawn.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("one answer", () => { const once = tabletopRowHopFor(rows(8), band);
    //   expect(tabletopRowHopFor(rows(8), band)).toEqual(once); });
    // ```
    /** The rule answers the same strip every time from the same placed rows. */
    @Test
    fun theRuleReadsOnlyThePlaceTheLayoutGaveTheText() {
        /** A band whose top sits inside the fourth row's text. */
        val band: TabletopBand = TabletopBand(topPx = rows(count = 8)[4].topPx + 1, bottomPx = BAND_TOP_PX + 150)
        assertEquals(
            "the rule answered a different strip for the same rows",
            tabletopRowHopFor(blocks = rows(count = 8), band = band),
            tabletopRowHopFor(blocks = rows(count = 8), band = band),
        )
    }

    // What:     `aRowIsMeasuredByItsHighestText` covers a child that draws more than one line.
    // Why:      The deck's heading group draws a title and a subtitle, and the group moves whole; measuring only the
    //           line the band cut would place the group's first line on the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("highest text", () => { const blocks = [{child:0,top:380,bottom:410},{child:0,top:420,bottom:450}];
    //   expect(tabletopRowHopFor(blocks, band, ABSENT).heightPx).toBe(BAND.bottomPx - 380); });
    // ```
    /** A group whose second line is the one the band cuts still clears it with its first line. */
    @Test
    fun aRowIsMeasuredByItsHighestText() {
        /** Two lines of one group, the first above the band and the second inside it. */
        val blocks: List<TabletopTextBlock> = listOf(
            TabletopTextBlock(child = 0, topPx = BAND_TOP_PX - 20, bottomPx = BAND_TOP_PX + 10),
            TabletopTextBlock(child = 0, topPx = BAND_TOP_PX + 20, bottomPx = BAND_TOP_PX + 50),
        )
        /** The strip this group needs. */
        val hop: TabletopRowHop = tabletopRowHopFor(blocks = blocks, band = BAND)
        assertEquals("the strip starts above the group", 0, hop.insertBefore)
        assertEquals(
            "the group's highest text rests on the band's bottom",
            BAND_TOP_PX + BAND_HEIGHT_PX,
            blocks[0].topPx + hop.heightPx,
        )
    }

    /** A text with no height holds no glyph, so the band never moves it. */
    @Test
    fun anEmptyTextIsNeverMoved() {
        assertFalse(
            "an empty text inside the band opened a strip",
            textTouchesBand(topPx = BAND_TOP_PX + 40, bottomPx = BAND_TOP_PX + 40, band = BAND),
        )
    }

    /** A text that ends exactly where the band starts does not touch it. */
    @Test
    fun aTextEndingOnTheBandsTopEdgeDoesNotTouchIt() {
        assertFalse(
            "a text ending on the band's top edge touched it",
            textTouchesBand(topPx = BAND_TOP_PX - 50, bottomPx = BAND_TOP_PX, band = BAND),
        )
        assertTrue(
            "a text reaching one pixel into the band did not touch it",
            textTouchesBand(topPx = BAND_TOP_PX - 50, bottomPx = BAND_TOP_PX + 1, band = BAND),
        )
    }

    // What:     `paddingThatReachesTheBandOpensNoStrip` checks the clearance is measured from the text, not its box.
    // Why:      D130 keeps the band for text alone: a row's padding may reach it, and only a row whose
    //           text does moves. The control proves the page opens a strip once its text reaches the band.
    //           The control proves the same page opens a strip once its text does reach the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("padding alone", () => { expect(hop(pageWithPaddingInBand)).toBe(ABSENT);
    //   expect(hop(pageWithTextInBand)).not.toBe(ABSENT); });
    // ```
    /** A page whose row padding reaches the band opens no strip; the same page opens one for its text. */
    @Test
    fun paddingThatReachesTheBandOpensNoStrip() {
        /** Two rows whose text lies clear of the band, above it and below it. */
        val padded: List<TabletopTextBlock> = listOf(
            TabletopTextBlock(child = 0, topPx = BAND_TOP_PX - 40, bottomPx = BAND_TOP_PX - 10),
            TabletopTextBlock(child = 1, topPx = BAND_TOP_PX + 120, bottomPx = BAND_TOP_PX + 170),
        )
        assertTrue(
            "padding that reached the band opened a strip",
            tabletopRowHopFor(blocks = padded, band = BAND).isAbsent,
        )
        /** The same two rows, with the second row's text reaching one pixel into the band. */
        val reaching: List<TabletopTextBlock> = listOf(
            TabletopTextBlock(child = 0, topPx = BAND_TOP_PX - 40, bottomPx = BAND_TOP_PX - 10),
            TabletopTextBlock(child = 1, topPx = BAND_TOP_PX + BAND_HEIGHT_PX - 1, bottomPx = BAND_TOP_PX + 160),
        )
        assertFalse(
            "control: a text one pixel into the band opened no strip",
            tabletopRowHopFor(blocks = reaching, band = BAND).isAbsent,
        )
    }

    // What:     `aBandPastTheLastRowOpensNoStrip` covers a short page that ends above the hinge.
    // Why:      A folder of a few tracks on a tall screen ends above the band, and nothing may move for a
    //           band that lies below the whole list.
    //           below the whole list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("short page", () => {
//   expect(tabletopRowHopFor(rows(2), bandBelow(rows(2)), ABSENT).isAbsent).toBe(true);
// });
    // ```
    /** A band below every row of a short page opens no strip. */
    @Test
    fun aBandPastTheLastRowOpensNoStrip() {
        /** The last row's text bottom, which is where the band starts. */
        val lastBottomPx: Int = rows(count = 2).last().bottomPx
        assertTrue(
            "a band below the whole page opened a strip",
            tabletopRowHopFor(
                blocks = rows(count = 2),
                band = TabletopBand(topPx = lastBottomPx, bottomPx = lastBottomPx + BAND_HEIGHT_PX),
            ).isAbsent,
        )
    }
}

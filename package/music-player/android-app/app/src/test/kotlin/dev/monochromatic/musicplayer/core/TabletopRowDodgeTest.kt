// What:     `package dev.monochromatic.musicplayer.core` places this test beside the dodge rule.
// Why:      The test reaches the internal pure function in the same package as the code under test.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     Imports from JUnit bring in the assertions and the test annotation.
// Why:      Each case compares the moved-out positions with an explicit expected set.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Test

// What:     `private const val ROW_HEIGHT_PX: Int = 117` is one track row's height at the Fold's density.
// Why:      The rule only reads the edges of a box, so a fixed row height keeps every case's arithmetic visible.
// Gotcha:   117 px is the 48 dp touch target at the inner display's 2.4375 physical pixels per dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_HEIGHT_PX = 117;
// ```
/** Height in pixels of one track row, which is the 48 dp touch target at the Fold's density. */
private const val ROW_HEIGHT_PX: Int = 117

// What:     `private const val TEXT_INSET_PX: Int = 29` is the row padding above and below its text.
// Why:      The rule reads the text's own edges, so a case must say where the glyphs sit inside the row's box.
// Gotcha:   29 px is the row's 12 dp vertical padding at 2.4375 physical pixels per dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_INSET_PX = 29;
// ```
/** Inset in pixels of a row's text from the top and the bottom of its box, which is its 12 dp padding. */
private const val TEXT_INSET_PX: Int = 29

/** Verifies which list entries keep their text out of the hinge band of tabletop posture (E3). */
class TabletopRowDodgeTest {
    /** The text of one entry whose box starts at [topPx], which is [ROW_HEIGHT_PX] tall. */
    private fun row(position: Int, topPx: Int): TabletopEntryText = TabletopEntryText(
        position = position,
        topPx = topPx + TEXT_INSET_PX,
        bottomPx = topPx + ROW_HEIGHT_PX - TEXT_INSET_PX,
    )

    /** [count] entries of one page, the first one's box starting at [topPxOfFirstRow] in the list's pixels. */
    private fun rowsFrom(topPxOfFirstRow: Int, count: Int): List<TabletopEntryText> = (0 until count).map { position ->
        row(position = position, topPx = topPxOfFirstRow + position * ROW_HEIGHT_PX)
    }

    /** The band that covers the text of entry [position] and nothing of its neighbours' texts. */
    private fun bandOverRowText(position: Int, topPxOfFirstRow: Int = 0): TabletopBand = TabletopBand(
        topPx = topPxOfFirstRow + position * ROW_HEIGHT_PX + TEXT_INSET_PX,
        bottomPx = topPxOfFirstRow + (position + 1) * ROW_HEIGHT_PX - TEXT_INSET_PX,
    )

    // What:     `noBandKeepsEveryTextWhereItIs` checks the folded cover, a tablet and a flip opened flat.
    // Why:      The rule is the only thing that withholds text, so a window the platform reports no band for must draw
    //           every list exactly as it does today.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no band", () => { expect(entriesMovedOutOfBand(rowsFrom(0, 2), null)).toEqual(new Set()); });
    // ```
    /** Confirms a window without a hinge band leaves every entry's text drawn. */
    @Test
    fun noBandKeepsEveryTextWhereItIs() {
        assertEquals(emptySet<Int>(), entriesMovedOutOfBand(rowsFrom(topPxOfFirstRow = 0, count = 2), null))
    }

    // What:     `theRowAcrossTheBandIsTheOnlyOneMovedOut` checks the row the fold falls on, with its neighbours drawn.
    // Why:      This is E3's own case: the fold lands on one row of a continuous list and only that row leaves it, so
    //           the case pins that the rows above and below keep their text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("the row across the band", () => {
    //   expect(entriesMovedOutOfBand(rowsFrom(0, 5), bandOverRowText(2))).toEqual(new Set([2]));
    // });
    // ```
    /** With the band over the third row's glyphs, exactly that row's text moves out. */
    @Test
    fun theRowAcrossTheBandIsTheOnlyOneMovedOut() {
        assertEquals(
            setOf(2),
            entriesMovedOutOfBand(rowsFrom(topPxOfFirstRow = 0, count = 5), bandOverRowText(position = 2)),
        )
    }

    // What:     `aBandThatFallsBetweenTwoTextsMovesNeitherOut` checks the band in the padding between two rows.
    // Why:      A band can land in the gap two rows leave between their texts, and then no glyph is in it, so no entry
    //           may lose its text: the rule reads the text's edges and not the row's box edges (D130).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("between two texts", () => {
    //   expect(entriesMovedOutOfBand(rowsFrom(0, 3), { topPx: 88, bottomPx: 146 })).toEqual(new Set());
    // });
    // ```
    /** With the band in the padding between the first and the second row's texts, no text moves out. */
    @Test
    fun aBandThatFallsBetweenTwoTextsMovesNeitherOut() {
        /** The first row's text ends at this pixel row, and the second row's text starts at the next case's band top. */
        val band = TabletopBand(
            topPx = ROW_HEIGHT_PX - TEXT_INSET_PX,
            bottomPx = ROW_HEIGHT_PX + TEXT_INSET_PX,
        )
        assertEquals(
            emptySet<Int>(),
            entriesMovedOutOfBand(rowsFrom(topPxOfFirstRow = 0, count = 3), band),
        )
    }

    /** Confirms an entry wholly inside the band is moved out, so a band taller than a row empties every row it holds. */
    @Test
    fun anEntryWhollyInsideTheBandIsMovedOut() {
        /** Band that begins inside the first row's text and ends inside the third row's text. */
        val band = TabletopBand(topPx = TEXT_INSET_PX + 1, bottomPx = 3 * ROW_HEIGHT_PX - TEXT_INSET_PX)
        assertEquals(
            setOf(0, 1, 2),
            entriesMovedOutOfBand(rowsFrom(topPxOfFirstRow = 0, count = 4), band),
        )
    }

    // What:     `aShortListThatNeverReachesTheBandIsUntouched` checks a list too short to meet the fold.
    // Why:      A folder of two tracks on a tall screen ends far above the hinge; the rule must not withhold a text for
    //           a band that lies below the list's whole content.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("a short list", () => { expect(entriesMovedOutOfBand(rowsFrom(0, 2), { topPx: 936, bottomPx: 1053 })).toEqual(new Set()); });
    // ```
    /** Confirms a list that ends above the band keeps every text. */
    @Test
    fun aShortListThatNeverReachesTheBandIsUntouched() {
        /** Band one full row below the last row of the short folder, which is where the hinge stands on the device. */
        val band = TabletopBand(topPx = 8 * ROW_HEIGHT_PX, bottomPx = 8 * ROW_HEIGHT_PX + ROW_HEIGHT_PX)
        assertEquals(
            emptySet<Int>(),
            entriesMovedOutOfBand(rowsFrom(topPxOfFirstRow = 0, count = 2), band),
        )
    }

    // What:     `aScrolledListMovesOutTheRowTheBandNowCrosses` checks the answer follows the scroll.
    // Why:      The band stays on the screen and the rows travel under it, so the entry the band cuts changes with the
    //           scroll; a rule that named a fixed position would withhold the wrong row's text after any scroll.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("scrolled", () => {
    //   expect(entriesMovedOutOfBand(rowsFrom(0, 6), bandOverRowText(2))).toEqual(new Set([2]));
    //   expect(entriesMovedOutOfBand(rowsFrom(-2 * 117, 6), bandOverRowText(2))).toEqual(new Set([4]));
    // });
    // ```
    /** The same band cuts the third row before a scroll and the fifth row after two rows have scrolled past. */
    @Test
    fun aScrolledListMovesOutTheRowTheBandNowCrosses() {
        /** Scroll distance of two whole rows, which the case moves the content up by. */
        val scrolledBy: Int = 2 * ROW_HEIGHT_PX
        assertEquals(
            setOf(2),
            entriesMovedOutOfBand(rowsFrom(topPxOfFirstRow = 0, count = 6), bandOverRowText(position = 2)),
        )
        assertEquals(
            setOf(4),
            entriesMovedOutOfBand(
                rowsFrom(topPxOfFirstRow = -scrolledBy, count = 6),
                bandOverRowText(position = 2),
            ),
        )
    }

    // What:     `aTextThatEndsWhereTheBandStartsTouchesNothing` checks the band's two edges are half-open.
    // Why:      A text whose last pixel row is the one above the band's first is not in the band; reading the edges as
    //           closed would withhold a text for a band that touches no glyph, on either edge.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("edges", () => {
    //   expect(entriesMovedOutOfBand([above, below], { topPx: 200, bottomPx: 300 })).toEqual(new Set());
    // });
    // ```
    /** Confirms a text that ends on the band's first pixel row and one that starts on its last are both untouched. */
    @Test
    fun aTextThatEndsWhereTheBandStartsTouchesNothing() {
        /** Text whose last pixel row is the one above the band's first. */
        val above = TabletopEntryText(position = 0, topPx = 0, bottomPx = 200)
        /** Text whose first pixel row is the one after the band's last. */
        val below = TabletopEntryText(position = 1, topPx = 300, bottomPx = 400)
        /** Band whose two edges are exactly where those two texts end and start. */
        val band = TabletopBand(topPx = 200, bottomPx = 300)
        assertEquals(emptySet<Int>(), entriesMovedOutOfBand(listOf(above, below), band))
    }

    // What:     `aBoxWithNoTextHeightIsNeverMovedOut` checks an entry cornered by the list's edge.
    // Why:      A row scrolled almost out of the list keeps a box with no room for text, and a box whose padding fills
    //           it holds no glyph to withhold; reading it as a text in the band would be a false hit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("no text height", () => {
    //   expect(entriesMovedOutOfBand([{ position: 0, topPx: 250, bottomPx: 250 }], band)).toEqual(new Set());
    // });
    // ```
    /** Confirms a text box with no height inside the band is not an entry to move out. */
    @Test
    fun aBoxWithNoTextHeightIsNeverMovedOut() {
        /** Text box of no height, as an entry clipped by the list's edge leaves it. */
        val empty = TabletopEntryText(position = 0, topPx = 250, bottomPx = 250)
        /** Band that surrounds the empty box's pixel row. */
        val band = TabletopBand(topPx = 240, bottomPx = 300)
        assertEquals(emptySet<Int>(), entriesMovedOutOfBand(listOf(empty), band))
    }
}

// Cases of E3's hop: a text the hinge band would touch is drawn clear of the band, a text the band does not touch is
// drawn where the layout put it, and a page scrolled through the band keeps every glyph off it. The numbers are the
// Fold's own inner-display pixels (390 dpi, 2.4375 px/dp), which is where the band was measured.

// What:     `package dev.monochromatic.musicplayer.core` places this test beside the hop rule.
// Why:      The test reaches the internal pure function in the same package as the code under test.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     JUnit's value and boolean assertions and its test annotation register each case.
// Why:      The cases compare integers the rule returns, so one assertion kind covers them all.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val BAND_TOP_PX: Int = 1000` places the band away from both window edges.
// Why:      A band at the window's top would clip half its texts and hide a mistake between clipping and hopping.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_TOP_PX = 1000;
// ```
/** Top edge of the hinge band every case works with, in the invented window's pixels. */
private const val BAND_TOP_PX: Int = 1000

// What:     `private const val BAND_HEIGHT_PX: Int = 110` is the crease floor `CREASE_FLOOR_WIDTH_PX`.
// Why:      D110's 7.5 mm floor is 110 px on the Fold's inner display, which is the band the rule acts on (E2, E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_HEIGHT_PX = 110;
// ```
/** Height of the hinge band in the Fold's inner-display pixels, which is the crease floor of D110. */
private const val BAND_HEIGHT_PX: Int = 110

// What:     `private const val ROW_TEXT_HEIGHT_PX: Int = 59` is one line of `bodyLarge` on the Fold.
// Why:      The track list's title takes a 24 sp line at 2.4375 px/dp, and the hop is measured from that line's edges.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_TEXT_HEIGHT_PX = 59;
// ```
/** Height in pixels of one `bodyLarge` line, which is a track row's title on the Fold's inner display. */
private const val ROW_TEXT_HEIGHT_PX: Int = 59

// What:     `private const val SUPPORTING_LINE_HEIGHT_PX: Int = 39` is one line of `bodySmall` on the Fold.
// Why:      A row's supporting line is a 16 sp line at 2.4375 px/dp, and it rides in the same block as the title.
//
// In TS you'd write (pseudocode):
// ```ts
// const SUPPORTING_LINE_HEIGHT_PX = 39;
// ```
/** Height in pixels of one `bodySmall` line, which is a track row's supporting line on the Fold's inner display. */
private const val SUPPORTING_LINE_HEIGHT_PX: Int = 39

// What:     `private const val HEADER_NAME_HEIGHT_PX: Int = 49` is one line of `titleSmall` on the Fold.
// Why:      A subfolder header's name is a 20 sp line at 2.4375 px/dp.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADER_NAME_HEIGHT_PX = 49;
// ```
/** Height in pixels of one `titleSmall` line, which is a subfolder header's name on the Fold's inner display. */
private const val HEADER_NAME_HEIGHT_PX: Int = 49

// What:     `private const val TEXT_SPACING_PX: Int = 5` is the 2 dp gap between a block's two lines.
// Why:      A row and a header stack two lines with that gap, and the gap is part of the block the hop moves.
//
// In TS you'd write (pseudocode):
// ```ts
// const TEXT_SPACING_PX = 5;
// ```
/** Height in pixels of the 2 dp gap between the two lines of one text block. */
private const val TEXT_SPACING_PX: Int = 5

// What:     `private const val ROW_PITCH_PX: Int = 117` is one 48 dp track row on the Fold.
// Why:      Rows are at least a 48 dp touch target, and the pitch decides how much room a hopping title has.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_PITCH_PX = 117;
// ```
/** Distance in pixels between the tops of two track rows with no supporting line, at the 48 dp minimum. */
private const val ROW_PITCH_PX: Int = 117

// What:     `private const val ROW_PADDING_PX: Int = 29` is the 12 dp a row keeps above and below its text.
// Why:      The padding is inside the row's box, so a box can reach the band while its text stays clear of it.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_PADDING_PX = 29;
// ```
/** Inset in pixels of a row's text from its box, above and below, which is 12 dp on the Fold's inner display. */
private const val ROW_PADDING_PX: Int = 29

// What:     `private val BAND: TabletopBand` is the band every case works with.
// Why:      One band value keeps the cases' numbers in step with the floor they are derived from.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND = { topPx: BAND_TOP_PX, bottomPx: BAND_TOP_PX + BAND_HEIGHT_PX };
// ```
/** The hinge band the cases hand the rule: the crease floor's height, starting at [BAND_TOP_PX]. */
private val BAND: TabletopBand = TabletopBand(topPx = BAND_TOP_PX, bottomPx = BAND_TOP_PX + BAND_HEIGHT_PX)

/// Verifies how far a text is drawn from where the layout put it, so no glyph sits on the hinge band (E3, D130).
class TabletopTextHopTest {
    // What:     `private fun drawnTop(layoutTopPx, heightPx, band, hopPx)` is where a block's top edge is painted.
    // Why:      Every case talks about the painted edges, and the rule answers a distance from the laid-out ones.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const drawnTop = (layoutTopPx, hopPx) => layoutTopPx + hopPx;
    // ```
    /** Top edge of a text block as the reader sees it, from the layout's top edge and the rule's hop. */
    private fun drawnTop(layoutTopPx: Int, heightPx: Int, band: TabletopBand?): Int =
        layoutTopPx + tabletopTextHopPx(
            edges = TabletopTextEdges(topPx = layoutTopPx, bottomPx = layoutTopPx + heightPx),
            band = band,
        )

    // What:     `private fun overlapsBand(topPx, heightPx, band)` says whether a painted block reaches the band.
    // Why:      "No text on the hinge" is this one test, repeated over every block of every frame of a scroll.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const overlapsBand = (top, height, band) => top < band.bottomPx && top + height > band.topPx;
    // ```
    /** Whether a block painted from [topPx] with [heightPx] reaches into [band]. */
    private fun overlapsBand(topPx: Int, heightPx: Int, band: TabletopBand): Boolean =
        topPx < band.bottomPx && topPx + heightPx > band.topPx

    /** Without a band, every text is drawn exactly where the layout put it. */
    @Test
    fun withoutABandEveryTextStaysWhereItLies() {
        for (layoutTopPx in listOf(BAND_TOP_PX - 300, BAND_TOP_PX, BAND_TOP_PX + 50, BAND_TOP_PX + 300)) {
            assertEquals(
                "text at $layoutTopPx px moved without a band",
                0,
                tabletopTextHopPx(
                    edges = TabletopTextEdges(
                        topPx = layoutTopPx,
                        bottomPx = layoutTopPx + ROW_TEXT_HEIGHT_PX,
                    ),
                    band = null,
                ),
            )
        }
    }

    /** A text wholly above the band is drawn where it lies, however close its bottom edge comes to the band. */
    @Test
    fun aTextWhollyAboveTheBandStaysWhereItLies() {
        /** Top edge of a text whose bottom edge rests exactly on the band's top edge. */
        val touchingTopPx: Int = BAND_TOP_PX - ROW_TEXT_HEIGHT_PX
        for (layoutTopPx in listOf(touchingTopPx - ROW_PITCH_PX, touchingTopPx)) {
            assertEquals(
                "text at $layoutTopPx px hopped although it is above the band",
                0,
                tabletopTextHopPx(
                    edges = TabletopTextEdges(
                        topPx = layoutTopPx,
                        bottomPx = layoutTopPx + ROW_TEXT_HEIGHT_PX,
                    ),
                    band = BAND,
                ),
            )
        }
    }

    /** A text wholly below the band is drawn where it lies, however close its top edge comes to the band. */
    @Test
    fun aTextWhollyBelowTheBandStaysWhereItLies() {
        /** Bottom edge of the band, which is where a text below it starts. */
        val bandBottomPx: Int = BAND.topPx + BAND_HEIGHT_PX
        for (layoutTopPx in listOf(bandBottomPx, bandBottomPx + ROW_PITCH_PX)) {
            assertEquals(
                "text at $layoutTopPx px hopped although it is below the band",
                0,
                tabletopTextHopPx(
                    edges = TabletopTextEdges(
                        topPx = layoutTopPx,
                        bottomPx = layoutTopPx + ROW_TEXT_HEIGHT_PX,
                    ),
                    band = BAND,
                ),
            )
        }
    }

    /** A text the band cuts near its bottom edge hops down, and its top edge comes to rest on the band's bottom. */
    @Test
    fun aTextTheBandCutsNearItsBottomHopsDown() {
        /** Top edge of a text whose first rows of pixels are inside the band. */
        val layoutTopPx: Int = BAND_TOP_PX + BAND_HEIGHT_PX - (ROW_TEXT_HEIGHT_PX / 2)
        /** Top edge as the reader sees it once the rule has answered. */
        val drawnPx: Int = drawnTop(layoutTopPx = layoutTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND)
        assertEquals("the text's top edge rests on the band's bottom", BAND_TOP_PX + BAND_HEIGHT_PX, drawnPx)
        assertTrue("the hop clears the band", !overlapsBand(drawnPx, ROW_TEXT_HEIGHT_PX, BAND))
        assertTrue("the hop moved the text down", drawnPx > layoutTopPx)
    }

    /** A text the band cuts near its top edge hops up, and its bottom edge comes to rest on the band's top. */
    @Test
    fun aTextTheBandCutsNearItsTopHopsUp() {
        /** Top edge of a text whose first rows of pixels are above the band and whose last rows are inside it. */
        val layoutTopPx: Int = BAND_TOP_PX - (ROW_TEXT_HEIGHT_PX / 2)
        /** Top edge as the reader sees it once the rule has answered. */
        val drawnPx: Int = drawnTop(layoutTopPx = layoutTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND)
        assertEquals("the text's bottom edge rests on the band's top", BAND_TOP_PX - ROW_TEXT_HEIGHT_PX, drawnPx)
        assertTrue("the hop clears the band", !overlapsBand(drawnPx, ROW_TEXT_HEIGHT_PX, BAND))
        assertTrue("the hop moved the text up", drawnPx < layoutTopPx)
    }

    /** A text wholly inside the band takes the shorter of the two travels, which the middle of the band decides. */
    @Test
    fun aTextInsideTheBandTakesTheShorterTravel() {
        /** Top edge of a text wholly inside the band, nearer the band's bottom edge. */
        val nearerBottomPx: Int = BAND_TOP_PX + (BAND_HEIGHT_PX / 2)
        /** Top edge of a text wholly inside the band, nearer the band's top edge. */
        val nearerTopPx: Int = BAND_TOP_PX + 1
        assertEquals(
            "a text nearer the band's bottom hops down onto the band's bottom edge",
            BAND_TOP_PX + BAND_HEIGHT_PX,
            drawnTop(layoutTopPx = nearerBottomPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND),
        )
        assertEquals(
            "a text nearer the band's top hops up under the band's top edge",
            BAND_TOP_PX - ROW_TEXT_HEIGHT_PX,
            drawnTop(layoutTopPx = nearerTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND),
        )
    }

    /**
     * A text whose two travels are equal hops up, so a window that stops mid-band never leaves text below the hinge
     * by choice.
     */
    @Test
    fun aTextWithEqualTravelHopsUp() {
        // What:     The case's block is one pixel taller than a title line, which makes the two travels whole numbers.
        // Why:      The band's two edges are 110 px apart, so its middle and a text's edges meet on a whole pixel only
        //           for an even text height; a title line is 59 px and a tie then falls between two pixels.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const TIED_HEIGHT = ROW_TEXT_HEIGHT_PX + 1;
        // ```
        /** Height of the block whose two travels are equal, one pixel taller than one title line. */
        val tiedHeightPx: Int = ROW_TEXT_HEIGHT_PX + 1
        /** Top edge whose travel up and travel down are the same: the band's middle less half the block's height. */
        val layoutTopPx: Int = BAND_TOP_PX + ((BAND_HEIGHT_PX - tiedHeightPx) / 2)
        /** Distance up to the band's top edge, which this case makes equal to the distance down. */
        val travelUpPx: Int = layoutTopPx + tiedHeightPx - BAND_TOP_PX
        /** Distance down to the band's bottom edge. */
        val travelDownPx: Int = BAND_TOP_PX + BAND_HEIGHT_PX - layoutTopPx
        assertEquals("the case's two travels are equal", travelUpPx, travelDownPx)
        assertEquals(
            "equal travel hops the text up",
            BAND_TOP_PX - tiedHeightPx,
            drawnTop(layoutTopPx = layoutTopPx, heightPx = tiedHeightPx, band = BAND),
        )
    }

    /** A block with no height holds no glyph, so the band never moves it. */
    @Test
    fun anEmptyBlockIsNeverMoved() {
        assertEquals(
            "an empty block inside the band hopped",
            0,
            tabletopTextHopPx(
                edges = TabletopTextEdges(topPx = BAND_TOP_PX, bottomPx = BAND_TOP_PX),
                band = BAND,
            ),
        )
    }

    // What:     `paddingThatReachesTheBandMovesNothing` checks the clearance is measured from the text, not its box.
    // Why:      D130 keeps the band for text alone: a row's box, fill, ring and padding may reach it, and only the text
    //           moves. The control proves the same box hops once its text does reach the band.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("padding alone does not hop", () => {
    //   const box = { top, bottom }; const text = { top: top + PAD, bottom: top + PAD + H };
    //   expect(hop(text)).toBe(0); expect(hop({ top: text.top, bottom: text.top + H + 30 })).not.toBe(0);
    // });
    // ```
    /** A box whose padding reaches the band keeps its text where it lies; the same box hops once its text does. */
    @Test
    fun paddingThatReachesTheBandMovesNothing() {
        /** Top edge of that box's text, whose bottom edge rests on the band's top edge and so stays clear of it. */
        val textTopPx: Int = BAND_TOP_PX - ROW_TEXT_HEIGHT_PX
        /** Top edge of a row's box whose last [ROW_PADDING_PX] pixels are inside the band. */
        val boxTopPx: Int = textTopPx - ROW_PADDING_PX
        assertTrue(
            "the case's box reaches the band",
            overlapsBand(topPx = boxTopPx, heightPx = 2 * ROW_PADDING_PX + ROW_TEXT_HEIGHT_PX, band = BAND),
        )
        assertTrue(
            "the case's text stays above the band",
            !overlapsBand(topPx = textTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND),
        )
        assertEquals(
            "padding that reaches the band moved the text",
            0,
            tabletopTextHopPx(
                edges = TabletopTextEdges(topPx = textTopPx, bottomPx = textTopPx + ROW_TEXT_HEIGHT_PX),
                band = BAND,
            ),
        )
        /** Text that does reach the band by the same padding, whose hop must not be zero. */
        val reachingTopPx: Int = BAND_TOP_PX - 1
        assertTrue(
            "control: a text one pixel into the band hops",
            tabletopTextHopPx(
                edges = TabletopTextEdges(
                    topPx = reachingTopPx,
                    bottomPx = reachingTopPx + ROW_TEXT_HEIGHT_PX,
                ),
                band = BAND,
            ) != 0,
        )
    }

    // What:     `aScrolledPageKeepsEveryGlyphOffTheBand` sweeps a page of rows through the band, one pixel at a time.
    // Why:      The band stays where the hinge is and the rows travel under it, so every phase of the scroll must
    //           leave the band empty. Without the rule the same sweep puts text on the band, which proves the sweep can
    //           see it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("swept page", () => {
    //   for (const scroll of phases()) { for (const row of rows) {
    //     expect(overlapsBand(drawnTop(row, scroll), H, BAND)).toBe(false); } }
    // });
    // ```
    /** Over one row of scroll, no laid-out text stays on the band for a whole frame and no drawn text ever does. */
    @Test
    fun aScrolledPageKeepsEveryGlyphOffTheBand() {
        /** Frames of the sweep whose drawn text reached the band, which must stay zero. */
        var drawnOnBand = 0
        /** Frames of the sweep whose laid-out text reached the band, which must be more than zero. */
        var laidOutOnBand = 0
        for (scrollPx in 0 until ROW_PITCH_PX) {
            for (row in 0 until 6) {
                /** Top edge of this row's text as the layout put it at this scroll position. */
                val layoutTopPx: Int = BAND_TOP_PX - 3 * ROW_PITCH_PX + scrollPx + row * ROW_PITCH_PX
                if (overlapsBand(topPx = layoutTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND)) {
                    laidOutOnBand += 1
                }
                /** Top edge of this row's text as the reader sees it. */
                val drawnPx: Int = drawnTop(layoutTopPx = layoutTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND)
                if (overlapsBand(topPx = drawnPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND)) {
                    drawnOnBand += 1
                }
            }
        }
        assertTrue("control: the laid-out page puts text on the band", laidOutOnBand > 0)
        assertEquals("no drawn text reaches the band", 0, drawnOnBand)
    }

    // What:     `eachCrossingHopsOnceAndHoldsForTheRest` measures what a reader sees while one text passes the band.
    // Why:      A rigid text cannot cross a band and keep moving with its row, so the reader sees the text hold still
    //           and then hop. The case pins both sizes: one hop of the band plus the text's own height, and a hold that
    //           lasts the same distance, so a change in either is a change of the design and not a detail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("one hop", () => {
    //   const path = frames().map(drawnTop); const hops = diffs(path).filter((d) => d !== -1);
    //   expect(hops).toEqual([-(BAND_HEIGHT + H)]); expect(holds + hops.length).toBe(BAND_HEIGHT + H);
    // });
    // ```
    /** One text, swept from just below the band to just above it, hops once by the band plus its height. */
    @Test
    fun eachCrossingHopsOnceAndHoldsForTheRest() {
        /** Texts crossed by this sweep, which is the one text the case follows. */
        val crossings: Int = 1
        /** Frames of the sweep where the drawn text did not move although the layout did, which is the hold. */
        var heldFrames = 0
        /** Hops the sweep saw, each as the distance the drawn text moved in one frame. */
        val hops: MutableList<Int> = mutableListOf()
        /** First layout position of the sweep: one text height and a margin below the band. */
        val firstTop: Int = BAND_TOP_PX + BAND_HEIGHT_PX + ROW_TEXT_HEIGHT_PX
        /** Last layout position of the sweep: one text height and a margin above the band. */
        val lastTop: Int = BAND_TOP_PX - 2 * ROW_TEXT_HEIGHT_PX
        /** Drawn top at the previous frame, or null at the sweep's first frame. */
        var previousDrawn: Int? = null
        for (layoutTopPx in firstTop downTo lastTop) {
            /** Top edge of this text as the reader sees it at this frame. */
            val drawnPx: Int = drawnTop(layoutTopPx = layoutTopPx, heightPx = ROW_TEXT_HEIGHT_PX, band = BAND)
            previousDrawn?.let { previous ->
                /** Distance the drawn text moved in this frame, which the scroll moves by one pixel. */
                val stepPx: Int = drawnPx - previous
                if (stepPx == 0) {
                    heldFrames += 1
                } else if (stepPx != -1) {
                    hops.add(stepPx)
                }
            }
            previousDrawn = drawnPx
        }
        assertEquals("one hop per crossing", crossings, hops.size)
        assertEquals("the hop is the band plus the text's own height", -(BAND_HEIGHT_PX + ROW_TEXT_HEIGHT_PX), hops[0])
        assertEquals(
            "the hold and the hop together are the band plus the text's own height",
            BAND_HEIGHT_PX + ROW_TEXT_HEIGHT_PX,
            heldFrames + hops.size,
        )
    }

    // What:     `everyTextSurfaceKeepsItsOwnBlockOffTheBand` walks the four surfaces E3 names, at their own heights.
    // Why:      The track list, the folder grid, the alphabet rail and the deck hand the rule blocks of different
    //           heights (a title with a supporting line, a header's name and count, a rail glyph, a clock). The rule is
    //           one rule, and this case shows each surface's block comes out clear of the band and moves once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("every surface", () => {
    //   for (const block of blocks()) { expect(overlapsBand(hop(block))).toBe(false); }
    // });
    // ```
    /** Every surface's text block, at the height that surface gives it on the Fold's inner display. */
    @Test
    fun everyTextSurfaceKeepsItsOwnBlockOffTheBand() {
        /** Text block heights and the surface each belongs to. */
        val blocks: List<Pair<String, Int>> = listOf(
            "track row" to ROW_TEXT_HEIGHT_PX,
            "track row with a supporting line" to ROW_TEXT_HEIGHT_PX + TEXT_SPACING_PX + SUPPORTING_LINE_HEIGHT_PX,
            "subfolder header" to HEADER_NAME_HEIGHT_PX + TEXT_SPACING_PX + SUPPORTING_LINE_HEIGHT_PX,
            "folder name" to ROW_TEXT_HEIGHT_PX,
            "section heading" to HEADER_NAME_HEIGHT_PX + SUPPORTING_LINE_HEIGHT_PX,
            "rail glyph" to HEADER_NAME_HEIGHT_PX,
            "deck clock" to SUPPORTING_LINE_HEIGHT_PX,
            "deck subtitle" to SUPPORTING_LINE_HEIGHT_PX,
        )
        for ((surface, heightPx) in blocks) {
            for (offsetPx in 0 until BAND_HEIGHT_PX) {
                /** Top edge of this surface's block, one pixel at a time through the band. */
                val layoutTopPx: Int = BAND_TOP_PX - heightPx + offsetPx
                /** Top edge of the block as the reader sees it. */
                val drawnPx: Int = drawnTop(layoutTopPx = layoutTopPx, heightPx = heightPx, band = BAND)
                assertTrue(
                    "the $surface's block at $layoutTopPx px is drawn on the band",
                    !overlapsBand(topPx = drawnPx, heightPx = heightPx, band = BAND),
                )
            }
        }
    }
}

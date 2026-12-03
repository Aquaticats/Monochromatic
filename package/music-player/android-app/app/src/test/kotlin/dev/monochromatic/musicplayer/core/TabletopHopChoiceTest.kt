// The measurement that chose E3's hop direction: three placements of a text the hinge band touches, swept through the
// band in the Fold's own pixels, with what a reader would see of each. All three keep every glyph off the band, hold
// the text still for the same distance and hop it by the same distance; they differ only in how far the hop carries
// the text into a neighbouring text's place, and the nearest-edge placement carries it least. That is the whole reason
// `tabletopTextHopPx` moves a text to the band's nearer side.

// What:     `package dev.monochromatic.musicplayer.core` places the measurement beside the rule it chose.
// Why:      The candidates are written out here, beside the chosen rule, so a reader can rerun the comparison.
//
// In TS you'd write (pseudocode):
// ```ts
// // File path supplies the test module namespace.
// ```
package dev.monochromatic.musicplayer.core

// What:     JUnit's value assertion and its test annotation register each measured claim.
// Why:      The case compares whole-pixel measurements, so the assertions read as numbers a reader can check.
//
// In TS you'd write (pseudocode):
// ```ts
// import { expect, test } from "test";
// ```
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

// What:     `private const val BAND_TOP_PX: Int = 1000` places the band away from both window edges.
// Why:      A band at the window's edge would clip the swept text and hide a mistake between clipping and hopping.
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_TOP_PX = 1000;
// ```
/** Top edge of the hinge band the sweep uses, in the invented window's pixels. */
private const val BAND_TOP_PX: Int = 1000

// What:     `private const val BAND_HEIGHT_PX: Int = 110` is the crease floor `CREASE_FLOOR_WIDTH_PX` on the Fold.
// Why:      D110's 7.5 mm floor is the band the rule acts on, so the measurement must use its real height (E2, E3).
//
// In TS you'd write (pseudocode):
// ```ts
// const BAND_HEIGHT_PX = 110;
// ```
/** Height of the hinge band in the Fold's inner-display pixels, which is the crease floor of D110. */
private const val BAND_HEIGHT_PX: Int = 110

// What:     `private const val ROW_PITCH_PX: Int = 117` and `ROW_TEXT_HEIGHT_PX` are a one-line row and its title.
// Why:      A row with no supporting line is a 48 dp touch target at 2.4375 px/dp, and its title is a 24 sp line.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_PITCH_PX = 117; const ROW_TEXT_HEIGHT_PX = 59;
// ```
/** Distance in pixels between two one-line track rows, which is a 48 dp touch target on the Fold. */
private const val ROW_PITCH_PX: Int = 117

/** Height in pixels of a one-line row's title, which is a 24 sp `bodyLarge` line on the Fold. */
private const val ROW_TEXT_HEIGHT_PX: Int = 59

// What:     `private const val ROW_WITH_LINE_PITCH_PX: Int = 175` and `ROW_WITH_LINE_TEXT_HEIGHT_PX` are a taller row.
// Why:      A row whose supporting line shows is a 72 dp touch target, and its text block is the title, the 2 dp gap
//           and the supporting line, which is the wider-spaced geometry the measurement also checks.
//
// In TS you'd write (pseudocode):
// ```ts
// const ROW_WITH_LINE_PITCH_PX = 175; const ROW_WITH_LINE_TEXT_HEIGHT_PX = 103;
// ```
/** Distance in pixels between two rows that show a supporting line, which is a 72 dp touch target on the Fold. */
private const val ROW_WITH_LINE_PITCH_PX: Int = 175

/** Height in pixels of a row's whole text block: its title, the 2 dp gap, and its supporting line. */
private const val ROW_WITH_LINE_TEXT_HEIGHT_PX: Int = 103

// What:     `private enum class HopCandidate` names a placement a text the band touches could take.
// Why:      These three are the shapes a placement can take without moving any other text: up, down, or the shorter
//           way.
//
// In TS you'd write (pseudocode):
// ```ts
// type HopCandidate = "hop-up" | "hop-down" | "hop-nearest";
// ```
/** One placement of a text the hinge band touches. */
private enum class HopCandidate {
    /** Always hop up, so the text's bottom edge rests on the band's top edge. */
    HOP_UP,

    /** Always hop down, so the text's top edge rests on the band's bottom edge. */
    HOP_DOWN,

    /** Hop to the band's nearer side, which is the rule this package ships. */
    HOP_NEAREST,
}

/**
 * What one page sweep of one candidate measured: the pixels of drawn text that reached the band, and the most pixels of
 * a neighbouring text the hop covered.
 */
private data class HopMeasurement(
    /** Pixels of drawn text that reached into the band over the whole sweep, which must be none. */
    val inBandPx: Int,
    /** Most pixels of a neighbouring text that the drawn text covered in one frame. */
    val maxOverlapPx: Int,
)

/** What one text's crossing of the band measured: the distances it hopped by, and how long it held still. */
private data class HopMotion(
    /** Distances the drawn text moved in one frame that were neither the scroll nor a hold, in the order they came. */
    val hops: List<Int>,
    /** Frames in which the drawn text did not move although the layout did. */
    val heldFrames: Int,
)

// What:     `private fun candidateHopPx(candidate, topPx, heightPx)` is the distance one candidate draws a text away.
// Why:      Each candidate is the chosen rule with its direction fixed, so the comparison isolates the direction.
//
// In TS you'd write (pseudocode):
// ```ts
// const candidateHopPx = (candidate, topPx, heightPx) => { ... };
// ```
/**
 * Returns the distance [candidate] draws a text away from its layout, given the text's top edge and height and the
 * module's band.
 *
 * @param candidate placement to measure.
 * @param topPx top edge of the text in the invented window's pixels.
 * @param heightPx height of the text block in pixels.
 */
private fun candidateHopPx(candidate: HopCandidate, topPx: Int, heightPx: Int): Int {
    /** The band every candidate is measured against. */
    val band: TabletopBand = TabletopBand(topPx = BAND_TOP_PX, bottomPx = BAND_TOP_PX + BAND_HEIGHT_PX)
    /** Whether this text reaches the band, which is when any candidate moves it at all. */
    val touches: Boolean = textTouchesBand(
        edges = TabletopTextEdges(topPx = topPx, bottomPx = topPx + heightPx),
        band = band,
    )
    if (!touches) {
        return 0
    }
    /** Travel up until the bottom edge rests on the band's top edge: zero or negative. */
    val upPx: Int = band.topPx - (topPx + heightPx)
    /** Travel down until the top edge rests on the band's bottom edge: zero or positive. */
    val downPx: Int = band.bottomPx - topPx
    return when (candidate) {
        HopCandidate.HOP_UP -> upPx
        HopCandidate.HOP_DOWN -> downPx
        HopCandidate.HOP_NEAREST -> if (-upPx <= downPx) upPx else downPx
    }
}

// What:     `private fun sweep(candidate, pitchPx, heightPx)` measures one candidate over a page scrolling one pitch.
// Why:      One pitch of scroll covers every phase a text can have against the band, so the sweep is the whole story a
//           reader ever sees of this rule.
//
// In TS you'd write (pseudocode):
// ```ts
// const sweep = (candidate, pitchPx, heightPx) => { /* per frame: in-band pixels, neighbour overlap, hops, holds */ };
// ```
/**
 * Measures [candidate] over a six-text page scrolled one whole pitch, one pixel per frame.
 *
 * @param candidate placement to measure.
 * @param pitchPx distance between two neighbouring texts' top edges, in pixels.
 * @param heightPx height of every text block, in pixels.
 */
private fun sweep(candidate: HopCandidate, pitchPx: Int, heightPx: Int): HopMeasurement {
    /** Most pixels of a neighbour's text that the drawn text covered in one frame. */
    var maxOverlapPx: Int = 0
    /** Pixels of drawn text that reached into the band over the whole sweep. */
    var inBandPx: Int = 0
    for (scrollPx in 0 until pitchPx) {
        /** Drawn top of every text of the page at this scroll position, in page order. */
        val drawn: List<Int> = (0 until 6).map { row ->
            /** Top edge of this text as the layout put it at this scroll position. */
            val layoutTopPx: Int = BAND_TOP_PX - 3 * pitchPx + scrollPx + row * pitchPx
            layoutTopPx + candidateHopPx(candidate = candidate, topPx = layoutTopPx, heightPx = heightPx)
        }
        for (topPx in drawn) {
            /** Pixels of this text that reach into the band. */
            val inside: Int = minOf(topPx + heightPx, BAND_TOP_PX + BAND_HEIGHT_PX) - maxOf(topPx, BAND_TOP_PX)
            if (inside > 0) {
                inBandPx += inside
            }
        }
        for (at in 1 until drawn.size) {
            /** Pixels the two neighbouring texts share in this frame. */
            val overlap: Int = minOf(drawn[at - 1] + heightPx, drawn[at] + heightPx) - maxOf(drawn[at - 1], drawn[at])
            if (overlap > maxOverlapPx) {
                maxOverlapPx = overlap
            }
        }
    }
    return HopMeasurement(inBandPx = inBandPx, maxOverlapPx = maxOverlapPx)
}

// What:     `private fun motion(candidate, heightPx)` follows one text from below the band to above it.
// Why:      A page sweep shows where text lands; one text's whole crossing shows how it moves, which is what a reader
//           sees as a hold and a hop.
//
// In TS you'd write (pseudocode):
// ```ts
// const motion = (candidate, heightPx) => { /* per frame: hold, hop, or one pixel of scroll */ };
// ```
/**
 * Measures how one text crosses the band under [candidate], one pixel of scroll per frame.
 *
 * @param candidate placement to measure.
 * @param heightPx height of the text block in pixels.
 */
private fun motion(candidate: HopCandidate, heightPx: Int): HopMotion {
    /** Frames in which the drawn text did not move although the layout did. */
    var heldFrames = 0
    /** Distances the drawn text moved in one frame that were neither the scroll nor a hold. */
    val hops: MutableList<Int> = mutableListOf()
    /** Drawn top at the previous frame, or null at the sweep's first frame. */
    var previousDrawn: Int? = null
    /** First layout position of the sweep: one text height and the band below the band's bottom edge. */
    val firstTop: Int = BAND_TOP_PX + BAND_HEIGHT_PX + heightPx
    /** Last layout position of the sweep: one text height above the band's top edge. */
    val lastTop: Int = BAND_TOP_PX - 2 * heightPx
    for (layoutTopPx in firstTop downTo lastTop) {
        /** Top edge of this text as the reader sees it at this frame. */
        val drawnPx: Int = layoutTopPx + candidateHopPx(candidate = candidate, topPx = layoutTopPx, heightPx = heightPx)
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
    return HopMotion(hops = hops, heldFrames = heldFrames)
}

/// Measures the three placements of a text the band touches, and shows the nearest-edge one is the steadiest of them.
class TabletopHopChoiceTest {
    // What:     `private fun everyCandidate()` runs the three placements over both of the track list's geometries.
    // Why:      A row with and a row without a supporting line leave different room around a hopping text, and the
    //           choice must hold for both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const everyCandidate = () => geometries.flatMap((g) => candidates.map((c) => [g, c, sweep(c, g.pitch, g.h)]));
    // ```
    /** Every candidate's measurement, on a page of one-line rows and on a page of rows with a supporting line. */
    private fun everyCandidate(): List<Triple<String, HopCandidate, HopMeasurement>> {
        /** The track list's two row shapes: without and with a supporting line. */
        val shapes: List<Pair<Int, Int>> = listOf(
            ROW_PITCH_PX to ROW_TEXT_HEIGHT_PX,
            ROW_WITH_LINE_PITCH_PX to ROW_WITH_LINE_TEXT_HEIGHT_PX,
        )
        return shapes.flatMap { (pitchPx, heightPx) ->
            HopCandidate.entries.map { candidate ->
                Triple(
                    "$pitchPx/$heightPx",
                    candidate,
                    sweep(candidate = candidate, pitchPx = pitchPx, heightPx = heightPx),
                )
            }
        }
    }

    // What:     `everyCandidateKeepsEveryGlyphOffTheBand` is the first half of the comparison.
    // Why:      Keeping text off the band is the requirement, and a candidate that failed it would not be a candidate
    //           at all, so this case says the choice was decided by something else.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("off the band", () => { for (const [, , m] of everyCandidate()) expect(m.inBandPx).toBe(0); });
    // ```
    /** Every placement leaves the band empty, on both row shapes. */
    @Test
    fun everyCandidateKeepsEveryGlyphOffTheBand() {
        for ((shape, candidate, measurement) in everyCandidate()) {
            assertEquals(
                "$candidate on rows of $shape px drew text on the band",
                0,
                measurement.inBandPx,
            )
        }
    }

    // What:     `everyCandidateHoldsAndHopsByTheSameDistance` is the second half: motion is not what decides it.
    // Why:      A rigid text cannot keep moving with its row through the band, so every placement holds the text still
    //           for the band plus the text's height and hops it by that same distance exactly once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("same motion", () => { for (const [shape, c, m] of everyCandidate()) expect(m.hops.length).toBe(1); });
    // ```
    /** Every placement hops once, by the band plus the text's own height, and holds for the rest of that distance. */
    @Test
    fun everyCandidateHoldsAndHopsByTheSameDistance() {
        for ((shape, candidate, _) in everyCandidate()) {
            /** Height of the text blocks this shape drew. */
            val heightPx: Int = shape.substringAfter("/").toInt()
            /** How one text of this shape crossed the band. */
            val crossing: HopMotion = motion(candidate = candidate, heightPx = heightPx)
            assertEquals("$candidate on rows of $shape px hopped more than once", 1, crossing.hops.size)
            assertEquals(
                "$candidate on rows of $shape px hopped by the wrong distance",
                -(BAND_HEIGHT_PX + heightPx),
                crossing.hops[0],
            )
            assertEquals(
                "$candidate on rows of $shape px held for the wrong distance",
                BAND_HEIGHT_PX + heightPx,
                crossing.heldFrames + crossing.hops.size,
            )
        }
    }

    // What:     `theNearestSideCoversTheLeastOfANeighbour` is the measurement that chose the shipped rule.
    // Why:      A text is taller than the gap between two texts, so no free place exists beside the band and every hop
    //           lands on part of a neighbour. The nearest side lands on the least of it, on both row shapes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // test("least overlap", () => {
    //   for (const shape of shapes) expect(overlap(shape, nearest)).toBeLessThan(overlap(shape, up));
    // });
    // ```
    /** The nearer-sided hop covers strictly fewer pixels of a neighbour than hopping always up or always down. */
    @Test
    fun theNearestSideCoversTheLeastOfANeighbour() {
        /** Every measurement, in the order the comparison reads them. */
        val measurements: List<Triple<String, HopCandidate, HopMeasurement>> = everyCandidate()
        /** Row shapes the comparison covers, which are the two the track list draws. */
        val shapes: List<String> = listOf(
            "$ROW_PITCH_PX/$ROW_TEXT_HEIGHT_PX",
            "$ROW_WITH_LINE_PITCH_PX/$ROW_WITH_LINE_TEXT_HEIGHT_PX",
        )
        for (shape in shapes) {
            /** Most of a neighbour the nearer-sided hop covers on this row shape. */
            val nearest: Int = overlapOf(measurements, shape, HopCandidate.HOP_NEAREST)
            /** Most of a neighbour a hop that always goes up covers on this row shape. */
            val up: Int = overlapOf(measurements, shape, HopCandidate.HOP_UP)
            /** Most of a neighbour a hop that always goes down covers on this row shape. */
            val down: Int = overlapOf(measurements, shape, HopCandidate.HOP_DOWN)
            assertTrue("the nearer side covers less than hopping up on $shape", nearest < up)
            assertTrue("the nearer side covers less than hopping down on $shape", nearest < down)
        }
    }

    /** The overlap one candidate measured on one row shape, in pixels of a neighbour's text. */
    private fun overlapOf(
        measurements: List<Triple<String, HopCandidate, HopMeasurement>>,
        shape: String,
        candidate: HopCandidate,
    ): Int {
        /** The measurement this shape and candidate produced. */
        val found: HopMeasurement = measurements
            .first { (measuredShape, measuredCandidate, _) ->
                measuredShape == shape && measuredCandidate == candidate
            }
            .third
        return found.maxOverlapPx
    }
}

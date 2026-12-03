// The rule that hops a text out of the horizontal hinge band a half-opened device puts across the window (E3, D130).
// The band is the fold widened to D110's 7.5 mm floor, in the window's own pixels. Only the text moves: the row's box,
// its fill, its state layers and its focus ring may still cross the band, because D130 keeps the crease for text alone.
// A text the band would touch is drawn on the band's nearer side, at the least distance that leaves the band: its edge
// sits on the band's edge, so a reader never sees a glyph on the hinge and never loses one either.

// What:     `package dev.monochromatic.musicplayer.core` places the rule beside the band reading it consumes.
// Why:      The rule takes plain numbers only, so it shares the core package and is unit-tested on the JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal data class TabletopTextEdges` is one text's own two edges in the window's pixels.
// Why:      Only text dodges the band (D130), and the clearance is measured from the glyph box's edges, so the rule
//           reads the text's edges rather than the box that carries it.
//
// In TS you'd write (pseudocode):
// ```ts
// type TabletopTextEdges = { topPx: number; bottomPx: number };
// ```
/** One text block's top and bottom edges, in the pixels of the window that holds it. */
internal data class TabletopTextEdges(
    /** Top edge of the text block in window pixels. */
    val topPx: Int,
    /** Bottom edge of the text block in window pixels. */
    val bottomPx: Int,
)

// What:     `internal fun textTouchesBand(edges, band)` says whether the band would cut through this text.
// Why:      A text wholly above or wholly below the band is drawn where it lies; only the text the band touches moves,
//           so a window whose band falls in a gap between two texts moves nothing at all.
//
// In TS you'd write (pseudocode):
// ```ts
// const textTouchesBand = (edges, band) =>
//   edges.bottomPx > edges.topPx && edges.topPx < band.bottomPx && edges.bottomPx > band.topPx;
// ```
/**
 * Whether [band] overlaps [edges], which is when a glyph of the text would sit on the hinge.
 *
 * A block with no height holds no glyph, so it never touches the band even when its (empty) edges lie inside it.
 *
 * @param edges the text block's edges in window pixels.
 * @param band the hinge band in the same window pixels.
 */
internal fun textTouchesBand(edges: TabletopTextEdges, band: TabletopBand): Boolean {
    /** Whether this block has any height at all, which an empty box has not. */
    val hasText: Boolean = edges.bottomPx > edges.topPx
    return hasText && edges.topPx < band.bottomPx && edges.bottomPx > band.topPx
}

// What:     `internal fun tabletopTextHopPx(edges, band)` is how far this text is drawn from where the layout put it.
// Why:      One number carries the whole rule, so the drawing layer and the unit tests share it. Zero means the text
//           lies where the layout put it, which is every text the band does not touch.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopTextHopPx = (edges, band) => {
//   if (band === null || !textTouchesBand(edges, band)) return 0;
//   const up = band.topPx - edges.bottomPx;
//   const down = band.bottomPx - edges.topPx;
//   return -up <= down ? up : down;
// };
// ```
/**
 * Returns the distance in pixels to draw [edges] away from where the layout placed it, so no glyph sits on the hinge.
 *
 * A text the band touches is moved to the band's nearer side: up until its bottom edge rests on the band's top edge, or
 * down until its top edge rests on the band's bottom edge, whichever is the shorter travel. Equal travel moves the text
 * up, so a window that stops mid-band never leaves a text hanging below the hinge by choice.
 *
 * @param edges the text block's edges in window pixels.
 * @param band the hinge band in the same window pixels, or null when the window is not in tabletop posture.
 */
internal fun tabletopTextHopPx(edges: TabletopTextEdges, band: TabletopBand?): Int {
    if (band == null) {
        return 0
    }
    if (!textTouchesBand(edges = edges, band = band)) {
        return 0
    }
    /** Travel up until the bottom edge rests on the band's top edge: zero or negative. */
    val upPx: Int = band.topPx - edges.bottomPx
    /** Travel down until the top edge rests on the band's bottom edge: zero or positive. */
    val downPx: Int = band.bottomPx - edges.topPx
    if (-upPx <= downPx) {
        return upPx
    }
    return downPx
}

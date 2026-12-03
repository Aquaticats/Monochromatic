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

// What:     `internal data class TabletopTextHop` is one text and the distance the rule draws it away from its place.
// Why:      Only text dodges the band (D130), and the clearance is measured from the glyph box's edges, so the rule
//           reads the text's own edges and answers with the box a reader sees, which a test can assert whole.
//
// In TS you'd write (pseudocode):
// ```ts
// type TabletopTextHop = { topPx: number; bottomPx: number; hopPx: number };
// ```
/** One text block's edges in the window's pixels, and the distance the rule draws it away from them. */
internal data class TabletopTextHop(
    /** Top edge of the text block where the layout placed it, in window pixels. */
    val topPx: Int,
    /** Bottom edge of the text block where the layout placed it, in window pixels. */
    val bottomPx: Int,
    /** Distance the text is drawn away from its place: positive down, negative up, zero when nothing moves it. */
    val hopPx: Int,
) {
    /** Top edge of the text block as the reader sees it. */
    val drawnTopPx: Int get() = topPx + hopPx

    /** Bottom edge of the text block as the reader sees it. */
    val drawnBottomPx: Int get() = bottomPx + hopPx
}

// What:     `internal fun textTouchesBand(topPx, bottomPx, band)` says whether the band would cut through this text.
// Why:      A text wholly above or wholly below the band is drawn where it lies; only the text the band touches moves,
//           so a window whose band falls in a gap between two texts moves nothing at all.
//
// In TS you'd write (pseudocode):
// ```ts
// const textTouchesBand = (topPx, bottomPx, band) =>
//   bottomPx > topPx && topPx < band.bottomPx && bottomPx > band.topPx;
// ```
/**
 * Whether [band] overlaps a text block with these edges, which is when a glyph of the text would sit on the hinge.
 *
 * A block with no height holds no glyph, so it never touches the band even when its (empty) edges lie inside it.
 *
 * @param topPx top edge of the text block in window pixels.
 * @param bottomPx bottom edge of the text block in window pixels.
 * @param band the hinge band in the same window pixels.
 */
internal fun textTouchesBand(topPx: Int, bottomPx: Int, band: TabletopBand): Boolean {
    /** Whether this block has any height at all, which an empty box has not. */
    val hasText: Boolean = bottomPx > topPx
    return hasText && topPx < band.bottomPx && bottomPx > band.topPx
}

// What:     `internal fun tabletopTextHopOf(topPx, bottomPx, band)` is the whole rule for one text.
// Why:      One function carries the answer the drawing layer needs and the tests assert, so neither of them decides
//           anything by itself; a text the band does not touch comes back with a hop of zero.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopTextHopOf = (topPx, bottomPx, band) => {
//   if (band === null || !textTouchesBand(topPx, bottomPx, band)) return { topPx, bottomPx, hopPx: 0 };
//   const up = band.topPx - bottomPx;
//   const down = band.bottomPx - topPx;
//   return { topPx, bottomPx, hopPx: -up <= down ? up : down };
// };
// ```
/**
 * Returns where [band] draws a text block with these edges: still in its place, or on the band's nearer side.
 *
 * A text the band touches is moved to the band's nearer side: up until its bottom edge rests on the band's top edge, or
 * down until its top edge rests on the band's bottom edge, whichever is the shorter travel. Equal travel moves the text
 * up, so a window that stops mid-band never leaves a text hanging below the hinge by choice.
 *
 * @param topPx top edge of the text block in window pixels.
 * @param bottomPx bottom edge of the text block in window pixels.
 * @param band the hinge band in the same window pixels, or null when the window is not in tabletop posture.
 */
internal fun tabletopTextHopOf(topPx: Int, bottomPx: Int, band: TabletopBand?): TabletopTextHop {
    if (band == null || !textTouchesBand(topPx = topPx, bottomPx = bottomPx, band = band)) {
        return TabletopTextHop(topPx = topPx, bottomPx = bottomPx, hopPx = 0)
    }
    /** Travel up until the bottom edge rests on the band's top edge: zero or negative. */
    val upPx: Int = band.topPx - bottomPx
    /** Travel down until the top edge rests on the band's bottom edge: zero or positive. */
    val downPx: Int = band.bottomPx - topPx
    if (-upPx <= downPx) {
        return TabletopTextHop(topPx = topPx, bottomPx = bottomPx, hopPx = upPx)
    }
    return TabletopTextHop(topPx = topPx, bottomPx = bottomPx, hopPx = downPx)
}

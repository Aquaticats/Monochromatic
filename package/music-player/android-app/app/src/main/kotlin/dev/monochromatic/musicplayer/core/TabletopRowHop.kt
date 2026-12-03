// The rule that lays a container's rows out around the horizontal hinge band a half-opened device puts across the
// window (E3, D130). The band is the fold widened to D110's 7.5 mm floor, in the window's own pixels. A row whose text
// would touch the band is drawn past the band, and every row after it follows, so the list stays continuous with an
// empty strip at the hinge; a row whose text misses the band is drawn where the layout put it. The row moves whole, its
// box, fill, ring and tap target with its text, which keeps a title over its own row and its own tap target.

// What:     `package dev.monochromatic.musicplayer.core` places the rule beside the band reading it consumes.
// Why:      The rule takes plain numbers only, so it shares the core package and is unit-tested on the JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal data class TabletopTextBlock` is one run of text a container draws, in the container's pixels.
// Why:      Only text is measured (D130), and one row's text may sit lower in its box than another's, so each run
//           carries its own two edges beside the child that draws it.
//
// In TS you'd write (pseudocode):
// ```ts
// type TabletopTextBlock = { child: number; topPx: number; bottomPx: number };
// ```
/** One run of text a container draws, with the child of the container that draws it. */
internal data class TabletopTextBlock(
    /** Which child of the container draws this text, which is the unit the container moves. */
    val child: Int,
    /** Top edge of the text in the container's pixels. */
    val topPx: Int,
    /** Bottom edge of the text in the container's pixels. */
    val bottomPx: Int,
)

// What:     `internal data class TabletopRowHop` is the space a container inserts before one of its children.
// Why:      One value carries the whole answer: which child the strip starts above, and how tall it is, from which
//           every child's own shift follows.
//
// In TS you'd write (pseudocode):
// ```ts
// type TabletopRowHop = { insertBefore: number; heightPx: number };
// ```
/** The empty strip a container opens at the hinge: how far down it starts, and in which child. */
internal data class TabletopRowHop(
    /** Index of the child the strip is inserted before, or -1 when the container opens no strip. */
    val insertBefore: Int,
    /** Height of the strip in pixels, which is the distance every child from [insertBefore] on moves down. */
    val heightPx: Int,
) {
    /** Whether this container opens no strip at all, which is every container whose text misses the band. */
    val isAbsent: Boolean get() = insertBefore < 0

    /**
     * Distance the child at [child] is drawn below where the layout put it.
     *
     * A child before [insertBefore] does not move; the child at [insertBefore] and every child after it move by
     * [heightPx].
     */
    fun shiftOf(child: Int): Int = if (isAbsent || child < insertBefore) 0 else heightPx

    /** Values that stand for a container with no strip at all, which is every window with no band. */
    companion object {
        /** The answer for a container that opens no strip: nothing moves. */
        val ABSENT: TabletopRowHop = TabletopRowHop(insertBefore = -1, heightPx = 0)
    }
}

// What:     `internal fun textTouchesBand(topPx, bottomPx, band)` says whether the band would cut this text.
// Why:      A text wholly above or wholly below the band is drawn where it lies; only the text the band touches moves,
//           so a window whose band falls in a gap between two texts moves nothing at all.
//
// In TS you'd write (pseudocode):
// ```ts
// const textTouchesBand = (topPx, bottomPx, band) =>
//   bottomPx > topPx && topPx < band.bottomPx && bottomPx > band.topPx;
// ```
/**
 * Whether [band] overlaps a text with these edges, which is when a glyph of the text would sit on the hinge.
 *
 * Text with no height holds no glyph, so it never touches the band even when its (empty) edges lie inside it.
 *
 * @param topPx top edge of the text in the container's pixels.
 * @param bottomPx bottom edge of the text in the container's pixels.
 * @param band the hinge band in the same pixels.
 */
internal fun textTouchesBand(topPx: Int, bottomPx: Int, band: TabletopBand): Boolean {
    /** Whether this text has any height at all, which an empty box has not. */
    val hasText: Boolean = bottomPx > topPx
    return hasText && topPx < band.bottomPx && bottomPx > band.topPx
}

// What:     `internal fun tabletopRowHopFor(blocks, band)` is the whole rule for one container.
// Why:      The container asks this once per frame instead of deciding anything itself, so the JVM tests own the
//           behaviour, and the drawing code only inserts the strip it answers.
//
// In TS you'd write (pseudocode):
// ```ts
// const tabletopRowHopFor = (blocks, band) => {
//   if (band === null) return ABSENT;
//   const touching = blocks.filter((b) => textTouchesBand(b.topPx, b.bottomPx, band));
//   if (touching.length === 0) return ABSENT;
//   const child = touching[0].child;
//   const top = Math.min(...blocks.filter((b) => b.child === child).map((b) => b.topPx));
//   return { insertBefore: child, heightPx: band.bottomPx - top };
// };
// ```
/**
 * Returns the strip this container must open so none of its text sits on [band], measured from the text's own edges.
 *
 * The strip goes before the first child whose text the band touches, and it is as tall as the gap between the band's
 * bottom edge and that child's highest text: the child comes to rest just below the band, and every child after it
 * follows, so no text lands on a neighbour. A child's whole text is measured, because the child moves whole.
 *
 * The answer is always measured from the text's own place, never from a place a strip moved it to: a container that
 * answered from the moved text would answer its own answer and the strip would grow every frame. So a caller passes
 * the blocks as the layout placed them, and the strip the container draws is a placement offset that leaves that
 * layout's own numbers alone.
 *
 * @param blocks the text runs as the layout placed them, in the container's pixels.
 * @param band the hinge band in the container's pixels, or null when the window is not in tabletop posture.
 */
internal fun tabletopRowHopFor(blocks: List<TabletopTextBlock>, band: TabletopBand?): TabletopRowHop {
    if (band == null) {
        return TabletopRowHop.ABSENT
    }
    /** The text runs the band would cut, in the order the container drew them. */
    val touching: List<TabletopTextBlock> = blocks
        .filter { block -> textTouchesBand(topPx = block.topPx, bottomPx = block.bottomPx, band = band) }
        .sortedBy { block -> block.topPx }
    if (touching.isEmpty()) {
        return TabletopRowHop.ABSENT
    }
    /** The child that has to come to rest below the band. */
    val crossingChild: Int = touching[0].child
    /** Highest text that child draws, which is what has to clear the band's bottom edge. */
    val highestTextPx: Int = blocks
        .filter { block -> block.child == crossingChild }
        .minOf { block -> block.topPx }
    /** Height of the strip, which places that text on the band's bottom edge. */
    val heightPx: Int = band.bottomPx - highestTextPx
    if (heightPx <= 0) {
        return TabletopRowHop.ABSENT
    }
    return TabletopRowHop(insertBefore = crossingChild, heightPx = heightPx)
}

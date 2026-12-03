// The rule that keeps a track list's text out of the horizontal hinge band a half-opened device puts across the window
// (E3, D130). The list stays one continuous scroll: nothing is added to its content, no entry changes its height and no
// entry moves. The entry whose text the band would cut draws no text while it is there, which is what "moved out"
// means here: the text leaves the band, and the box carries the fill, the state layers and the ring through it, because
// D130 keeps the crease for text alone.

// What:     `package dev.monochromatic.musicplayer.core` places the rule beside the crease reading it consumes.
// Why:      The rule takes plain numbers only, so it shares the core package and is unit-tested on the JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `internal data class TabletopEntryText` is the text of one list entry as the list laid it out.
// Why:      Only the text dodge the band (D130), so the rule reads the text's own two edges in the list's pixels rather
//           than the entry's box, whose fill and ring reach the band.
//
// In TS you'd write (pseudocode):
// ```ts
// type TabletopEntryText = { position: number; topPx: number; bottomPx: number };
// ```
/** One entry's text box in the pixels of the list it sits in. */
internal data class TabletopEntryText(
    /** Position of the entry among the list's entries, which is what the list draws by. */
    val position: Int,
    /** Top edge of the text in the list's pixels. */
    val topPx: Int,
    /** Bottom edge of the text in the list's pixels. */
    val bottomPx: Int,
)

// What:     `internal fun entriesMovedOutOfBand(texts, band)` names the entries whose text leaves the band.
// Why:      The track list withholds exactly these entries' text, so the band holds no glyph, and every other entry is
//           drawn whole; the answer changes as the list scrolls, and nothing else about the list depends on it.
//
// In TS you'd write (pseudocode):
// ```ts
// const entriesMovedOutOfBand = (texts, band) =>
//   new Set(texts.filter((text) => textCrossesBand(text, band)).map((text) => text.position));
// ```
/**
 * Returns the positions of the entries whose text the hinge band cuts, so the list can withhold that text (E3).
 *
 * @param texts the text box of every entry the list has laid out, in the list's own pixels.
 * @param band the hinge band in the same pixels, or null when the window is not in tabletop posture.
 */
internal fun entriesMovedOutOfBand(texts: List<TabletopEntryText>, band: TabletopBand?): Set<Int> {
    if (band == null) {
        return emptySet()
    }
    return texts
        .filter { text -> textCrossesBand(text = text, band = band) }
        .map { text -> text.position }
        .toSet()
}

// What:     `internal fun textCrossesBand(text, band)` says whether one text box reaches into the band.
// Why:      The test is the plain overlap of two vertical spans, and a text box with no height (an entry clipped at the
//           list's edge, or one whose padding fills it) holds no glyph, so it never needs withholding.
//
// In TS you'd write (pseudocode):
// ```ts
// const textCrossesBand = (text, band) =>
//   text.bottomPx > text.topPx && text.topPx < band.bottomPx && text.bottomPx > band.topPx;
// ```
/**
 * Whether [text] overlaps [band] in the vertical direction, which is when the band would cut through a glyph.
 *
 * @param text the text box of one list entry in the list's pixels.
 * @param band the hinge band in the list's pixels.
 */
internal fun textCrossesBand(text: TabletopEntryText, band: TabletopBand): Boolean {
    /** Whether this entry has any text height at all, which a box cornered by the list's edge may not. */
    val hasText: Boolean = text.bottomPx > text.topPx
    return hasText && text.topPx < band.bottomPx && text.bottomPx > band.topPx
}

// Pure rules that keep the transport deck steady: the width the shuffle-folder segment's label takes, whether the
// row's leftover still holds the reference folder name, and the heading type and hit targets.
// They depend on the layout and the text size only, never on the folder name, so browsing never moves the deck or the
// folder pane's lower edge.

// What:     `package dev.monochromatic.musicplayer.core` places the rules beside the other pure layout helpers.
// Why:      The rules take plain numbers only, so they share the core package and are unit-tested on the JVM.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

/** The approved heading can wrap once at every font size. */
internal const val HEADING_MAX_LINES: Int = 2

/** At this font scale the compact Material title keeps more text on the large-text deck. */
private const val LARGE_TEXT_FONT_SCALE: Float = 1.5f

/** Font size affects the style independently of the shared two-line budget. */
internal fun compactHeading(fontScale: Float): Boolean = fontScale >= LARGE_TEXT_FONT_SCALE

/**
 * Grow the tap target around the actual ink without moving a glyph or covering the slash.
 * The two limits are the outside of the pane and the appropriate edge of the slash.
 */
internal fun headingTarget(
    start: Int,
    end: Int,
    lower: Int,
    upper: Int,
    minimum: Int,
): IntRange {
    /** Limit the expanded touch area to the side of the separator that owns it. */
    val width = maxOf(end - start, minimum).coerceAtMost(upper - lower)
    if (width <= 0) return IntRange.EMPTY
    /** Prefer equal padding, moving only the target if the ink is near an edge. */
    val left = (start - (width - (end - start)) / 2).coerceIn(lower, upper - width)
    return left until left + width
}

// What:     `internal fun shuffleFolderTextWidthPx(naturalPx, roomPx)` is the width of the folder name's text.
// Why:      The name takes whichever is narrower, its own width or the room its label leaves after the prefix, so a
//           name that fits is shown whole and a wider one keeps its head and tail with a middle ellipsis (D1, D135).
//
// In TS you'd write (pseudocode):
// ```ts
// const shuffleFolderTextWidthPx = (naturalPx, roomPx) => Math.min(naturalPx, roomPx);
// ```
/** Returns the width of the folder name text inside the shuffle segment, cut to the room its label leaves. */
internal fun shuffleFolderTextWidthPx(naturalPx: Int, roomPx: Int): Int = minOf(naturalPx, roomPx)

// What:     `internal fun shuffleLabelSlotWidthPx(prefixPx, referencePx)` is the width the hugging label takes.
// Why:      In the shared transport line the segment reserves the prefix plus the reference name's width whatever the
//           folder is called, so the decision to put the mode control beside the transport buttons, which reads this
//           width, never changes with the name (D1, D18).
//
// In TS you'd write (pseudocode):
// ```ts
// const shuffleLabelSlotWidthPx = (prefixPx, referencePx) => prefixPx + referencePx;
// ```
/** Returns the fixed width of the shuffle label: the prefix plus the reference name, independent of the folder. */
internal fun shuffleLabelSlotWidthPx(prefixPx: Int, referencePx: Int): Int = prefixPx + referencePx

// What:     `internal fun shuffleFolderRoomPx(labelRoomPx, prefixPx)` is the width left for the folder name.
// Why:      A stacked cell gives the label its whole cell width and an own-row one row gives it the row's leftover, so
//           both work from the room the label has less the prefix (D135, D136).
//
// In TS you'd write (pseudocode):
// ```ts
// const shuffleFolderRoomPx = (labelRoomPx, prefixPx) => Math.max(0, labelRoomPx - prefixPx);
// ```
/** Returns the width the folder name may use: the label's room less the fixed prefix, never below zero. */
internal fun shuffleFolderRoomPx(labelRoomPx: Int, prefixPx: Int): Int = (labelRoomPx - prefixPx).coerceAtLeast(0)

// What:     `internal fun shuffleRoomHoldsReference(labelRoomPx, prefixPx, referencePx)` decides an own-row one row.
// Why:      D136 chooses one row only when the four segments still fit with the Shuffle label at D1's reference name,
//           and gives the extra width to the shuffle segment only after that choice.
//
// In TS you'd write (pseudocode):
// ```ts
// const shuffleRoomHoldsReference = (labelRoomPx, prefixPx, referencePx) =>
//   shuffleFolderRoomPx(labelRoomPx, prefixPx) >= referencePx;
// ```
/** Returns true when the shuffle label's room still holds the reference name's width. */
internal fun shuffleRoomHoldsReference(labelRoomPx: Int, prefixPx: Int, referencePx: Int): Boolean =
    shuffleFolderRoomPx(labelRoomPx = labelRoomPx, prefixPx = prefixPx) >= referencePx

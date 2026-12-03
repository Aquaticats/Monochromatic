// Pure rules that keep the transport deck steady: the width the shuffle-folder segment's label takes, whether the
// row's leftover still holds the reference folder name, and how many lines a heading may use at a given text size.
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

// What:     `internal const val LARGE_TEXT_FONT_SCALE: Float = 1.5f` is the font scale from which headings wrap.
// Why:      D1 records that the mode control already moves to four rows at 150 percent text, so the same step is where
//           a heading stops fitting one line and gets a second one instead of an ellipsis.
//
// In TS you'd write (pseudocode):
// ```ts
// const LARGE_TEXT_FONT_SCALE = 1.5;
// ```
/** Font scale from which the deck heading and the cover title may use two lines. */
internal const val LARGE_TEXT_FONT_SCALE: Float = 1.5f

// What:     `internal fun headingLineBudget(fontScale)` is the number of lines each heading part gets.
// Why:      One line with an ellipsis keeps the deck's height fixed at ordinary text sizes. At large text one line
//           truncates both parts, so each part reserves exactly two lines (minimum and maximum), which wraps a long
//           name and still keeps the deck the same height for every name.
//
// In TS you'd write (pseudocode):
// ```ts
// const headingLineBudget = (fontScale: number) => (fontScale >= LARGE_TEXT_FONT_SCALE ? 2 : 1);
// ```
/** Returns how many lines a heading part reserves and may use at this font scale. */
internal fun headingLineBudget(fontScale: Float): Int = if (fontScale >= LARGE_TEXT_FONT_SCALE) 2 else 1

// What:     `internal fun titleLineBudget(fontScale)` is the number of lines the track title part gets.
// Why:      The title shares the heading line with the folder name and gets the narrower remainder, so at large text it
//           reserves one line more than the folder part before it is cut.
//
// In TS you'd write (pseudocode):
// ```ts
// const titleLineBudget = (fontScale: number) =>
//   headingLineBudget(fontScale) + (fontScale >= LARGE_TEXT_FONT_SCALE ? 1 : 0);
// ```
/** Returns how many lines the track title reserves and may use at this font scale. */
internal fun titleLineBudget(fontScale: Float): Int =
    headingLineBudget(fontScale) + if (fontScale >= LARGE_TEXT_FONT_SCALE) 1 else 0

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

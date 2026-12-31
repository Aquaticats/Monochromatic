//! Where the letter rail scrolls so the letters whose folders stand in view are whole on it
//!
//! The names list and the rail are separate scroll areas. This pure rule decides the rail's new offset from the first
//! and last letter in view, the drawn places of the rail's letters, and the rail's own offset and height. It has no
//! Android or Compose code, so Rust can hold the same rule and the same table of cases.
package dev.monochromatic.musicplayer.core

// What:     `data class RailLetterPlace` is a record of the two edges of one letter's rail cell in the rail's content.
// Why:      Section hairlines and the tabletop strip change the distance between cells, so each cell carries its own
//           drawn top and bottom instead of an index being multiplied by a cell height.
//
// In TS you'd write (pseudocode):
// ```ts
// type RailLetterPlace = { topPx: number; bottomPx: number };
// ```
/**
 * Drawn vertical edges of one rail cell, in the rail content's pixels.
 *
 * @param topPx top edge of the cell in the rail content, hairlines and tabletop strip included.
 * @param bottomPx bottom edge of the cell in the rail content.
 */
internal data class RailLetterPlace(
    /** Top edge of the cell in the rail content. */
    val topPx: Int,
    /** Bottom edge of the cell in the rail content. */
    val bottomPx: Int,
)

/**
 * Returns the rail offset that shows the letters from [firstInView] to [lastInView] by the shortest move.
 *
 * An offset already showing every letter in the range whole changes nothing. Otherwise the result is the closest
 * offset that shows them whole. When the range is taller than the rail itself the upper letters win: the first
 * letter in view comes to the top as far as the rail's end allows.
 *
 * @param firstInView index of the first letter whose heading or names touch the visible part of the names list, or an
 *     index greater than [lastInView] when no letter is in view.
 * @param lastInView index of the last letter whose heading or names touch the visible part of the names list.
 * @param places drawn vertical edges of every rail letter, in rail order.
 * @param railOffsetPx current scroll offset of the rail in pixels.
 * @param railHeightPx height of the rail's visible part in pixels.
 * @return the rail offset to use now.
 */
internal fun railOffsetShowingLetters(
    firstInView: Int,
    lastInView: Int,
    places: List<RailLetterPlace>,
    railOffsetPx: Int,
    railHeightPx: Int,
): Int {
    if (
        railHeightPx <= 0 ||
        places.isEmpty() ||
        firstInView < 0 ||
        lastInView < 0 ||
        firstInView >= places.size ||
        lastInView >= places.size ||
        firstInView > lastInView
    ) {
        return railOffsetPx
    }
    // What:     `maxOf` is TS's `Math.max`, here the greatest bottom edge among all the rail letters.
    // Why:      The rail cannot scroll past the end of its last cell, which is its content height.
    /** Bottom of the last rail cell, which is the rail content's height. */
    val contentHeightPx: Int = places.maxOf { place -> place.bottomPx }
    /** Greatest offset the rail can scroll to, or zero when all its cells fit. */
    val maxOffsetPx: Int = maxOf(0, contentHeightPx - railHeightPx)
    /** Top of the first letter in view. */
    val topOfFirstPx: Int = places[firstInView].topPx
    /** Bottom of the last letter in view. */
    val bottomOfLastPx: Int = places[lastInView].bottomPx
    // What:     `lowestOffsetShowingAll` is the smallest offset whose viewport bottom reaches the last letter's bottom.
    // Why:      Every offset at or above it keeps the last letter's bottom inside the viewport.
    /** Smallest offset that shows the last letter whole. */
    val lowestOffsetShowingAll: Int = bottomOfLastPx - railHeightPx
    /** Largest offset that shows the first letter whole, before clamping to the rail's own range. */
    val highestOffsetShowingAll: Int = topOfFirstPx
    /** Smallest allowed offset that can show the whole range. */
    val low: Int = maxOf(0, lowestOffsetShowingAll)
    /** Largest allowed offset that can show the whole range. */
    val high: Int = minOf(maxOffsetPx, highestOffsetShowingAll)
    if (low <= high) {
        // What:     `coerceIn(low, high)` is TS's `Math.min(high, Math.max(low, value))`.
        // Why:      Keeping an offset already inside the allowed range is the shortest move of all: none.
        return railOffsetPx.coerceIn(low, high)
    }
    // What:     `minOf(maxOffsetPx, maxOf(0, topOfFirstPx))` puts the first visible letter at the top, or as near the
    //           top as the rail's end lets it go.
    // Why:      When even the shortest range cannot fit, the upper letters are the ones kept whole.
    return minOf(maxOffsetPx, maxOf(0, topOfFirstPx))
}

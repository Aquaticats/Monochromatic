//! The rules of the round button that stands for the deck in a short window (D162): when a window is short, where the
//! button and its card are during the motion, and what the button says. Plain numbers and strings, no Android types.
package dev.monochromatic.musicplayer.core

// What:     `import kotlin.math.cos` and its two siblings bring in the cosine, sine and length of a diagonal.
// Why:      The button travels along a quarter of an ellipse, and the growing circle ends at the card's half diagonal.
//
// In TS you'd write (pseudocode):
// ```ts
// const { cos, sin, hypot } = Math;
// ```
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

/**
 * What:     `object DeckButtonValues` is one shared bag of named constants (`const val` inside an `object`).
 * Why:      Every size and duration both apps agree on stands in this one place. The numbers are those measured
 *           from the owner's video for the desktop's and Android's buttons.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const DeckButtonValues = { diameterDp: 56, /* ... */ } as const;
 * ```
 */
object DeckButtonValues {
    // Sizes in density-independent pixels (dp), which TS writers know as CSS pixels.
    /** Width and height of the round button. */
    const val DIAMETER_DP: Int = 56
    /** Room between the button or the card and the window edges. */
    const val MARGIN_DP: Int = 16
    /** Widest the floating card becomes. */
    const val CARD_MAX_WIDTH_DP: Int = 480
    /** Corner radius of the floating card. */
    const val CARD_CORNER_DP: Int = 12
    /** Width of the thin edge. */
    const val EDGE_DP: Int = 1
    /** Height that casts the shadow. */
    const val ELEVATION_DP: Int = 6
    /** Side of the square a letter or mark takes in its quarter (the owner's math: 16 in a circle of 56). */
    const val QUARTER_DP: Int = 16
    /** Room between a quarter's square and the disc's middle lines, which are not drawn. */
    const val QUARTER_GAP_DP: Int = 2
    /** The typography's letter size at normal text, and the next smaller one for a very wide character. */
    const val LETTER_SP: Int = 16
    /** Letter size for a character too wide for the usual one. */
    const val WIDE_LETTER_SP: Int = 14
    /** Largest letter whose capitals still stand inside the quarter's square, in dp. */
    const val LETTER_MAX_DP: Int = 22
    /** Strength of the en dash that stands for an empty name. */
    const val EMPTY_ALPHA: Float = 0.6f
    /** Track rows the list must keep in view beside the full deck. */
    const val ROWS_KEPT: Int = 2
    /** Extra room a short window needs before the deck comes back, so the limit cannot flicker. */
    const val RETURN_SLACK_DP: Int = 8

    // Motion, in milliseconds.
    /** Time along the arc when opening. */
    const val TRAVEL_OPEN_MS: Int = 383
    /** Time along the arc when closing. */
    const val TRAVEL_CLOSE_MS: Int = 333
    /** Wait before the circle grows. */
    const val GROW_OPEN_DELAY_MS: Int = 50
    /** Time the circle takes to grow. */
    const val GROW_OPEN_MS: Int = 283
    /** Time the circle takes to shrink. */
    const val GROW_CLOSE_MS: Int = 183
    /** Wait before the button face fades out. */
    const val FACE_OPEN_DELAY_MS: Int = 83
    /** Time the face takes to fade out. */
    const val FACE_OPEN_MS: Int = 117
    /** Wait before the face fades in. */
    const val FACE_CLOSE_DELAY_MS: Int = 67
    /** Time the face takes to fade in. */
    const val FACE_CLOSE_MS: Int = 167
}

/**
 * What:     `fun isShortWindow(...): Boolean` answers whether the full deck would leave under two track rows.
 * Why:      The answer comes from measured heights. A window that is already short needs some slack more before it
 *           counts as tall again, so one pixel at the limit cannot switch back and forth.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function isShortWindow(a: { listRoomPx: number; rowPx: number; slackPx: number; wasShort: boolean }): boolean
 * ```
 *
 * @param listRoomPx height the list would keep with the full deck under it.
 * @param rowPx height of the usual track row at the current text size.
 * @param slackPx extra room needed to leave the short state.
 * @param wasShort the previous answer.
 * @returns true when the deck becomes the button.
 */
fun isShortWindow(listRoomPx: Int, rowPx: Int, slackPx: Int, wasShort: Boolean): Boolean {
    /** Height of the rows that must stay in view. */
    val needed: Int = DeckButtonValues.ROWS_KEPT * rowPx
    // `if (..) a else b` is an expression in Kotlin, like TS's `c ? a : b`.
    return listRoomPx < if (wasShort) needed + slackPx else needed
}

/**
 * What:     `data class DeckPoint(val x: Float, val y: Float)` is a plain record of two numbers.
 *           `Float` is the 32-bit sibling of `Double`; Compose draws in `Float`.
 * Why:      Centres travel through the arc function as one value.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckPoint = { x: number; y: number };
 * ```
 */
data class DeckPoint(val x: Float, val y: Float)

/**
 * The centre after the share [travelled] of the way from the button to the card: a quarter ellipse that moves
 * sideways first (`x = fx + (tx - fx) sin a`, `y = ty + (fy - ty) cos a`).
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function arcCentre(from: DeckPoint, to: DeckPoint, travelled: number): DeckPoint
 * ```
 *
 * @param from centre of the button.
 * @param to centre of the card.
 * @param travelled eased share of the way, 0 at the button and 1 at the card.
 * @returns the centre at that share.
 */
fun arcCentre(from: DeckPoint, to: DeckPoint, travelled: Float): DeckPoint {
    /** Angle from 0 to a quarter turn; `.toFloat()` narrows the 64-bit result back to 32 bits. */
    val angle: Float = travelled * (PI / 2).toFloat()
    return DeckPoint(
        x = from.x + (to.x - from.x) * sin(angle),
        y = to.y + (from.y - to.y) * cos(angle),
    )
}

/**
 * Returns where a side of the travelling card starts so that the card stays between two edges.
 *
 * The card's middle follows the arc from the button, which stands near a corner, so for most of the way half of the
 * card would otherwise lie past the window's edge; the desktop app keeps its card inside its window too.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const keptInside = (start, size, from, to) => Math.min(Math.max(start, from), Math.max(from, to - size));
 * ```
 *
 * @param start where the arc would put the near side
 * @param size length of the card along the same axis
 * @param from near edge the card stays behind
 * @param to far edge the card stays before; a card longer than the room starts at [from]
 * @return where the near side stands
 */
fun keptInside(start: Float, size: Float, from: Float, to: Float): Float = start.coerceIn(from, maxOf(from, to - size))

/**
 * Radius of the circle that shows the card: the button's own at [grown] 0, the card's half diagonal at 1.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function revealRadius(buttonRadius: number, cardWidth: number, cardHeight: number, grown: number): number
 * ```
 */
fun revealRadius(buttonRadius: Float, cardWidth: Float, cardHeight: Float, grown: Float): Float {
    /** Radius at which the circle uncovers the whole card. */
    val halfDiagonal: Float = hypot(cardWidth, cardHeight) / 2
    return buttonRadius + (halfDiagonal - buttonRadius) * grown
}

/**
 * What:     `enum class DeckStatus` is a closed set of named values, like a TS string-literal union.
 * Why:      The lower left quarter shows one status, and the screen reader says it in words.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckStatus = 'playing' | 'paused' | 'nothingChosen' | 'noTracks' | 'noOutput' | 'cannotPlay';
 * ```
 */
enum class DeckStatus(val spoken: String) {
    /** Sound is playing. */
    PLAYING("Playing"),
    /** A chosen track waits. */
    PAUSED("Paused"),
    /** No track is chosen. */
    NOTHING_CHOSEN("Nothing chosen"),
    /** The library has no tracks. */
    NO_TRACKS("No tracks"),
    /** No device can sound. */
    NO_SOUND_OUTPUT("No sound output"),
    /** The last track failed to open. */
    CANNOT_BE_PLAYED("Cannot be played"),
}

/**
 * Picks the one status to show; the earlier a case stands here, the more it says.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deckStatus(a: { hasTracks: boolean; outputMissing: boolean; failed: boolean; chosen: boolean;
 *     playing: boolean }): DeckStatus
 * ```
 */
fun deckStatus(
    hasTracks: Boolean,
    outputMissing: Boolean,
    failed: Boolean,
    chosen: Boolean,
    playing: Boolean,
): DeckStatus = when {
    // What:     `when { cond -> value }` is a chain of `if / else if` that yields a value.
    !hasTracks -> DeckStatus.NO_TRACKS
    outputMissing -> DeckStatus.NO_SOUND_OUTPUT
    failed && !playing -> DeckStatus.CANNOT_BE_PLAYED
    !chosen -> DeckStatus.NOTHING_CHOSEN
    playing -> DeckStatus.PLAYING
    else -> DeckStatus.PAUSED
}

/**
 * What the button says to a screen reader: what plays, whether it plays, the mode, and what a press does.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deckButtonDescription(title: string, status: DeckStatus, mode: string): string
 * ```
 */
fun deckButtonDescription(title: String, status: DeckStatus, mode: String): String {
    // What:     `ifEmpty { .. }` replaces an empty string with the block's value.
    /** What plays, as words. */
    val what: String = title.ifEmpty { "No track" }
    // What:     `"$name"` inside a string is Kotlin's `${name}`.
    return "$what. ${status.spoken}. Mode: $mode. Opens the playback controls."
}

/**
 * Picks the size of one letter of the button. It grows with the system's text size as far as it fits its quarter;
 * the button does not grow. A character wider than the quarter at the usual size starts from the next smaller one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function deckLetterSizeSp(a: { widthPerSize: number; dpPerSp: (sp: number) => number }): { sp: number; dp: number }
 * ```
 *
 * @param widthPerSize width of the character divided by the font size it was measured at.
 * @param scaledDp turns a typography size into the dp the system's text size makes of it.
 * @returns font size in dp.
 */
fun deckLetterSizeDp(widthPerSize: Float, scaledDp: (Int) -> Float): Float {
    /** True when the usual size overflows the quarter. */
    val wide: Boolean = widthPerSize * DeckButtonValues.LETTER_SP > DeckButtonValues.QUARTER_DP
    /** Letter size in sp before fitting. */
    val nominal: Int = if (wide) DeckButtonValues.WIDE_LETTER_SP else DeckButtonValues.LETTER_SP
    // What:     `minOf` is TS's `Math.min`.
    return minOf(
        scaledDp(nominal),
        DeckButtonValues.QUARTER_DP / widthPerSize,
        DeckButtonValues.LETTER_MAX_DP.toFloat(),
    )
}

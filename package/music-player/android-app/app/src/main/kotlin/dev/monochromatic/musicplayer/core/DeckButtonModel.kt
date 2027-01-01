//! The rules of the round button that stands for the deck in a short window (D162): when a window is short, where the
//! button and its deck are during the motion, and which status mark it shows. Plain numbers and enums, no Android
//! types.
package dev.monochromatic.musicplayer.core

// What:     `import kotlin.math.cos` and its two siblings bring in the cosine, sine and length of a diagonal.
// Why:      The button travels along a quarter of an ellipse, and the growing circle ends at the deck's half diagonal.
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
    /** Room between the button and the edges of the area it stands in. */
    const val MARGIN_DP: Int = 16
    /** Room between a quarter's square and the disc's middle lines, which are not drawn. */
    const val QUARTER_GAP_DP: Int = 2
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
 * The centre after the share [travelled] of the way from the button to the deck: a quarter ellipse that moves
 * sideways first (`x = fx + (tx - fx) sin a`, `y = ty + (fy - ty) cos a`).
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function arcCentre(from: DeckPoint, to: DeckPoint, travelled: number): DeckPoint
 * ```
 *
 * @param from centre of the button.
 * @param to centre of the deck.
 * @param travelled eased share of the way, 0 at the button and 1 at the deck.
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
 * Radius of the circle that shows the deck: the button's own at [grown] 0, the deck's half diagonal at 1.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function revealRadius(buttonRadius: number, deckWidth: number, deckHeight: number, grown: number): number
 * ```
 */
fun revealRadius(buttonRadius: Float, deckWidth: Float, deckHeight: Float, grown: Float): Float {
    /** Radius at which the circle uncovers the whole deck. */
    val halfDiagonal: Float = hypot(deckWidth, deckHeight) / 2
    return buttonRadius + (halfDiagonal - buttonRadius) * grown
}

/**
 * What:     `enum class DeckStatus` is a closed set of named values, like a TS string-literal union.
 * Why:      The lower left quarter shows one status, and the host maps it to the shared status mark.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type DeckStatus = 'playing' | 'paused' | 'nothingChosen' | 'noTracks' | 'noOutput' | 'cannotPlay';
 * ```
 */
enum class DeckStatus {
    /** Sound is playing. */
    PLAYING,
    /** A chosen track waits. */
    PAUSED,
    /** No track is chosen. */
    NOTHING_CHOSEN,
    /** The library has no tracks. */
    NO_TRACKS,
    /** No device can sound. */
    NO_SOUND_OUTPUT,
    /** The last track failed to open. */
    CANNOT_BE_PLAYED,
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

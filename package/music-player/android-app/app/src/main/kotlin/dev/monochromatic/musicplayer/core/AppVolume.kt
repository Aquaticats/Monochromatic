// Pure rules of the app-volume slider in Settings: its words, its whole percentages and the near-left zero end.

// What:     `package dev.monochromatic.musicplayer.core` places these rules beside the other platform-independent
//           helpers so the JVM tests reach them without a device.
// Why:      the row, the host and the preferences share one set of words and one percent mapping.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import kotlin.math.roundToInt` rounds the whole-percentage value from the slider position.
// Why:      every target is a whole percent as D194 asks.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Math.round(value)
// ```
import kotlin.math.roundToInt

// What:     `const val FULL_APP_VOLUME_PERCENT: Int = 100` is the right end of the slider.
// Why:      the shared Rust constant names the same value; this one is the default kept percentage and the clamp.
//
// In TS you'd write (pseudocode):
// ```ts
// const FULL_APP_VOLUME_PERCENT = 100;
// ```
/** Percentage at the right end of the app-volume slider and the default when nothing was saved. */
const val FULL_APP_VOLUME_PERCENT: Int = 100

// What:     `const val APP_VOLUME_TITLE: String = "Volume"` is the row title and the slider's spoken name.
// Why:      the row label and TalkBack use the same words (D194).
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_TITLE = "Volume";
// ```
/** Title of the app-volume row and the spoken name of its slider. */
const val APP_VOLUME_TITLE: String = "Volume"

// What:     `private const val APP_VOLUME_SILENT_SUFFIX: String = ", silent"` follows the zero percentage.
// Why:      D194's row says "0%, silent" at the left end so silence is visible as well as heard.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_SILENT_SUFFIX = ", silent";
// ```
/** Words added after the zero percentage so silence is shown in text. */
private const val APP_VOLUME_SILENT_SUFFIX: String = ", silent"

// What:     `const val APP_VOLUME_ZERO_ZONE_DP: Float = 20f` is a quarter of a 48 dp touch target and 8 dp more.
// Why:
//     the left end counts as 0% for that width,
//     and from there to the right end the percentages are even (D194).
//     Compose counts a touch as a drag only after 8 dp and leaves them out of the way,
//     so the handle stays that much behind the finger:
//     without them a finger lifted a quarter target before the end left 1%.
//
// In TS you would write (pseudocode):
// ```ts
// const APP_VOLUME_ZERO_ZONE_DP = 20;
// ```
/** Width in dp of the left-end zero zone: a quarter of the 48 dp touch target, and the way a drag starts late. */
internal const val APP_VOLUME_ZERO_ZONE_DP: Float = 20f

// What:     `fun appVolumePercentText(percent: Int): String` words one whole percentage for the row and screen reader.
// Why:      the text is "100%" and "40%", with "0%, silent" at the left end (D194).
//
// In TS you'd write (pseudocode):
// ```ts
// const appVolumePercentText = (percent: number): string =>
//   percent <= 0 ? "0%, silent" : `${percent}%`;
// ```
/** Returns the row's percentage text, with ", silent" at zero. */
fun appVolumePercentText(percent: Int): String {
    if (percent <= 0) {
        return "0%$APP_VOLUME_SILENT_SUFFIX"
    }
    return "$percent%"
}

// What:     `fun appVolumePercentForSlider(rawPercent: Float, trackWidthDp: Float): Int` maps a raw slider
//           position percentage to a whole percent, with the first 20 dp counting as 0%.
// Why:
//     every percentage is then reachable and the last piece before the touch target counts as the left end.
//
// In TS you would write (pseudocode):
// ```ts
// const appVolumePercentForSlider = (rawPercent: number, trackWidthDp: number): number => {
//   const clamped = Math.min(100, Math.max(0, rawPercent));
//   if (trackWidthDp <= 0) return Math.round(clamped);
//   const x = clamped / 100 * trackWidthDp;
//   if (x <= 20) return 0;
//   return Math.round((x - 20) / (trackWidthDp - 20) * 100);
// };
// ```
/** Maps [rawPercent] on a track [trackWidthDp] wide to a whole percentage, with the first 20 dp at zero. */
fun appVolumePercentForSlider(rawPercent: Float, trackWidthDp: Float): Int {
    // What:     clamp to the slider range; `coerceIn` is Kotlin inclusive clamp.
    // Why:      a pointer at an edge or a bad input never yields a percentage outside the slider.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // const clamped = Math.min(100, Math.max(0, rawPercent));
    // ```
    /** Slider position inside its range. */
    val clamped: Float = rawPercent.coerceIn(0f, FULL_APP_VOLUME_PERCENT.toFloat())
    if (trackWidthDp <= 0f) {
        return clamped.roundToInt().coerceIn(0, FULL_APP_VOLUME_PERCENT)
    }
    // What:     distance of this slider position from the left edge in dp.
    // Why:      the first 20 dp of the touch target is the zero end.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // const x = clamped / 100 * trackWidthDp;
    // ```
    /** Distance of the position from the left end. */
    val xDp: Float = clamped / FULL_APP_VOLUME_PERCENT.toFloat() * trackWidthDp
    if (xDp <= APP_VOLUME_ZERO_ZONE_DP) {
        return 0
    }
    // What:     width left after the zero zone.
    // Why:      percentages are even from 20 dp to the right end.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // const usable = trackWidthDp - 20;
    // ```
    /** Width on which the percentages above 0 lie. */
    val usableDp: Float = trackWidthDp - APP_VOLUME_ZERO_ZONE_DP
    if (usableDp <= 0f) {
        return 0
    }
    // What:     round the even fraction to the nearest whole percent and return it.
    // Why:      the row shows whole percentages and the engine takes a whole percentage.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // return Math.round((x - 20) / usable * 100);
    // ```
    return (((xDp - APP_VOLUME_ZERO_ZONE_DP) / usableDp) * FULL_APP_VOLUME_PERCENT.toFloat())
        .roundToInt().coerceIn(0, FULL_APP_VOLUME_PERCENT)
}

// What:     `fun appVolumeSliderPositionForPercent(percent: Int, trackWidthDp: Float): Float` places the slider
//           state for a whole percent so its thumb stands at that value on the mapped track.
// Why:
//     the thumb stays where a finger leaves it and a saved value shows at its even position.
//
// In TS you would write (pseudocode):
// ```ts
// const appVolumeSliderPositionForPercent = (percent: number, width: number): number => {
//   if (width <= 0) return percent;
//   if (percent <= 0) return 0;
//   return (20 + percent / 100 * (width - 20)) / width * 100;
// };
// ```
/** Returns the 0..100 slider state position for a whole [percent] on a track [trackWidthDp] wide. */
internal fun appVolumeSliderPositionForPercent(percent: Int, trackWidthDp: Float): Float {
    /** Percentage inside its range. */
    val clamped: Int = percent.coerceIn(0, FULL_APP_VOLUME_PERCENT)
    if (trackWidthDp <= 0f) {
        return clamped.toFloat()
    }
    if (clamped == 0) {
        return 0f
    }
    /** Width on which the percentages above 0 lie. */
    val usableDp: Float = trackWidthDp - APP_VOLUME_ZERO_ZONE_DP
    if (usableDp <= 0f) {
        return 0f
    }
    /** Distance of the thumb from the left end. */
    val xDp: Float = APP_VOLUME_ZERO_ZONE_DP +
        clamped / FULL_APP_VOLUME_PERCENT.toFloat() * usableDp
    return (xDp / trackWidthDp * FULL_APP_VOLUME_PERCENT.toFloat()).coerceIn(0f, FULL_APP_VOLUME_PERCENT.toFloat())
}

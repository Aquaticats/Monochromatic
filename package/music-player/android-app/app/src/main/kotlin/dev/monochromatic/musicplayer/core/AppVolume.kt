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

// What:     `const val APP_VOLUME_FINGER_ZONE_DP: Float = 12f` is the first quarter of a 48 dp touch target.
// Why:
//     a finger that lets go this near the left end means 0% (D194).
//     The row adds the way a drag starts late on the device, because the handle stays that much behind the finger.
//
// In TS you would write (pseudocode):
// ```ts
// const APP_VOLUME_FINGER_ZONE_DP = 12;
// ```
/** Width in dp before the left end in which a finger that lets go means 0%, a quarter of the 48 dp touch target. */
internal const val APP_VOLUME_FINGER_ZONE_DP: Float = 12f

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

// What:     `fun appVolumePercentForSlider(...): Int` maps a raw slider
//           position percentage to a whole percent, with the first `zeroZoneDp` counting as 0%.
// Why:
//     every percentage is then reachable and the last piece before the touch target counts as the left end.
//
// In TS you would write (pseudocode):
// ```ts
// const appVolumePercentForSlider = (rawPercent: number, trackWidthDp: number, zeroZone: number): number => {
//   const clamped = Math.min(100, Math.max(0, rawPercent));
//   if (trackWidthDp <= 0) return Math.round(clamped);
//   const x = clamped / 100 * trackWidthDp;
//   if (x <= zeroZone) return 0;
//   return Math.round((x - zeroZone) / (trackWidthDp - zeroZone) * 100);
// };
// ```
/** Maps [rawPercent] on a track [trackWidthDp] wide to a whole percentage, with the first [zeroZoneDp] at zero. */
fun appVolumePercentForSlider(rawPercent: Float, trackWidthDp: Float, zeroZoneDp: Float): Int {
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
    // Why:      the first `zeroZoneDp` of the touch target is the zero end.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // const x = clamped / 100 * trackWidthDp;
    // ```
    /** Distance of the position from the left end. */
    val xDp: Float = clamped / FULL_APP_VOLUME_PERCENT.toFloat() * trackWidthDp
    if (xDp <= zeroZoneDp) {
        return 0
    }
    // What:     width left after the zero zone.
    // Why:      percentages are even from the end of the zero zone to the right end.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // const usable = trackWidthDp - zeroZone;
    // ```
    /** Width on which the percentages above 0 lie. */
    val usableDp: Float = trackWidthDp - zeroZoneDp
    if (usableDp <= 0f) {
        return 0
    }
    // What:     round the even fraction to the nearest whole percent and return it.
    // Why:      the row shows whole percentages and the engine takes a whole percentage.
    //
    // In TS you would write (pseudocode):
    // ```ts
    // return Math.round((x - zeroZone) / usable * 100);
    // ```
    return (((xDp - zeroZoneDp) / usableDp) * FULL_APP_VOLUME_PERCENT.toFloat())
        .roundToInt().coerceIn(0, FULL_APP_VOLUME_PERCENT)
}

// What:     `fun appVolumeSliderPositionForPercent(...): Float` places the slider
//           state for a whole percent so its thumb stands at that value on the mapped track.
// Why:
//     the thumb stays where a finger leaves it and a saved value shows at its even position.
//
// In TS you would write (pseudocode):
// ```ts
// const appVolumeSliderPositionForPercent = (percent: number, width: number, zeroZone: number): number => {
//   if (width <= 0) return percent;
//   if (percent <= 0) return 0;
//   return (zeroZone + percent / 100 * (width - zeroZone)) / width * 100;
// };
// ```
/** Returns the 0..100 slider position for a whole [percent] on a track [trackWidthDp] wide, past [zeroZoneDp]. */
internal fun appVolumeSliderPositionForPercent(percent: Int, trackWidthDp: Float, zeroZoneDp: Float): Float {
    /** Percentage inside its range. */
    val clamped: Int = percent.coerceIn(0, FULL_APP_VOLUME_PERCENT)
    if (trackWidthDp <= 0f) {
        return clamped.toFloat()
    }
    if (clamped == 0) {
        return 0f
    }
    /** Width on which the percentages above 0 lie. */
    val usableDp: Float = trackWidthDp - zeroZoneDp
    if (usableDp <= 0f) {
        return 0f
    }
    /** Distance of the thumb from the left end. */
    val xDp: Float = zeroZoneDp +
        clamped / FULL_APP_VOLUME_PERCENT.toFloat() * usableDp
    return (xDp / trackWidthDp * FULL_APP_VOLUME_PERCENT.toFloat()).coerceIn(0f, FULL_APP_VOLUME_PERCENT.toFloat())
}

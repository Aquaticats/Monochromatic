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

// What:     `const val APP_VOLUME_FINGER_ZONE_DP: Float = 12f` is a quarter of a 48 dp touch target.
// Why:
//     a finger that lets go this near an end means that end, 0% or 100% (D194).
//     The row adds the way a drag starts late on the device, because the handle stays that much behind the finger.
//
// In TS you would write (pseudocode):
// ```ts
// const APP_VOLUME_FINGER_ZONE_DP = 12;
// ```
/** Width in dp before an end in which a finger that lets go means that end, a quarter of the 48 dp touch target. */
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

// What:     `fun appVolumePercentForSlider(...): Int` maps a raw slider position percentage to a whole percent.
// Why:
//     the first `endZoneDp` count as 0% and the last `endZoneDp` as 100%, and between them the percentages are even,
//     so both ends are easy to reach and every percentage can be reached.
//
// In TS you would write (pseudocode):
// ```ts
// const appVolumePercentForSlider = (rawPercent: number, width: number, endZone: number): number => {
//   const clamped = Math.min(100, Math.max(0, rawPercent));
//   if (width <= 0) return Math.round(clamped);
//   const x = clamped / 100 * width;
//   if (x <= endZone) return 0;
//   if (x >= width - endZone) return 100;
//   return Math.round((x - endZone) / (width - 2 * endZone) * 100);
// };
// ```
/** Maps [rawPercent] on a track [trackWidthDp] wide to a whole percentage, with [endZoneDp] at each end for the end. */
fun appVolumePercentForSlider(rawPercent: Float, trackWidthDp: Float, endZoneDp: Float): Int {
    /** Slider position inside its range. */
    val clamped: Float = rawPercent.coerceIn(0f, FULL_APP_VOLUME_PERCENT.toFloat())
    if (trackWidthDp <= 0f) {
        return clamped.roundToInt()
    }
    /** Distance of the position from the left end. */
    val xDp: Float = clamped / FULL_APP_VOLUME_PERCENT * trackWidthDp
    if (xDp <= endZoneDp) {
        return 0
    }
    if (xDp >= trackWidthDp - endZoneDp) {
        return FULL_APP_VOLUME_PERCENT
    }
    return ((xDp - endZoneDp) / (trackWidthDp - 2f * endZoneDp) * FULL_APP_VOLUME_PERCENT).roundToInt()
}

// What:     `fun appVolumeSliderPositionForPercent(...): Float` places the slider for a whole percent.
// Why:
//     the handle stays where a finger leaves it, a saved value shows at its even position,
//     and 0% and 100% stand at the very ends.
//
// In TS you would write (pseudocode):
// ```ts
// const appVolumeSliderPositionForPercent = (percent: number, width: number, endZone: number): number => {
//   if (width <= 2 * endZone || percent <= 0 || percent >= 100) return percent;
//   return (endZone + percent / 100 * (width - 2 * endZone)) / width * 100;
// };
// ```
/** Returns the 0..100 slider position for a whole [percent] on a track [trackWidthDp] wide with [endZoneDp] at each end. */
internal fun appVolumeSliderPositionForPercent(percent: Int, trackWidthDp: Float, endZoneDp: Float): Float {
    /** Percentage inside its range. */
    val clamped: Int = percent.coerceIn(0, FULL_APP_VOLUME_PERCENT)
    /** Width on which the percentages between the ends lie. */
    val evenDp: Float = trackWidthDp - 2f * endZoneDp
    if (evenDp <= 0f || clamped == 0 || clamped == FULL_APP_VOLUME_PERCENT) {
        return clamped.toFloat()
    }
    /** Distance of the handle from the left end. */
    val xDp: Float = endZoneDp + clamped.toFloat() / FULL_APP_VOLUME_PERCENT * evenDp
    return xDp / trackWidthDp * FULL_APP_VOLUME_PERCENT
}

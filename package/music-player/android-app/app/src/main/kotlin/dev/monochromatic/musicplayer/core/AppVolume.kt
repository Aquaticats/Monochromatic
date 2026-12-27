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

// What:     `import kotlin.math.min` supplies the smaller of two numbers for the zero-zone cap.
// Why:      the zone is a finger's width, capped so the low end stays usable.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Math.min(a, b)
// ```
import kotlin.math.min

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

// What:     `private const val APP_VOLUME_ZERO_FINGER_WIDTH_DP: Float = 48f` is one finger's width in dp.
// Why:      the up-to-48dp floor is the project's finger-width touch size, so dragging a finger's width before the
//           left end counts as the left end.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_ZERO_FINGER_WIDTH_DP = 48;
// ```
/** Finger width in dp of the near-left zero zone before the slider track. */
private const val APP_VOLUME_ZERO_FINGER_WIDTH_DP: Float = 48f

// What:     `private const val APP_VOLUME_ZERO_ZONE_MAX_FRACTION: Float = 0.08f` caps the zero zone's share of the
//           track.
// Why:      keeps the low percentages settable on the narrow list pane, where 48dp would cover half the track.
//
// In TS you'd write (pseudocode):
// ```ts
// const APP_VOLUME_ZERO_ZONE_MAX_FRACTION = 0.08;
// ```
/** Largest share of the track the near-left zero zone may cover, so low percentages stay settable. */
private const val APP_VOLUME_ZERO_ZONE_MAX_FRACTION: Float = 0.08f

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
//           percentage to a whole percent, treating the near-left finger width as zero.
// Why:      whole percentages keep the value simple, and the zero zone lets the left end count as 0% instead of
//           1% or 2% without taking away the fine low percentages of D194.
//
// In TS you'd write (pseudocode):
// ```ts
// const appVolumePercentForSlider = (rawPercent: number, trackWidthDp: number): number => {
//   const clamped = Math.min(100, Math.max(0, rawPercent));
//   if (trackWidthDp > 0) {
//     const zeroZoneDp = Math.min(48, trackWidthDp * 0.08);
//     if (clamped / 100 * trackWidthDp <= zeroZoneDp) return 0;
//   }
//   return Math.round(clamped);
// };
// ```
/** Maps [rawPercent] on a track [trackWidthDp] wide to a whole percentage, with the near-left zone at zero. */
fun appVolumePercentForSlider(rawPercent: Float, trackWidthDp: Float): Int {
    // What:     clamp to the slider's 0..100 range; `coerceIn` is Kotlin's inclusive clamp.
    // Why:      a pointer at an edge or a bad input never yields a percentage outside the slider.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const clamped = Math.min(100, Math.max(0, rawPercent));
    // ```
    val clamped: Float = rawPercent.coerceIn(0f, FULL_APP_VOLUME_PERCENT.toFloat())
    if (trackWidthDp > 0f) {
        // What:     the shorter of a finger's width and the capped share of this track.
        // Why:      a narrow pane keeps enough of the low end usable to set a percentage.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const zeroZoneDp = Math.min(48, trackWidthDp * 0.08);
        // ```
        val zeroZoneDp: Float = min(APP_VOLUME_ZERO_FINGER_WIDTH_DP, trackWidthDp * APP_VOLUME_ZERO_ZONE_MAX_FRACTION)
        // What:     distance in dp of this raw percentage from the left end; `<` or `<=` both put the zone in zero.
        // Why:      the last piece of the way counts as the left end as D194 asks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const positionDp = clamped / 100 * trackWidthDp;
        // ```
        val positionDp: Float = clamped / FULL_APP_VOLUME_PERCENT.toFloat() * trackWidthDp
        if (positionDp <= zeroZoneDp) {
            return 0
        }
    }
    // What:     round to the nearest whole percentage and return it.
    // Why:      the row shows whole percentages and the engine receives an integer percentage.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return Math.round(clamped);
    // ```
    return clamped.roundToInt().coerceIn(0, FULL_APP_VOLUME_PERCENT)
}

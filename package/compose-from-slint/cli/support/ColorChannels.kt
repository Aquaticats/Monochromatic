package screensonce.runtime

// What: `import androidx.compose.ui.graphics.Color` is Compose's 32-bit ARGB color.
// Why: Slint's color channel reads ask a color for its four bytes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Color } from '@compose/ui/graphics';
// ```
import androidx.compose.ui.graphics.Color

// What: `import kotlin.math.roundToInt` rounds a float to its nearest whole number.
// Why: Compose stores channels from 0 to 1 while Slint exposes them as bytes from 0 to 255.
//
// In TS you'd write (pseudocode):
// ```ts
// Math.round
// ```
import kotlin.math.roundToInt

// What: `data class ColorChannelValues` holds a color's red, green, blue and alpha bytes.
// Why: Slint's `.red`, `.green`, `.blue` and `.alpha` reads return each channel as an integer from 0 to 255.
//
// In TS you'd write (pseudocode):
// ```ts
// type ColorChannelValues = { red: number; green: number; blue: number; alpha: number };
// ```
data class ColorChannelValues(
    // Red channel, from 0 to 255.
    val red: Int,
    // Green channel, from 0 to 255.
    val green: Int,
    // Blue channel, from 0 to 255.
    val blue: Int,
    // Alpha channel, from 0 to 255.
    val alpha: Int,
)

// What: `fun colorChannels(color: Color): ColorChannelValues` reads a Compose color's four bytes.
// Why: Slint's `ColorRgbaStruct` and its field reads become one small support helper.
//
// In TS you'd write (pseudocode):
// ```ts
// function colorChannels(color: Color): ColorChannelValues { return { red: Math.round(color.red * 255), ... }; }
// ```
fun colorChannels(color: Color): ColorChannelValues = ColorChannelValues(
    // Each Compose channel is a fraction from 0 to 1; Slint reports the matching byte.
    red = (color.red * 255f).roundToInt(),
    // The green channel in the same 0 to 255 range.
    green = (color.green * 255f).roundToInt(),
    // The blue channel in the same 0 to 255 range.
    blue = (color.blue * 255f).roundToInt(),
    // The alpha channel in the same 0 to 255 range.
    alpha = (color.alpha * 255f).roundToInt(),
)

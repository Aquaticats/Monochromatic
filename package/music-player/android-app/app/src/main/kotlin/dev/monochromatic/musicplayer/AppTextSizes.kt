// The four text sizes the Text size page edits, carried to the Android screens that draw those four texts. The values
// default to the sizes the app drew before the setting existed, so an untouched install looks the same.

// What:     `package dev.monochromatic.musicplayer` places this state beside the theme and screens that read it.
// Why:      The values are Compose state and the font helper builds a Compose font family, so they belong in the app.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.runtime.Composable` marks the style helper that remembers a font family.
// Why:      Every caller reads a Compose theme and the chosen size, so the scaling helper composes.
//
// In TS you'd write (pseudocode):
// ```ts
// // a React hook
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.compositionLocalOf` makes a value the whole player can read.
// Why:      The Settings page changes the sizes while the player is open, so every screen follows the new value.
//
// In TS you'd write (pseudocode):
// ```ts
// const LocalAppTextSizes = createContext(TextSizes.Default);
// ```
import androidx.compose.runtime.compositionLocalOf

// What:     `import androidx.compose.runtime.remember` keeps one Roboto Flex family per requested size.
// Why:      Scaling a text style builds a family whose optical size follows the new text size.
//
// In TS you'd write (pseudocode):
// ```ts
// const family = useMemo(() => robotoFlexFamily(size.sp), [size]);
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.platform.LocalDensity` reads the device density and text scale of this window.
// Why:      the scaled Roboto Flex family resolves its optical size axis with the density that draws the text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from 'compose/ui/platform';
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.text.TextStyle` is the style type the scaling helper returns.
// Why:      The four text sites start from a Material role and copy it with the chosen size.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from 'compose/ui/text';
// ```
import androidx.compose.ui.text.TextStyle

// What:     `import androidx.compose.ui.unit.sp` builds the chosen text size in sp.
// Why:      D215 keeps both apps' sizes in sp so the system text size still scales them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { sp } from 'compose/ui/unit';
// ```
import androidx.compose.ui.unit.sp

// What:     `import dev.monochromatic.musicplayer.core.TextSizes` is the immutable four-size value.
// Why:      The composition local starts at the app's defaults before the host provides the stored sizes.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextSizes } from './core/TextSizeSetting';
// ```
import dev.monochromatic.musicplayer.core.TextSizes

/** The four text sizes in force for the screens below the player host. */
internal val LocalAppTextSizes = compositionLocalOf { TextSizes.Default }

// What:     `scaledTextStyle(base, sizeSp)` returns [base] drawn at [sizeSp] sp with Roboto Flex at that optical size.
// Why:      A text size setting changes both the drawn size and the optical size axis, while the default returns the
//           unchanged Material role so every screen at the defaults draws exactly as before.
//
// In TS you'd write (pseudocode):
// ```ts
// function scaledTextStyle(base: TextStyle, sizeSp: number): TextStyle {
//   if (base.fontSize.value === sizeSp) return base;
//   const ratio = sizeSp / base.fontSize.value;
//   const density = useDensity();
//   return { ...base, fontSize: sizeSp.sp, lineHeight: base.lineHeight.value * ratio + 'sp',
//     fontFamily: robotoFlexFamily(sizeSp.sp, density) };
// }
// ```
/** Returns [base] at [sizeSp] sp with its line height scaled and Roboto Flex's optical size at the new size. */
@Composable
internal fun scaledTextStyle(base: TextStyle, sizeSp: Int): TextStyle {
    /** Base size in sp at 100 percent. */
    val baseSp: Float = base.fontSize.value
    if (baseSp == sizeSp.toFloat() && base.fontSize.isSp) {
        return base
    }
    /** Line height scaled in proportion to the new size, or unspecified when the role has none. */
    val lineHeight = if (base.lineHeight.isSp && base.lineHeight.value > 0f && baseSp > 0f) {
        (base.lineHeight.value * sizeSp.toFloat() / baseSp).sp
    } else {
        base.lineHeight
    }
    /** Device density and text scale of the window drawing this style. */
    val density = LocalDensity.current
    /** Roboto Flex family at the new size's optical size. */
    val family = remember(sizeSp, density) { robotoFlexFamily(fontSize = sizeSp.sp, density = density) }
    return base.copy(fontSize = sizeSp.sp, lineHeight = lineHeight, fontFamily = family)
}

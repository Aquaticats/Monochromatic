// One place for the text style of any text that can turn bold and back without moving its letters.
// The song list, Search, the folder names, the Settings rows, the folder rail and the template help all ask here,
// so the font change that turns bold by its grade edits this file alone instead of every place that emphasises text.

// What:     `package dev.monochromatic.musicplayer` places this style beside the list composables that use it.
// Why:      The style is a Compose theme lookup, so it belongs with the player's other Material theme helpers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.material3.MaterialTheme` reads the app's Material typography roles.
// Why:      List names keep the body large role, and only the emphasised grade changes with selection or playback.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme } from "material3";
// ```
import androidx.compose.material3.MaterialTheme

// What:     `import androidx.compose.runtime.Composable` marks a function that reads the current theme.
// Why:      The style must follow a theme change, so it is read during composition rather than stored as a constant.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useTheme } from "compose/runtime";
// ```
import androidx.compose.runtime.Composable

// What:     `import androidx.compose.runtime.remember` keeps one font family while the theme and size stay the same.
// Why:      Every row asks for this style, and building a family per row would allocate it on each frame.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useMemo } from "react";
// ```
import androidx.compose.runtime.remember

// What:     `import androidx.compose.ui.platform.LocalDensity` reads the device density and text scale of this window.
// Why:      the Roboto Flex family resolves its optical size axis with the density that draws the text.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LocalDensity } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.LocalDensity

// What:     `import androidx.compose.ui.text.TextStyle` is the type that carries a text style's weight and font.
// Why:      Every list title passes this one style to Text, so changing it changes how all of them draw.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from "compose/ui/text";
// ```
import androidx.compose.ui.text.TextStyle

// What:     `import androidx.compose.ui.text.font.FontWeight` names the standard weights a title asks for.
// Why:      An emphasised name keeps weight 400, and the plain role's other weights stay as the theme sets them.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontWeight } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.FontWeight

// What:     `EMPHASIS_GRADE` is the grade emphasised text uses, 150, the highest Roboto Flex has.
// Why:      At weight 400 grade 150 reads as bold and changes no glyph's width (D218).
//
// In TS you'd write (pseudocode):
// ```ts
// const EMPHASIS_GRADE = 150;
// ```
/** Grade that reads as bold without changing any letter's width, from D218. */
private const val EMPHASIS_GRADE: Int = 150

// What:     `emphasisedTextStyle(base)` returns [base] drawn at weight 400 with Roboto Flex's grade 150.
// Why:      Every place where text turns bold and back uses this one style, so the emphasised text keeps weight 400
//           and its letters keep their width (D218).
//
// In TS you'd write (pseudocode):
// ```ts
// function emphasisedTextStyle(base: TextStyle): TextStyle {
//   const density = useDensity();
//   const family = useMemo(() => robotoFlexFamily(base.fontSize, density, 150), [base.fontSize, density]);
//   return { ...base, fontWeight: 400, fontFamily: family };
// }
// ```
/**
 * Returns [base] drawn in Roboto Flex at weight 400 and graded 150.
 *
 * @param base style whose text size sets the optical size and whose other properties stay
 */
@Composable
internal fun emphasisedTextStyle(base: TextStyle): TextStyle {
    /** Device density and text scale of the window drawing this style. */
    val density = LocalDensity.current
    /** Roboto Flex family of this text size, graded 150 for emphasised text. */
    val family = remember(base.fontSize, density) {
        robotoFlexFamily(fontSize = base.fontSize, density = density, grade = EMPHASIS_GRADE)
    }
    // What:     Emphasised text keeps weight 400 and takes grade 150 through its family.
    // Why:      The grade reads as bold without moving a letter's width, so a row's height and line breaks stay put.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...base, fontWeight: 400, fontFamily: family };
    // ```
    return base.copy(fontWeight = FontWeight.Normal, fontFamily = family)
}

// What:     `listNameStyle(emphasised)` returns the style a list title draws with, graded at 150 when [emphasised].
// Why:      The playing song, the Search highlight, the chosen folder and the chosen Settings row share one body large
//           style, so the font and its grade are applied here for all of them.
//
// In TS you'd write (pseudocode):
// ```ts
// function listNameStyle(emphasised: boolean = false): TextStyle {
//   const plain = MaterialTheme.typography.bodyLarge;
//   if (!emphasised) return plain;
//   return emphasisedTextStyle(plain);
// }
// ```
/**
 * Returns the body large style of a list name, drawn in Roboto Flex at weight 400 and graded 150 when emphasised.
 *
 * @param emphasised true for a playing song, a chosen folder or a chosen Search result; false for a plain name
 * @param sizeSp the chosen folder-name or track-title size in sp when the Text size setting changes it, or null
 */
@Composable
internal fun listNameStyle(emphasised: Boolean = false, sizeSp: Int? = null): TextStyle {
    /** Body large role that every list name starts from. */
    val base: TextStyle = MaterialTheme.typography.bodyLarge
    /** Body large role at the chosen setting size, unchanged when the setting is at its default. */
    val plain: TextStyle = if (sizeSp == null) base else scaledTextStyle(base = base, sizeSp = sizeSp)
    // What:     A plain name returns the theme's own style, already drawn in Roboto Flex at grade 0.
    // Why:      Keeping it untouched preserves the exact drawing of a row that fits one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!emphasised) return plain;
    // ```
    if (!emphasised) {
        return plain
    }
    // What:     An emphasised name takes weight 400 and grade 150 through the shared emphasis style.
    // Why:      The grade reads as bold without moving a letter's width, so a row's height and line breaks stay put.
    return emphasisedTextStyle(plain)
}

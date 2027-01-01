// One place for the text style of a title that can turn bold in the lists.
// The song list, Search, the folder names and the Settings rows all ask here, so the font change that turns bold by
// its grade edits this file alone instead of every list row.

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

// What:     `LIST_NAME_GRADE` is the grade the emphasised names use, 150, the highest Roboto Flex has.
// Why:      At weight 400 grade 150 reads as bold and changes no glyph's width (D218).
//
// In TS you'd write (pseudocode):
// ```ts
// const LIST_NAME_GRADE = 150;
// ```
/** Grade that reads as bold without changing any letter's width, from D218. */
private const val LIST_NAME_GRADE: Int = 150

// What:     `listNameStyle(emphasised)` returns the style a list title draws with, graded at 150 when [emphasised].
// Why:      The playing song, the Search highlight, the chosen folder and the chosen Settings row share one body large
//           style, so the font and its grade are applied here for all of them.
//
// In TS you'd write (pseudocode):
// ```ts
// function listNameStyle(emphasised: boolean = false): TextStyle {
//   const plain = MaterialTheme.typography.bodyLarge;
//   if (!emphasised) return plain;
//   const family = useMemo(() => robotoFlexFamily(plain.fontSize, 150), [plain.fontSize]);
//   return { ...plain, fontWeight: 400, fontFamily: family };
// }
// ```
/**
 * Returns the body large style of a list name, drawn in Roboto Flex at weight 400 and graded 150 when emphasised.
 *
 * @param emphasised true for a playing song, a chosen folder or a chosen Search result; false for a plain name
 */
@Composable
internal fun listNameStyle(emphasised: Boolean = false): TextStyle {
    /** Body large role that every list name starts from. */
    val plain: TextStyle = MaterialTheme.typography.bodyLarge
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
    /** Roboto Flex family of this name's text size, graded 150 for emphasised names. */
    val family = remember(plain.fontSize) {
        robotoFlexFamily(fontSize = plain.fontSize, grade = LIST_NAME_GRADE)
    }
    // What:     An emphasised name keeps weight 400 and takes grade 150 through its family.
    // Why:      The grade reads as bold without moving a letter's width, so a row's height and line breaks stay put.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...plain, fontWeight: 400, fontFamily: family };
    // ```
    return plain.copy(fontWeight = FontWeight.Normal, fontFamily = family)
}

// One place for the text style of a title that can turn bold in the lists.
// The song list, Search and the folder names all ask here, so the font change that turns bold by its grade edits this
// file alone instead of every list row.

// What:     `package dev.monochromatic.musicplayer` places this style beside the list composables that use it.
// Why:      The style is a Compose theme lookup, so it belongs with the player's other Material theme helpers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.material3.MaterialTheme` reads the app's Material typography roles.
// Why:      List names keep the body large role, and only the emphasised weight changes with selection or playback.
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

// What:     `import androidx.compose.ui.text.TextStyle` is the type that carries a text style's weight and font.
// Why:      Every list title passes this one style to Text, so changing it changes how all of them draw.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TextStyle } from "compose/ui/text";
// ```
import androidx.compose.ui.text.TextStyle

// What:     `import androidx.compose.ui.text.font.FontWeight` names the standard weight values a title asks for.
// Why:      A playing song is bold and a chosen folder is medium today; the caller says which weight it wants.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FontWeight } from "compose/ui/text/font";
// ```
import androidx.compose.ui.text.font.FontWeight

// What:     `listNameStyle(weight)` returns the style a list title draws with, optionally at [weight].
// Why:      The playing song, the Search highlight and the chosen folder share one body large style, so a future font
//           that turns bold without changing width can be applied here for all three.
//
// In TS you'd write (pseudocode):
// ```ts
// function listNameStyle(weight: FontWeight | null = null): TextStyle {
//   return { ...MaterialTheme.typography.bodyLarge, fontWeight: weight };
// }
// ```
/**
 * Returns the body large style of a list name, with the given weight when the name is emphasised.
 *
 * @param weight weight of an emphasised name, or null for a plain name.
 */
@Composable
internal fun listNameStyle(weight: FontWeight? = null): TextStyle {
    /** Body large role that every list name starts from. */
    val plain: TextStyle = MaterialTheme.typography.bodyLarge
    // What:     A plain name needs no copy of the body large role, so it returns the theme's own style.
    // Why:      Keeping it untouched preserves the exact drawing of a row that fits one line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (weight === null) return plain;
    // ```
    if (weight == null) {
        return plain
    }
    // What:     `.copy(fontWeight = weight)` makes one modified style without changing the theme's style object.
    // Why:      The emphasised name keeps every other body large measure and only changes its weight.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { ...plain, fontWeight: weight };
    // ```
    return plain.copy(fontWeight = weight)
}

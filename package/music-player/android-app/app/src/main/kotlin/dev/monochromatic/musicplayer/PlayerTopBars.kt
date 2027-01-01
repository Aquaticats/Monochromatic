// What:     `package dev.monochromatic.musicplayer` places the top bar's spoken words and action room beside the
//           generated headers.
// Why:      The headers are drawn from `bars.slint`; the spoken trigger name and the Open action's side padding stay
//           here so the host and its tests name the same shared values.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import androidx.compose.ui.unit.Dp` names the density-independent length type and `dp` builds one.
// Why:      The Open action's room on each side is a Compose length the layout test compares with its placed box.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dp, dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     `internal fun folderTriggerContentDescription(folderTitle: String): String` builds the spoken
//           name of the trigger.
// Why:      The generated trigger speaks `"Folder: " + root.folder-title` from `bars.slint`, so tests find the
//           trigger and check its words through this one name.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderTriggerContentDescription(title: string): string { return `Folder: ${title}`; }
// ```
/** Returns the spoken name of the folder title trigger. */
internal fun folderTriggerContentDescription(folderTitle: String): String = "Folder: $folderTitle"

// What:     `internal val OPEN_ACTION_SIDE_PADDING: Dp = 16.dp` is the room beside the labelled Open action's content.
// Why:      The owner decided on 2026-12-31T08:56 that both apps leave 16 on each side of the icon and word, and the
//           shared Open pill keeps that padding in `bars.slint`.
//
// In TS you'd write (pseudocode):
// ```ts
// const OPEN_ACTION_SIDE_PADDING = 16;
// ```
/** Room on each side of the labelled Open action's glyph and word. */
internal val OPEN_ACTION_SIDE_PADDING: Dp = 16.dp

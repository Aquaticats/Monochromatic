// What:     `package dev.monochromatic.musicplayer` places the player glyphs beside the other player composables.
// Why:      The Search page and the transport deck import the glyphs without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `androidx.compose.ui.graphics` bring in the fill color and the vector builder helpers.
// Why:      Each glyph is one filled path drawn in the tint the caller applies.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SolidColor, Color } from "compose/ui/graphics";
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes

// What:     Imports from `androidx.compose.ui.unit` bring in the density-independent size type and its builder.
// Why:      The glyph size is a Dp so it scales with the display density like the Material icon set.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dp, dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     `private val ICON_SIZE: Dp = 24.dp` is the nominal width and height of each glyph.
// Why:      The path data is drawn on the 24 by 24 grid of the Material icon set it replaces.
//
// In TS you'd write (pseudocode):
// ```ts
// const ICON_SIZE = 24;
// ```
/** Nominal width and height of each glyph. */
private val ICON_SIZE: Dp = 24.dp

// What:     `private const val ICON_VIEWPORT: Float = 24f` is the coordinate extent of each glyph path.
// Why:      The path data is written on a 24 by 24 grid so it scales with `ICON_SIZE`.
//
// In TS you'd write (pseudocode):
// ```ts
// const ICON_VIEWPORT = 24;
// ```
/** Coordinate extent of each glyph path on both axes. */
private const val ICON_VIEWPORT: Float = 24f

// What:     `private const val SEARCH_PATH: String` holds the magnifying glass outline.
// Why:      The path was copied from Material icon bytecode, so the glyph matches the library.
//
// In TS you'd write (pseudocode):
// ```ts
// const SEARCH_PATH = "<svg path data>";
// ```
/** SVG path data for the search glyph on a 24 by 24 grid. */
private const val SEARCH_PATH: String =
    "M15.5 14 h-0.79 l-0.28 -0.27 C15.41 12.59 16 11.11 16 9.5 C16 5.91 13.09 3 9.5 3 S3 5.91 3 9.5 " +
    "S5.91 16 9.5 16 c1.61 0 3.09 -0.59 4.23 -1.57 l0.27 0.28 v0.79 l5 4.99 L20.49 19 l-4.99 -5 ZM9.5 " +
    "14 C7.01 14 5 11.99 5 9.5 S7.01 5 9.5 5 S14 7.01 14 9.5 S11.99 14 9.5 14 Z"

// What:     `private const val FOLDER_OPEN_PATH: String` holds the open folder outline.
// Why:      The path was copied from extended Material icon bytecode, so the glyph matches the library.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOLDER_OPEN_PATH = "<svg path data>";
// ```
/** SVG path data for the open folder glyph on a 24 by 24 grid. */
private const val FOLDER_OPEN_PATH: String =
    "M20 6 h-8 l-2 -2 L4 4 c-1.1 0 -1.99 0.9 -1.99 2 L2 18 c0 1.1 0.9 2 2 2 h16 c1.1 0 2 -0.9 2 -2 " +
    "L22 8 c0 -1.1 -0.9 -2 -2 -2 ZM20 18 L4 18 L4 8 h16 v10 Z"

// What:     `private const val VOLUME_OFF_PATH: String` holds the struck-out loudspeaker outline.
// Why:      D150 marks a missing sound output with it.
//
// In TS you'd write (pseudocode):
// ```ts
// const VOLUME_OFF_PATH = "M16.5 12c0 ...";
// ```
/** SVG path data for the struck-out loudspeaker glyph on a 24 by 24 grid. */
private const val VOLUME_OFF_PATH: String =
    "M16.5 12c0-1.77-1.02-3.29-2.5-4.03v2.21l2.45 2.45c.03-.2.05-.41.05-.63z" +
        "M19 12c0 .94-.2 1.82-.54 2.64l1.51 1.51C20.63 14.91 21 13.5 21 12c0-4.28-2.99-7.86-7-8.77v2.06" +
        "c2.89.86 5 3.54 5 6.71z" +
        "M4.27 3L3 4.27 7.73 9H3v6h4l5 5v-6.73l4.25 4.25c-.67.52-1.42.93-2.25 1.18v2.06" +
        "c1.38-.31 2.63-.95 3.69-1.81L19.73 21 21 19.73l-9-9L4.27 3zM12 4L9.91 6.09 12 8.18V4z"

// What:     `private fun playerIcon(name: String, pathData: String): ImageVector` builds one filled glyph.
// Why:      Every glyph shares the same size, viewport, and fill, so one builder keeps them consistent.
//
// In TS you'd write (pseudocode):
// ```ts
// function playerIcon(name: string, pathData: string): ImageVector { ... }
// ```
/** Builds one filled glyph from SVG path data on the shared 24 by 24 grid. */
private fun playerIcon(name: String, pathData: String): ImageVector = ImageVector.Builder(
    name = name,
    defaultWidth = ICON_SIZE,
    defaultHeight = ICON_SIZE,
    viewportWidth = ICON_VIEWPORT,
    viewportHeight = ICON_VIEWPORT,
).addPath(
    pathData = addPathNodes(pathData),
    fill = SolidColor(Color.Black),
).build()

// What:     `internal val VOLUME_OFF_ICON: ImageVector` is the struck-out loudspeaker glyph.
// Why:      The deck draws it beside the words about a missing output.
//
// In TS you'd write (pseudocode):
// ```ts
// export const VOLUME_OFF_ICON = playerIcon("Player.VolumeOff", VOLUME_OFF_PATH);
// ```
/** Struck-out loudspeaker glyph for a missing sound output. */
internal val VOLUME_OFF_ICON: ImageVector = playerIcon(name = "Player.VolumeOff", pathData = VOLUME_OFF_PATH)

// What:     `internal val SEARCH_ICON: ImageVector` is the search glyph.
// Why:      The top bar uses it for the search action, shown only when a search page exists.
//
// In TS you'd write (pseudocode):
// ```ts
// const SEARCH_ICON = playerIcon("Player.Search", SEARCH_PATH);
// ```
/** Magnifying glass glyph for the search action. */
internal val SEARCH_ICON: ImageVector = playerIcon(name = "Player.Search", pathData = SEARCH_PATH)

// What:     `internal val FOLDER_OPEN_ICON: ImageVector` is the open folder glyph.
// Why:      The Search page draws it beside its folder action.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOLDER_OPEN_ICON = playerIcon("Player.FolderOpen", FOLDER_OPEN_PATH);
// ```
/** Open folder glyph shown on the Search page's action. */
internal val FOLDER_OPEN_ICON: ImageVector = playerIcon(name = "Player.FolderOpen", pathData = FOLDER_OPEN_PATH)

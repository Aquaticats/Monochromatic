// What:     `package dev.monochromatic.musicplayer` places the Settings row icons beside the other player composables.
// Why:      The Settings rows draw one leading icon each without an icon font or the extended icon set.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `androidx.compose.ui.graphics` bring in the fill colour and the vector builder helpers.
// Why:      Each icon is one filled path, tinted by the caller.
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
// Why:      The icon size is a Dp so it scales with the display density like the other icons.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Dp, dp } from "compose/ui/unit";
// ```
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

// What:     `private val SETTINGS_ICON_SIZE: Dp = 24.dp` is the nominal width and height of each icon.
// Why:      Material Symbols are drawn at the 24 px optical size, and the icon sits in a 40 dp circle.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_ICON_SIZE = 24;
// ```
/** Nominal width and height of each Settings icon. */
private val SETTINGS_ICON_SIZE: Dp = 24.dp

// What:     `private const val SETTINGS_ICON_VIEWPORT: Float = 960f` is the coordinate extent of each icon path.
// Why:      The upstream SVGs use `viewBox="0 -960 960 960"`, so their path data lives on a 960 unit grid.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_ICON_VIEWPORT = 960;
// ```
/** Coordinate extent of each icon path on both axes, as the upstream `viewBox` gives it. */
private const val SETTINGS_ICON_VIEWPORT: Float = 960f

// What:     `private val QUEUE_MUSIC_PATH: String` holds the Material Symbols `queue_music` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/queue_music/materialsymbolsoutlined/queue_music_24px.svg` (weight 400, grade 0, optical
//           size 24, unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const QUEUE_MUSIC_PATH = "<svg path data>";
// ```
/** SVG path data for the `queue_music` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private val QUEUE_MUSIC_PATH: String = listOf(
    "M640-160q-50 0-85-35t-35-85q0-50 35-85t85-35q11 0 21 1.5t19 6.5v-328h200v80H760v360q0 50-35 85t-85 35Z",
    "M120-320v-80h320v80H120Zm0-160v-80h480v80H120Zm0-160v-80h480v80H120Z",
).joinToString(separator = "")

// What:     `private val PLAY_CIRCLE_PATH: String` holds the Material Symbols `play_circle` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/play_circle/materialsymbolsoutlined/play_circle_24px.svg` (weight 400, grade 0, optical
//           size 24, unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const PLAY_CIRCLE_PATH = "<svg path data>";
// ```
/** SVG path data for the `play_circle` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private val PLAY_CIRCLE_PATH: String = listOf(
    "m380-300 280-180-280-180v360ZM480-80q-83 0-156-31.5T197-197q-54-54-85.5-127T80-480q0-83 31.5-156T197-763",
    "q54-54 127-85.5T480-880q83 0 156 31.5T763-763q54 54 85.5 127T880-480q0 83-31.5 156T763-197q-54 54-127 85.5",
    "T480-80Zm0-80q134 0 227-93t93-227q0-134-93-227t-227-93q-134 0-227 93t-93 227q0 134 93 227t227 93Zm0-320Z",
).joinToString(separator = "")

// What:     `private fun settingsIcon(name: String, pathData: String): ImageVector` builds one filled icon.
// Why:      Both icons share one size, viewport and fill, and the group shifts the upstream y range of -960 to 0
//           down onto the 0 to 960 viewport, so the path data stays exactly as published.
//
// In TS you'd write (pseudocode):
// ```ts
// function settingsIcon(name: string, pathData: string): ImageVector { ... }
// ```
/** Builds one filled icon from upstream SVG path data whose `viewBox` starts at y = -960. */
private fun settingsIcon(name: String, pathData: String): ImageVector = ImageVector.Builder(
    name = name,
    defaultWidth = SETTINGS_ICON_SIZE,
    defaultHeight = SETTINGS_ICON_SIZE,
    viewportWidth = SETTINGS_ICON_VIEWPORT,
    viewportHeight = SETTINGS_ICON_VIEWPORT,
).addGroup(
    translationY = SETTINGS_ICON_VIEWPORT,
).addPath(
    pathData = addPathNodes(pathData),
    fill = SolidColor(Color.Black),
).clearGroup().build()

// What:     `internal val SETTINGS_TRACK_ROWS_ICON: ImageVector` is the icon of the Track rows template row.
// Why:      D109 picked `queue_music` for the template that shapes the supporting line of a track row.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_TRACK_ROWS_ICON = settingsIcon("Settings.TrackRows", QUEUE_MUSIC_PATH);
// ```
/** Queue-with-note icon of the Track rows template row. */
internal val SETTINGS_TRACK_ROWS_ICON: ImageVector = settingsIcon(
    name = "Settings.TrackRows",
    pathData = QUEUE_MUSIC_PATH,
)

// What:     `internal val SETTINGS_PLAYING_TRACK_ICON: ImageVector` is the icon of the Playing track template row.
// Why:      D109 picked `play_circle` for the template that shapes the line under the playing track's title.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_PLAYING_TRACK_ICON = settingsIcon("Settings.PlayingTrack", PLAY_CIRCLE_PATH);
// ```
/** Circled play triangle icon of the Playing track template row. */
internal val SETTINGS_PLAYING_TRACK_ICON: ImageVector = settingsIcon(
    name = "Settings.PlayingTrack",
    pathData = PLAY_CIRCLE_PATH,
)

// What:     `private val AUTOPLAY_PATH: String` holds the Material Symbols `autoplay` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/autoplay/materialsymbolsoutlined/autoplay_24px.svg` (weight 400, grade 0, optical
//           size 24, unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const AUTOPLAY_PATH = "<svg path data>";
// ```
/** SVG path data for the `autoplay` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private val AUTOPLAY_PATH: String = listOf(
    "M380-300v-360l280 180-280 180ZM480-40q-108 0-202.5-49.5T120-228v108H40v-240h240v80h-98q51 75 129.5 117.5T480-120",
    "q115 0 208.5-66T820-361l78 18q-45 136-160 219.5T480-40ZM42-520q7-67 32-128.5T143-762l57 57q-32 41-52 87.5T123-520",
    "H42Zm214-241-57-57q53-44 114-69.5T440-918v80q-51 5-97 25t-87 52Zm449 0q-41-32-87.5-52T520-838v-80q67 6 128.5 31",
    "T762-818l-57 57Zm133 241q-5-51-25-97.5T761-705l57-57q44 52 69 113.5T918-520h-80Z",
).joinToString(separator = "")

// What:     `private const val CHECK_PATH: String` holds the Material Symbols `check` outline.
// Why:      The text is the `d` attribute of `symbols/web/check/materialsymbolsoutlined/check_24px.svg` (weight 400,
//           grade 0, optical size 24, unfilled) from the same commit, copied unchanged; Apache 2.0.
//
// In TS you'd write (pseudocode):
// ```ts
// const CHECK_PATH = "<svg path data>";
// ```
/** SVG path data for the `check` icon on the upstream 960 unit grid, drawn in the thumb of an on switch. */
private const val CHECK_PATH: String = "M382-240 154-468l57-57 171 171 367-367 57 57-424 424Z"

// What:     `private const val CLOSE_PATH: String` holds the Material Symbols `close` outline.
// Why:      The text is the `d` attribute of `symbols/web/close/materialsymbolsoutlined/close_24px.svg` (weight 400,
//           grade 0, optical size 24, unfilled) from the same commit, copied unchanged; Apache 2.0.
//
// In TS you'd write (pseudocode):
// ```ts
// const CLOSE_PATH = "<svg path data>";
// ```
/** SVG path data for the `close` icon on the upstream 960 unit grid, drawn in the thumb of an off switch. */
private const val CLOSE_PATH: String =
    "m256-200-56-56 224-224-224-224 56-56 224 224 224-224 56 56-224 224 224 224-56 56-224-224-224 224Z"

// What:     `internal val SETTINGS_AUTO_PLAY_ICON: ImageVector` is the icon of the Auto-play on select row.
// Why:      D129 picked `autoplay` (a play triangle inside a circling arrow), which no other screen uses.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_AUTO_PLAY_ICON = settingsIcon("Settings.AutoPlay", AUTOPLAY_PATH);
// ```
/** Play triangle inside a circular arrow, the icon of the Auto-play on select row. */
internal val SETTINGS_AUTO_PLAY_ICON: ImageVector = settingsIcon(
    name = "Settings.AutoPlay",
    pathData = AUTOPLAY_PATH,
)

// What:     `private val VOLUME_UP_PATH: String` holds the Material Symbols `volume_up` outline.
// Why:      the text is the `d` attribute of
//           `symbols/web/volume_up/materialsymbolsoutlined/volume_up_24px.svg` (weight 400, grade 0, optical
//           size 24, unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const VOLUME_UP_PATH = "M560-131v-82q90-26 145-100t55-168q0-94-55-168T560-749v-82q124 28 202 125.5T840-481q0 127-78 224.5T560-131ZM120-360v-240h160l200-200v640L280-360H120Zm440 40v-322q47 22 73.5 66t26.5 96q0 51-26.5 94.5T560-320ZM400-606l-86 86H200v80h114l86 86v-252ZM300-480Z";
// ```
/** SVG path data for the `volume_up` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private const val VOLUME_UP_PATH: String =
    "M560-131v-82q90-26 145-100t55-168q0-94-55-168T560-749v-82q124 28 202 125.5T840-481q0 127-78 224.5T560-131ZM120-360v-240h160l200-200v640L280-360H120Zm440 40v-322q47 22 73.5 66t26.5 96q0 51-26.5 94.5T560-320ZM400-606l-86 86H200v80h114l86 86v-252ZM300-480Z"

// What:     `private val VOLUME_OFF_PATH: String` holds the Material Symbols `volume_off` outline.
// Why:      the text is the `d` attribute of
//           `symbols/web/volume_off/materialsymbolsoutlined/volume_off_24px.svg` (weight 400, grade 0, optical
//           size 24, unfilled) from the same commit, copied unchanged; Apache 2.0.
//
// In TS you'd write (pseudocode):
// ```ts
// const VOLUME_OFF_PATH = "M792-56 671-177q-25 16-53 27.5T560-131v-82q14-5 27.5-10t25.5-12L480-368v208L280-360H120v-240h128L56-792l56-56 736 736-56 56Zm-8-232-58-58q17-31 25.5-65t8.5-70q0-94-55-168T560-749v-82q124 28 202 125.5T840-481q0 53-14.5 102T784-288ZM650-422l-90-90v-130q47 22 73.5 66t26.5 96q0 15-2.5 29.5T650-422ZM480-592 376-696l104-104v208Zm-80 238v-94l-72-72H200v80h114l86 86Zm-36-130Z";
// ```
/** SVG path data for the `volume_off` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private const val VOLUME_OFF_PATH: String =
    "M792-56 671-177q-25 16-53 27.5T560-131v-82q14-5 27.5-10t25.5-12L480-368v208L280-360H120v-240h128L56-792l56-56 736 736-56 56Zm-8-232-58-58q17-31 25.5-65t8.5-70q0-94-55-168T560-749v-82q124 28 202 125.5T840-481q0 53-14.5 102T784-288ZM650-422l-90-90v-130q47 22 73.5 66t26.5 96q0 15-2.5 29.5T650-422ZM480-592 376-696l104-104v208Zm-80 238v-94l-72-72H200v80h114l86 86Zm-36-130Z"

// What:     `internal val SETTINGS_VOLUME_ICON: ImageVector` is the speaker of the Volume row above zero.
// Why:      Playback's pink circle holds a speaker, matching the other rows of its group.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_VOLUME_ICON = settingsIcon("Settings.Volume", VOLUME_UP_PATH);
// ```
/** Speaker with sound waves, the icon of the Volume row above zero. */
internal val SETTINGS_VOLUME_ICON: ImageVector = settingsIcon(
    name = "Settings.Volume",
    pathData = VOLUME_UP_PATH,
)

// What:     `internal val SETTINGS_VOLUME_OFF_ICON: ImageVector` is the crossed-out speaker at zero percent.
// Why:      D194 shows silence by the crossed-out speaker as well as the text "0%, silent".
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_VOLUME_OFF_ICON = settingsIcon("Settings.VolumeOff", VOLUME_OFF_PATH);
// ```
/** Crossed-out speaker, the icon of the Volume row at zero percent. */
internal val SETTINGS_VOLUME_OFF_ICON: ImageVector = settingsIcon(
    name = "Settings.VolumeOff",
    pathData = VOLUME_OFF_PATH,
)

// What:     `internal val SETTINGS_SWITCH_ON_ICON: ImageVector` is the mark in the thumb of an on switch.
// Why:      A check in the thumb is a second channel for the on state besides the thumb position and the track fill.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_SWITCH_ON_ICON = settingsIcon("Settings.SwitchOn", CHECK_PATH);
// ```
/** Check mark drawn in the thumb of an on switch. */
internal val SETTINGS_SWITCH_ON_ICON: ImageVector = settingsIcon(name = "Settings.SwitchOn", pathData = CHECK_PATH)

// What:     `internal val SETTINGS_SWITCH_OFF_ICON: ImageVector` is the mark in the thumb of an off switch.
// Why:      A cross in the thumb is a second channel for the off state besides the thumb position and the track fill.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_SWITCH_OFF_ICON = settingsIcon("Settings.SwitchOff", CLOSE_PATH);
// ```
/** Cross drawn in the thumb of an off switch. */
internal val SETTINGS_SWITCH_OFF_ICON: ImageVector = settingsIcon(name = "Settings.SwitchOff", pathData = CLOSE_PATH)

// What:     `private val LICENSE_PATH: String` holds the Material Symbols `license` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/license/materialsymbolsoutlined/license_24px.svg` (weight 400, grade 0, optical
//           size 24, unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const LICENSE_PATH = "<svg path data>";
// ```
/** SVG path data for the `license` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private val LICENSE_PATH: String = listOf(
    "M480-440q-50 0-85-35t-35-85q0-50 35-85t85-35q50 0 85 35t35 85q0 50-35 85t-85 35Z",
    "M240-40v-309q-38-42-59-96t-21-115q0-134 93-227t227-93q134 0 227 93t93 227q0 61-21 115t-59 96v309l-240-80-240 80Z",
    "m240-280q100 0 170-70t70-170q0-100-70-170t-170-70q-100 0-170 70t-70 170q0 100 70 170t170 70Z",
    "M320-159l160-41 160 41v-124q-35 20-75.5 31.5T480-240q-44 0-84.5-11.5T320-283v124Zm160-62Z",
).joinToString(separator = "")

// What:     `internal val SETTINGS_LICENSES_ICON: ImageVector` is the icon of the Licenses row.
// Why:      The desktop Licenses row draws the same `license` symbol, so both products show one icon for the row.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_LICENSES_ICON = settingsIcon("Settings.Licenses", LICENSE_PATH);
// ```
/** Ribbon badge on a certificate, the icon of the Licenses row. */
internal val SETTINGS_LICENSES_ICON: ImageVector = settingsIcon(
    name = "Settings.Licenses",
    pathData = LICENSE_PATH,
)

// What:     `private val MEMORY_PATH: String` holds the Material Symbols `memory` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/memory/materialsymbolsoutlined/memory_24px.svg` (weight 400, grade 0, optical size 24,
//           unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const MEMORY_PATH = "<svg path data>";
// ```
/** SVG path data for the `memory` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private const val MEMORY_PATH: String =
    "M360-360v-240h240v240H360Zm80-80h80v-80h-80v80Zm-80 320v-80h-80q-33 0-56.5-23.5T200-280v-80h-80v-80h80" +
        "v-80h-80v-80h80v-80q0-33 23.5-56.5T280-760h80v-80h80v80h80v-80h80v80h80q33 0 56.5 23.5T760-680v80h80v80h-80" +
        "v80h80v80h-80v80q0 33-23.5 56.5T680-200h-80v80h-80v-80h-80v80h-80Zm320-160v-400H280v400h400ZM480-480Z"

// What:     `internal val SETTINGS_TRACK_LEVEL_MEMORY_ICON: ImageVector` is the icon of the memory limit row.
// Why:      D144 puts the memory for track levels in its own group, and the `memory` chip is its leading icon.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_TRACK_LEVEL_MEMORY_ICON = settingsIcon("Settings.TrackLevelMemory", MEMORY_PATH);
// ```
/** Memory chip icon of the Memory for track levels row. */
internal val SETTINGS_TRACK_LEVEL_MEMORY_ICON: ImageVector = settingsIcon(
    name = "Settings.TrackLevelMemory",
    pathData = MEMORY_PATH,
)

// What:     `private const val REMOVE_PATH: String` holds the Material Symbols `remove` outline.
// Why:      The text is the `d` attribute of `symbols/web/remove/materialsymbolsoutlined/remove_24px.svg` (weight 400,
//           grade 0, optical size 24, unfilled) from the same commit, copied unchanged; Apache 2.0.
//
// In TS you'd write (pseudocode):
// ```ts
// const REMOVE_PATH = "<svg path data>";
// ```
/** SVG path data for the `remove` icon on the upstream 960 unit grid, the minus button's glyph. */
private const val REMOVE_PATH: String = "M200-440v-80h560v80H200Z"

// What:     `private const val ADD_PATH: String` holds the Material Symbols `add` outline.
// Why:      The text is the `d` attribute of `symbols/web/add/materialsymbolsoutlined/add_24px.svg` (weight 400,
//           grade 0, optical size 24, unfilled) from the same commit, copied unchanged; Apache 2.0.
//
// In TS you'd write (pseudocode):
// ```ts
// const ADD_PATH = "<svg path data>";
// ```
/** SVG path data for the `add` icon on the upstream 960 unit grid, the plus button's glyph. */
private const val ADD_PATH: String = "M440-440H200v-80h240v-240h80v240h240v80H520v240h-80v-240Z"

// What:     `internal val SETTINGS_STEPPER_MINUS_ICON: ImageVector` is the minus button's glyph.
// Why:      A vector glyph keeps the button's mark the same at every font scale, unlike a typed minus sign.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_STEPPER_MINUS_ICON = settingsIcon("Settings.StepperMinus", REMOVE_PATH);
// ```
/** Horizontal minus bar, the glyph of the memory stepper's smaller button. */
internal val SETTINGS_STEPPER_MINUS_ICON: ImageVector = settingsIcon(
    name = "Settings.StepperMinus",
    pathData = REMOVE_PATH,
)

// What:     `internal val SETTINGS_STEPPER_PLUS_ICON: ImageVector` is the plus button's glyph.
// Why:      A vector glyph keeps the button's mark the same at every font scale, unlike a typed plus sign.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_STEPPER_PLUS_ICON = settingsIcon("Settings.StepperPlus", ADD_PATH);
// ```
/** Cross of two bars, the glyph of the memory stepper's larger button. */
internal val SETTINGS_STEPPER_PLUS_ICON: ImageVector = settingsIcon(
    name = "Settings.StepperPlus",
    pathData = ADD_PATH,
)

/** A circle split into a solid and an outlined half. */
internal val SETTINGS_INVERT_THEME_ICON: ImageVector = settingsIcon(
    name = "Settings.InvertTheme",
    pathData = "M480 -880a400 400 0 1 0 0 800a400 400 0 1 0 0 -800Z" +
        "M480 -800a320 320 0 0 1 0 640Z",
)

// What:     `private const val SHIELD_PATH: String` holds the Material Symbols `shield` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/shield/materialsymbolsoutlined/shield_24px.svg` (weight 400, grade 0, optical size 24,
//           unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const SHIELD_PATH = "M...Z";
// ```
/** SVG path data for the `shield` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private const val SHIELD_PATH: String = "M480-80q-139-35-229.5-159.5T160-516v-244l320-120 320 120v244q0 152-90.5 276.5T480-80Zm0-84q104-33 172-132t68-220v-189l-240-90-240 90v189q0 121 68 220t172 132Zm0-316Z"

// What:     `internal val SETTINGS_PERMISSIONS_ICON: ImageVector` is a ready vector image built from the path.
// Why:      The Permissions row and its entries draw their icon like every Settings row.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_PERMISSIONS_ICON = settingsIcon("Settings.Permissions", SHIELD_PATH);
// ```
/** Shield, the icon of the Permissions row. */
internal val SETTINGS_PERMISSIONS_ICON: ImageVector = settingsIcon(
    name = "Settings.Permissions",
    pathData = SHIELD_PATH,
)

// What:     `private const val LIBRARY_MUSIC_PATH: String` holds the Material Symbols `library_music` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/library_music/materialsymbolsoutlined/library_music_24px.svg` (weight 400, grade 0, optical
//   size 24,
//           unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const LIBRARY_MUSIC_PATH = "M...Z";
// ```
/** SVG path data for the `library_music` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private const val LIBRARY_MUSIC_PATH: String = "M500-360q42 0 71-29t29-71v-220h120v-80H560v220q-13-10-28-15t-32-5q-42 0-71 29t-29 71q0 42 29 71t71 29ZM320-240q-33 0-56.5-23.5T240-320v-480q0-33 23.5-56.5T320-880h480q33 0 56.5 23.5T880-800v480q0 33-23.5 56.5T800-240H320Zm0-80h480v-480H320v480ZM160-80q-33 0-56.5-23.5T80-160v-560h80v560h560v80H160Zm160-720v480-480Z"

// What:     `internal val SETTINGS_MUSIC_ACCESS_ICON: ImageVector` is a ready vector image built from the path.
// Why:      The Permissions row and its entries draw their icon like every Settings row.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_MUSIC_ACCESS_ICON = settingsIcon("Settings.MusicAccess", LIBRARY_MUSIC_PATH);
// ```
/** Stacked music note, the icon of the music entry. */
internal val SETTINGS_MUSIC_ACCESS_ICON: ImageVector = settingsIcon(
    name = "Settings.MusicAccess",
    pathData = LIBRARY_MUSIC_PATH,
)

// What:     `private const val NOTIFICATIONS_PATH: String` holds the Material Symbols `notifications` outline.
// Why:      The text is the `d` attribute of
//           `symbols/web/notifications/materialsymbolsoutlined/notifications_24px.svg` (weight 400, grade 0, optical
//   size 24,
//           unfilled) from google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4,
//           copied unchanged; Apache 2.0, see `LICENSES/Apache-2.0.txt`.
//
// In TS you'd write (pseudocode):
// ```ts
// const NOTIFICATIONS_PATH = "M...Z";
// ```
/** SVG path data for the `notifications` icon on the upstream 960 unit grid, whose y axis starts at -960. */
private const val NOTIFICATIONS_PATH: String = "M160-200v-80h80v-280q0-83 50-147.5T420-792v-28q0-25 17.5-42.5T480-880q25 0 42.5 17.5T540-820v28q80 20 130 84.5T720-560v280h80v80H160Zm320-300Zm0 420q-33 0-56.5-23.5T400-160h160q0 33-23.5 56.5T480-80ZM320-280h320v-280q0-66-47-113t-113-47q-66 0-113 47t-47 113v280Z"

// What:     `internal val SETTINGS_NOTIFICATIONS_ICON: ImageVector` is a ready vector image built from the path.
// Why:      The Permissions row and its entries draw their icon like every Settings row.
//
// In TS you'd write (pseudocode):
// ```ts
// const SETTINGS_NOTIFICATIONS_ICON = settingsIcon("Settings.Notifications", NOTIFICATIONS_PATH);
// ```
/** Bell, the icon of the notifications entry. */
internal val SETTINGS_NOTIFICATIONS_ICON: ImageVector = settingsIcon(
    name = "Settings.Notifications",
    pathData = NOTIFICATIONS_PATH,
)

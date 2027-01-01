//! The glyphs of the round button's lower quarters: Material Symbols Outlined, weight 400, grade 0, 24 px, unfilled,
//! from github.com/google/material-design-icons at commit 49d4db35df873165d6bd6ba09b063c7dafbac2f4, Apache 2.0.
//! The path text is copied unchanged from each icon's SVG.
package dev.monochromatic.musicplayer

// What:     `SolidColor` is a brush of one colour, the sibling of gradient brushes.
// Why:      A path needs some fill; the icon's real colour is applied as a tint where it is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// const fill = 'black';
// ```
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.graphics.vector.addPathNodes
import androidx.compose.ui.graphics.vector.group
import androidx.compose.ui.unit.dp

/** Side of the square the SVG files draw in; their y axis runs from `-SYMBOL_BOX` to 0. */
private const val SYMBOL_BOX: Float = 960f

/**
 * Builds one vector icon from the path text of a Material Symbols SVG.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const deckIcon = (name: string, d: string) => `<svg viewBox="0 -960 960 960"><path d="${d}"/></svg>`;
 * ```
 */
private fun deckIcon(name: String, pathData: String): ImageVector = ImageVector.Builder(
    name = name,
    defaultWidth = 24.dp,
    defaultHeight = 24.dp,
    viewportWidth = SYMBOL_BOX,
    viewportHeight = SYMBOL_BOX,
).apply {
    // What:     `group(translationY = ..) { }` moves everything added inside it.
    // Why:      The SVG's coordinates are negative in y, and a Compose icon starts at 0.
    group(translationY = SYMBOL_BOX) {
        addPath(pathData = addPathNodes(pathData), fill = SolidColor(Color.Black))
    }
}.build()

// What:     `val x: T by lazy { }` computes the value on first read and keeps it.
// Why:      A tall window never draws the button, so it builds no icon.
//
// In TS you'd write (pseudocode):
// ```ts
// let cached: Icon | undefined; const icon = () => (cached ??= build());
// ```

/** Material Symbols outline `repeat_one`. */
internal val DECK_REPEAT_ONE_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.repeat_one",
        pathData = "M460-360v-180h-60v-60h120v240h-60ZM280-80 120-240l160-160 56 58-62 62h406v-160h80v240H274l" +
            "62 62-56 58Zm-80-440v-240h486l-62-62 56-58 160 160-160 160-56-58 62-62H280v160h-80Z",
    )
}

/** Material Symbols outline `format_list_numbered`. */
internal val DECK_IN_ORDER_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.format_list_numbered",
        pathData = "M120-80v-60h100v-30h-60v-60h60v-30H120v-60h120q17 0 28.5 11.5T280-280v40q0 17-11.5 28.5T24" +
            "0-200q17 0 28.5 11.5T280-160v40q0 17-11.5 28.5T240-80H120Zm0-280v-110q0-17 11.5-28.5T160-5" +
            "10h60v-30H120v-60h120q17 0 28.5 11.5T280-560v70q0 17-11.5 28.5T240-450h-60v30h100v60H120Zm" +
            "60-280v-180h-60v-60h120v240h-60Zm180 440v-80h480v80H360Zm0-240v-80h480v80H360Zm0-240v-80h4" +
            "80v80H360Z",
    )
}

/** Material Symbols outline `shuffle`. */
internal val DECK_SHUFFLE_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.shuffle",
        pathData = "M560-160v-80h104L537-367l57-57 126 126v-102h80v240H560Zm-344 0-56-56 504-504H560v-80h240v2" +
            "40h-80v-104L216-160Zm151-377L160-744l56-56 207 207-56 56Z",
    )
}

/** Material Symbols outline `folder`. */
internal val DECK_FOLDER_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.folder",
        pathData = "M160-160q-33 0-56.5-23.5T80-240v-480q0-33 23.5-56.5T160-800h240l80 80h320q33 0 56.5 23.5T8" +
            "80-640v400q0 33-23.5 56.5T800-160H160Zm0-80h640v-400H447l-80-80H160v480Zm0 0v-480 480Z",
    )
}

/** Material Symbols outline `graphic_eq`. */
internal val DECK_PLAYING_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.graphic_eq",
        pathData = "M280-240v-480h80v480h-80ZM440-80v-800h80v800h-80ZM120-400v-160h80v160h-80Zm480 160v-480h80" +
            "v480h-80Zm160-160v-160h80v160h-80Z",
    )
}

/** Material Symbols outline `pause`. */
internal val DECK_PAUSED_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.pause",
        pathData = "M520-200v-560h240v560H520Zm-320 0v-560h240v560H200Zm400-80h80v-400h-80v400Zm-320 0h80v-400" +
            "h-80v400Zm0-400v400-400Zm320 0v400-400Z",
    )
}

/** Material Symbols outline `music_note`. */
internal val DECK_NOTHING_CHOSEN_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.music_note",
        pathData = "M400-120q-66 0-113-47t-47-113q0-66 47-113t113-47q23 0 42.5 5.5T480-418v-422h240v160H560v40" +
            "0q0 66-47 113t-113 47Z",
    )
}

/** Material Symbols outline `music_off`. */
internal val DECK_NO_TRACKS_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.music_off",
        pathData = "M792-56 56-792l56-56 736 736-56 56ZM560-514l-80-80v-246h240v160H560v166ZM400-120q-66 0-113" +
            "-47t-47-113q0-66 47-113t113-47q23 0 42.5 5.5T480-418v-62l80 80v120q0 66-47 113t-113 47Z",
    )
}

/** Material Symbols outline `volume_off`. */
internal val DECK_NO_OUTPUT_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.volume_off",
        pathData = "M792-56 671-177q-25 16-53 27.5T560-131v-82q14-5 27.5-10t25.5-12L480-368v208L280-360H120v-2" +
            "40h128L56-792l56-56 736 736-56 56Zm-8-232-58-58q17-31 25.5-65t8.5-70q0-94-55-168T560-749v-" +
            "82q124 28 202 125.5T840-481q0 53-14.5 102T784-288ZM650-422l-90-90v-130q47 22 73.5 66t26.5 " +
            "96q0 15-2.5 29.5T650-422ZM480-592 376-696l104-104v208Zm-80 238v-94l-72-72H200v80h114l86 86" +
            "Zm-36-130Z",
    )
}

/** Material Symbols outline `error`. */
internal val DECK_FAILED_ICON: ImageVector by lazy {
    deckIcon(
        name = "DeckButton.error",
        pathData = "M480-280q17 0 28.5-11.5T520-320q0-17-11.5-28.5T480-360q-17 0-28.5 11.5T440-320q0 17 11.5 2" +
            "8.5T480-280Zm-40-160h80v-240h-80v240Zm40 360q-83 0-156-31.5T197-197q-54-54-85.5-127T80-480" +
            "q0-83 31.5-156T197-763q54-54 127-85.5T480-880q83 0 156 31.5T763-763q54 54 85.5 127T880-480" +
            "q0 83-31.5 156T763-197q-54 54-127 85.5T480-80Zm0-80q134 0 227-93t93-227q0-134-93-227t-227-" +
            "93q-134 0-227 93t-93 227q0 134 93 227t227 93Zm0-320Z",
    )
}

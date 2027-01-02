// What:     `package dev.monochromatic.musicplayer` places the folder picker beside the other player composables.
// Why:      The picker is a generated screen from the desktop's folders.slint, wrapped in the app's host answers.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.InputMode
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalInputModeManager
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.HostKeyZone
import dev.monochromatic.musicplayer.core.KeyActivateRow
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.ringAfter
import dev.monochromatic.musicplayer.core.startFocus
import dev.monochromatic.musicplayer.generated.Focus
import dev.monochromatic.musicplayer.generated.FolderNamesApp
import dev.monochromatic.musicplayer.generated.FolderNamesState
import dev.monochromatic.musicplayer.generated.FolderPickerPane
import dev.monochromatic.musicplayer.generated.FolderPickerPaneState
import dev.monochromatic.musicplayer.generated.PickerLayout
import dev.monochromatic.musicplayer.generated.S_FolderRailCell
import dev.monochromatic.musicplayer.generated.TextSize
import dev.monochromatic.musicplayer.generated.support.LocalSlintFocusWholeWindow
import dev.monochromatic.musicplayer.rail.RailLetterPlace
import dev.monochromatic.musicplayer.rail.railOffsetShowingLetters
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.launch

// What:     `internal fun cellsInOrder(sections: List<RailSection>): List<RailCell>` flattens every section's cells.
// Why:      The names list shows one item per cell, and its item indexes follow this flat order.
//
// In TS you'd write (pseudocode):
// ```ts
// function cellsInOrder(sections: RailSection[]): RailCell[] {
//   return sections.flatMap(section => section.cells);
// }
// ```
/** Returns every rail cell in rail order, across all writing-system sections. */
internal fun cellsInOrder(sections: List<RailSection>): List<RailCell> =
    sections.flatMap { section -> section.cells }

// What:     `internal fun cellKeyForFolder(sections, folder): String?` finds the cell that lists a folder.
// Why:      The rail highlights the current folder's cell, and a null folder or an unknown name has no cell.
//
// In TS you'd write (pseudocode):
// ```ts
// function cellKeyForFolder(sections: RailSection[], folder: string | null): string | undefined {
//   return cellsInOrder(sections).find(cell => cell.names.includes(folder ?? ""))?.key;
// }
// ```
/** Returns the key of the cell listing the folder, or null when the folder is null or listed nowhere. */
internal fun cellKeyForFolder(sections: List<RailSection>, folder: String?): String? {
    if (folder == null) {
        return null
    }
    return cellsInOrder(sections).firstOrNull { cell -> folder in cell.names }?.key
}

// What:     `internal fun railHighlightKey(tappedKey, currentKey): String?` picks the rail cell to circle.
// Why:      A tapped letter must show as selected at once, even though the current folder is still in another cell;
//           the tap stands until the current folder changes.
//
// In TS you'd write (pseudocode):
// ```ts
// function railHighlightKey(tappedKey: string | null, currentKey: string | null): string | null {
//   return tappedKey ?? currentKey;
// }
// ```
// What:     The host values the app-drawn names list reads while it composes.
// Why:      The generated FolderPickerPane state needs one interface object, and the values change with each call.
//
// In TS you'd write (pseudocode):
// ```ts
// class FolderNamesHost { cells = []; currentFolder = null; scroll = null; ... }
// ```
/** Host values shared between the wrapper and the generated app interface. */
internal class FolderNamesHost(
    initialCells: List<RailCell>,
    initialFolder: String?,
    initialCellKey: String?,
) {
    /** Rail cells in flat order, as Compose state so the app-drawn list redraws when a new library arrives. */
    var cells: List<RailCell> by mutableStateOf(initialCells)
    /** Folder shown as current, as Compose state so the list redraws when it changes. */
    var currentFolder: String? by mutableStateOf(initialFolder)
    /** Key of the current folder's rail cell, as Compose state so the list opens at its letter. */
    var currentCellKey: String? by mutableStateOf(initialCellKey)
    /** Scroll position kept across a turned screen. */
    var scroll: FolderNamesScroll? = null
    /** Coroutine scope that runs scroll jumps. */
    var scope: CoroutineScope? = null
    /** Called with a folder name when a name target is activated. */
    var onSelectFolder: (String) -> Unit = { }
    /** Reports the first and last letter whose rows touch the viewport. */
    var onLettersInView: (Int, Int) -> Unit = { _, _ -> }
    /** Reports the names viewport height in dp. */
    var onViewportHeight: (Float) -> Unit = { }
    /** Height of the names viewport in dp, as Compose state so a size change redraws the list. */
    var viewportHeightDp: Float by mutableStateOf(0f)
    /** True while the names list holds keyboard focus. */
    var listFocused: Boolean = false
    /** Screen density in pixels per dp. */
    var density: Float = 1f
    /** Window density outside the generated screen, whose font scale measures the name rows as before. */
    var measureDensity: Density = Density(1f, 1f)
    /** Drawn rail cell places in pixels. */
    var railPlaces: List<RailLetterPlace> = emptyList()
    /** First letter whose rows touch the viewport, or -1. */
    var firstLetterInView: Int = -1
    /** Last letter whose rows touch the viewport, or -1. */
    var lastLetterInView: Int = -1
    /** Number of rail cells. */
    var cellCount: Int = 0
    /** Number of folder names across all cells. */
    var nameCount: Int = 0
    /** Runs a reveal of the current folder name when the shared screen asks for it. */
    var revealCurrent: (() -> Unit)? = null
    /** Runs a keyboard focus request for the names list when the shared screen asks for it. */
    var focusList: (() -> Unit)? = null
}

// What:     `GeneratedFolderNamesApp` draws the names list in Android's own lazy list and forwards the
//           shared list functions.
// Why:      The shared FolderNames component is app-drawn on Android, while its rows still come from the shared
//           Slint file.
//
// In TS you'd write (pseudocode):
// ```ts
// class GeneratedFolderNamesApp implements FolderNamesApp { FolderNames(state, modifier) { ... } }
// ```
/** Draws the shared folder name rows in Android's lazy list and forwards the shared list functions. */
internal class GeneratedFolderNamesApp(
    /** Host values shared with the wrapper. */
    private val host: FolderNamesHost,
) : FolderNamesApp {
    /** Draws the lazy list of shared folder name rows. */
    @Composable
    override fun FolderNames(state: FolderNamesState, modifier: Modifier) {
        // The whole window builds both layouts; only the one on screen draws, so the two copies never share one scroll state.
        if (!state.active.value) {
            Box(modifier)
            return
        }
        /** Scroll position of the names list. */
        val scroll: FolderNamesScroll = host.scroll ?: return
        /** Rail cells read here so a new library recomposes this app-drawn list. */
        val cells: List<RailCell> = host.cells
        // An empty library draws no list to stop on, as the hand-written picker draws an empty box.
        if (cells.isEmpty()) {
            Box(modifier)
            return
        }
        /** Current folder read here so a changed selection recomposes this app-drawn list. */
        val currentFolder: String? = host.currentFolder
        /** Current cell key read here so the list opens at the right letter when it changes. */
        val currentCellKey: String? = host.currentCellKey
        /** Viewport height read here so a rotation recomposes this app-drawn list. */
        val viewportHeightDp: Float = host.viewportHeightDp
        SideEffect {
            if (state.viewportHeight.value != viewportHeightDp) state.viewportHeight.value = viewportHeightDp
            /** Whether the names list holds keyboard focus. */
            val focus: Boolean = host.listFocused
            if (state.hasFocus.value != focus) state.hasFocus.value = focus
        }
        folderNameList(
            cells = cells,
            currentFolder = currentFolder,
            currentCellKey = currentCellKey,
            scroll = scroll,
            onSelectFolder = { name -> host.onSelectFolder(name) },
            onLettersInView = { first, last -> host.onLettersInView(first, last) },
            modifier = modifier,
            onViewportHeight = { height -> host.onViewportHeight(height) },
            measureDensity = host.measureDensity,
        )
    }

    /** Scrolls the names list to the heading of the cell with [key]. */
    override fun requestScroll(state: FolderNamesState, key: String) {
        /** Scroll position to move. */
        val scroll: FolderNamesScroll = host.scroll ?: return
        /** Scope that runs the suspend scroll. */
        val scope: CoroutineScope = host.scope ?: return
        scope.launch { scroll.jumpTo(key) }
    }

    /** Reveals the current folder's name when the host has a scroll action. */
    override fun revealCurrent(state: FolderNamesState) {
        host.revealCurrent?.invoke()
    }

    /** Reveals the ringed folder's name; the list's own effect does this as the ring moves. */
    override fun revealRing(state: FolderNamesState): Unit = Unit

    /** Takes keyboard focus for the names list when the host has a focus action. */
    override fun focusList(state: FolderNamesState) {
        host.focusList?.invoke()
    }
}

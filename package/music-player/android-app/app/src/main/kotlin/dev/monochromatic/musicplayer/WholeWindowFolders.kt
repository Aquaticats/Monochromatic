// What:     `package dev.monochromatic.musicplayer` places the window's folder list beside the host that calls it.
// Why:      The letter strip and the headers are generated; the names stand in the app's own lazy list (D214).
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports name Compose's parts, the app's own models and the records the generated window reads.
// Why:      This part of the window turns the first two into the third.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useEffect } from 'react';
// import { AppWindowState } from './generated';
// ```
import android.os.Environment
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.LayoutDirection
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.KeyActivateRow
import dev.monochromatic.musicplayer.core.KeyJumpToLetter
import dev.monochromatic.musicplayer.core.KeyMoveList
import dev.monochromatic.musicplayer.core.ListKeyCommand
import dev.monochromatic.musicplayer.core.ListMove
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.ringAfter
import dev.monochromatic.musicplayer.core.startFocus
import dev.monochromatic.musicplayer.generated.FolderPickerPaneState
import dev.monochromatic.musicplayer.generated.PickerLayout
import dev.monochromatic.musicplayer.generated.S_FolderRailCell
import dev.monochromatic.musicplayer.rail.RailLetterPlace
import dev.monochromatic.musicplayer.rail.railOffsetShowingLetters
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.distinctUntilChanged

/** Height of one rail cell in dp, which the shared rail layout uses for its rows. */
private val WINDOW_RAIL_CELL_SIZE: Dp = 48.dp

/** Number of rail cells that Page up and Page down move the rail's keyboard ring by. */
private const val WINDOW_RAIL_PAGE_CELLS: Int = 8

/** Slint's text for the Return key, as the generated rail stop reports it. */
private const val SLINT_RETURN: String = "\n"

/** Slint's text for the Space key, as the generated rail stop reports it. */
private const val SLINT_SPACE: String = " "

/** Slint's text for the Up arrow key. */
private const val SLINT_UP: String = "\uF700"

/** Slint's text for the Down arrow key. */
private const val SLINT_DOWN: String = "\uF701"

/** Slint's text for the Home key. */
private const val SLINT_HOME: String = "\uF729"

/** Slint's text for the End key. */
private const val SLINT_END: String = "\uF72B"

/** Slint's text for the Page up key. */
private const val SLINT_PAGE_UP: String = "\uF72C"

/** Slint's text for the Page down key. */
private const val SLINT_PAGE_DOWN: String = "\uF72D"

// What:     `private fun slintRailCellsOf(sections)` flattens the rail sections into the shared rail records.
// Why:      The generated folder picker draws its rail from these cells.
//
// In TS you'd write (pseudocode):
// ```ts
// function slintRailCellsOf(sections: RailSection[]): S_FolderRailCell[] { /* flatten cells */ }
// ```
/** Returns every rail cell in rail order, with the first cell of each later section marked. */
private fun slintRailCellsOf(sections: List<RailSection>): List<S_FolderRailCell> = buildList {
    sections.forEachIndexed { sectionIndex, section ->
        section.cells.forEachIndexed { cellIndex, cell ->
            add(
                S_FolderRailCell(
                    key = cell.key,
                    label = cell.label,
                    sectionStart = sectionIndex > 0 && cellIndex == 0,
                ),
            )
        }
    }
}

// What:     `private fun railCellContaining(sections, folder)` finds the rail cell that lists a folder.
// Why:      The window highlights the current folder's cell.
//
// In TS you'd write (pseudocode):
// ```ts
// function railCellContaining(sections, folder) {
//   return sections.flatMap((s) => s.cells).find((c) => c.names.includes(folder))?.key ?? "";
// }
// ```
/** Returns the key of the rail cell listing [folder], or empty when none does. */
private fun railCellContaining(sections: List<RailSection>, folder: String?): String {
    if (folder == null) {
        return ""
    }
    return sections.flatMap { section -> section.cells }
        .firstOrNull { cell -> folder in cell.names }?.key.orEmpty()
}

// What:     `fun wholeWindowFolders(window, model, pickerOpen, actions)` hands the folders over and takes the choice
//           of one.
// Why:      The host knows the library and which folder is open.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFolders(window, model, pickerOpen, actions): void {
//   useEffect(() => { /* write each property that differs */ });
// }
// ```
/** Hands the folders of [model] to [window] and sends its folder presses to the host. */
@Composable
internal fun wholeWindowFolders(
    // The generated window.
    window: WholeWindow,
    // Everything the player page draws.
    model: PlayerContentModel,
    // Whether a narrow window shows the folder list in place of the songs.
    pickerOpen: Boolean,
    // What the host does for the player page's own buttons.
    actions: PlayerContentActions,
) {
    CompositionTestHook.record("wholeWindowFolders")
    /** Letter cells in the order the names stand. */
    val cells: List<RailCell> = remember(model.sections) { cellsInOrder(model.sections) }
    /** Key of the letter that lists the open folder. */
    val currentCellKey: String? = remember(model.sections, model.currentFolder) {
        cellKeyForFolder(model.sections, model.currentFolder)
    }
    /** Place of the names list, kept through a turn of the device. */
    val scroll: FolderNamesScroll = rememberSaveable(saver = FolderNamesScroll.SAVER) { FolderNamesScroll() }
    /** Scope whose work ends with the window. */
    val scope: CoroutineScope = rememberCoroutineScope()
    /** Key of the rail cell the keyboard ring is on, or null before it starts. */
    var railRingKey: String? by remember { mutableStateOf<String?>(null) }
    /** True while the rail's Tab stop holds keyboard focus. */
    var railFocused: Boolean by remember { mutableStateOf(false) }
    /** Whether the window is narrow enough that the picker stands in place of the songs, by the window's own width. */
    val narrow: Boolean = remember(window) { derivedStateOf { !window.state.unfolded.value } }.value
    /** Whether the narrow window shows the picker, read so its edges are set once it exists after composition. */
    val pickerShown: Boolean = remember(window) { derivedStateOf { window.state.pickerOpen.value } }.value
    /** The picker on the narrow window is closed by Back, as on the hand-written cover. */
    BackHandler(enabled = pickerOpen && narrow && model.sections.isNotEmpty()) { actions.onToggleFolderPicker() }
    window.folderNames.scroll = scroll
    window.folderNames.scope = scope
    /** Host values the app-drawn names list reads and reports. */
    val host: FolderNamesHost = window.folderNames
    /** Density of the window, for lengths and pixels. */
    val density = LocalDensity.current
    /** Pixels per dp. */
    val densityValue: Float = density.density
    /** True when the window reads right to left, so the rail stands at the pane's end edge. */
    val rightToLeft: Boolean = LocalLayoutDirection.current == LayoutDirection.Rtl
    /** Width the light-mode rail boundary takes before the names; dark mode draws no boundary. */
    val namesStartExtra: Float = if (isPlayerInDarkTheme()) 0f else 1f
    /** First letter whose rows touch the viewport, or -1. */
    var firstLetterInView: Int by remember { mutableIntStateOf(-1) }
    /** Last letter whose rows touch the viewport, or -1. */
    var lastLetterInView: Int by remember { mutableIntStateOf(-1) }
    /** Height of the names viewport in dp. */
    var viewportHeightDp: Float by remember { mutableFloatStateOf(0f) }
    /** Height of one rail cell in pixels. */
    val cellHeightPx: Int = with(density) { WINDOW_RAIL_CELL_SIZE.roundToPx() }
    /** Drawn rail cell places in pixels. */
    val railPlaces: List<RailLetterPlace> = remember(cells, cellHeightPx) {
        cells.indices.map { at ->
            RailLetterPlace(topPx = at * cellHeightPx, bottomPx = (at + 1) * cellHeightPx)
        }
    }
    host.onLettersInView = { first, last ->
        firstLetterInView = first
        lastLetterInView = last
        host.firstLetterInView = first
        host.lastLetterInView = last
    }
    host.onViewportHeight = { height ->
        if (viewportHeightDp != height) viewportHeightDp = height
        if (host.viewportHeightDp != height) host.viewportHeightDp = height
    }
    host.measureDensity = density
    host.density = densityValue
    host.railPlaces = railPlaces
    host.cellCount = cells.size
    host.nameCount = cells.sumOf { cell -> cell.names.size }
    remember(window) {
        PickerLayout.railOffset.f = { _, _, _, _, _, _, _, _, offset, height, _ ->
            /** First letter whose rows are in view. */
            val first: Int = host.firstLetterInView
            /** Last letter whose rows are in view. */
            val last: Int = host.lastLetterInView
            if (first < 0 || last < 0 || host.railPlaces.isEmpty() || host.density <= 0f) {
                offset
            } else {
                /** Target offset the rail follow rule asks for, in logical pixels. */
                val targetPx: Int = railOffsetShowingLetters(
                    firstInView = first,
                    lastInView = last,
                    places = host.railPlaces,
                    railOffsetPx = (offset * host.density).roundToInt(),
                    railHeightPx = (height * host.density).roundToInt().coerceAtLeast(1),
                )
                targetPx / host.density
            }
        }
        PickerLayout.railFoldInsert.f = { railTop, bandT, bandB, cellHeight, textInset, textHeight, _ ->
            if (bandB <= bandT || host.cellCount <= 0) {
                -1
            } else {
                /** First cell whose text touches the band, or -1. */
                var found: Int = -1
                for (at in 0 until host.cellCount) {
                    /** Top of this cell's text before any strip. */
                    val top: Float = railTop + at * cellHeight + textInset
                    if (top < bandB && top + textHeight > bandT) {
                        found = at
                        break
                    }
                }
                found
            }
        }
        PickerLayout.nameCount.f = { _ -> host.nameCount }
        true
    }
    LaunchedEffect(cells) {
        snapshotFlow { Triple(firstLetterInView, lastLetterInView, viewportHeightDp) }
            .distinctUntilChanged()
            .collect {
                window.state.folderPickerUnfolded.followRail()
                window.state.scope_AppWindow_folderPickerFoldedState?.followRail()
            }
    }
    /** Whether the strip has the keyboard, read here so a change draws the ring again. */
    val ringShown: Boolean = railFocused
    /** Letter the ring is on, read here for the same reason. */
    val ringLetter: String = railRingKey.orEmpty()
    handToWindow("folders") {
        window.folderNames.cells = cells
        window.folderNames.currentFolder = model.currentFolder
        window.folderNames.currentCellKey = currentCellKey
        window.folderNames.onSelectFolder = { folder -> actions.onSelectFolder(folder) }
        if (host.firstLetterInView != firstLetterInView) host.firstLetterInView = firstLetterInView
        if (host.lastLetterInView != lastLetterInView) host.lastLetterInView = lastLetterInView
        if (host.viewportHeightDp != viewportHeightDp) host.viewportHeightDp = viewportHeightDp
        window.state.pickerOpen.setIfChanged(pickerOpen)
        window.state.folderTitle.setIfChanged(model.folderTitle)
        /** Name the narrow header shows, the opened folder's own name or the library's while no folder is open. */
        val foldedName: String = if (model.sections.isNotEmpty()) {
            model.folderTitle
        } else {
            model.libraryName.takeIf { model.folderOpen }.orEmpty()
        }
        window.state.foldedTitle.setIfChanged(foldedName)
        window.state.foldedTitleProbe.setIfChanged(foldedName.ifEmpty { Environment.DIRECTORY_MUSIC })
        window.state.foldedTriggerShown.setIfChanged(model.sections.isNotEmpty() || model.folderOpen)
        window.state.libraryName.setIfChanged(model.libraryName)
        window.state.foldersHostDrawn.setIfChanged(true)
        window.state.folderPickerUnfolded.railAtEnd.setIfChanged(rightToLeft)
        window.state.folderPickerUnfolded.namesStartExtra.setIfChanged(namesStartExtra)
        /** Picker of the narrow window, present while the folder list stands in place of the songs. */
        val foldedPicker = window.state.scope_AppWindow_folderPickerFoldedState
        if (foldedPicker != null && pickerShown) {
            foldedPicker.railAtEnd.setIfChanged(rightToLeft)
            foldedPicker.namesStartExtra.setIfChanged(namesStartExtra)
        }
        window.state.currentFolder.setIfChanged(model.currentFolder.orEmpty())
        window.state.currentCell.setIfChanged(railCellContaining(model.sections, model.currentFolder))
        window.state.railCells.setIfChanged(slintRailCellsOf(model.sections))
        window.state.selectFolder.f = { folder -> actions.onSelectFolder(folder) }
        window.state.openFiles.f = { actions.onOpen() }
        window.state.foldersRailStop.setIfChanged(true)
        window.state.foldersRailFocused.setIfChanged(ringShown)
        window.state.foldersRailRingCell.setIfChanged(ringLetter)
        window.state.folderRailFocusChanged.f = { focused ->
            railFocused = focused
            if (focused && cells.none { cell -> cell.key == railRingKey }) {
                railRingKey = startFocus(
                    selectable = cells.map { true },
                    preferred = cells.indexOfFirst { cell -> cell.key == currentCellKey }.takeIf { at -> at >= 0 },
                )?.let { at -> cells[at].key }
            }
        }
        window.state.folderRailKey.f = { text ->
            if (!railFocused || cells.isEmpty()) {
                false
            } else {
                /** Command the key text asks of the rail, or null when it asks none. */
                val command: ListKeyCommand? = when (text) {
                    SLINT_RETURN, SLINT_SPACE -> KeyActivateRow
                    SLINT_UP -> KeyMoveList(ListMove.UP)
                    SLINT_DOWN -> KeyMoveList(ListMove.DOWN)
                    SLINT_HOME -> KeyMoveList(ListMove.HOME)
                    SLINT_END -> KeyMoveList(ListMove.END)
                    SLINT_PAGE_UP -> KeyMoveList(ListMove.PAGE_UP)
                    SLINT_PAGE_DOWN -> KeyMoveList(ListMove.PAGE_DOWN)
                    else -> if (text.length == 1) KeyJumpToLetter(text[0]) else null
                }
                if (command == null) {
                    false
                } else if (command == KeyActivateRow) {
                    /** Key of the rail cell to go to, or null when the ring is not on one. */
                    val key: String? = railRingKey
                    if (key == null) {
                        false
                    } else {
                        /** The picker on screen, folded or unfolded. */
                        val picker: FolderPickerPaneState? = if (window.state.unfolded.value) {
                            window.state.folderPickerUnfolded
                        } else {
                            window.state.scope_AppWindow_folderPickerFoldedState
                        }
                        picker?.chooseCell(key)
                        true
                    }
                } else {
                    /** Cell the ring moves to, or null when the command moves it nowhere. */
                    val moved: Int? = ringAfter(
                        command = command,
                        selectable = cells.map { true },
                        labels = cells.map { cell -> cell.label },
                        current = cells.indexOfFirst { cell -> cell.key == railRingKey }.takeIf { at -> at >= 0 },
                        page = WINDOW_RAIL_PAGE_CELLS,
                    )
                    if (moved != null) {
                        railRingKey = cells[moved].key
                    }
                    moved != null
                }
            }
        }
    }
}

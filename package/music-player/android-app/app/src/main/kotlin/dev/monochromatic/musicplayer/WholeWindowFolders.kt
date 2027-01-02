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
import androidx.activity.compose.BackHandler
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import dev.monochromatic.musicplayer.core.PlayerContentModel
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.generated.S_FolderRailCell
import kotlinx.coroutines.CoroutineScope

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

// What:     `fun wholeWindowFolders(window, model, pickerOpen, actions)` hands the folders over and takes the choice of one.
// Why:      The host knows the library and which folder is open.
//
// In TS you'd write (pseudocode):
// ```ts
// function wholeWindowFolders(window, model, pickerOpen, actions): void { useEffect(() => { /* write each property that differs */ }); }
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
    /** Whether the window is narrow enough that the picker stands in place of the songs, by the window's own width. */
    val narrow: Boolean = !window.state.unfolded.value
    println("WOF narrow=$narrow pickerOpen=$pickerOpen sections=${model.sections.size} assigned=${window.state.assignedWidth.value}")
    /** The picker on the narrow window is closed by Back, as on the hand-written cover. */
    BackHandler(enabled = pickerOpen && narrow && model.sections.isNotEmpty()) {
        println("WOF BACK fired")
        actions.onToggleFolderPicker()
    }
    window.folderNames.scroll = scroll
    window.folderNames.scope = scope
    SideEffect {
        window.folderNames.cells = cells
        window.folderNames.currentFolder = model.currentFolder
        window.folderNames.currentCellKey = currentCellKey
        window.folderNames.onSelectFolder = { folder -> actions.onSelectFolder(folder) }
        window.state.pickerOpen.setIfChanged(pickerOpen)
        window.state.folderTitle.setIfChanged(model.folderTitle)
        window.state.foldedTitle.setIfChanged(
            if (model.sections.isNotEmpty()) model.folderTitle else model.libraryName.takeIf { model.folderOpen }.orEmpty(),
        )
        window.state.libraryName.setIfChanged(model.libraryName)
        window.state.foldersHostDrawn.setIfChanged(true)
        window.state.currentFolder.setIfChanged(model.currentFolder.orEmpty())
        window.state.currentCell.setIfChanged(railCellContaining(model.sections, model.currentFolder))
        window.state.railCells.setIfChanged(slintRailCellsOf(model.sections))
        window.state.togglePicker.f = { _ -> actions.onToggleFolderPicker() }
        window.state.selectFolder.f = { folder -> actions.onSelectFolder(folder) }
        window.state.openFiles.f = { actions.onOpen() }
    }
}

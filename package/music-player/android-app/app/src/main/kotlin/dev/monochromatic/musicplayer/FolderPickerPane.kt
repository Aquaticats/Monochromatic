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

/** Height of one rail cell in dp, which the shared rail layout uses for its rows. */
private val RAIL_CELL_SIZE: Dp = 48.dp

/** Number of rail cells that Page up and Page down move the rail's keyboard ring by. */
private const val RAIL_PAGE_CELLS: Int = 8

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
/** Returns the tapped cell's key when a tap is pending, otherwise the key of the current folder's cell. */
internal fun railHighlightKey(tappedKey: String?, currentKey: String?): String? = tappedKey ?: currentKey

// What:     `internal fun firstNameForCell(sections, cellKey): String?` returns the first folder under a cell.
// Why:      A rail tap scrolls the names to this name, so the list lands on the cell's first folder.
//
// In TS you'd write (pseudocode):
// ```ts
// function firstNameForCell(sections: RailSection[], cellKey: string): string | undefined {
//   return cellsInOrder(sections).find(cell => cell.key === cellKey)?.names[0];
// }
// ```
/** Returns the first folder name under the cell with the key, or null when no such cell has a name. */
internal fun firstNameForCell(sections: List<RailSection>, cellKey: String): String? =
    cellsInOrder(sections).firstOrNull { cell -> cell.key == cellKey }?.names?.firstOrNull()

// What:     `internal fun itemIndexForCell(sections, cellKey): Int?` gives the list position of one cell.
// Why:      The names list uses one item per cell, so this index is what the list scrolls to.
//
// In TS you'd write (pseudocode):
// ```ts
// function itemIndexForCell(sections: RailSection[], cellKey: string | null): number | undefined {
//   const index = cellsInOrder(sections).findIndex(cell => cell.key === cellKey);
//   return index < 0 ? undefined : index;
// }
// ```
/** Returns the list position of the cell with the key, or null when no cell has that key. */
internal fun itemIndexForCell(sections: List<RailSection>, cellKey: String?): Int? {
    /** Position of the cell in the flat cell list, or -1 when the key is unknown. */
    val index: Int = cellsInOrder(sections).indexOfFirst { cell -> cell.key == cellKey }
    if (index < 0) {
        return null
    }
    return index
}

// What:     `internal fun itemIndexForFolder(sections, folder): Int?` gives the list position of a folder's cell.
// Why:      The picker opens on the current folder and scrolls to a rail cell's first name through this lookup.
//
// In TS you'd write (pseudocode):
// ```ts
// function itemIndexForFolder(sections: RailSection[], folder: string | null): number | undefined {
//   return itemIndexForCell(sections, cellKeyForFolder(sections, folder));
// }
// ```
/** Returns the list position of the cell that lists the folder, or null when no cell lists it. */
internal fun itemIndexForFolder(sections: List<RailSection>, folder: String?): Int? =
    itemIndexForCell(sections, cellKeyForFolder(sections, folder))

/** Test tag of the rule beside the letter rail, which stands only with letters. */
internal const val RAIL_BOUNDARY_TAG: String = "rail-boundary"

// What:     `internal const val FOLDER_PICKER_TAG: String = "folder-picker"` names the folder browser's own row.
// Why:      D83 forbids a message from resizing the folder browser, so a wiring case measures the row that holds the
//           letter rail and the folder names, not one name inside it, because a name keeps its place when the row loses
//           height.
//
// In TS you'd write (pseudocode):
// ```ts
// const FOLDER_PICKER_TAG = "folder-picker";
// ```
/** Test tag of the folder picker's own row, whose bounds the no-resize rule holds (D83). */
internal const val FOLDER_PICKER_TAG: String = "folder-picker"

// What:     `@Composable private fun emptyFolderPicker(modifier)` draws the picker's place while it lists no folder.
// Why:      The place keeps its size, so nothing around it moves when folders arrive.
//
// In TS you'd write (pseudocode):
// ```ts
// function emptyFolderPicker({ modifier }: { modifier: Modifier }): UIElement;
// ```
/**
 * Draws an empty box in the picker's place, which holds nothing to focus or to read.
 *
 * A key chord may have asked one of the two lists to take focus. Neither exists here, so the request is dropped;
 * kept, it would move focus by itself when folders arrive later.
 *
 * @param modifier outer modifier of the picker
 */
@Composable
private fun emptyFolderPicker(modifier: Modifier) {
    // What:     `HostKeyLocalFocusRequest.current` reads a value the host hands down the tree without a parameter.
    // Why:      It names the list a focus chord asked for, which the lists themselves serve while they exist.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = useContext(FocusRequestContext);
    // ```
    /** Pending request to move focus into a list. */
    val request: HostKeyZone? = HostKeyLocalFocusRequest.current
    /** Clears the pending request once it was dealt with. */
    val handled: () -> Unit = HostKeyLocalFocusHandled.current
    // What:     `LaunchedEffect(request)` runs its block after drawing, and again when `request` changes.
    // Why:      A request is cleared outside of drawing, as the lists do it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { if (request === "folders" || request === "names") handled(); }, [request]);
    // ```
    LaunchedEffect(request) {
        if (request == HostKeyZone.FOLDERS || request == HostKeyZone.NAMES) {
            handled()
        }
    }
    Box(modifier = modifier.fillMaxSize().testTag(FOLDER_PICKER_TAG))
}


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
        // The whole window builds both layouts; only the one on screen draws,
        // so the two copies never share one scroll state.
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

// What:     `@Composable fun folderPickerPane(...)` draws the generated folder picker behind the app's host functions.
// Why:      The shared Slint component draws the rail and shared rows, while the app hosts the lazy list and keyboard.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderPickerPane(props: { sections: RailSection[]; currentFolder: string | null;
//   onSelectFolder(name: string): void; modifier?: Modifier }): UIElement;
// ```
/**
 * Draws the folder picker: a one-column letter rail on the left and wrapped folder names on the right.
 *
 * The names list opens at the current folder's cell, and a rail tap scrolls it to that cell's first name.
 * The picker takes its height from the parent, so the caller sets the height through `modifier`.
 *
 * @param sections rail model built from the library folder names
 * @param currentFolder folder shown as current, or null when none is selected
 * @param onSelectFolder invoked with the folder name when a name is tapped
 * @param modifier outer modifier applied to the picker row
 */
@Composable
fun folderPickerPane(
    sections: List<RailSection>,
    currentFolder: String?,
    onSelectFolder: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    if (sections.isEmpty()) {
        emptyFolderPicker(modifier = modifier)
        return
    }
    /** Flat rail cells in rail order. */
    val cells: List<RailCell> = remember(sections) { cellsInOrder(sections) }
    /** Key of the cell listing the current folder, for highlight and opening. */
    val currentCellKey: String? = remember(sections, currentFolder) { cellKeyForFolder(sections, currentFolder) }
    /** Scroll position kept across a turned screen. */
    val scroll: FolderNamesScroll = rememberSaveable(saver = FolderNamesScroll.SAVER) { FolderNamesScroll() }
    /** Scope that runs rail-tap scroll animations. */
    val scope = rememberCoroutineScope()
    /** Host values shared between the wrapper and the generated app interface. */
    val host = remember { FolderNamesHost(cells, currentFolder, currentCellKey) }
    /** App drawing of the shared names component. */
    val app: FolderNamesApp = remember(host) { GeneratedFolderNamesApp(host) }
    /** Generated folder picker state, kept across redraws. */
    val state: FolderPickerPaneState = remember(app) {
        FolderPickerPaneState(folderNamesApp = app).apply {
            hostList.init(true)
            selectFolder.f = { name -> host.onSelectFolder(name) }
            namePointerEvent.f = { name, kind -> }
            focused.f = { }
            pageRows.f = { }
        }
    }
    /** Density of the window, for lengths and pixels. */
    val density = LocalDensity.current
    /** Whether the last input was a keyboard, which shows the shared focus rings. */
    val keyboardInput: Boolean = LocalInputModeManager.current.inputMode == InputMode.Keyboard
    /** True when the window reads right to left, so the rail stands at the pane's end edge. */
    val rightToLeft: Boolean = LocalLayoutDirection.current == LayoutDirection.Rtl
    /** Width the light-mode rail boundary takes before the names; dark mode draws no boundary. */
    val namesStartExtra: Float = if (isPlayerInDarkTheme()) 0f else 1f
    /** Pixels per dp. */
    val densityValue: Float = density.density
    /** Hinge band of tabletop posture in window pixels, or null. */
    val tabletopBand: TabletopBand? = LocalTabletopBand.current
    /** End clearance of the pane beside an upright fold, in dp. */
    val endClearance: Float = LocalPaneEndClearance.current.value
    /** Room under the list for the round deck button in a short window, in dp. */
    val deckClearance: Float = deckButtonClearance().value
    /** The app's four saved text sizes, shared with the generated screen. */
    val appTextSizes = LocalAppTextSizes.current
    /** First letter whose rows touch the viewport, or -1. */
    var firstLetterInView: Int by remember { mutableIntStateOf(-1) }
    /** Last letter whose rows touch the viewport, or -1. */
    var lastLetterInView: Int by remember { mutableIntStateOf(-1) }
    /** Height of the names viewport in dp. */
    var viewportHeightDp: Float by remember { mutableFloatStateOf(0f) }
    /** Focus state of the letter rail as one keyboard stop. */
    val railZone: ListZoneState = rememberListZone(HostKeyZone.FOLDERS)
    /** Key of the rail cell the keyboard ring is on, or null before it starts. */
    var railRingKey: String? by remember { mutableStateOf<String?>(null) }
    /** Launched effect placed below starts the rail ring on the current cell when focus arrives. */
    LaunchedEffect(railZone.focused) {
        if (railZone.focused && cells.none { cell -> cell.key == railRingKey }) {
            railRingKey = startFocus(
                selectable = cells.map { true },
                preferred = cells.indexOfFirst { cell -> cell.key == currentCellKey }.takeIf { at -> at >= 0 },
            )?.let { at -> cells[at].key }
        }
    }
    /** Height of one rail cell in pixels. */
    val cellHeightPx: Int = with(density) { RAIL_CELL_SIZE.roundToPx() }
    /** Drawn rail cell places in pixels. */
    val railPlaces: List<RailLetterPlace> = remember(cells, cellHeightPx) {
        cells.indices.map { at ->
            RailLetterPlace(topPx = at * cellHeightPx, bottomPx = (at + 1) * cellHeightPx)
        }
    }
    /** Shared rail cell records, with the first cell of every later section marked. */
    val railCells: List<S_FolderRailCell> = remember(sections) {
        buildList {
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
    }
    /** Top of the lying fold's band in dp, or zero when none crosses. */
    val bandTop: Float = tabletopBand?.topPx?.div(densityValue) ?: 0f
    /** Bottom of the lying fold's band in dp, or zero when none crosses. */
    val bandBottom: Float = tabletopBand?.bottomPx?.div(densityValue) ?: 0f
    host.scroll = scroll
    host.scope = scope
    host.onSelectFolder = onSelectFolder
    host.onLettersInView = { first, last ->
        firstLetterInView = first
        lastLetterInView = last
    }
    host.onViewportHeight = { height ->
        if (viewportHeightDp != height) viewportHeightDp = height
    }
    host.measureDensity = density
    host.density = densityValue
    host.railPlaces = railPlaces
    host.firstLetterInView = firstLetterInView
    host.lastLetterInView = lastLetterInView
    host.cellCount = cells.size
    host.nameCount = cells.sumOf { cell -> cell.names.size }
    remember(state) {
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
    SideEffect {
        if (host.cells != cells) host.cells = cells
        if (host.currentFolder != currentFolder) host.currentFolder = currentFolder
        if (host.currentCellKey != currentCellKey) host.currentCellKey = currentCellKey
        if (host.viewportHeightDp != viewportHeightDp) host.viewportHeightDp = viewportHeightDp
        if (state.cells.value != railCells) state.cells.value = railCells
        /** Folder shown as current. */
        val folder: String = currentFolder.orEmpty()
        if (state.currentFolder.value != folder) state.currentFolder.value = folder
        /** Key of the current folder's rail cell. */
        val key: String = currentCellKey.orEmpty()
        if (state.currentCell.value != key) state.currentCell.value = key
        if (state.bottomInset.value != deckClearance) state.bottomInset.value = deckClearance
        if (state.endClearance.value != endClearance) state.endClearance.value = endClearance
        if (state.railAtEnd.value != rightToLeft) state.railAtEnd.value = rightToLeft
        if (state.namesStartExtra.value != namesStartExtra) state.namesStartExtra.value = namesStartExtra
        if (state.bandTop.value != bandTop) state.bandTop.value = bandTop
        if (state.bandBottom.value != bandBottom) state.bandBottom.value = bandBottom
        /** Key of the rail cell holding the ring. */
        val ringCell: String = railRingKey.orEmpty()
        if (state.railRingCell.value != ringCell) state.railRingCell.value = ringCell
        if (state.railFocused.value != railZone.focused) state.railFocused.value = railZone.focused
        if (Focus.ringVisible.value != keyboardInput) Focus.ringVisible.value = keyboardInput
        state.selectFolder.f = { name -> onSelectFolder(name) }
        if (TextSize.paneTitle.value != appTextSizes.paneTitleSp.toFloat()) {
            TextSize.paneTitle.value = appTextSizes.paneTitleSp.toFloat()
        }
        if (TextSize.groupHeading.value != appTextSizes.groupHeadingSp.toFloat()) {
            TextSize.groupHeading.value = appTextSizes.groupHeadingSp.toFloat()
        }
        if (TextSize.folderName.value != appTextSizes.folderNameSp.toFloat()) {
            TextSize.folderName.value = appTextSizes.folderNameSp.toFloat()
        }
        if (TextSize.trackTitle.value != appTextSizes.trackTitleSp.toFloat()) {
            TextSize.trackTitle.value = appTextSizes.trackTitleSp.toFloat()
        }
    }
    LaunchedEffect(state, firstLetterInView, lastLetterInView, viewportHeightDp, cells) {
        state.followRail()
    }
    Box(
        modifier = modifier
            .fillMaxSize()
            .testTag(FOLDER_PICKER_TAG)
            .listZone(zone = HostKeyZone.FOLDERS, state = railZone) { command ->
                if (command == KeyActivateRow) {
                    railRingKey?.let { key -> state.chooseCell(key) }
                    return@listZone railRingKey != null
                }
                /** Cell the ring moves to, or null when the command does not move it. */
                val moved: Int? = ringAfter(
                    command = command,
                    selectable = cells.map { true },
                    labels = cells.map { cell -> cell.label },
                    current = cells.indexOfFirst { cell -> cell.key == railRingKey }.takeIf { at -> at >= 0 },
                    page = RAIL_PAGE_CELLS,
                )
                if (moved != null) {
                    railRingKey = cells[moved].key
                }
                moved != null
            },
    ) {
        // The picker is an area beside the hand-written player controls, so Tab hands on at its edges.
        CompositionLocalProvider(LocalSlintFocusWholeWindow provides false) {
            // The picker sits inside the hand-written screen, so its colours follow that screen's Material scheme.
            generatedScreenHost(reducedMotionProperty = state.reducedMotion, fromMaterialScheme = true) {
                FolderPickerPane(state, Modifier.fillMaxSize())
            }
        }
    }
}

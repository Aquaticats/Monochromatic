// What:     `package dev.monochromatic.musicplayer` places the folder picker beside the other player composables.
// Why:      The picker is a stateless composable that screens import without reaching into MainActivity.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `core` bring in the rail section and cell models built by `railFor`.
// Why:      The picker draws the rail and names from the same model the library index produces.
//
// In TS you'd write (pseudocode):
// ```ts
// import { RailCell, RailSection } from "core/FolderRail";
// ```
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.RailSection
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop
import dev.monochromatic.musicplayer.rail.RailLetterPlace
import dev.monochromatic.musicplayer.rail.railOffsetShowingLetters

// What:     `import androidx.compose.ui.platform.testTag` puts a name on a composable's node that a test can search
//           for.
// Why:      The folder browser has no other handle a wiring case can measure, and D83 names it beside the track
//           list, so the case holds its bounds through this name while a message floats over the page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { testTag } from "compose/ui/platform";
// ```
import androidx.compose.ui.platform.testTag

// What:     Imports from `androidx.compose.foundation` bring in layout, lazy list, scrolling, selection,
//           and background helpers.
// Why:      The rail scrolls on its own, the names list is lazy, and every target is selectable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LazyColumn, verticalScroll, selectable } from "compose/foundation";
// ```
import androidx.compose.animation.core.tween
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.selectable
import androidx.compose.foundation.selection.selectableGroup
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.verticalScroll

// What:     Imports from `androidx.compose.material3` and `runtime` bring in the theme accessor, text,
//           and the coroutine scope used to animate the list.
// Why:      Colors and type come from the Material roles, and a rail tap launches one scroll animation.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MaterialTheme, Text } from "material3";
// ```
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.ui.focus.focusProperties
import dev.monochromatic.musicplayer.core.FocusRingPlacement
import dev.monochromatic.musicplayer.core.ringAfter
import dev.monochromatic.musicplayer.core.startFocus
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.foundation.layout.Column
import dev.monochromatic.musicplayer.core.HostKeyZone
import dev.monochromatic.musicplayer.core.KeyActivateRow
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity

// What:     Imports from `androidx.compose.ui` bring in modifiers, alignment, geometry, colors, and semantics.
// Why:      The indicator is drawn in the draw phase, and each target publishes radio-button semantics.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Modifier, Color, Offset, Size } from "compose/ui";
// ```
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.launch

// What:     `private val RAIL_WIDTH: Dp = 48.dp` is the width of the letter rail column.
// Why:      One 48dp cell fills the column, so the rail is exactly one touch target wide, and the cell's focus ring
//           lies just inside its edge (D120) because the scrolling column clips anything outside it.
//
// In TS you'd write (pseudocode):
// ```ts
// const RAIL_WIDTH = 48;
// ```
/** Width of the letter rail column: one minimum touch target; the focus ring of a cell lies inside the cell. */
private val RAIL_WIDTH: Dp = 48.dp

// What:     `private val RAIL_CELL_SIZE: Dp = 48.dp` is the side of each rail cell.
// Why:      Every rail cell stays a 48dp target so it meets the touch-target minimum.
//
// In TS you'd write (pseudocode):
// ```ts
// const RAIL_CELL_SIZE = 48;
// ```
/** Side length of one rail cell, which is also its minimum touch target. */
private val RAIL_CELL_SIZE: Dp = 48.dp

// What:     `private val RAIL_HIGHLIGHT_SIZE: Dp = 32.dp` is the diameter of the current cell's circle.
// Why:      The circle sits inside the 48dp cell and leaves room for the touch target around it.
//
// In TS you'd write (pseudocode):
// ```ts
// const RAIL_HIGHLIGHT_SIZE = 32;
// ```
/** Diameter of the circle behind the rail label of the current folder's cell. */
private val RAIL_HIGHLIGHT_SIZE: Dp = 32.dp

// What:     `private val SECTION_HAIRLINE_HEIGHT: Dp = 1.dp` is the thickness of the rule between sections.
// Why:      A hairline separates writing systems without adding a heavier divider to the rail.
//
// In TS you'd write (pseudocode):
// ```ts
// const SECTION_HAIRLINE_HEIGHT = 1;
// ```
/** Thickness of the hairline drawn between writing-system sections of the rail. */
private val SECTION_HAIRLINE_HEIGHT: Dp = 1.dp

// What:     `private val RAIL_BOUNDARY_WIDTH: Dp = 1.dp` is the thickness of the rule between the rail and the names.
// Why:      D34 specifies a one-pixel rule so the letter targets read as separate from the folder names.
//
// In TS you'd write (pseudocode):
// ```ts
// const RAIL_BOUNDARY_WIDTH = 1;
// ```
/** Width of the vertical rule drawn between the letter rail and the folder names in light mode. */
private val RAIL_BOUNDARY_WIDTH: Dp = 1.dp

/** Number of rail cells that Page up and Page down move the focus ring by. */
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

// What:     `@Composable fun folderPickerPane(...)` draws the letter rail beside the wrapped folder names.
// Why:      The caller owns the library and the current folder, so the picker stays stateless and previewable.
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
    // What:     `sections.isEmpty()` is true when there is no folder to list, and `return` ends the function there.
    // Why:      A rail and a names list that hold nothing would still be composed as scrolling, focusable areas,
    //           which a screen reader, Tab and a switch stop on without anything to say. So neither is composed at all.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (sections.length === 0) return <emptyFolderPicker modifier={modifier} />;
    // ```
    if (sections.isEmpty()) {
        emptyFolderPicker(modifier = modifier)
        return
    }
    /** Flat list of every cell, in rail order. */
    val cells: List<RailCell> = remember(sections) { cellsInOrder(sections) }
    /** Key of the cell listing the current folder, used for the rail highlight and the opening scroll. */
    val currentCellKey: String? = remember(sections, currentFolder) { cellKeyForFolder(sections, currentFolder) }
    // What:     `rememberSaveable` keeps a value across a screen built anew, such as after a rotation.
    // Why:      The names list comes back showing what it showed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const scroll = useSessionStorage(() => new FolderNamesScroll());
    // ```
    /** Scroll position of the names list, which a rail tap moves. */
    val scroll: FolderNamesScroll = rememberSaveable(saver = FolderNamesScroll.SAVER) { FolderNamesScroll() }
    /** Coroutine scope that runs the scroll animation started by a rail tap. */
    val scope = rememberCoroutineScope()
    /** Cell the user last tapped on the rail, forgotten when the current folder changes. */
    val tappedCellKey = remember(currentFolder) { mutableStateOf<String?>(null) }
    /** First letter whose heading or names are in view, or -1 before the list lays out. */
    var firstLetterInView: Int by remember { mutableIntStateOf(-1) }
    /** Last letter whose heading or names are in view, or -1 before the list lays out. */
    var lastLetterInView: Int by remember { mutableIntStateOf(-1) }
    /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
    val tabletopBand: TabletopBand? = LocalTabletopBand.current
    // What:     `val railHop` holds where the rail's labels laid out, and the strip they need (E3).
    // Why:      The rail is an ordinary scrolling column, so each cell's label reports its own window bounds and the
    //           holder answers the strip from them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const railHop = useMemo(() => new TabletopChildHop(), []);
    // ```
    /** Where the rail's labels laid out, and the strip the rail opens at the hinge band. */
    val railHop = remember { TabletopChildHop() }
    /** The strip the rail opens, recomputed only when the labels' own bounds change it. */
    val railHopHop: TabletopRowHop by remember(railHop, tabletopBand) { derivedStateOf { railHop.hop(tabletopBand) } }
    Row(modifier = modifier.fillMaxSize().testTag(FOLDER_PICKER_TAG)) {
        letterRail(
            sections = sections,
            currentCellKey = railHighlightKey(tappedKey = tappedCellKey.value, currentKey = currentCellKey),
            hop = railHopHop,
            boundsOf = railHop,
            firstLetterInView = firstLetterInView,
            lastLetterInView = lastLetterInView,
            namesMovingByRailTap = scroll.movingByRailTap,
            onCellSelected = { cellKey ->
                tappedCellKey.value = cellKey
                scope.launch { scroll.jumpTo(cellKey) }
            },
        )
        // What:     The light-mode rail boundary is a one-pixel rule in the outline-variant role.
        // Why:      D34 keeps a visible rail line in light mode, and the dark theme keeps its stable black surfaces.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!dark) rail.append(<div style={{ width: 1, background: scheme.outlineVariant }} />);
        // ```
        if (!isPlayerInDarkTheme()) {
            Box(
                modifier = Modifier
                    .testTag(RAIL_BOUNDARY_TAG)
                    .width(RAIL_BOUNDARY_WIDTH)
                    .fillMaxHeight()
                    .background(MaterialTheme.colorScheme.outlineVariant),
            )
        }
        folderNameList(
            cells = cells,
            currentFolder = currentFolder,
            currentCellKey = currentCellKey,
            scroll = scroll,
            onSelectFolder = onSelectFolder,
            onLettersInView = { first, last ->
                firstLetterInView = first
                lastLetterInView = last
            },
            modifier = Modifier.weight(1f),
        )
    }
}

// What:     `@Composable private fun letterRail(...)` draws the one-column rail of writing-system cells.
// Why:      The rail scrolls on its own with no scrollbar, and a hairline separates each writing system.
//
// In TS you'd write (pseudocode):
// ```ts
// function letterRail(props: { sections: RailSection[]; currentCellKey: string | null;
//   onCellSelected(key: string): void }): UIElement;
// ```
/**
 * Draws the rail column, with a hairline before every section after the first.
 *
 * The rail is one keyboard focus stop. While it holds focus a focus ring marks one cell, the arrow, Home, End and
 * page keys move the ring, a typed letter jumps to the first cell with that glyph, and Enter does what a tap on the
 * cell does. The cells themselves take no focus, so Tab passes the rail in one step (D106).
 */
@Composable
private fun letterRail(
    sections: List<RailSection>,
    currentCellKey: String?,
    hop: TabletopRowHop,
    boundsOf: TabletopChildHop,
    firstLetterInView: Int,
    lastLetterInView: Int,
    namesMovingByRailTap: Boolean,
    onCellSelected: (String) -> Unit,
) {
    /** Focus state of the rail as one list. */
    val zone: ListZoneState = rememberListZone(HostKeyZone.FOLDERS)
    /** Every cell in rail order, which is the order the ring walks. */
    val cells: List<RailCell> = remember(sections) { cellsInOrder(sections) }
    /** Key of the cell the focus ring is on, or null when the ring has not started. */
    var ringKey: String? by remember { mutableStateOf<String?>(null) }
    /** Scroll position of the rail column, which the follow rule moves. */
    val railScroll: ScrollState = rememberScrollState()
    /** Height of the rail's visible part in pixels, or 0 before layout. */
    var railHeightPx: Int by remember { mutableIntStateOf(0) }
    /** Whether a finger or mouse button is down on the rail now, which holds the rail still. */
    var railPressed: Boolean by remember { mutableStateOf(false) }
    /** Whether the rail has taken its opening place, before which the rule jumps without a glide. */
    var railPlaced: Boolean by remember { mutableStateOf(false) }
    /** Whether the rail already stands at the offset the last applied rule answer asked for. */
    var railSettled: Boolean by remember { mutableStateOf(false) }
    /** Whether names changed while a finger held the rail, so the rail must catch up on release. */
    var catchUpAfterRelease: Boolean by remember { mutableStateOf(false) }
    /** Whether names were gliding from a rail tap when last composed, so arrival applies the rule again. */
    var wasGlidingFromRailTap: Boolean by remember { mutableStateOf(false) }
    /** Follow inputs last taken in, so a release that changed none of them leaves a hand-scrolled rail alone. */
    var lastFollowInput: RailFollowInput? by remember { mutableStateOf<RailFollowInput?>(null) }
    /** Density of the screen, which turns cell and hairline sizes into pixels. */
    val density = LocalDensity.current
    /** Height of one rail cell in pixels. */
    val cellHeightPx: Int = with(density) { RAIL_CELL_SIZE.roundToPx() }
    /** Height of the hairline between two writing systems in pixels. */
    val hairlinePx: Int = with(density) { SECTION_HAIRLINE_HEIGHT.roundToPx() }
    /** First cell index of each section after the first, before which a hairline stands. */
    val sectionStarts: Set<Int> = remember(cells) {
        sections.drop(1).map { section ->
            cells.indexOfFirst { listed -> listed.key == section.cells.first().key }
        }.toSet()
    }
    // What:     `railPlaces` is the drawn position of every rail cell in the rail's own content pixels.
    // Why:      Section hairlines and the strip the hinge band inserts change each cell's place, so the rule takes
    //           the cells' drawn positions instead of multiplying an index by a cell height.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const railPlaces = cells.map((cell, at) => ({ top: layoutTop(at) + hop.shiftOf(at), bottom: ... }));
    // ```
    /** Drawn top and bottom of every rail cell in rail content pixels, hairlines and tabletop strip included. */
    val railPlaces: List<RailLetterPlace> = remember(cells, sectionStarts, cellHeightPx, hairlinePx, hop) {
        /** Top of the next child the column lays out, before the hinge strip moves it. */
        var layoutTopPx = 0
        cells.indices.map { at ->
            if (at in sectionStarts) {
                layoutTopPx += hairlinePx
            }
            /** Top of this cell once the tabletop strip moves it. */
            val drawnTopPx = layoutTopPx + hop.shiftOf(at)
            layoutTopPx += cellHeightPx
            RailLetterPlace(topPx = drawnTopPx, bottomPx = drawnTopPx + cellHeightPx)
        }
    }
    // What:     `followInput` groups every value the rule depends on, so the effect restarts only when one changes.
    // Why:      Rail scrolling itself does not change this value, so the rail can animate without restarting itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const followInput = {
    //   first: firstLetterInView, last: lastLetterInView, places: railPlaces, height: railHeightPx
    // };
    // ```
    /** Everything the follow rule reads besides the current rail offset. */
    val followInput = RailFollowInput(
        firstInView = firstLetterInView,
        lastInView = lastLetterInView,
        places = railPlaces,
        railHeightPx = railHeightPx,
    )
    // What:     `LaunchedEffect` restarts its block when its keys change and cancels the old run, like a `useEffect`
    //           cleanup. `animateScrollTo` is a suspend call that glides the rail's scroll state.
    // Why:      The rule runs on every names change, rail tap arrival, resize, new library and release after a press,
    //           and cancels a glide when a finger lands on the rail.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // useEffect(() => { follow(); return () => cancelGlide(); }, [followInput, namesMovingByRailTap, railPressed]);
    // ```
    LaunchedEffect(followInput, namesMovingByRailTap, railPressed) {
        /** Whether a rail tap's glide arrived since the last composition of this effect. */
        val glideArrived: Boolean = wasGlidingFromRailTap && !namesMovingByRailTap
        wasGlidingFromRailTap = namesMovingByRailTap
        if (namesMovingByRailTap) {
            return@LaunchedEffect
        }
        /** Whether the names or rail geometry changed since the last time the effect took them in. */
        val inputChanged: Boolean = followInput != lastFollowInput
        if (railPressed) {
            if (inputChanged) {
                lastFollowInput = followInput
            }
            if (inputChanged || (railPlaced && !railSettled)) {
                catchUpAfterRelease = true
            }
            return@LaunchedEffect
        }
        /** Whether this run of the effect has a reason to move or place the rail. */
        val shouldApply: Boolean = inputChanged || glideArrived || !railPlaced || catchUpAfterRelease
        if (!shouldApply) {
            return@LaunchedEffect
        }
        lastFollowInput = followInput
        catchUpAfterRelease = false
        if (followInput.railHeightPx <= 0 || followInput.firstInView < 0 || followInput.lastInView < 0) {
            return@LaunchedEffect
        }
        /** Offset the pure rule asks for. */
        val targetOffsetPx: Int = railOffsetShowingLetters(
            firstInView = followInput.firstInView,
            lastInView = followInput.lastInView,
            places = followInput.places,
            railOffsetPx = railScroll.value,
            railHeightPx = followInput.railHeightPx,
        )
        if (targetOffsetPx == railScroll.value) {
            railPlaced = true
            railSettled = true
            return@LaunchedEffect
        }
        if (!railPlaced) {
            railScroll.scrollTo(targetOffsetPx)
            railPlaced = true
            railSettled = true
        } else {
            railSettled = false
            railScroll.animateScrollTo(targetOffsetPx, tween(durationMillis = MODE_SLIDE_MILLIS))
            railSettled = true
        }
    }
    LaunchedEffect(zone.focused) {
        if (zone.focused && cells.none { cell -> cell.key == ringKey }) {
            ringKey = startFocus(
                selectable = cells.map { true },
                preferred = cells.indexOfFirst { cell -> cell.key == currentCellKey }.takeIf { at -> at >= 0 },
            )?.let { at -> cells[at].key }
        }
    }
    Column(
        modifier = Modifier
            .width(RAIL_WIDTH)
            .fillMaxHeight()
            .onGloballyPositioned { coordinates -> railHeightPx = coordinates.size.height }
            .pointerInput(Unit) {
                awaitPointerEventScope {
                    while (true) {
                        /** Pointer event on the rail, seen before the scroll column handles it. */
                        val event = awaitPointerEvent(PointerEventPass.Initial)
                        railPressed = event.changes.any { change -> change.pressed }
                    }
                }
            }
            .verticalScroll(railScroll)
            .selectableGroup()
            .listZone(zone = HostKeyZone.FOLDERS, state = zone) { command ->
                if (command == KeyActivateRow) {
                    ringKey?.let { key -> onCellSelected(key) }
                    return@listZone ringKey != null
                }
                /** Cell the ring moves to, or null when the command does not move it. */
                val moved: Int? = ringAfter(
                    command = command,
                    selectable = cells.map { true },
                    labels = cells.map { cell -> cell.label },
                    current = cells.indexOfFirst { cell -> cell.key == ringKey }.takeIf { at -> at >= 0 },
                    page = RAIL_PAGE_CELLS,
                )
                if (moved != null) {
                    ringKey = cells[moved].key
                }
                moved != null
            },
        horizontalAlignment = Alignment.CenterHorizontally,
    ) {
        sections.forEachIndexed { sectionIndex, section ->
            if (sectionIndex > 0) {
                /** Position of the section's first cell, which its hairline follows past the hinge band (E3). */
                val firstCellAt: Int = cells.indexOfFirst { listed -> listed.key == section.cells.first().key }
                Box(
                    modifier = Modifier
                        .fillMaxWidth()
                        .tabletopRowOffset(child = firstCellAt, hop = hop)
                        .height(SECTION_HAIRLINE_HEIGHT)
                        .background(MaterialTheme.colorScheme.outlineVariant),
                )
            }
            section.cells.forEach { cell ->
                // What:     The rail's cells are numbered across its sections, which is how the strip names the cell
                //           it starts above (E3).
                // Why:      The rail opens its strip above one cell, and every cell after it follows whole.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const at = cells.indexOfCell(cell);
                // <div style={{ position: "relative", top: hop.shiftOf(at) }}><RailCell ... /></div>
                // ```
                /** Position of this cell among all the rail's cells, across sections. */
                val at: Int = cells.indexOfFirst { listed -> listed.key == cell.key }
                Box(modifier = Modifier.tabletopRowOffset(child = at, hop = hop)) {
                    railCellTarget(
                        cell = cell,
                        selected = cell.key == currentCellKey,
                        ringed = zone.focused && cell.key == ringKey,
                        boundsOf = boundsOf,
                        cellIndex = at,
                        hop = hop,
                        onClick = { onCellSelected(cell.key) },
                    )
                }
            }
        }
    }
}

// What:     `private data class RailFollowInput` groups the names-side values the rail follow rule reads.
// Why:      Equality on one value lets the effect tell a changed names view from a recomposition that changed none.
//
// In TS you'd write (pseudocode):
// ```ts
// type RailFollowInput = { firstInView: number; lastInView: number; places: RailLetterPlace[]; railHeightPx: number };
// ```
/** Everything the follow rule reads besides the rail's own scroll offset. */
private data class RailFollowInput(
    /** First letter whose heading or names are in view. */
    val firstInView: Int,
    /** Last letter whose heading or names are in view. */
    val lastInView: Int,
    /** Drawn top and bottom of every rail cell in rail content pixels. */
    val places: List<RailLetterPlace>,
    /** Height of the rail's visible part in pixels. */
    val railHeightPx: Int,
)

// What:     `@Composable private fun railCellTarget(...)` draws one 48dp rail cell.
// Why:      The current folder's cell gets a circle and a graded label, which is a second channel besides color.
//
// In TS you'd write (pseudocode):
// ```ts
// function railCellTarget(props: { cell: RailCell; selected: boolean; onClick(): void }): UIElement;
// ```
/**
 * Draws one rail label, highlighted with a circle and grade 150 text when it is the current cell.
 *
 * The cell takes no keyboard focus of its own; [ringed] draws the rail's focus ring on it while the rail is focused.
 */
@Composable
private fun railCellTarget(
    cell: RailCell,
    selected: Boolean,
    ringed: Boolean,
    boundsOf: TabletopChildHop,
    cellIndex: Int,
    hop: TabletopRowHop,
    onClick: () -> Unit,
) {
    /** Lets the rail scroll the ringed cell into view when a key moves the ring there. */
    val bringIntoView = remember { BringIntoViewRequester() }
    LaunchedEffect(ringed) {
        if (ringed) {
            bringIntoView.bringIntoView()
        }
    }
    /** Label style at weight 400, the base that the selected cell keeps while its grade turns bold (D218). */
    val labelStyle: TextStyle = MaterialTheme.typography.labelLarge.copy(fontWeight = FontWeight.Normal)
    /** Label style of the current cell, keeping weight 400 and taking grade 150. */
    val selectedLabelStyle: TextStyle = emphasisedTextStyle(labelStyle)
    Box(
        modifier = Modifier
            .size(RAIL_CELL_SIZE)
            .bringIntoViewRequester(bringIntoView)
            .keyboardFocusRing(visible = ringed, shape = CircleShape, placement = FocusRingPlacement.INSIDE)
            .focusProperties { canFocus = false }
            .selectable(selected = selected, onClick = onClick, role = Role.RadioButton),
        contentAlignment = Alignment.Center,
    ) {
        if (selected) {
            Box(
                modifier = Modifier
                    .size(RAIL_HIGHLIGHT_SIZE)
                    .background(
                        color = MaterialTheme.colorScheme.secondaryContainer,
                        shape = CircleShape,
                    ),
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    text = cell.label,
                    // What:     The label's own window bounds are what the rail's hinge rule measures (E3).
                    // Why:      The band must not cut a glyph, and the glyph is smaller than the 48dp cell around it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // <span ref={measure(cellIndex)}>{cell.label}</span>
                    // ```
                    modifier = Modifier.tabletopChildBounds(child = cellIndex, hop = boundsOf, drawnUnder = hop),
                    color = MaterialTheme.colorScheme.onSecondaryContainer,
                    style = selectedLabelStyle,
                )
            }
        } else {
            Text(
                text = cell.label,
                // The rail's other cells report their own bounds the same way the selected one does (E3).
                modifier = Modifier.tabletopChildBounds(child = cellIndex, hop = boundsOf, drawnUnder = hop),
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                style = labelStyle,
            )
        }
    }
}

// What:     `package` places this file beside the folder picker.
// Why:      The picker's names side lives here; the rail stays with the picker.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     The imports bring in Compose's layout, lazy list, semantics, keyboard and hinge helpers,
//           and the row models.
// Why:      The names list is lazy over rows of names, focusable as one stop, and read by a screen reader.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState, useEffect } from "react";
// ```
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.ExperimentalLayoutApi
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListLayoutInfo
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.selection.selectable
import androidx.compose.ui.graphics.RectangleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.snapshots.Snapshot
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.focus.focusProperties
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.CollectionInfo
import androidx.compose.ui.semantics.CollectionItemInfo
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.collectionInfo
import androidx.compose.ui.semantics.collectionItemInfo
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import dev.monochromatic.musicplayer.core.FolderNameRows
import dev.monochromatic.musicplayer.core.FolderNamesPlace
import dev.monochromatic.musicplayer.core.HostKeyZone
import dev.monochromatic.musicplayer.core.KeyActivateRow
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop
import dev.monochromatic.musicplayer.core.TabletopTextBlock
import dev.monochromatic.musicplayer.core.ringAfter
import dev.monochromatic.musicplayer.core.startFocus
import dev.monochromatic.musicplayer.core.tabletopRowHopFor
import kotlinx.coroutines.flow.distinctUntilChanged

/** Number of folder names that Page up and Page down move the focus ring by. */
private const val NAMES_PAGE: Int = 10

/** Minimum width and height of one folder name target. */
internal val NAME_TARGET_MIN: Dp = 48.dp

// What:     `internal val NAME_SPACING: Dp = 8.dp` is the gap between wrapped folder names.
// Why:      The gap adds to the inner text padding so names read as separate targets.
//
// In TS you'd write (pseudocode):
// ```ts
// const NAME_SPACING = 8;
// ```
/** Horizontal gap between neighboring folder name targets in a wrapped line. */
internal val NAME_SPACING: Dp = 8.dp

// What:     `internal val NAME_TEXT_PADDING: Dp = 4.dp` is the inner horizontal padding of each name.
// Why:      Padding on both sides of each name keeps the visible gap between names at the design width.
//
// In TS you'd write (pseudocode):
// ```ts
// const NAME_TEXT_PADDING = 4;
// ```
/** Horizontal padding on each side of one folder name's text. */
internal val NAME_TEXT_PADDING: Dp = 4.dp

// What:     `private val SELECTED_INDICATOR_HEIGHT: Dp = 2.dp` is the bar under the current folder's target.
// Why:      A bar on the target's bottom edge marks the selection without underlining the label text.
//
// In TS you'd write (pseudocode):
// ```ts
// const SELECTED_INDICATOR_HEIGHT = 2;
// ```
/** Thickness of the bar drawn along the bottom edge of the current folder's target. */
private val SELECTED_INDICATOR_HEIGHT: Dp = 2.dp

// What:     `private val HEADING_START: Dp = 16.dp` is the start padding of a section heading.
// Why:      The heading aligns with the first name of its section and sits above the wrapped names.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADING_START = 16;
// ```
/** Start padding of a section heading, aligned with the names below it. */
private val HEADING_START: Dp = 16.dp

// What:     `private val HEADING_TOP: Dp = 8.dp` is the space above a section heading's label.
// Why:      The label sits clear of the rule or the previous section's last line of names.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADING_TOP = 8;
// ```
/** Top padding of a section heading above its label. */
private val HEADING_TOP: Dp = 8.dp

// What:     `private val HEADING_END: Dp = 16.dp` is the end padding of a section heading.
// Why:      The heading keeps the same inset on the right as on the left.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADING_END = 16;
// ```
/** End padding of a section heading. */
private val HEADING_END: Dp = 16.dp

// What:     `private val HEADING_BOTTOM: Dp = 2.dp` is the space between a section heading and its names.
// Why:      A small gap keeps the label visually attached to the names it introduces.
//
// In TS you'd write (pseudocode):
// ```ts
// const HEADING_BOTTOM = 2;
// ```
/** Bottom padding of a section heading, separating it from the names. */
private val HEADING_BOTTOM: Dp = 2.dp

// What:     `private val NAMES_START: Dp = 12.dp` is the start padding of a wrapped line of names.
// Why:      The names start a little left of the heading so their targets line up with the text padding.
//
// In TS you'd write (pseudocode):
// ```ts
// const NAMES_START = 12;
// ```
/** Start padding of a wrapped line of folder names. */
private val NAMES_START: Dp = 12.dp

// What:     `private val NAMES_END: Dp = 16.dp` is the end padding of a wrapped line of names.
// Why:      The last name on a line keeps a margin from the window edge.
//
// In TS you'd write (pseudocode):
// ```ts
// const NAMES_END = 16;
// ```
/** End padding of a wrapped line of folder names. */
private val NAMES_END: Dp = 16.dp

// What:     `private val NAMES_BOTTOM: Dp = 16.dp` is the space under one section's last line of names.
// Why:      The next section's heading starts after a clear gap, so the sections read as separate groups.
//
// In TS you'd write (pseudocode):
// ```ts
// const NAMES_BOTTOM = 16;
// ```
/** Bottom padding under the last wrapped line of folder names of one section. */
private val NAMES_BOTTOM: Dp = 16.dp

// What:     `folderNameSizingStyle` is the style a name's target takes its width from: the selected weight.
// Why:      The drawn text and the line breaking must measure with the same style,
//           or a line would break elsewhere than drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// const folderNameSizingStyle = () => ({ ...theme.bodyLarge, fontWeight: 500 });
// ```
/** Returns the text style every name's target is as wide as. */
@Composable
internal fun folderNameSizingStyle(): TextStyle =
    listNameStyle(weight = FontWeight.Medium)

// What:     `class FolderNamesScroll` holds the list's scroll position and the rows it belongs to.
// Why:      The rows change with the width, the text size and the library,
//           and the person must keep seeing the same names.
//
// In TS you'd write (pseudocode):
// ```ts
// class FolderNamesScroll { listState; show(rows) {}; jumpTo(cellKey) {}; place() {} }
// ```
/** Scroll position of the names list, carried over from one set of rows to the next. */
internal class FolderNamesScroll(
    /** Place saved before the screen was built anew, or null on a first opening. */
    restored: FolderNamesPlace? = null,
) {
    /** Scroll state of the list, whose items are the rows. */
    val listState: LazyListState = LazyListState()

    /** Rows the list shows, or null before the first are ready. */
    var rows: FolderNameRows? = null
        private set

    /** Place to go to once rows are there: a restored one, or a rail tap that came early. */
    private var wanted: FolderNamesPlace? = restored

    /** What stands at the top of the view now, or null when nothing was shown yet. */
    fun place(): FolderNamesPlace? = wanted ?: Snapshot.withoutReadObservation {
        rows?.placeAt(row = listState.firstVisibleItemIndex, offsetPx = listState.firstVisibleItemScrollOffset)
    }

    /**
     * Takes [next] as the rows of the list, keeping what stood at the top at the top.
     *
     * @param next rows about to be composed
     * @param opening place of a first showing, when nothing is saved or wanted
     */
    fun show(next: FolderNameRows, opening: FolderNamesPlace?) {
        if (next === rows) {
            return
        }
        /** What has to stand at the top of the new rows. */
        val place: FolderNamesPlace? = place() ?: opening
        rows = next
        wanted = null
        /** Row of that place among the new rows. */
        val row: Int = place?.let { kept -> next.rowOf(kept) } ?: return
        // Applies at the next measuring of the list; it also wins over the list's own search by item key.
        listState.requestScrollToItem(row, place.offsetPx)
    }

    /** Scrolls to the heading of the cell with [cellKey], now or as soon as there are rows. */
    suspend fun jumpTo(cellKey: String) {
        /** The heading of the tapped letter. */
        val target = FolderNamesPlace(cellKey = cellKey, name = null, offsetPx = 0)
        /** Rows shown now. */
        val shown: FolderNameRows? = rows
        if (shown == null) {
            wanted = target
            return
        }
        /** Row of the heading. */
        val row: Int = shown.rowOf(target) ?: return
        // What:     `activeRailJumps` counts the rail-tap animations running now, kept as snapshot state.
        // Why:      The letter rail reads it and waits for the animation to arrive, so it moves once at the end rather
        //           than chasing every letter the names pass on the way.
        activeRailJumps += 1
        try {
            listState.animateScrollToItem(row)
        } finally {
            activeRailJumps -= 1
        }
    }

    /** Whether a rail tap's scroll animation is running now, which holds the rail's follow until it arrives. */
    val movingByRailTap: Boolean get() = activeRailJumps > 0

    /** Number of rail-tap scroll animations running now. */
    private var activeRailJumps: Int by mutableStateOf(0)

    /** Saves the place across a rebuilt screen, such as a rotation. */
    companion object {
        /** Turns the scroll into the place at its top and back. */
        val SAVER: Saver<FolderNamesScroll, Any> = listSaver(
            save = { scroll ->
                scroll.place()?.let { place -> listOf<Any>(place.cellKey, place.name.orEmpty(), place.offsetPx) }
                    ?: emptyList()
            },
            restore = { saved ->
                // No folder name is empty, so an empty one stands for the heading.
                /** The saved name, empty for a heading. */
                val name: String = saved[1] as String
                FolderNamesScroll(
                    FolderNamesPlace(
                        cellKey = saved[0] as String,
                        name = name.ifEmpty { null },
                        offsetPx = saved[2] as Int,
                    ),
                )
            },
        )
    }
}

/**
 * Returns the text box of every row the names list has laid out, in the list's own pixels.
 *
 * The strip at the hinge moves a letter whole while its heading is in view (E3). Once the heading has scrolled out,
 * the lines of that letter move one by one, since a lazy list holds nothing of what is above the view.
 *
 * @param layoutInfo the list's latest layout.
 * @param rows rows the list shows.
 * @param headingTopInsetPx space above a heading's text.
 * @param namesBottomInsetPx space under a cell's last line of names.
 */
private fun rowTextBlocks(
    layoutInfo: LazyListLayoutInfo,
    rows: FolderNameRows,
    headingTopInsetPx: Int,
    namesBottomInsetPx: Int,
): List<TabletopTextBlock> {
    /** Rows in view that the current rows still have. */
    val seen = layoutInfo.visibleItemsInfo.filter { item -> item.index < rows.size }
    /** Headings among them. */
    val headings: Set<Int> = seen.map { item -> item.index }.filter { row -> rows.isHeading(row) }.toSet()
    return seen.map { item ->
        /** Heading row of the letter this row belongs to. */
        val heading: Int = rows.headingRowOf(rows.cellOf(item.index))
        /** Space above the text in this row. */
        val topInsetPx: Int = if (rows.isHeading(item.index)) headingTopInsetPx else 0
        /** Space under the text in this row. */
        val bottomInsetPx: Int =
            if (!rows.isHeading(item.index) && rows.isLastOfCell(item.index)) namesBottomInsetPx else 0
        TabletopTextBlock(
            child = if (heading in headings) heading else item.index,
            topPx = item.offset + topInsetPx,
            bottomPx = item.offset + item.size - bottomInsetPx,
        )
    }
}

// What:     `private fun lettersInView(...)` finds the first and last letter whose heading or names touch the visible
//           part of the names list.
// Why:      The rail follows only what the person can see, measured in the same pixels the list and the row strip use.
//
// In TS you'd write (pseudocode):
// ```ts
// function lettersInView(info, rows, hop, namesBottomInsetPx): [number, number] { ... }
// ```
/**
 * Returns the shortest and longest letter indexes whose heading or names touch the list viewport, or `-1 to -1` when
 * none does.
 *
 * @param layoutInfo the list's latest layout
 * @param rows rows the list shows
 * @param hop the tabletop strip each row is drawn under
 * @param namesBottomInsetPx space under a cell's last line of names
 */
private fun lettersInView(
    layoutInfo: LazyListLayoutInfo,
    rows: FolderNameRows,
    hop: TabletopRowHop,
    namesBottomInsetPx: Int,
): Pair<Int, Int> {
    /** Top of the visible part of the list, in the list's own offset pixels. */
    val viewportTopPx: Int = layoutInfo.viewportStartOffset
    /** Bottom of the visible part, above the room the round button and the hinge strip reserve. */
    val viewportBottomPx: Int = layoutInfo.viewportEndOffset - layoutInfo.afterContentPadding
    /** First letter whose content touches the viewport, or -1 while none does. */
    var first: Int = -1
    /** Last letter whose content touches the viewport, or -1 while none does. */
    var last: Int = -1
    for (item in layoutInfo.visibleItemsInfo) {
        if (item.index < 0 || item.index >= rows.size) {
            continue
        }
        // What:     `hop.shiftOf(item.index)` is the placement offset the row is drawn under (E3).
        // Why:      The strip moves rows without changing the list's layout offsets, so the drawn text sits lower.
        /** Top of the row as drawn, including its tabletop strip. */
        val topPx: Int = item.offset + hop.shiftOf(item.index)
        /** Bottom of the heading or names as drawn, without the gap under a cell's last line. */
        val bottomPx: Int = topPx + item.size -
            if (!rows.isHeading(item.index) && rows.isLastOfCell(item.index)) namesBottomInsetPx else 0
        if (bottomPx > viewportTopPx && topPx < viewportBottomPx) {
            /** Letter this row belongs to. */
            val cell: Int = rows.cellOf(item.index)
            if (first < 0 || cell < first) {
                first = cell
            }
            if (cell > last) {
                last = cell
            }
        }
    }
    return first to last
}

// What:     `@Composable internal fun folderNameList(...)` draws the folder names as a lazy list of headings and lines.
// Why:      Only the rows in view are composed, however many names a letter has.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderNameList(props: { cells: RailCell[]; currentFolder: string | null }): UIElement;
// ```
/**
 * Draws the letters as headings and their folder names wrapped under them, composing only the rows in view.
 *
 * @param cells letter cells in list order
 * @param currentFolder folder shown as current, or null when none is selected
 * @param currentCellKey key of the cell listing that folder, where the list opens
 * @param scroll scroll position, held by the picker so a rail tap reaches it
 * @param onSelectFolder invoked with the folder name when a name is tapped
 * @param onLettersInView reports the first and last letter whose heading or names touch the visible list part
 * @param modifier outer modifier of the list
 */
@Composable
internal fun folderNameList(
    cells: List<RailCell>,
    currentFolder: String?,
    currentCellKey: String?,
    scroll: FolderNamesScroll,
    onSelectFolder: (String) -> Unit,
    onLettersInView: (first: Int, last: Int) -> Unit,
    modifier: Modifier = Modifier,
) {
    /** Focus state of the folder name list as one keyboard stop, whose focus ring marks one name. */
    val namesZone: ListZoneState = rememberListZone(HostKeyZone.NAMES)
    /** Every folder name in list order, which is the order the ring walks. */
    val names: List<String> = remember(cells) { cells.flatMap { cell -> cell.names } }
    /** How many names stand before each cell, which gives a name its place among all of them. */
    val namesBefore: IntArray = remember(cells) {
        /** Names counted so far. */
        var count = 0
        IntArray(cells.size) { at -> count.also { count += cells[at].names.size } }
    }
    /** Folder name the focus ring is on, or null when the ring has not started. */
    var ringName: String? by remember { mutableStateOf<String?>(null) }
    /** Hinge band of tabletop posture in window pixels, or null when the window is not half-opened (E3). */
    val tabletopBand: TabletopBand? = LocalTabletopBand.current
    /** Window bounds of the names list, or null before its first layout. */
    var gridBounds: Rect? by remember { mutableStateOf<Rect?>(null) }
    // What:     `BoxWithConstraints` composes its content knowing the size the parent offers it.
    // Why:      The lines break at the list's width, which has to be known before the rows are made.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // <Measured>{(maxWidth) => <List rows={rowsFor(maxWidth)} />}</Measured>
    // ```
    BoxWithConstraints(modifier = modifier.fillMaxHeight()) {
        /** Space around a line of names, which is the padding the line is drawn with. */
        val endInset: Dp = paneEndInset(NAMES_END)
        /** Width one line of names has, in pixels. */
        val availablePx: Int = with(LocalDensity.current) {
            (constraints.maxWidth - NAMES_START.roundToPx() - endInset.roundToPx()).coerceAtLeast(1)
        }
        /** Key of the cell at the top of the view when the list is first shown. */
        val openingKey: String? = scroll.place()?.cellKey ?: currentCellKey
        /** Rows to show: while a large library is first laid out, those of the first view alone. */
        val rows: FolderNameRows =
            rememberFolderNameRows(cells = cells, availablePx = availablePx, openingKey = openingKey)
        // Rows that stand in leave the kept place alone, for the whole rows to go to.
        if (!rows.standsIn) {
            scroll.show(
                next = rows,
                opening = currentCellKey?.let { key -> FolderNamesPlace(cellKey = key, name = null, offsetPx = 0) },
            )
        }
        /** Scroll state of the list; rows that stand in have their own, which opens at the same letter. */
        val listState: LazyListState = if (rows.standsIn) {
            remember(rows) {
                /** Position of the opening letter, or the first. */
                val cell: Int = rows.cells.indexOfFirst { listed -> listed.key == openingKey }.coerceAtLeast(0)
                LazyListState(firstVisibleItemIndex = rows.headingRowOf(cell))
            }
        } else {
            scroll.listState
        }
        /** Space in pixels above a heading's text, which the heading keeps as padding. */
        val headingInsetPx: Int = with(LocalDensity.current) { HEADING_TOP.roundToPx() }
        /** Space in pixels under a cell's last line of names. */
        val namesInsetPx: Int = with(LocalDensity.current) { NAMES_BOTTOM.roundToPx() }
        // What:     `gridHop` is the empty strip the list opens at the hinge band (E3).
        // Why:      Text that would touch the band is placed just below it and everything after follows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const gridHop = tabletopRowHopFor(rowTextBlocks(layoutInfo, rows), bandInList(band, gridBounds));
        // ```
        /** The strip the list opens, from the text of every row it laid out, recomputed only when it changes. */
        val gridHop: TabletopRowHop by remember(
            listState,
            rows,
            tabletopBand,
            gridBounds,
            headingInsetPx,
            namesInsetPx,
        ) {
            derivedStateOf {
                if (tabletopBand == null) {
                    TabletopRowHop.ABSENT
                } else {
                    tabletopRowHopFor(
                        blocks = rowTextBlocks(
                            layoutInfo = listState.layoutInfo,
                            rows = rows,
                            headingTopInsetPx = headingInsetPx,
                            namesBottomInsetPx = namesInsetPx,
                        ),
                        band = bandInList(band = tabletopBand, listBounds = gridBounds),
                    )
                }
            }
        }
        // What:     `snapshotFlow { ... }` runs its block on every snapshot change of what it reads.
        // Why:      The visible letters change as the names scroll, resize or gain a new library, and the rail follows
        //           from the report this effect sends.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // useEffect(() => subscribe(listLayout, () => onLettersInView(lettersInView(...))), [rows, layout]);
        // ```
        LaunchedEffect(listState, rows, gridHop, namesInsetPx) {
            snapshotFlow {
                /** Layout the list shows now. */
                val info: LazyListLayoutInfo = listState.layoutInfo
                /** First and last letter in view. */
                val range: Pair<Int, Int> = lettersInView(
                    layoutInfo = info,
                    rows = rows,
                    hop = gridHop,
                    namesBottomInsetPx = namesInsetPx,
                )
                // The viewport height is part of the value, so a resize reports again even when the letters stay the
                // same: the rail's own height may then need another move.
                Triple(range.first, range.second, info.viewportSize.height)
            }.distinctUntilChanged().collect { seen ->
                onLettersInView(seen.first, seen.second)
            }
        }
        LaunchedEffect(namesZone.focused) {
            if (namesZone.focused && ringName !in names) {
                ringName = startFocus(
                    selectable = names.map { true },
                    preferred = names.indexOf(currentFolder).takeIf { at -> at >= 0 },
                )?.let { at -> names[at] }
            }
        }
        // The line of the ringed name must be on screen for the ring to be seen.
        LaunchedEffect(ringName, rows.standsIn) {
            /** Name the ring is on. */
            val ringed: String = ringName ?: return@LaunchedEffect
            /** Rows shown now; those that stand in may lack the name, and are soon gone. */
            val shown: FolderNameRows = rows.takeUnless { it.standsIn } ?: return@LaunchedEffect
            /** Cell that lists the name. */
            val cell: Int = shown.cells.indexOfFirst { listed -> ringed in listed.names }
            if (cell < 0) {
                return@LaunchedEffect
            }
            /** Row of the line that holds the name. */
            val row: Int = shown.rowOfName(cell = cell, nameAt = shown.cells[cell].names.indexOf(ringed))
            if (listState.layoutInfo.visibleItemsInfo.none { item -> item.index == row }) {
                // A letter's first line is shown with its heading.
                listState.scrollToItem(if (shown.isHeading(row - 1)) row - 1 else row)
            }
        }
        LazyColumn(
            state = listState,
            // The list reserves the strip's height at its end, so its edge still reaches the last row (E3).
            contentPadding = PaddingValues(
                bottom = with(LocalDensity.current) { gridHop.heightPx.toDp() } + deckButtonClearance(),
            ),
            modifier = Modifier
                .fillMaxSize()
                .onGloballyPositioned { coordinates -> gridBounds = coordinates.boundsInWindow() }
                .listZone(zone = HostKeyZone.NAMES, state = namesZone) { command ->
                    if (command == KeyActivateRow) {
                        ringName?.let { name -> onSelectFolder(name) }
                        return@listZone ringName != null
                    }
                    /** Name the ring moves to, or null when the command does not move it. */
                    val moved: Int? = ringAfter(
                        command = command,
                        selectable = names.map { true },
                        labels = names,
                        current = names.indexOf(ringName).takeIf { at -> at >= 0 },
                        page = NAMES_PAGE,
                    )
                    if (moved != null) {
                        ringName = names[moved]
                    }
                    moved != null
                }
                // One list of all the names, though only those in view exist (D156).
                .semantics { collectionInfo = CollectionInfo(rowCount = names.size, columnCount = 1) },
        ) {
            items(
                count = rows.size,
                key = { row -> "${rows.cells[rows.cellOf(row)].key} ${rows.fromOf(row)}" },
                contentType = { row -> rows.isHeading(row) },
            ) { row ->
                /** Position of the letter this row belongs to. */
                val at: Int = rows.cellOf(row)
                Box(modifier = Modifier.fillMaxWidth().tabletopRowOffset(child = row, hop = gridHop)) {
                    if (rows.isHeading(row)) {
                        folderNameHeading(label = rows.cells[at].label)
                    } else {
                        folderNameLine(
                            names = rows.namesOn(row),
                            firstPlace = namesBefore.getOrElse(at) { 0 } + rows.fromOf(row),
                            last = rows.isLastOfCell(row),
                            currentFolder = currentFolder,
                            ringName = if (namesZone.focused) ringName else null,
                            onSelectFolder = onSelectFolder,
                        )
                    }
                }
            }
        }
    }
}

/** Draws one letter's heading. */
@Composable
private fun folderNameHeading(label: String) {
    Text(
        text = label,
        // The heading keeps its padding; the hinge rule measures the text from these insets (E3).
        modifier = Modifier
            .semantics { heading() }
            .padding(
                start = HEADING_START,
                top = HEADING_TOP,
                end = paneEndInset(HEADING_END),
                bottom = HEADING_BOTTOM,
            ),
        color = MaterialTheme.colorScheme.primary,
        style = MaterialTheme.typography.titleLarge,
    )
}

// What:     `@OptIn(ExperimentalLayoutApi::class)` allows the `FlowRow` used to wrap names.
// Why:      The line breaks are computed beforehand, and `FlowRow` still wraps a line that would not fit after all,
//           so a name is never cut off.
//
// In TS you'd write (pseudocode):
// ```ts
// // Wrapping flex rows need no opt-in in TypeScript.
// ```
/** Draws the names of one line. */
@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun folderNameLine(
    names: List<String>,
    firstPlace: Int,
    last: Boolean,
    currentFolder: String?,
    ringName: String?,
    onSelectFolder: (String) -> Unit,
) {
    FlowRow(
        modifier = Modifier
            .fillMaxWidth()
            .padding(start = NAMES_START, end = paneEndInset(NAMES_END), bottom = if (last) NAMES_BOTTOM else 0.dp),
        horizontalArrangement = Arrangement.spacedBy(NAME_SPACING),
    ) {
        names.forEachIndexed { at, name ->
            folderNameTarget(
                name = name,
                place = firstPlace + at,
                selected = name == currentFolder,
                ringed = name == ringName,
                onClick = { onSelectFolder(name) },
            )
        }
    }
}

// What:     `@Composable private fun folderNameTarget(...)` draws one plain-text folder name as a 48dp target.
// Why:      The selected name is marked by primary color, a medium weight, and a bar on its bottom edge, not by a fill.
//
// In TS you'd write (pseudocode):
// ```ts
// function folderNameTarget(props: { name: string; selected: boolean; onClick(): void }): UIElement;
// ```
/**
 * Draws one folder name with the selection bar on the bottom edge of its target.
 *
 * The target takes no keyboard focus of its own; [ringed] draws the name list's focus ring on it while the list is
 * focused.
 */
@Composable
private fun folderNameTarget(
    name: String,
    place: Int,
    selected: Boolean,
    ringed: Boolean,
    onClick: () -> Unit,
) {
    /** Color of the name text and the selection bar, both taken from the primary role when selected. */
    val accentColor: Color = MaterialTheme.colorScheme.primary
    /** Text color of the name, primary when it is the current folder and on-surface otherwise. */
    val textColor: Color = if (selected) accentColor else MaterialTheme.colorScheme.onSurface
    /** Text style of the name, with medium weight when it is the current folder. */
    val textStyle = listNameStyle(weight = if (selected) FontWeight.Medium else null)
    Box(
        modifier = Modifier
            .defaultMinSize(minWidth = NAME_TARGET_MIN, minHeight = NAME_TARGET_MIN)
            .keyboardFocusRing(visible = ringed, shape = RectangleShape)
            .focusProperties { canFocus = false }
            .selectable(selected = selected, onClick = onClick, role = Role.RadioButton)
            // What:     `collectionItemInfo` tells a screen reader which item of the list this name is.
            // Why:      Only the names in view exist, so the place cannot be counted from them.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // <div aria-posinset={place + 1}>{name}</div>
            // ```
            .semantics {
                collectionItemInfo = CollectionItemInfo(rowIndex = place, rowSpan = 1, columnIndex = 0, columnSpan = 1)
            }
            .drawBehind {
                if (selected) {
                    /** Bar thickness in pixels, converted from the Dp constant for the current density. */
                    val indicatorHeight: Float = SELECTED_INDICATOR_HEIGHT.toPx()
                    drawRect(
                        color = accentColor,
                        topLeft = Offset(0f, size.height - indicatorHeight),
                        size = Size(size.width, indicatorHeight),
                    )
                }
            },
        contentAlignment = Alignment.Center,
    ) {
        // What:     A transparent copy of the name at the selected weight sets the target's width for every name.
        // Why:      The selected name is drawn heavier and so wider; sizing each target by the heavier copy keeps
        //           the flow's line breaks the same whichever folder is selected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // <span style={{ fontWeight: 500, color: 'transparent' }} aria-hidden>{name}</span>
        // ```
        Text(
            text = name,
            modifier = Modifier.padding(horizontal = NAME_TEXT_PADDING).clearAndSetSemantics {},
            color = Color.Transparent,
            style = folderNameSizingStyle(),
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
        Text(
            text = name,
            // The name keeps its padding; the cell it belongs to moves whole when the band would cut it (E3).
            modifier = Modifier.padding(horizontal = NAME_TEXT_PADDING),
            color = textColor,
            style = textStyle,
            maxLines = 2,
            overflow = TextOverflow.Ellipsis,
        )
    }
}

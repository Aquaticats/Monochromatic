// The row's file facts outlive the menu that requested them and disappear with the dialog.
package dev.monochromatic.musicplayer

import android.util.Log
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.sizeIn
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.material3.AlertDialogDefaults
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.boundsInWindow
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import dev.monochromatic.musicplayer.core.CHAPTERS_HEADING
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FILE_DETAILS_CELL_GAP_DP
import dev.monochromatic.musicplayer.core.FILE_DETAILS_EDGE_INSET_DP
import dev.monochromatic.musicplayer.core.FILE_DETAILS_MIN_TIME_COLUMN_DP
import dev.monochromatic.musicplayer.core.FactCell
import dev.monochromatic.musicplayer.core.FileDetailsGroupLayout
import dev.monochromatic.musicplayer.core.FileDetailsRow
import dev.monochromatic.musicplayer.core.FileFactGroup
import dev.monochromatic.musicplayer.core.TabletopBand
import dev.monochromatic.musicplayer.core.TabletopRowHop
import dev.monochromatic.musicplayer.core.TabletopTextBlock
import dev.monochromatic.musicplayer.core.TrackFileInfo
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.fileDetailRows
import dev.monochromatic.musicplayer.core.fileDetailsCellWidthPx
import dev.monochromatic.musicplayer.core.fileDetailsColumnCount
import dev.monochromatic.musicplayer.core.fileDetailsFolder
import dev.monochromatic.musicplayer.core.fileDetailsPlacement
import dev.monochromatic.musicplayer.core.layoutFactGroups
import dev.monochromatic.musicplayer.core.splitLongTextRows
import dev.monochromatic.musicplayer.core.tabletopRowHopFor
import dev.monochromatic.musicplayer.core.trackFileNameOf
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.withContext

/** How long the dialog waits for a file that answers quickly before appearing with the reading line (D188). */
private const val FILE_DETAILS_OPEN_WAIT_MS: Long = 150L

/** What the tall dialog says while a slow drive is still being read (D188). */
private const val FILE_DETAILS_READING_TEXT: String = "Reading the file…"

/** What the dialog says when the bounded read gave up or the descriptor could not be opened. */
private const val FILE_DETAILS_UNREADABLE_TEXT: String = "Could not read the file."

/** Horizontal and vertical padding inside the dialog surface, matching Material's alert dialog. */
private val FILE_DETAILS_SURFACE_PADDING: Dp = 24.dp

/** Test tag of the dialog surface, used by wiring tests to measure its width and position. */
internal const val FILE_DETAILS_DIALOG_TAG: String = "file-details-dialog"

/** Log tag of the File details open and shown lines the capture tool waits for. */
private const val FILE_DETAILS_LOG_TAG: String = "FileDetails"

/**
 * What: A Compose content function draws the inspected track as one scrolling list of cells and long texts (D188).
 * Why: The listener can read every tag and fact, keep reading while playback advances, and dismiss during a slow read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function fileDetailsDialog(track, measure, crease, beforeRowsPrepared, onInfoRead, onDismiss) {
 *   const info = useFileInfo(track);
 *   return <Dialog onClose={onDismiss} groups={fileDetailRows(info, measure)} />;
 * }
 * ```
 */
@Composable
internal fun fileDetailsDialog(
    track: Track,
    measure: TrackMeasure?,
    crease: CreaseState,
    /** Optional door a wiring test uses to hold row preparation while it checks the dialog's first frames. */
    beforeRowsPrepared: suspend () -> Unit = {},
    /** Optional observer a wiring test uses to see the facts object the dialog owns and closes. */
    onInfoRead: (TrackFileInfo) -> Unit = {},
    onDismiss: () -> Unit,
) {
    /** Context holding the existing library grant. */
    val context = LocalContext.current
    /** File facts for this row only, initially pending even if a different row just finished loading. */
    var info: TrackFileInfo? by remember(track) { mutableStateOf(null) }
    /** Whether the read answered; the rows for it are prepared after that. */
    var answered: Boolean by remember(track) { mutableStateOf(false) }
    /** Whether the rows of the read file are prepared, so the dialog shows either the reading line or these rows. */
    var rowsReady: Boolean by remember(track) { mutableStateOf(false) }
    /** Whether the short wait passed without rows, so the dialog opened tall for a slow drive. */
    var openedTall: Boolean by remember(track) { mutableStateOf(false) }
    // Leaving the composition cancels the handoff and closes a facts object the read finished while cancelling.
    LaunchedEffect(track) {
        /** Loaded facts not yet handed to the dialog state, so a cancelled read can release them. */
        var loaded: TrackFileInfo? = null
        try {
            withContext(Dispatchers.IO) {
                /** Facts read from the file, handed to the read observer before the handoff to state. */
                val readInfo: TrackFileInfo = readTrackFileInfo(context, track)
                loaded = readInfo
                onInfoRead(readInfo)
            }
            info = loaded?.takeIf { loadedInfo ->
                loadedInfo.hasFacts() || loadedInfo.sizeBytes != null || loadedInfo.modifiedMillis != null
            }
            loaded = null
            answered = true
        } finally {
            loaded?.close()
        }
    }
    // A short moment lets ordinary storage answer before the dialog opens, as D188 asks.
    LaunchedEffect(track) {
        delay(FILE_DETAILS_OPEN_WAIT_MS)
        if (!rowsReady) {
            openedTall = true
        }
    }
    // The descriptor is closed inside its bounded call; the facts object lives until this dialog leaves.
    DisposableEffect(track) {
        onDispose {
            info?.close()
        }
    }
    /** Rows cut at line breaks for the current facts, built off main so a huge tag list does not stall a frame. */
    var splitGroups: List<FileFactGroup> by remember(track) { mutableStateOf(emptyList()) }
    // The shared package answers thousands of rows; turning them into app rows and cutting long lines runs on a
    // background dispatcher so the dialog's first frame and later recompositions stay short.
    LaunchedEffect(info, measure, answered) {
        splitGroups = withContext(Dispatchers.Default) {
            beforeRowsPrepared()
            splitLongTextRows(fileDetailRows(info, measure))
        }
        if (answered) {
            rowsReady = true
        }
    }
    /** Density used for pixel measurements and dp conversions. */
    val density = LocalDensity.current
    /** One scroll position across a fold change; the state reports the first visible item and its offset. */
    val scrollPosition: LazyListState = rememberLazyListState()
    /** First visible item index of the list, saved across a fold change that recreates the dialog. */
    var savedIndex: Int by rememberSaveable(track) { mutableStateOf(0) }
    /** Offset in pixels of the first visible item, saved across a fold change. */
    var savedOffset: Int by rememberSaveable(track) { mutableStateOf(0) }
    // The dialog may be recreated when the fold changes; return the list to the place it had before once rows show.
    // A list without its rows would take the place back to the top, so this waits for them.
    LaunchedEffect(track, rowsReady) {
        if (!rowsReady) {
            return@LaunchedEffect
        }
        scrollPosition.scrollToItem(index = savedIndex, scrollOffset = savedOffset)
        // Remember every later scroll place so a new fold reading can restore it.
        snapshotFlow {
            if (scrollPosition.layoutInfo.totalItemsCount == 0) {
                null
            } else {
                Pair(scrollPosition.firstVisibleItemIndex, scrollPosition.firstVisibleItemScrollOffset)
            }
        }.filterNotNull().collect { (index, offset) ->
            savedIndex = index
            savedOffset = offset
        }
    }
    // The capture tool waits for these two lines: reading when a slow dialog opens before the read answers,
    // shown when its rows stand. Neither line carries a song name or path.
    LaunchedEffect(track, openedTall, rowsReady) {
        if (openedTall && !rowsReady) {
            Log.i(FILE_DETAILS_LOG_TAG, "file details reading")
        }
        if (rowsReady) {
            Log.i(FILE_DETAILS_LOG_TAG, "file details shown")
        }
    }
    // A quick answer opens with everything in the list; a slow one opens after the short wait, tall and reading.
    if (openedTall || rowsReady) {
        Dialog(
            onDismissRequest = onDismiss,
            properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
        ) {
            BoxWithConstraints(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(WindowInsets.safeDrawing),
            ) {
                /** Where the dialog sits and how wide it is: right half for a vertical fold, whole window for a
                 * horizontal hinge band. */
                val placement = fileDetailsPlacement(
                    windowWidthDp = maxWidth.value,
                    creasePresent = crease.present,
                    tabletopBandPresent = crease.tabletopBand != null,
                    creaseWidthPx = crease.widthPxOrNull,
                    density = density.density,
                )
                /** Whether the dialog stands whole in the right half. */
                val rightHalf: Boolean = placement.inRightHalf
                /** Distance kept free at the start edge. */
                val startInsetDp: Float = placement.startInsetDp
                /** Distance kept free at the end edge. */
                val endInsetDp: Float = placement.endInsetDp
                /** Width of the dialog surface in dp. */
                val dialogWidthDp: Float = placement.widthDp
                /** Height limit of the dialog surface, keeping 16 dp above and below. */
                val maxDialogHeightDp: Dp = (maxHeight - FILE_DETAILS_EDGE_INSET_DP.dp * 2).coerceAtLeast(0.dp)
                /** The half of the window the dialog occupies; the right half with a vertical fold, the whole window
                 * otherwise. */
                val place: Modifier = if (rightHalf) {
                    Modifier
                        .fillMaxWidth(0.5f)
                        .fillMaxHeight()
                        .align(Alignment.CenterEnd)
                } else {
                    Modifier
                        .fillMaxSize()
                        .align(Alignment.Center)
                }
                /** Inner padding kept free on both sides of the dialog surface. */
                val padded: Modifier = place.padding(
                    start = startInsetDp.dp,
                    end = endInsetDp.dp,
                    top = FILE_DETAILS_EDGE_INSET_DP.dp,
                    bottom = FILE_DETAILS_EDGE_INSET_DP.dp,
                )
                Box(modifier = padded, contentAlignment = Alignment.Center) {
                    fileDetailsSurface(
                        track = track,
                        answered = rowsReady,
                        tall = openedTall,
                        dialogWidthDp = dialogWidthDp,
                        maxDialogHeightDp = maxDialogHeightDp,
                        splitGroups = splitGroups,
                        listState = scrollPosition,
                        onDismiss = onDismiss,
                    )
                }
            }
        }
    }
}

/**
 * What: The dialog surface with title, scrolling groups and Close.
 * Why: The surface sizes itself from the window, keeps Close fixed and lays out only visible rows.
 */
@Composable
private fun fileDetailsSurface(
    track: Track,
    answered: Boolean,
    tall: Boolean,
    dialogWidthDp: Float,
    maxDialogHeightDp: Dp,
    splitGroups: List<FileFactGroup>,
    listState: LazyListState,
    onDismiss: () -> Unit,
) {
    /** Measures text widths once per width, font size or facts change. */
    val textMeasurer = rememberTextMeasurer()
    /** Current density and font scale. */
    val density = LocalDensity.current
    /** Width inside the surface padding, in pixels. */
    val availableWidthPx: Float = with(density) {
        (dialogWidthDp.dp - FILE_DETAILS_SURFACE_PADDING * 2).toPx()
    }
    /** Style of labels and values in the cells. */
    val labelStyle = MaterialTheme.typography.bodyMedium
    /** Style of values in the cells, the one they are drawn in. */
    val valueStyle: TextStyle = shortValueStyle()
    /** Packed group layouts, measured before the LazyColumn and only when width, font size or facts change. */
    val packed: Pair<List<FileDetailsGroupLayout>, Float> = remember(
        splitGroups,
        availableWidthPx,
        density.fontScale,
        textMeasurer,
    ) {
        /** Width of the words that set the minimum width of one cell. */
        val encoderWidthPx: Float = textMeasurer.measure("Encoder settings", labelStyle).size.width.toFloat()
        /** Gap between cells in pixels. */
        val gapPx: Float = with(density) { FILE_DETAILS_CELL_GAP_DP.dp.toPx() }
        /** Column count that fits at this width and text size. */
        val columns: Int = fileDetailsColumnCount(
            availableWidthPx = availableWidthPx,
            encoderWidthPx = encoderWidthPx,
            gapPx = gapPx,
        )
        /** Width of each equal column. */
        val cellWidthPx: Float = fileDetailsCellWidthPx(
            availableWidthPx = availableWidthPx,
            columns = columns,
            gapPx = gapPx,
        )
        /** Laid-out rows for every group. */
        val layouts: List<FileDetailsGroupLayout> = layoutFactGroups(
            groups = splitGroups,
            columns = columns,
            cellWidthPx = cellWidthPx,
            measureValueWidthPx = { value ->
                textMeasurer.measure(
                    text = value,
                    style = valueStyle,
                    maxLines = 1,
                    softWrap = false,
                ).size.width.toFloat()
            },
        )
        Pair(layouts, cellWidthPx)
    }
    /** Packed group layouts. */
    val packedLayouts: List<FileDetailsGroupLayout> = packed.first
    /** Width of one equal cell in dp. */
    val cellWidthDp: Dp = with(density) { packed.second.toDp() }
    /** Width of the chapter time column, the widest chapter time plus the cell gap. */
    val timeColumnWidthDp: Dp = remember(packedLayouts, density.fontScale, textMeasurer) {
        /** Widest chapter time measured at the current text size. */
        val widestPx: Int = packedLayouts
            .filter { layout -> layout.heading == CHAPTERS_HEADING }
            .flatMap { layout -> layout.rows }
            .filterIsInstance<FileDetailsRow.Chapter>()
            .maxOfOrNull { chapter -> textMeasurer.measure(chapter.time, labelStyle).size.width }
            ?: 0
        /** Minimum width in pixels for a short time column. */
        val minimumPx: Float = with(density) { FILE_DETAILS_MIN_TIME_COLUMN_DP.dp.toPx() }
        with(density) {
            maxOf(widestPx.toFloat(), minimumPx).toDp() + FILE_DETAILS_CELL_GAP_DP.dp
        }
    }
    /** Hinge band in window pixels, or null when the window is not in tabletop posture. */
    val tabletopBand: TabletopBand? = LocalTabletopBand.current
    /** Window bounds of the scrolling list, used to move the band into the list's own pixels. */
    var listBounds: Rect? by remember { mutableStateOf(null) }
    /** Strip the list opens at the horizontal hinge band. */
    val listHop: TabletopRowHop by remember(listState, tabletopBand, listBounds, packedLayouts) {
        derivedStateOf {
            if (tabletopBand == null) {
                TabletopRowHop.ABSENT
            } else {
                tabletopRowHopFor(
                    blocks = listState.layoutInfo.visibleItemsInfo.map { item ->
                        TabletopTextBlock(
                            child = item.index,
                            topPx = item.offset,
                            bottomPx = item.offset + item.size,
                        )
                    },
                    band = bandInList(band = tabletopBand, listBounds = listBounds),
                )
            }
        }
    }
    /** Surface height: full allowed height for a slow read, otherwise content height up to the limit. */
    val surfaceHeight: Modifier = if (tall) {
        Modifier.height(maxDialogHeightDp)
    } else {
        Modifier.heightIn(max = maxDialogHeightDp)
    }
    Surface(
        modifier = Modifier
            .width(dialogWidthDp.dp)
            .then(surfaceHeight)
            .testTag(FILE_DETAILS_DIALOG_TAG),
        shape = AlertDialogDefaults.shape,
        color = AlertDialogDefaults.containerColor,
        tonalElevation = 0.dp,
    ) {
        Column(modifier = Modifier.padding(FILE_DETAILS_SURFACE_PADDING)) {
            // The title hops past a horizontal hinge as its own text block.
            tabletopHoppedBlock(band = tabletopBand) { textModifier ->
                Text(
                    text = "File details",
                    style = MaterialTheme.typography.headlineSmall,
                    color = MaterialTheme.colorScheme.onSurface,
                    modifier = textModifier,
                )
            }
            LazyColumn(
                state = listState,
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f, fill = tall),
                contentPadding = PaddingValues(
                    top = 8.dp,
                    bottom = 8.dp + with(density) { listHop.heightPx.toDp() },
                ),
                verticalArrangement = Arrangement.Top,
            ) {
                item(key = "file-name") {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .tabletopRowOffset(child = 0, hop = listHop)
                            .padding(bottom = 6.dp),
                    ) {
                        Text(
                            text = trackFileNameOf(track.displayPath),
                            style = MaterialTheme.typography.titleMedium,
                            color = MaterialTheme.colorScheme.onSurface,
                        )
                    }
                }
                item(key = "file-folder") {
                    Box(Modifier.fillMaxWidth().tabletopRowOffset(child = 1, hop = listHop)) {
                        Text(
                            text = fileDetailsFolder(track.displayPath),
                            style = MaterialTheme.typography.bodyMedium,
                            color = MaterialTheme.colorScheme.onSurfaceVariant,
                        )
                    }
                }
                item(key = "folder-divider") {
                    Box(
                        Modifier
                            .fillMaxWidth()
                            .tabletopRowOffset(child = 2, hop = listHop)
                            .padding(top = 8.dp, bottom = 8.dp),
                    ) {
                        HorizontalDivider(color = MaterialTheme.colorScheme.outlineVariant)
                    }
                }
                if (!answered) {
                    item(key = "reading-file") {
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .tabletopRowOffset(child = 3, hop = listHop)
                                .padding(bottom = 12.dp),
                        ) {
                            Text(
                                text = FILE_DETAILS_READING_TEXT,
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                } else if (packedLayouts.isEmpty()) {
                    item(key = "unreadable-file") {
                        Box(
                            Modifier
                                .fillMaxWidth()
                                .tabletopRowOffset(child = 3, hop = listHop)
                                .padding(bottom = 12.dp),
                        ) {
                            Text(
                                text = FILE_DETAILS_UNREADABLE_TEXT,
                                style = MaterialTheme.typography.bodyMedium,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                            )
                        }
                    }
                } else {
                    /** Item index assigned to the next list row, matching the list's own layout order. */
                    var itemIndex = 3
                    for ((groupIndex, group) in packedLayouts.withIndex()) {
                        if (group.heading.isNotEmpty()) {
                            /** Child index of this heading row for the hinge strip. */
                            val headingChild = itemIndex
                            item(key = "group-$groupIndex-heading") {
                                Box(
                                    Modifier
                                        .fillMaxWidth()
                                        .tabletopRowOffset(child = headingChild, hop = listHop)
                                        .padding(bottom = 8.dp),
                                ) {
                                    Text(
                                        text = group.heading,
                                        style = MaterialTheme.typography.titleMedium,
                                        fontWeight = FontWeight.Bold,
                                        color = MaterialTheme.colorScheme.primary,
                                    )
                                }
                            }
                            itemIndex += 1
                        }
                        for ((rowIndex, rowLayout) in group.rows.withIndex()) {
                            /** Child index of this fact row for the hinge strip. */
                            val rowChild = itemIndex
                            /** Row following this one inside the same group, or null at the group's end. */
                            val nextInGroup: FileDetailsRow? = group.rows.getOrNull(rowIndex + 1)
                            /** Whether a later group carries a heading, so this row leaves 16 dp above it. */
                            val headingFollows: Boolean = nextInGroup == null &&
                                packedLayouts.drop(groupIndex + 1).any { later -> later.heading.isNotEmpty() }
                            /** Gap below this row: 0 inside one long text, 12 between rows, 16 before a heading. */
                            val gapAfter: Dp = when {
                                nextInGroup is FileDetailsRow.Wide && nextInGroup.continuesAbove -> 0.dp
                                nextInGroup == null && headingFollows -> 16.dp
                                else -> 12.dp
                            }
                            item(key = "group-$groupIndex-row-$rowIndex") {
                                Box(
                                    Modifier
                                        .fillMaxWidth()
                                        .tabletopRowOffset(child = rowChild, hop = listHop)
                                        .padding(bottom = gapAfter),
                                ) {
                                    when (rowLayout) {
                                        is FileDetailsRow.Cells -> factCellsRow(rowLayout.cells, cellWidthDp)
                                        is FileDetailsRow.Wide -> factWideRow(
                                            label = rowLayout.label,
                                            value = rowLayout.value,
                                            longText = rowLayout.longText,
                                        )
                                        is FileDetailsRow.Chapter -> factChapterRow(
                                            time = rowLayout.time,
                                            title = rowLayout.title,
                                            timeColumnWidthDp = timeColumnWidthDp,
                                        )
                                    }
                                }
                            }
                            itemIndex += 1
                        }
                    }
                }
            }
            // The dismiss control is its own block and hops past a horizontal hinge too.
            tabletopHoppedBlock(band = tabletopBand) { textModifier ->
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.End,
                ) {
                    TextButton(
                        onClick = onDismiss,
                        modifier = textModifier.sizeIn(minWidth = 48.dp, minHeight = 48.dp),
                    ) {
                        Text("Close")
                    }
                }
            }
        }
    }
}

/**
 * What: The style of a short value: body text in medium weight.
 * Why: The layout measures a value to see whether it fits its cell; medium letters are wider than normal ones, so a
 * value measured in another weight than it is drawn in broke in the middle of a number.
 */
@Composable
private fun shortValueStyle(): TextStyle = MaterialTheme.typography.bodyMedium.copy(fontWeight = FontWeight.Medium)

/** Draws one row of equal-width cells filled from left to right with the 16 dp gap. */
@Composable
private fun factCellsRow(
    cells: List<FactCell>,
    cellWidth: Dp,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(FILE_DETAILS_CELL_GAP_DP.dp),
    ) {
        for (cell in cells) {
            Column(modifier = Modifier.width(cellWidth)) {
                Text(
                    text = cell.label,
                    style = MaterialTheme.typography.bodyMedium,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
                Text(
                    text = cell.value,
                    style = shortValueStyle(),
                    color = MaterialTheme.colorScheme.onSurface,
                    textAlign = TextAlign.Start,
                )
            }
        }
    }
}

/** Draws a full-width fact or long text with the label above its wrapped value. */
@Composable
private fun factWideRow(
    label: String,
    value: String,
    longText: Boolean,
) {
    Column(Modifier.fillMaxWidth()) {
        if (label.isNotEmpty()) {
            Text(
                text = label,
                style = MaterialTheme.typography.bodyMedium,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        // A blank line between verses or paragraphs keeps the line height of one space.
        Text(
            text = value.ifEmpty { " " },
            style = if (longText) MaterialTheme.typography.bodyMedium else shortValueStyle(),
            color = MaterialTheme.colorScheme.onSurface,
            textAlign = TextAlign.Start,
        )
    }
}

/** Draws one chapter with its time in the narrow column and its title right beside it. */
@Composable
private fun factChapterRow(
    time: String,
    title: String,
    timeColumnWidthDp: Dp,
) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(FILE_DETAILS_CELL_GAP_DP.dp),
    ) {
        Text(
            text = time,
            style = MaterialTheme.typography.bodyMedium,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.width(timeColumnWidthDp - FILE_DETAILS_CELL_GAP_DP.dp),
        )
        Text(
            text = title,
            style = shortValueStyle(),
            color = MaterialTheme.colorScheme.onSurface,
            modifier = Modifier.weight(1f),
        )
    }
}

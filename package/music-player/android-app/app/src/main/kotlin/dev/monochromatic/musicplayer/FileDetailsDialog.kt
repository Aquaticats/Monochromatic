// The row's file facts outlive the menu that requested them and disappear with the dialog. The dialog itself is the
// generated FileDetailsDialog from the desktop's file_details.slint; this file reads the facts, measures the rows for
// its cells and carries Android's dialog window around it.
package dev.monochromatic.musicplayer

import android.util.Log
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.WindowInsets
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.safeDrawing
import androidx.compose.foundation.layout.windowInsetsPadding
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.key.KeyEventType
import androidx.compose.ui.input.key.onPreviewKeyEvent
import androidx.compose.ui.input.key.type
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalLayoutDirection
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.rememberTextMeasurer
import androidx.compose.ui.window.Dialog
import androidx.compose.ui.window.DialogProperties
import dev.monochromatic.musicplayer.core.CHAPTERS_HEADING
import dev.monochromatic.musicplayer.core.CreaseState
import dev.monochromatic.musicplayer.core.FILE_DETAILS_CELL_GAP_DP
import dev.monochromatic.musicplayer.core.FILE_DETAILS_SIDE_MARGIN_DP
import dev.monochromatic.musicplayer.core.FactCell
import dev.monochromatic.musicplayer.core.FileDetailsRow
import dev.monochromatic.musicplayer.core.FileFactGroup
import dev.monochromatic.musicplayer.core.TrackFileInfo
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.fileDetailRows
import dev.monochromatic.musicplayer.core.fileDetailsCellWidthPx
import dev.monochromatic.musicplayer.core.fileDetailsColumnCount
import dev.monochromatic.musicplayer.core.fileDetailsFolder
import dev.monochromatic.musicplayer.core.fileDetailsPlacement
import dev.monochromatic.musicplayer.core.layoutFactGroups
import dev.monochromatic.musicplayer.core.splitLongTextRows
import dev.monochromatic.musicplayer.core.trackFileNameOf
import dev.monochromatic.musicplayer.generated.FileDetailsDialog
import dev.monochromatic.musicplayer.generated.FileDetailsDialogState
import dev.monochromatic.musicplayer.generated.S_FactCell
import dev.monochromatic.musicplayer.generated.S_FileDetails
import dev.monochromatic.musicplayer.generated.S_FileFact
import dev.monochromatic.musicplayer.generated.support.slintKeyEventOf
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.delay
import kotlinx.coroutines.withContext

/** How long the dialog waits for a file that answers quickly before appearing with the reading line (D188). */
private const val FILE_DETAILS_OPEN_WAIT_MS: Long = 120L

/** What the reading row says while a slow drive is still being read (D188). */
private const val FILE_DETAILS_READING_TEXT: String = "Reading the file…"

/** What the dialog says when the bounded read gave up or the descriptor could not be opened. */
private const val FILE_DETAILS_UNREADABLE_TEXT: String = "Could not read the file."

/** Test tag of the dialog's full window, used by wiring tests to press outside the card. */
internal const val FILE_DETAILS_DIALOG_TAG: String = "file-details-dialog"

/** Log tag of the File details open and shown lines the capture tool waits for. */
private const val FILE_DETAILS_LOG_TAG: String = "FileDetails"

/** The generated facts list and the cell width the route measured for it. */
private data class FileDetailsView(
    /** Rows the generated dialog draws, in D188 order. */
    val facts: List<S_FileFact>,
    /** Equal width of one fact cell in logical pixels. */
    val cellWidth: Float,
)

/**
 * What: Builds the generated dialog's facts from the shared ordered groups at the current width and text size.
 * Why: The generated screen draws cells of one measured width and full-width values whose measured text overflows it.
 */
private fun buildFileDetailsView(
    track: Track,
    groups: List<FileFactGroup>,
    reading: Boolean,
    listWidthDp: Float,
    measureWidthDp: (String, Boolean) -> Float,
): FileDetailsView {
    /** Rows of the dialog in D188 order. */
    val facts: MutableList<S_FileFact> = mutableListOf()
    facts.add(S_FileFact(kind = 3, value = trackFileNameOf(track.displayPath)))
    facts.add(S_FileFact(kind = 4, value = fileDetailsFolder(track.displayPath)))
    facts.add(S_FileFact(kind = 5))
    if (reading) {
        facts.add(S_FileFact(kind = 6, value = FILE_DETAILS_READING_TEXT))
        return FileDetailsView(facts = facts, cellWidth = listWidthDp)
    }
    if (groups.isEmpty()) {
        facts.add(S_FileFact(kind = 6, value = FILE_DETAILS_UNREADABLE_TEXT))
        return FileDetailsView(facts = facts, cellWidth = listWidthDp)
    }
    /** Width of the label that decides how many equal cells fit in one row. */
    val encoderWidthDp: Float = measureWidthDp("Encoder settings", false)
    /** Number of equal cells that fit the list width at this text size. */
    val columns: Int = fileDetailsColumnCount(
        availableWidthPx = listWidthDp,
        encoderWidthPx = encoderWidthDp,
        gapPx = FILE_DETAILS_CELL_GAP_DP,
    )
    /** Width of each equal cell in logical pixels. */
    val cellWidthDp: Float = fileDetailsCellWidthPx(
        availableWidthPx = listWidthDp,
        columns = columns,
        gapPx = FILE_DETAILS_CELL_GAP_DP,
    )
    /** Groups packed into cells, wide rows and chapters. */
    val layouts = layoutFactGroups(
        groups = groups,
        columns = columns,
        cellWidthPx = cellWidthDp,
        measureValueWidthPx = { value -> measureWidthDp(value, true) },
    )
    /** Widest chapter time measured at this text size, the time column's width. */
    val chapterWidthDp: Float = layouts
        .filter { layout -> layout.heading == CHAPTERS_HEADING }
        .flatMap { layout -> layout.rows }
        .filterIsInstance<FileDetailsRow.Chapter>()
        .maxOfOrNull { chapter -> measureWidthDp(chapter.time, false) }
        ?: 0f
    for (layout in layouts) {
        if (layout.heading.isNotEmpty()) {
            facts.add(S_FileFact(kind = 0, heading = layout.heading))
        }
        for (row in layout.rows) {
            when (row) {
                is FileDetailsRow.Cells -> facts.add(
                    S_FileFact(
                        kind = 1,
                        cells = row.cells.map { cell: FactCell -> S_FactCell(label = cell.label, value = cell.value) },
                    ),
                )
                is FileDetailsRow.Wide -> facts.add(
                    S_FileFact(
                        kind = if (row.longText) 8 else 2,
                        label = row.label,
                        value = row.value,
                    ),
                )
                is FileDetailsRow.Chapter -> facts.add(
                    S_FileFact(
                        kind = 7,
                        label = row.time,
                        value = row.title,
                        labelWidth = chapterWidthDp,
                    ),
                )
            }
        }
    }
    return FileDetailsView(facts = facts, cellWidth = cellWidthDp)
}

/**
 * What: A Compose content function draws the inspected track as one scrolling list of cells and long texts (D188).
 * Why: The listener can read every tag and fact, keep reading while playback advances, and dismiss during a slow read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function fileDetailsDialog(track, measure, crease, beforeRowsPrepared, onInfoRead, onDismiss) {
 *   const info = useFileInfo(track);
 *   return <Dialog onClose={onDismiss}><FileDetailsDialog state={view(info, measure)} /></Dialog>;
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
    /** Rows cut at long text limits for the current facts, built off main so a huge tag list does not stall a frame. */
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
    /** Saved scroll offset of the list, in logical pixels, so a fold rebuild keeps the row on top. */
    var savedScrollY: Float by rememberSaveable(track) { mutableStateOf(0f) }
    /** Scroll offset the restored composition starts with, before its first rows are laid out. */
    val restoreScrollY: Float = remember(track) { savedScrollY }
    /** Whether the restored scroll offset has been applied. */
    var scrollRestored: Boolean by remember(track) { mutableStateOf(restoreScrollY == 0f) }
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
    /** Reading direction of the composition around the dialog window. */
    val outerDirection = LocalLayoutDirection.current
    // A quick answer opens with everything in the list; a slow one opens after the short wait, tall and reading.
    if (openedTall || rowsReady) {
        Dialog(
            onDismissRequest = onDismiss,
            properties = DialogProperties(usePlatformDefaultWidth = false, decorFitsSystemWindows = false),
        ) {
            CompositionLocalProvider(LocalLayoutDirection provides outerDirection) {
            BoxWithConstraints(
                modifier = Modifier
                    .fillMaxSize()
                    .windowInsetsPadding(WindowInsets.safeDrawing)
                    .testTag(FILE_DETAILS_DIALOG_TAG),
            ) {
                /** Device density and text scale of this window. */
                val density = LocalDensity.current
                /** The dialog's width and side insets from the window and fold. */
                val placement = remember(maxWidth, crease, density.density) {
                    fileDetailsPlacement(
                        windowWidthDp = maxWidth.value,
                        creasePresent = crease.present,
                        tabletopBandPresent = crease.tabletopBand != null,
                        creaseWidthPx = crease.widthPxOrNull,
                        density = density.density,
                    )
                }
                /** Width left for the facts rows inside the card's side padding. */
                val listWidthDp: Float = (placement.widthDp - 2f * FILE_DETAILS_SIDE_MARGIN_DP).coerceAtLeast(0f)
                /** Measures text once per width, text size or style change. */
                val textMeasurer = rememberTextMeasurer()
                /** Style of fact labels. */
                val labelStyle = MaterialTheme.typography.bodyMedium
                /** Style of short fact values, drawn semi-bold in the generated screen. */
                val valueStyle = remember(labelStyle) { labelStyle.copy(fontWeight = FontWeight.SemiBold) }
                /** Width of one text in logical pixels, measured in the style the generated screen draws it. */
                val measureWidthDp: (String, Boolean) -> Float = remember(
                    textMeasurer,
                    density,
                    labelStyle,
                    valueStyle,
                ) {
                    { text, bold ->
                        /** Style of this text in the generated screen. */
                        val style = if (bold) valueStyle else labelStyle
                        textMeasurer.measure(
                            text = text,
                            style = style,
                            softWrap = false,
                            maxLines = 1,
                        ).size.width.toFloat() / density.density
                    }
                }
                /** Whether the dialog is still waiting for the read to answer. */
                val reading: Boolean = !rowsReady
                /** Generated facts and cell width for this frame. */
                val view: FileDetailsView = remember(
                    splitGroups,
                    reading,
                    listWidthDp,
                    density.fontScale,
                    textMeasurer,
                    track,
                ) {
                    buildFileDetailsView(
                        track = track,
                        groups = splitGroups,
                        reading = reading,
                        listWidthDp = listWidthDp,
                        measureWidthDp = measureWidthDp,
                    )
                }
                /** Details of the song the card describes. */
                val details = S_FileDetails(
                    name = trackFileNameOf(track.displayPath),
                    folder = fileDetailsFolder(track.displayPath),
                    reading = reading,
                    tall = openedTall,
                )
                /** Generated dialog state, kept across redraws of this dialog. */
                val state: FileDetailsDialogState = remember(track) {
                    FileDetailsDialogState().apply {
                        this.details.value = details
                        this.facts.value = view.facts
                        this.cellWidth.value = view.cellWidth
                        dismiss.f = { onDismiss() }
                    }
                }
                // Copy what changed after composition, never while it runs.
                SideEffect {
                    if (state.details.value != details) state.details.value = details
                    if (state.facts.value != view.facts) state.facts.value = view.facts
                    if (state.cellWidth.value != view.cellWidth) state.cellWidth.value = view.cellWidth
                    state.dismiss.f = { onDismiss() }
                }
                // Put the keyboard on Close once the dialog stands.
                LaunchedEffect(state) {
                    withFrameNanos { }
                    state.reset(false)
                }
                // Restore the saved list place once the rows stand, then remember every later scroll place.
                LaunchedEffect(state, rowsReady) {
                    if (!rowsReady) {
                        return@LaunchedEffect
                    }
                    if (!scrollRestored) {
                        withFrameNanos { }
                        state.scrollTo(restoreScrollY)
                        withFrameNanos { }
                        scrollRestored = true
                    }
                    snapshotFlow { state.scrollY.value }.collect { y ->
                        if (scrollRestored) {
                            savedScrollY = y
                        }
                    }
                }
                Box(
                    modifier = Modifier
                        .fillMaxSize()
                        .onPreviewKeyEvent { event ->
                            if (event.type != KeyEventType.KeyDown) {
                                return@onPreviewKeyEvent false
                            }
                            /** Slint's key text for this Android key. */
                            val key: String = slintKeyEventOf(event).text
                            if (key.isEmpty()) {
                                return@onPreviewKeyEvent false
                            }
                            state.handleKey(key)
                            true
                        },
                ) {
                    generatedScreenHost(fold = crease) {
                        FileDetailsDialog(state, Modifier.fillMaxSize())
                    }
                }
            }
            }
        }
    }
}

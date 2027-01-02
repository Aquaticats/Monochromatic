// What:     `package` places this file beside the folder picker it serves.
// Why:      The picker's names list asks here for its rows.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     The imports bring in Compose's state and effects, its text measuring, and Kotlin coroutines.
// Why:      Widths are measured as the drawn text measures itself, and a large library is measured off the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { useState, useEffect } from "react";
// ```
import android.os.Build
import android.os.SystemClock
import android.util.Log
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFontFamilyResolver
import androidx.compose.ui.platform.LocalLocaleList
import androidx.compose.ui.text.ParagraphIntrinsics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.intl.LocaleList
import androidx.compose.ui.unit.Density
import dev.monochromatic.musicplayer.core.FolderNameRows
import dev.monochromatic.musicplayer.core.RailCell
import dev.monochromatic.musicplayer.core.SameList
import dev.monochromatic.musicplayer.core.cellsOfFirstView
import dev.monochromatic.musicplayer.core.lineStarts
import kotlin.math.ceil
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.ensureActive
import kotlinx.coroutines.withContext

/**
 * Most folder names that are laid into lines during composition, so the first frame shows them.
 *
 * The number is the one D156 chose for the desktop's picker; a choice and no measurement.
 */
internal const val NAMES_LAID_OUT_AT_ONCE: Int = 256

/** Names between two looks at whether the layout off the main thread is still wanted. */
private const val NAMES_BETWEEN_CANCEL_CHECKS: Int = 512

/** Log tag of the folder pane's layout. */
private const val FOLDER_PANE_LOG_TAG: String = "MusicPlayerFolderPane"

/** Everything that decides where the lines of the names list break, but the cells themselves. */
private data class NameRowsKey(
    /** Width of one line in pixels. */
    val availablePx: Int,
    /** Gap between two names on a line. */
    val spacingPx: Int,
    /** Least width of one name's target. */
    val minimumPx: Int,
    /** Padding on each side of one name's text. */
    val paddingPx: Int,
    /** Style the targets take their width from. */
    val style: TextStyle,
    /** Pixels per dp. */
    val density: Float,
    /** The person's text size. */
    val fontScale: Float,
    /** Languages, which change which font draws a name. */
    val locales: LocaleList,
    /** The bold text setting. */
    val boldness: Int,
)

/** Rows together with what they were laid out from. */
private class LaidOutNames(
    /** What the rows were laid out from. */
    val key: NameRowsKey,
    /** The rows. */
    val rows: FolderNameRows,
)

// What:     `fun sameCells(left, right)` tells whether two cells lists hold the very same cell objects.
// Why:      reopening the pane makes a new list around the same cells, and comparing their names would read every
//           folder name.
//
// In TS you'd write (pseudocode):
// ```ts
// const sameCells = (a: RailCell[], b: RailCell[]) => a.length === b.length && a.every((c, i) => c === b[i]);
// ```
/** Whether [left] and [right] hold the same cells, without looking at any name. */
private fun sameCells(left: List<RailCell>, right: List<RailCell>): Boolean =
    left.size == right.size && left.indices.all { at -> left[at] === right[at] }

// What:     `fun LaidOutNames.matches(key, cells)` tells whether these rows were laid out from this key and these rows.
// Why:      the cells are checked by identity, so a new list or a new library costs no name comparison.
//
// In TS you'd write (pseudocode):
// ```ts
// const matches = (laid, key, cells) => laid.key === key && sameCells(laid.rows.cells, cells);
// ```
/** Whether this layout was made from [key] and [cells]. */
private fun LaidOutNames.matches(key: NameRowsKey, cells: List<RailCell>): Boolean =
    this.key == key && sameCells(rows.cells, cells)

/**
 * The last rows laid out, so a picker opened again on the same library at the same size shows its names at once.
 *
 * It is read and written on the main thread only, and holds no context.
 */
private var lastLaidOut: LaidOutNames? = null

/** Lays [key]'s names into rows, measuring each name as its drawn text does; [checkpoint] may stop it. */
private fun layOutNames(
    key: NameRowsKey,
    cells: List<RailCell>,
    density: Density,
    fontResolver: FontFamily.Resolver,
    standsIn: Boolean = false,
    checkpoint: () -> Unit,
): FolderNameRows {
    /** Names measured so far. */
    var measured = 0
    /** First name of each line, for each cell. */
    val starts: List<IntArray> = cells.map { cell ->
        lineStarts(
            count = cell.names.size,
            widthAt = { at ->
                measured += 1
                if (measured % NAMES_BETWEEN_CANCEL_CHECKS == 0) {
                    checkpoint()
                }
                /** Width of the name's text on one line, as `Text` would take it. */
                val textPx: Int = ceil(
                    ParagraphIntrinsics(
                        text = cell.names[at],
                        style = key.style,
                        annotations = emptyList(),
                        density = density,
                        fontFamilyResolver = fontResolver,
                        placeholders = emptyList(),
                        softWrap = true,
                        defaultLocaleList = key.locales,
                    ).maxIntrinsicWidth,
                ).toInt()
                maxOf(key.minimumPx, textPx + key.paddingPx + key.paddingPx)
            },
            availablePx = key.availablePx,
            spacingPx = key.spacingPx,
        )
    }
    return FolderNameRows(cells = cells, lineStartsOfCell = starts, standsIn = standsIn)
}

// What:     `@Composable` marks a function that may keep state between redraws, like a React hook.
// Why:      The list needs rows, and they are only known once every name before them is measured.
//
// In TS you'd write (pseudocode):
// ```ts
// function useFolderNameRows(cells, availablePx, openingKey): FolderNameRows;
// ```
/**
 * Returns the rows of the names list.
 *
 * Up to [NAMES_LAID_OUT_AT_ONCE] names are laid out at once. More are laid out off the main thread, and the rows
 * shown before stay until the new ones are ready (D156). Where none were shown before, rows that stand in are
 * returned: they hold that many names from the cell with [openingKey] on.
 *
 * @param cells letter cells in list order
 * @param availablePx width of one line of names in pixels
 * @param openingKey key of the cell the list opens at, or null for its start
 * @param measurementDensity density whose font scale measures the names, by default the composition's own
 */
@Composable
internal fun rememberFolderNameRows(
    cells: List<RailCell>,
    availablePx: Int,
    openingKey: String?,
    measurementDensity: Density = LocalDensity.current,
): FolderNameRows {
    /** Density and text size whose font scale measures the names. */
    val density: Density = measurementDensity
    /** Finds the font files, as the drawn text does. */
    val fontResolver: FontFamily.Resolver = LocalFontFamilyResolver.current
    /** Languages, which change which font draws a name. */
    val locales: LocaleList = LocalLocaleList.current
    /** Settings of the window, among them bold text. */
    val configuration = LocalConfiguration.current
    /** Bold text setting, which older Android has not. */
    val boldness: Int = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) configuration.fontWeightAdjustment else 0
    /** What these rows are laid out from. */
    val key: NameRowsKey = with(density) {
        NameRowsKey(
            availablePx = availablePx,
            spacingPx = NAME_SPACING.roundToPx(),
            minimumPx = NAME_TARGET_MIN.roundToPx(),
            paddingPx = NAME_TEXT_PADDING.roundToPx(),
            style = listNameStyle(sizeSp = LocalAppTextSizes.current.folderNameSp),
            density = density.density,
            fontScale = density.fontScale,
            locales = locales,
            boldness = boldness,
        )
    }
    /** Rows shown now, which may be older than [key] while new ones are laid out. */
    var shown: LaidOutNames? by remember { mutableStateOf(lastLaidOut?.takeIf { last -> last.matches(key, cells) }) }
    /** Whether the library is small enough to lay out during composition. */
    val small: Boolean = remember(cells) { cells.sumOf { cell -> cell.names.size } <= NAMES_LAID_OUT_AT_ONCE }
    /** Rows of a small library, laid out now, or null when nothing has to be laid out now. */
    val atOnce: LaidOutNames? = if (small && shown?.matches(key, cells) != true) {
        remember(key, SameList(cells)) {
            LaidOutNames(key, layOutNames(key, cells, density, fontResolver, checkpoint = { }))
        }
    } else {
        null
    }
    // `SideEffect` runs after a composition that took effect, like a `useLayoutEffect` without dependencies.
    SideEffect {
        if (atOnce != null) {
            shown = atOnce
            lastLaidOut = atOnce
        }
    }
    // Restarted, and the running layout cancelled, when anything in the key or the cells changes.
    LaunchedEffect(key, SameList(cells)) {
        if (!small && shown?.matches(key, cells) != true) {
            /** When the layout began. */
            val began: Long = SystemClock.elapsedRealtime()
            // `withContext(Dispatchers.Default)` runs the block on a worker thread and waits for it.
            /** Rows of the whole library. */
            val rows: FolderNameRows = withContext(Dispatchers.Default) {
                layOutNames(key, cells, density, fontResolver, checkpoint = { ensureActive() })
            }
            Log.i(
                FOLDER_PANE_LOG_TAG,
                "folder names laid out rows=${rows.size} cells=${cells.size} " +
                    "ms=${SystemClock.elapsedRealtime() - began}",
            )
            /** The finished rows and their key. */
            val built = LaidOutNames(key, rows)
            shown = built
            lastLaidOut = built
        }
    }
    return (atOnce ?: shown)?.rows ?: remember(key, openingKey, SameList(cells)) {
        /** Position of the cell the view opens at. */
        val from: Int = cells.indexOfFirst { cell -> cell.key == openingKey }.coerceAtLeast(0)
        /** When this layout began. */
        val began: Long = SystemClock.elapsedRealtime()
        /** Rows of the first view. */
        val first: FolderNameRows = layOutNames(
            key,
            cellsOfFirstView(cells = cells, from = from, most = NAMES_LAID_OUT_AT_ONCE),
            density,
            fontResolver,
            standsIn = true,
            checkpoint = { },
        )
        Log.i(FOLDER_PANE_LOG_TAG, "first view of folder names laid out ms=${SystemClock.elapsedRealtime() - began}")
        first
    }
}

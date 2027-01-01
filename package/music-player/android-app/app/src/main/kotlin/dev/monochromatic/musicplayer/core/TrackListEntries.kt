// Track list entries for one top-level folder's flat list (D5 and D6). The track list pane draws these
// entries as rows and subfolder headers in the order the folder index gives them. This file is pure logic
// with no Compose imports, so it is unit-tested on the JVM.

// What:     `package dev.monochromatic.musicplayer.core` places these entries beside the folder index they consume.
// Why:      The entries are derived from `FolderEntry`, so they share its package and need no import.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `private const val EXTENSION_SEPARATOR: Char = '.'` separates a file name from its extension.
// Why:      Only the text after the last dot is the extension, so the title and the `ext` field cut on this character.
//
// In TS you'd write (pseudocode):
// ```ts
// const EXTENSION_SEPARATOR = ".";
// ```
/** Separator between a file name and its extension. */
private const val EXTENSION_SEPARATOR: Char = '.'

// What:     `data class TrackRowModel(...)` is one track row as the track list pane draws it.
// Why:      The pane needs only the library index, the title, the optional supporting line, and the current flag.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackRowModel = { indexInLibrary: number; title: string; supportingLine: string | null; isCurrent: boolean };
// ```
/** One track row: its library position, title, optional supporting line, and whether it is the playing track. */
data class TrackRowModel(
    /** Position of the track in the library list, passed back when the row is played. */
    val indexInLibrary: Int,
    /** File name without its extension and without the folder part. */
    val title: String,
    /** Template text under the title, or null when the template shows no text for this track. */
    val supportingLine: String?,
    /** Whether this row is the track that is playing now. */
    val isCurrent: Boolean,
    /**
     * Display path the row was made from, set by a list that reads it when the row is asked for, so that the
     * supporting line does not read it again; null from a list that made every row at once.
     */
    val displayPath: String? = null,
)

// What:     `fun rowWithPlayingFlag(row: TrackRowModel, playingIndex: Int?): TrackRowModel` sets a row's current flag
//           from the playing track's library index.
// Why:      The host builds the rows of a page once and does not rebuild them when the playing track changes, so each
//           visible row learns whether it is playing from this one comparison when it is drawn.
//
// In TS you'd write (pseudocode):
// ```ts
// const rowWithPlayingFlag = (row: TrackRowModel, playingIndex: number | null): TrackRowModel => {
//   const isCurrent = row.indexInLibrary === playingIndex;
//   return isCurrent === row.isCurrent ? row : { ...row, isCurrent };
// };
// ```
/** Returns the row flagged current exactly when its library index is [playingIndex], the row itself when unchanged. */
fun rowWithPlayingFlag(row: TrackRowModel, playingIndex: Int?): TrackRowModel {
    /** Whether this row is the playing track. */
    val isCurrent: Boolean = row.indexInLibrary == playingIndex
    if (isCurrent == row.isCurrent) {
        return row
    }
    return row.copy(isCurrent = isCurrent)
}

// What:     `sealed interface TrackListEntry` is one entry of a folder's flat track list. Its two variants are a
//           track row and a subfolder header.
// Why:      A sealed type lets the pane render both entry kinds exhaustively, as the folder index does.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackListEntry = { kind: "row"; row: TrackRowModel } | { kind: "header"; name: string; trackCount: number };
// ```
/** One entry of a folder's flat track list, either a track row or a subfolder header. */
sealed interface TrackListEntry {
    // What:     `data class RowEntry(val row: TrackRowModel) : TrackListEntry` is a playable track row.
    // Why:      Wrapping the row lets the pane tell it apart from headers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: "row", row };
    // ```
    /** A playable track row inside the folder's list. */
    data class RowEntry(
        /** The row to draw. */
        val row: TrackRowModel,
    ) : TrackListEntry

    // What:     `data class HeaderEntry(val name: String, val trackCount: Int) : TrackListEntry` is the header
    //           row for one subfolder.
    // Why:      The header names the subfolder and counts the tracks directly under it, and its tracks follow it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // { kind: "header", name, trackCount };
    // ```
    /** A header row that names a subfolder and counts the tracks listed directly under it. */
    data class HeaderEntry(
        /** Subfolder path between the top-level folder and the tracks, such as `Album/Disc 1`. */
        val name: String,
        /** Number of tracks listed directly under this header. */
        val trackCount: Int,
    ) : TrackListEntry
}

// What:     `fun trackTitleFor(displayPath: String): String` returns the file name without its last extension.
// Why:      The row title shows the file name only, so the folder part and the extension are removed.
//
// In TS you'd write (pseudocode):
// ```ts
// const trackTitleFor = (displayPath: string): string => {
//   const name = displayPath.split("/").pop() ?? "";
//   const dot = name.lastIndexOf(".");
//   return dot > 0 ? name.slice(0, dot) : name;
// };
// ```
/** File name of a display path with its last extension removed, keeping the name of a hidden file whole. */
fun trackTitleFor(displayPath: String): String {
    /** The file name, which is the last segment of the display path. */
    val fileName: String = displayPath.substringAfterLast(PATH_SEPARATOR_CHAR)
    /** Position of the last dot in the file name, where a dot at the start marks a hidden file. */
    val dotIndex: Int = fileName.lastIndexOf(EXTENSION_SEPARATOR)
    if (dotIndex <= 0) {
        return fileName
    }
    return fileName.substring(0, dotIndex)
}

// What:     `private fun extensionOf(fileName: String): String` returns the text after the last dot of a file name.
// Why:      The template's `ext` field shows the extension without its dot, and a name without one has none.
//
// In TS you'd write (pseudocode):
// ```ts
// const extensionOf = (fileName: string): string => {
//   const dot = fileName.lastIndexOf(".");
//   return dot > 0 ? fileName.slice(dot + 1) : "";
// };
// ```
/** Extension of a file name without its dot, or an empty text when the name has no extension. */
private fun extensionOf(fileName: String): String {
    /** Position of the last dot in the file name, where a dot at the start marks a hidden file. */
    val dotIndex: Int = fileName.lastIndexOf(EXTENSION_SEPARATOR)
    if (dotIndex <= 0) {
        return ""
    }
    return fileName.substring(dotIndex + 1)
}

// What:     `internal fun trackFieldsFor(displayPath: String, measure: TrackMeasure?, folderOverride: String?,
//           lengthSec: Double?)` gathers the template fields of one track.
// Why:      Row supporting lines and the playing track's deck line read the same fields, so both call this one owner;
//           `lengthSec` lets the deck pass a length it already knows, and otherwise the measure's duration stands in.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackFieldsFor(displayPath: string, measure?: TrackMeasure, folderOverride?: string,
//   lengthSec = measure?.durationSec): TrackFields {
//   return { title, file: title, ext, folder, path: displayPath, len: lengthSec, peak: peakText(measure) };
// }
// ```
/**
 * Builds the template fields of one track from its display path, with duration and exact peak taken from its measure.
 * `folderOverride` replaces the folder the display path would give, and an empty string means no folder is known.
 */
internal fun trackFieldsFor(
    displayPath: String,
    measure: TrackMeasure?,
    folderOverride: String? = null,
    lengthSec: Double? = measure?.durationSec,
): TrackFields {
    /** The file name, which is the last segment of the display path. */
    val fileName: String = displayPath.substringAfterLast(PATH_SEPARATOR_CHAR)
    /** The folder path that holds the file, empty for a file at the library root. */
    val parentPath: String = displayPath.substringBeforeLast(PATH_SEPARATOR_CHAR, "")
    /** The innermost folder name, which is the last segment of the parent path. */
    val derivedFolder: String = parentPath.substringAfterLast(PATH_SEPARATOR_CHAR)
    /** What the folder field shows: a caller's answer when given, else the display path's folder. */
    val folderName: String = folderOverride ?: derivedFolder
    /** The file name without its extension, which is also the row title. */
    val title: String = trackTitleFor(displayPath)
    return TrackFields(
        title = title,
        file = title,
        ext = extensionOf(fileName),
        folder = folderName,
        path = displayPath,
        len = lengthSec,
        peak = measurePeakText(measure),
    )
}

// What:     `private fun rowFor(row: FolderTrackRow, currentIndexInLibrary: Int?)` maps one folder track to its row.
// Why:      The title and current flag come from the track and playing index; a line is added in one batch later.
//
// In TS you'd write (pseudocode):
// ```ts
// function rowFor(row: FolderTrackRow, current: number | null): TrackRowModel { /* ... */ }
// ```
/** Maps one folder track to a row with its title and current flag, and no supporting line yet. */
private fun rowFor(row: FolderTrackRow, currentIndexInLibrary: Int?): TrackRowModel {
    /** Display path of the track, which supplies the title. */
    val displayPath: String = row.track.displayPath
    return TrackRowModel(
        indexInLibrary = row.indexInLibrary,
        title = trackTitleFor(displayPath),
        supportingLine = null,
        isCurrent = row.indexInLibrary == currentIndexInLibrary,
    )
}

// What:     `fun trackListEntries(...)` maps one folder's flat list to track list entries in the same order.
// Why:      The pane draws entries in order, so the folder index's own-tracks-first order (D5) and the playback order
//           (D6) carry through unchanged.
//
// In TS you'd write (pseudocode):
// ```ts
// export function trackListEntries(folder: FolderEntry, current: number | null, template = DEFAULT): TrackListEntry[] {
//   return folder.items.map((item) => entryFor(item, current, template));
// }
// ```
/**
 * Maps a folder's flat list to track rows and headers, flagging the playing row and its supporting line.
 *
 * @param withSupportingLines false leaves every row's supporting line null, for a caller that draws the lines itself
 *     from [supportingLineOf] so a new measure never rebuilds the list
 */
fun trackListEntries(
    folder: FolderEntry,
    currentIndexInLibrary: Int?,
    template: String = DEFAULT_TRACK_TEMPLATE,
    measuresByIndex: Map<Int, TrackMeasure> = emptyMap(),
    withSupportingLines: Boolean = true,
): List<TrackListEntry> {
    /** Entries built in folder order, before supporting lines are added. */
    val entries: MutableList<TrackListEntry> = ArrayList(folder.items.size)
    /** Positions of the row entries in [entries], in row order. */
    val rowPositions: MutableList<Int> = mutableListOf()
    /** Inputs of the native row batch, in row order. */
    val inputs: MutableList<RowLineInput> = mutableListOf()
    for (item in folder.items) {
        when (item) {
            is FolderListItem.TrackItem -> {
                /** The row model with no line yet. */
                val row: TrackRowModel = rowFor(item.row, currentIndexInLibrary)
                if (withSupportingLines) {
                    /** Display path of the row's track. */
                    val path: String = item.row.track.displayPath
                    rowPositions.add(entries.size)
                    inputs.add(
                        RowLineInput(
                            path = path,
                            folder = folderOf(path),
                            measure = measuresByIndex[row.indexInLibrary],
                            unplayable = false,
                        ),
                    )
                }
                entries.add(TrackListEntry.RowEntry(row))
            }
            is FolderListItem.SubfolderHeader -> entries.add(TrackListEntry.HeaderEntry(item.name, item.trackCount))
        }
    }
    if (!withSupportingLines) {
        return entries
    }
    /** Lines computed for every row in one batch call. */
    val lines: List<String?> = rowLineTexts(template, inputs)
    for (index in rowPositions.indices) {
        /** Position in the entry list of the row these inputs belong to. */
        val position: Int = rowPositions[index]
        /** The row entry at that position. */
        val entry: TrackListEntry.RowEntry = entries[position] as TrackListEntry.RowEntry
        entries[position] = TrackListEntry.RowEntry(entry.row.copy(supportingLine = lines[index]))
    }
    return entries
}

// What:     `private fun folderOf(displayPath)` gives the innermost folder name of a path.
// Why:      the folder field shows the folder directly around the file, not the whole parent path.
//
// In TS you'd write (pseudocode):
// ```ts
// const folderOf = (path: string) => path.split("/").slice(0, -1).pop() ?? "";
// ```
/** Returns the innermost folder name of a display path, or empty for a root file. */
internal fun folderOf(displayPath: String): String {
    /** The path before the file name. */
    val parent: String = displayPath.substringBeforeLast('/', "")
    return parent.substringAfterLast('/')
}

// What:     `internal const val UNPLAYABLE_ROW_TEXT: String = "Can't be played"` is the second line of a track row
//           whose song could not be played.
// Why:      D122 gives this wording on the desktop and makes the row mark the only in-window sign of such a file, so
//           Android's row says the same words in its own second line.
//
// In TS you'd write (pseudocode):
// ```ts
// const UNPLAYABLE_ROW_TEXT = "Can't be played";
// ```
/** Second line shown for a song that could not be played, as on the desktop (D122). */
internal const val UNPLAYABLE_ROW_TEXT: String = "Can't be played"

// What:     `fun supportingLineOf(displayPath: String, measure: TrackMeasure?, template: String): String?` gives the
//           supporting line of one track row.
// Why:      A row's line depends only on its own path, its own measure and the template, so a row can compute its
//           line when it is drawn instead of the host rebuilding every row when any measure arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// const supportingLineOf = (path: string, measure: TrackMeasure | null, template: string): string | null =>
//   shownLine(evaluate(parse(template), fieldsOf(path, measure)));
// ```
/**
 * Supporting line of one track row from its display path and measure, or null when the template shows nothing.
 * A non-null [folderOverride] replaces the folder field; an empty text means no folder is known for the song.
 * An [unplayable] track's line is [UNPLAYABLE_ROW_TEXT] regardless of the template and folder.
 */
fun supportingLineOf(
    displayPath: String,
    measure: TrackMeasure?,
    template: String,
    folderOverride: String? = null,
    unplayable: Boolean = false,
): String? {
    if (unplayable) {
        return UNPLAYABLE_ROW_TEXT
    }
    /** Effective folder name for the template's folder field. */
    val folder: String = folderOverride ?: folderOf(displayPath)
    return rowLineTexts(
        template = template,
        inputs = listOf(
            RowLineInput(
                path = displayPath,
                folder = folder,
                measure = measure,
                unplayable = false,
            ),
        ),
    ).single()
}

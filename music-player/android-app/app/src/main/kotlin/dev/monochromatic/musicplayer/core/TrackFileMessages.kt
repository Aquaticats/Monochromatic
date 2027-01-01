// Feedback text for the track file actions. Each message names the affected file in plain words and fits two
// visible lines. Pure functions only, so the host JVM checks the wording and the line count.

// What:     `package dev.monochromatic.musicplayer.core` places the message text beside the file action rules.
// Why:      The messages are data built from the file name, so the core layer owns them and the tests read them
//           directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

import dev.monochromatic.musicplayer.LoadFailure
import dev.monochromatic.musicplayer.facts.AudioFileFactsHandle
import dev.monochromatic.musicplayer.facts.FactGroup
import dev.monochromatic.musicplayer.facts.KnownByTheApp
import java.time.Instant
import java.time.ZoneId
import java.time.format.DateTimeFormatter
import java.util.Locale

// What:     `internal const val TRASH_ERROR_ID: String` is the id of the single error message of the track actions.
// Why:      A fixed id lets the next action error replace the visible one instead of stacking another.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRASH_ERROR_ID = "track-action-error";
// ```
/** Id of the error message that the track actions show; a later error replaces it. */
internal const val TRASH_ERROR_ID: String = "track-action-error"

// What:     `enum class TrackActionFailure` lists every failure the track actions can report to the user.
// Why:      A closed set keeps each failure's wording in one place, so no action shows an unnamed or silent error.
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackActionFailure = "COPY_FAILED" | "DELETE_FAILED" | ...;
// ```
/** The closed set of failures a track action can show; each one has exactly one message. */
enum class TrackActionFailure {
    // What:     `COPY_FAILED` means the bytes could not be copied to the cache, so nothing was deleted.
    // Why:      The message must say the file is untouched, since the copy step runs before any delete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // COPY_FAILED = "COPY_FAILED";
    // ```
    /** The copy to the app cache failed or did not match the size, so the file was not deleted. */
    COPY_FAILED,

    // What:     `DELETE_FAILED` means the provider refused or failed to delete after a verified copy.
    // Why:      The file is still in place, so the message says it was not changed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // DELETE_FAILED = "DELETE_FAILED";
    // ```
    /** The provider did not delete the document, so the file remains where it was. */
    DELETE_FAILED,

    // What:     `ROUTE_UNAVAILABLE` means the held folder grant does not cover the file or lacks write access.
    // Why:      The user must choose the folder again, which the message says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ROUTE_UNAVAILABLE = "ROUTE_UNAVAILABLE";
    // ```
    /** The folder grant does not cover this file or cannot change files, so nothing was deleted. */
    ROUTE_UNAVAILABLE,

    // What:     `NO_PARENT` means the folder that holds the file could not be confirmed.
    // Why:      Undo needs the folder, so the app refuses to delete a file it could not restore.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // NO_PARENT = "NO_PARENT";
    // ```
    /** The containing folder could not be confirmed, so the file was kept. */
    NO_PARENT,

    // What:     `RESTORE_FAILED` means Undo could not recreate the file.
    // Why:      The message says where the copy is kept, since it is the only remaining copy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // RESTORE_FAILED = "RESTORE_FAILED";
    // ```
    /** Undo could not recreate the file, and its copy stays in app storage until the app restarts. */
    RESTORE_FAILED,

    // What:     `MEDIASTORE_FAILED` means Android's trash request could not start or was refused with an error.
    // Why:      Android owns the trash here, so the file was not changed and the message says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // MEDIASTORE_FAILED = "MEDIASTORE_FAILED";
    // ```
    /** Android's trash request could not be started, so the file was not changed. */
    MEDIASTORE_FAILED,

    // What:     `MEDIASTORE_RESTORE_FAILED` means Android's restore request could not be started.
    // Why:      The item stays in the Android trash, which the message says.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // MEDIASTORE_RESTORE_FAILED = "MEDIASTORE_RESTORE_FAILED";
    // ```
    /** Android's restore request could not be started, so the item is still in the Android trash. */
    MEDIASTORE_RESTORE_FAILED,

    // What:     `MEDIASTORE_TOO_OLD` means this Android version has no trash request.
    // Why:      The app cannot move the item to trash on that version, and the message says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // MEDIASTORE_TOO_OLD = "MEDIASTORE_TOO_OLD";
    // ```
    /** This Android version has no trash request, so the item was not changed. */
    MEDIASTORE_TOO_OLD,

    // What:     `FILE_MANAGER_FAILED` means no app opened the folder of the file.
    // Why:      A silent failure would look like success, so the user is told the folder did not open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // FILE_MANAGER_FAILED = "FILE_MANAGER_FAILED";
    // ```
    /** No file manager could open the folder of the file. */
    FILE_MANAGER_FAILED,

    // What:     `FILE_MANAGER_NO_FOLDER` means the folder of a media-library track is not known to the app.
    // Why:      The media library gives the app no folder it may show; choosing the folder in the app does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // FILE_MANAGER_NO_FOLDER = "FILE_MANAGER_NO_FOLDER";
    // ```
    /** The track comes from the media library, which gives the app no folder to show. */
    FILE_MANAGER_NO_FOLDER,

    // What:     `FILE_MANAGER_OTHER_PROVIDER` means the chosen folder is not one of the device's storage.
    // Why:      Only the storage provider's folders can be handed to a file manager, so choosing it again from the same
    //           place would not help, and the advice of `FILE_MANAGER_NO_FOLDER` would be wrong.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // FILE_MANAGER_OTHER_PROVIDER = "FILE_MANAGER_OTHER_PROVIDER";
    // ```
    /** The track comes through another provider than the device's storage, whose folders the app cannot show. */
    FILE_MANAGER_OTHER_PROVIDER,

    // What:     `CLIPBOARD_FAILED` means the file name could not be copied.
    // Why:      A failed clipboard write must not look like a copied name.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // CLIPBOARD_FAILED = "CLIPBOARD_FAILED";
    // ```
    /** The file name could not be placed on the clipboard. */
    CLIPBOARD_FAILED,
}

// What:     `fun trackActionFailureMessage(...)` builds the error feedback for one failed track action.
// Why:      Every failure uses the same message id, so the newest error replaces the previous one.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackActionFailureMessage(failure: TrackActionFailure, fileName: string): FeedbackMessage { ... }
// ```
/** Returns the error message for one failure, naming the file in its first line. */
fun trackActionFailureMessage(failure: TrackActionFailure, fileName: String): FeedbackMessage {
    /** Name of the affected file, shortened so the message stays within two lines. */
    val name: String = shortName(fileName)
    return FeedbackMessage(
        id = TRASH_ERROR_ID,
        text = failureText(failure = failure, name = name),
        kind = FeedbackKind.ERROR,
        actionLabel = null,
    )
}

// What:     `private fun failureText(...)` gives the two-line wording of one failure.
// Why:      The wording lives beside the failure names, so a change to one message is one edit.
//
// In TS you'd write (pseudocode):
// ```ts
// function failureText(failure: TrackActionFailure, name: string): string { /* exhaustive switch */ }
// ```
/** Returns the two-line text of one failure, with the shortened file name in its first line. */
private fun failureText(failure: TrackActionFailure, name: String): String = when (failure) {
    TrackActionFailure.COPY_FAILED -> "Could not copy $name.\nNothing was moved to trash."
    TrackActionFailure.DELETE_FAILED -> "Could not move $name to trash.\nThe file was not changed."
    TrackActionFailure.ROUTE_UNAVAILABLE ->
        "Could not move $name to trash.\nChoose the folder again to allow changes."
    TrackActionFailure.NO_PARENT -> "Could not move $name to trash.\nIts folder could not be read, so it was kept."
    TrackActionFailure.RESTORE_FAILED ->
        "Could not put $name back.\nIts copy stays in app storage until the app restarts."
    TrackActionFailure.MEDIASTORE_FAILED -> "Could not move $name to trash.\nThe file was not changed."
    TrackActionFailure.MEDIASTORE_RESTORE_FAILED -> "Could not restore $name.\nIt is still in the Android trash."
    TrackActionFailure.MEDIASTORE_TOO_OLD -> "Could not move $name to trash.\nThis Android version cannot do it."
    TrackActionFailure.FILE_MANAGER_FAILED -> "Could not open the folder of $name.\nNo file manager opened it."
    TrackActionFailure.FILE_MANAGER_NO_FOLDER ->
        "Could not open the folder of $name.\nChoose that folder with Open first."
    TrackActionFailure.FILE_MANAGER_OTHER_PROVIDER ->
        "Could not open the folder of $name.\nThe file manager cannot show folders of other apps."
    TrackActionFailure.CLIPBOARD_FAILED -> "Could not copy the file name of $name."
}

// What:     `fun trashUndoMessage(record: TrashRecord): FeedbackMessage` builds the Undo message of one trash.
// Why:      The message carries the record's own id, so its Undo action finds the right record and no other.
//
// In TS you'd write (pseudocode):
// ```ts
// function trashUndoMessage(record: TrashRecord): FeedbackMessage {
//   return { id: `trash-undo-${record.id}`, text: `Moved ${record.name} to trash`, kind: "UNDO", actionLabel: "Undo" };
// }
// ```
/** Returns the Undo message that says the named file was moved to trash and offers the Undo action. */
fun trashUndoMessage(record: TrashRecord): FeedbackMessage = FeedbackMessage(
    id = record.messageId,
    text = "Moved ${shortName(record.displayName)} to trash",
    kind = FeedbackKind.UNDO,
    actionLabel = TRASH_UNDO_ACTION_LABEL,
)

// What:     `internal const val TRASH_UNDO_ACTION_LABEL: String` is the visible label of the Undo action.
// Why:      The label is accepted D8 wording, and a single constant keeps every Undo message identical.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRASH_UNDO_ACTION_LABEL = "Undo";
// ```
/** Visible label of the Undo action on a trash message. */
internal const val TRASH_UNDO_ACTION_LABEL: String = "Undo"

// What:     `internal const val TRACK_LOAD_ERROR_ID: String` is the id of the message shown when a tapped track cannot
//           be opened.
// Why:      A second failure replaces the first instead of stacking, because the overlay keeps one message per id.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_LOAD_ERROR_ID = "track-load-error";
// ```
/** Id of the error message for a track that could not be opened for playback. */
internal const val TRACK_LOAD_ERROR_ID: String = "track-load-error"

// What:     `fun trackLoadFailureMessage(reason: LoadFailure, fileName: String): FeedbackMessage` words why a tapped
//           track did not start.
// Why:      M6: the open of a track file can stall when the media provider is busy; the message says what happened
//           and what to do, in two lines like the other file errors.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackLoadFailureMessage(reason: LoadFailure, fileName: string): FeedbackMessage { ... }
// ```
/** What the app and its notification say of an open the music library never answered. */
internal const val MUSIC_LIBRARY_DID_NOT_ANSWER: String = "The music library did not answer."

/**
 * Returns the error message for a track that could not be opened, naming the file and the likely remedy.
 *
 * [folderNotThere] is the name of the chosen folder when the track's file cannot be opened because that folder is not
 * there, such as on a card that was taken out. The second line is then the headline the player without tracks says
 * of such a folder.
 */
fun trackLoadFailureMessage(
    reason: LoadFailure,
    fileName: String,
    folderNotThere: String? = null,
): FeedbackMessage = FeedbackMessage(
    id = TRACK_LOAD_ERROR_ID,
    text = when (reason) {
        // What:     `if ... else ...` is an expression here; `String?` is text or nothing.
        // Why:      A card that is out is no fault of the file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // folderNotThere === null ? "No sound could be read from it."
        //   : `The folder “${folderNotThere}” couldn't be read.`
        // ```
        LoadFailure.UNREADABLE -> "Could not play ${shortName(fileName)}.\n" +
            if (folderNotThere == null) {
                "No sound could be read from it."
            } else {
                "The folder “$folderNotThere” couldn't be read."
            }
        LoadFailure.TIMED_OUT ->
            // Proposed words, short enough for two lines at the ordinary font.
            "Could not play ${shortName(fileName)}.\n$MUSIC_LIBRARY_DID_NOT_ANSWER"
        LoadFailure.NO_OUTPUT, LoadFailure.OUTPUT_LOST ->
            "Could not play ${shortName(fileName)}.\nThe sound output could not be opened. Press Play to try again."
    },
    kind = FeedbackKind.ERROR,
    actionLabel = null,
)

/**
 * What: One finished row of File details, as the shared audio-file-facts package orders it.
 * Why: The dialog draws labels, values and long texts according to this shape without knowing tag names.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type FileFactRow = { label: string; value: string; standsBelowItsLabel: boolean };
 * ```
 */
internal data class FileFactRow(
    /** Label of the cell, or above the value when the value is a long text. */
    val label: String,
    /** What the file or the app says for this label. */
    val value: String,
    /** Whether the value stands below its label over the whole width, as comments and lyrics do. */
    val standsBelowItsLabel: Boolean,
)

/**
 * What: One group of File details rows with its quiet heading; an empty heading is the recording's own rows.
 * Why: The dialog shows the group heading only when the file or the app has one.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type FileFactGroup = { heading: string; rows: FileFactRow[] };
 * ```
 */
internal data class FileFactGroup(
    /** Heading of the group, empty for the rows directly under the file name. */
    val heading: String,
    /** Rows of the group in the order the shared package gives them. */
    val rows: List<FileFactRow>,
)

/**
 * What: App-known facts read for one open File details dialog, holding the UniFFI facts object until closed.
 * Why: The file is read once by the shared reader; the dialog asks again for rows when a level arrives, and closes
 * the object in every case.
 */
internal class TrackFileInfo(
    facts: AudioFileFactsHandle? = null,
    /** File size in bytes the app knows, or null when the provider gave none. */
    val sizeBytes: Long? = null,
    /** Modification time in milliseconds the app knows, or null when unknown. */
    val modifiedMillis: Long? = null,
) {
    /** The facts object this object owns; null before a read and after [close]. */
    private var facts: AudioFileFactsHandle? = facts

    /** Whether this object still owns a facts handle. */
    @Synchronized
    fun hasFacts(): Boolean = facts != null

    /**
     * What: Returns the finished groups from the owned handle, or null when the dialog has no handle or closed it.
     * Why: Only this object touches the handle, so a call after close returns no rows instead of reading freed memory.
     */
    @Synchronized
    fun orderedGroups(known: KnownByTheApp): List<FactGroup>? {
        /** The handle while this object still owns it, or null after [close]. */
        val handle: AudioFileFactsHandle = facts ?: return null
        return handle.orderedGroups(known)
    }

    /**
     * What: Takes the handle out and releases it once; a second close does nothing.
     * Why: The handle is never used after release, and calls are synchronized so a row read cannot overlap a close.
     */
    @Synchronized
    fun close() {
        /** The handle owned at this moment, taken out before it is closed. */
        val handle: AudioFileFactsHandle? = facts
        facts = null
        handle?.close()
    }
}

/**
 * What: The exact words File details shows while a true peak was never measured.
 * Why: The Sound rows use finished words; the track menu keeps its own lower-case wording.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const FILE_DETAILS_NOT_MEASURED_TEXT = "Not measured yet";
 * ```
 */
internal const val FILE_DETAILS_NOT_MEASURED_TEXT: String = "Not measured yet"

/** True peak row text for File details: the measured peak with its estimate marker, or "Not measured yet". */
internal fun fileDetailsTruePeakText(measure: TrackMeasure?): String {
    if (measure?.peakDbtp == null) {
        return FILE_DETAILS_NOT_MEASURED_TEXT
    }
    return measureDetailsValue(measure)
}

/**
 * What: Formats one instant in the person's own time zone as `17 Mar 2024, 14:05` in English.
 * Why: Dates in File details are local and unambiguous, and the month stays in English like every other word.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function fileDateText(millis: number, zone: string): string { /* d MMM yyyy, HH:mm, Locale.ENGLISH */ }
 * ```
 */
internal fun fileDateText(
    epochMillis: Long,
    zone: ZoneId = ZoneId.systemDefault(),
): String {
    /** Formatter with a day-first date, the English abbreviated month and a 24-hour clock. */
    val formatter: DateTimeFormatter = DateTimeFormatter.ofPattern("d MMM yyyy, HH:mm", Locale.ENGLISH)
    return formatter.format(Instant.ofEpochMilli(epochMillis).atZone(zone))
}

/**
 * What: Ask the shared audio-file-facts UniFFI object for the finished D188 groups of one inspected file.
 * Why: The package orders every tag and sound fact; the app adds size, dates, duration, true peak and playback level.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const rows = (info: TrackFileInfo | null, measure: TrackMeasure | null): FileFactGroup[] =>
 *   info?.facts?.orderedGroups(knownByTheApp(info, measure)).map(toGroup) ?? [];
 * ```
 */
internal fun fileDetailRows(
    info: TrackFileInfo?,
    measure: TrackMeasure?,
    zone: ZoneId = ZoneId.systemDefault(),
): List<FileFactGroup> {
    if (info == null) {
        return emptyList()
    }
    /** Modification date formatted in the person's zone. */
    val modifiedText: String? = info.modifiedMillis?.let { millis -> fileDateText(millis, zone) }
    /** Values Android knows for the ordered rows; Created stays absent where Android does not know it. */
    val known = KnownByTheApp(
        sizeBytes = info.sizeBytes?.toULong(),
        modified = modifiedText,
        created = null,
        durationSecs = measure?.durationSec,
        truePeak = fileDetailsTruePeakText(measure),
        playbackLevel = playbackLevelText(measure),
    )
    /** Groups from the owned handle, or empty when the dialog already closed its handle. */
    val sharedGroups: List<FactGroup> = info.orderedGroups(known) ?: return emptyList()
    /** Groups converted one by one into the app's own row shape. */
    val groups: MutableList<FileFactGroup> = mutableListOf()
    for (group in sharedGroups) {
        /** Rows of this group converted into the app's row shape. */
        val rows: MutableList<FileFactRow> = mutableListOf()
        for (row in group.rows) {
            rows.add(
                FileFactRow(
                    label = row.label,
                    value = row.value,
                    standsBelowItsLabel = row.standsBelowItsLabel,
                ),
            )
        }
        groups.add(FileFactGroup(heading = group.heading, rows = rows))
    }
    return groups
}

/** Longest text one visible row lays out before the next chunk is its own row. */
internal const val LONG_TEXT_ROW_CHARS: Int = 2_000

/** Number of Unicode code points in [text], as the desktop's splitting counts them. */
private fun codePointCount(text: String): Int = text.codePointCount(0, text.length)

/** Index after [count] code points of [text]. */
private fun indexAfterCodePoints(text: String, count: Int): Int {
    /** Start of the next code point still to count. */
    var index: Int = 0
    /** Code points counted so far. */
    var seen: Int = 0
    while (index < text.length && seen < count) {
        index += Character.charCount(text.codePointAt(index))
        seen += 1
    }
    return index
}

/** Index of the last space before [limit] code points of [line], or the end index of [limit] code points. */
private fun cutPoint(line: String, limit: Int): Int {
    /** Index just after the limit-th code point of the line. */
    val end: Int = indexAfterCodePoints(line, limit)
    return line.lastIndexOf(' ', startIndex = end - 1).let { space ->
        if (space > 0) space + 1 else end
    }
}

/**
 * What: Cuts a long text into bounded pieces at line breaks, blank lines and spaces, keeping every normal text whole.
 * Why: The desktop's Slint dialog and this one both split the same way, so a long lyric or comment is bounded without
 * changing an ordinary paragraph or a blank line between verses.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function splitBelowText(text: string, limit = 2000): string[] { /* bounded pieces of a long text */ }
 * ```
 */
internal fun splitBelowText(
    text: String,
    maxChars: Int = LONG_TEXT_ROW_CHARS,
): List<String> {
    require(maxChars > 0) { "Chunk size must be positive, was $maxChars." }
    if (codePointCount(text) <= maxChars) {
        return listOf(text)
    }
    /** Pieces cut from the text in order. */
    val parts: MutableList<String> = mutableListOf()
    /** Text collected for the next piece. */
    val current = StringBuilder()
    /** Characters in [current]. */
    var currentChars: Int = 0
    for (line in text.split('\n')) {
        if (line.isEmpty()) {
            if (current.isNotEmpty()) {
                parts.add(current.toString())
                current.setLength(0)
                currentChars = 0
            }
            parts.add("")
        } else {
            /** Characters in this line. */
            val lineChars: Int = codePointCount(line)
            if (lineChars > maxChars) {
                if (current.isNotEmpty()) {
                    parts.add(current.toString())
                    current.setLength(0)
                }
                /** Part of this overlong line still to cut. */
                var rest: String = line
                while (codePointCount(rest) > maxChars) {
                    /** End index of the piece cut from [rest]. */
                    val cut: Int = cutPoint(rest, maxChars)
                    parts.add(rest.substring(0, cut))
                    rest = rest.substring(cut)
                }
                current.append(rest)
                currentChars = codePointCount(rest)
            } else {
                /** Characters this line adds to the current piece, including its line break. */
                val added: Int = if (current.isEmpty()) lineChars else lineChars + 1
                if (currentChars + added > maxChars) {
                    parts.add(current.toString())
                    current.setLength(0)
                    currentChars = 0
                }
                if (current.isNotEmpty()) {
                    current.append('\n')
                    currentChars += 1
                }
                current.append(line)
                currentChars += lineChars
            }
        }
    }
    if (current.isNotEmpty() || parts.isEmpty()) {
        parts.add(current.toString())
    }
    return parts
}

/**
 * What: Turns every long text row into one row per piece, keeping the label on the first piece only.
 * Why: The lazy list then builds and lays out only the visible pieces instead of one huge text in one row.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const splitLong = (groups) => groups.map(g => ({ ...g, rows: g.rows.flatMap(splitRow) }));
 * ```
 */
internal fun splitLongTextRows(groups: List<FileFactGroup>): List<FileFactGroup> {
    return groups.map { group ->
        /** Rows of this group, with long texts cut into bounded pieces. */
        val rows: MutableList<FileFactRow> = mutableListOf()
        for (row in group.rows) {
            if (!row.standsBelowItsLabel) {
                rows.add(row)
                continue
            }
            /** Pieces this long text is cut into. */
            val pieces: List<String> = splitBelowText(row.value)
            for ((index, piece) in pieces.withIndex()) {
                rows.add(
                    FileFactRow(
                        label = if (index == 0) row.label else "",
                        value = piece,
                        standsBelowItsLabel = true,
                    ),
                )
            }
        }
        FileFactGroup(heading = group.heading, rows = rows)
    }
}

/**
 * What: Keep the full parent of the library display path.
 * Why: A provider URI is an opaque identifier, while this folder is recognizable in the player.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const folder = (path: string) => path.split("/").slice(0, -1).join("/") || "Library root";
 * ```
 */
internal fun fileDetailsFolder(displayPath: String): String =
    displayPath.substringBeforeLast('/', "").ifEmpty { "Library root" }

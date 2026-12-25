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
        // folderNotThere === null ? "Its file could not be opened."
        //   : `The folder “${folderNotThere}” couldn't be read.`
        // ```
        LoadFailure.UNREADABLE -> "Could not play ${shortName(fileName)}.\n" +
            if (folderNotThere == null) {
                "Its file could not be opened."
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

// What:     `private const val BYTES_PER_UNIT: Double = 1024.0` is the step between the sizes the dialog names.
// Why:      The desktop's File details uses the same step, so both apps print one size the same way.
//
// In TS you'd write (pseudocode):
// ```ts
// const BYTES_PER_UNIT = 1024;
// ```
/** Bytes in a kilobyte, megabyte or gigabyte of the printed size. */
private const val BYTES_PER_UNIT: Double = 1024.0

// What:     `fun humanFileSize(bytes: Long): String` writes a byte count as `1.5 MB`.
// Why:      File details names the size in the unit a person reads at a glance; the format (one decimal, KB, MB or GB)
//           is the desktop's `human_size`.
//
// In TS you'd write (pseudocode):
// ```ts
// function humanFileSize(bytes: number): string {
//   if (bytes >= 1024 ** 3) return (bytes / 1024 ** 3).toFixed(1) + " GB";
//   if (bytes >= 1024 ** 2) return (bytes / 1024 ** 2).toFixed(1) + " MB";
//   return (bytes / 1024).toFixed(1) + " KB";
// }
// ```
/** Returns the size as one decimal and the largest unit of KB, MB or GB that keeps it at one or more. */
fun humanFileSize(bytes: Long): String {
    /** The size as a fraction so the division below keeps its decimals. */
    val value: Double = bytes.toDouble()
    return when {
        value >= BYTES_PER_UNIT * BYTES_PER_UNIT * BYTES_PER_UNIT ->
            String.format(Locale.ROOT, "%.1f GB", value / (BYTES_PER_UNIT * BYTES_PER_UNIT * BYTES_PER_UNIT))
        value >= BYTES_PER_UNIT * BYTES_PER_UNIT ->
            String.format(Locale.ROOT, "%.1f MB", value / (BYTES_PER_UNIT * BYTES_PER_UNIT))
        else -> String.format(Locale.ROOT, "%.1f KB", value / BYTES_PER_UNIT)
    }
}

/**
 * What: File facts returned by a single request, with each unavailable value left null.
 * Why: A provider can return a byte count even when Android cannot read the audio header.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type TrackFileInfo = { sizeBytes?: number, durationSec?: number, sampleRate?: number, channels?: number };
 * ```
 */
internal data class TrackFileInfo(
    /** Use Long so large files keep their full byte count. */
    val sizeBytes: Long?,
    /** Header duration in the same fractional seconds as TrackMeasure. */
    val durationSec: Double? = null,
    /** Samples per channel per second, in Hz. */
    val sampleRate: Int? = null,
    /** Original channel count before playback mixing. */
    val channels: Int? = null,
)

/**
 * What: Build the popup's label and value pairs in reading order.
 * Why: A pending request looks different from a completed read with unavailable fields.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const facts = (info, measure) => [["File size", formatSize(info)], ["Duration", formatTime(measure, info)], ...];
 * ```
 */
internal fun fileDetailRows(info: TrackFileInfo?, measure: TrackMeasure?): List<Pair<String, String>> {
    /** Placeholder for facts that are pending or absent from a completed result. */
    val missing: String = if (info == null) "Reading…" else "Unknown"
    /** Measured length, falling back to the container duration while analysis runs. */
    val duration: Double? = measure?.durationSec ?: info?.durationSec
    // Keep the established file units and distinguish sampled peaks from exact measurements.
    return listOf(
        "File size" to (info?.sizeBytes?.let(::humanFileSize) ?: missing),
        "Duration" to (duration?.let(::durationText) ?: missing),
        "Sample rate" to (info?.sampleRate?.let { rate -> "$rate Hz" } ?: missing),
        "Channels" to (info?.channels?.toString() ?: missing),
        "True peak" to measureDetailsValue(measure),
    )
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

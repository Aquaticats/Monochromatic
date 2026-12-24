// Asks the volume and the documents provider whether a chosen folder is there.
// Asking blocks, so callers ask off the main thread.

// What:     `package` names the namespace.
// Why:      The app's own Android code lives here.
//
// In TS you'd write (pseudocode):
// ```ts
// // The file path is the module; there is no package line.
// ```
package dev.monochromatic.musicplayer

/// What: `Context` is Android's handle on the running app, through which its system services are reached.
/// Why: both questions, to the provider and to the storage service, go through it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Passed in as `app: App`.
/// ```
import android.content.Context
/// What: `Uri` is Android's address type, the sibling of TS's `URL`.
/// Why: a chosen folder is known by its address.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `URL`.
/// ```
import android.net.Uri
/// What: `Environment` holds the names of the states a volume can be in.
/// Why: a volume is read only in the two mounted states.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type VolumeState = "mounted" | "mounted_ro" | "unmounted" | "removed";
/// ```
import android.os.Environment
/// What: `StorageManager` is the system service that lists the volumes: the phone's own, cards and USB drives.
/// Why: it says that a card is out before the provider is asked anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // No browser or Node equivalent; think `os.volumes()`.
/// ```
import android.os.storage.StorageManager
/// What: `DocumentsContract` builds the addresses and column names of the documents provider protocol.
/// Why: the folder is asked about as a document.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: helper functions of the platform.
/// ```
import android.provider.DocumentsContract
/// What: `Log` writes to Android's log.
/// Why: the answer and its failures are traced.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // Built in: `console`.
/// ```
import android.util.Log
/// From this app: `core/TrackFileOps.kt`, the name of Android's own documents provider.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY } from "./core/TrackFileOps";
/// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
/// From this app: `core/FolderAnswer.kt`, the four answers.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { FolderAnswer } from "./core/FolderAnswer";
/// ```
import dev.monochromatic.musicplayer.core.FolderAnswer
/// From this app: `core/DocumentAncestry.kt`, which splits a document id into its volume and path.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { treeDocumentPathOf } from "./core/DocumentAncestry";
/// ```
import dev.monochromatic.musicplayer.core.treeDocumentPathOf
/// What: `FileNotFoundException` is the Java error for a file that is not there.
/// Why: a provider throws it for a folder or volume that is gone.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// // An `Error` whose `code` is "ENOENT".
/// ```
import java.io.FileNotFoundException
// What:     `File` names a file by its path.
// Why:      the table of mounts is one.
//
// In TS you'd write (pseudocode):
// ```ts
// import { readFileSync } from "node:fs";
// ```
import java.io.File
// What:     `IOException` is the failure of reading a file.
// Why:      an unreadable table answers "not read only" and is logged.
//
// In TS you'd write (pseudocode):
// ```ts
// class IOError extends Error {}
// ```
import java.io.IOException

/** Tag of this file's log lines. */
private const val FOLDER_ANSWER_LOG_TAG: String = "FolderAnswer"

/** The ids Android's provider gives the volumes that are part of the phone and cannot be taken out. */
private val BUILT_IN_VOLUME_IDS: Set<String> = setOf("primary", "home")

/** Place of the mount point among the space-separated fields of a line of the table of mounts. */
private const val MOUNT_POINT_FIELD: Int = 1

/** Place of the comma-separated mount options among those fields. */
private const val MOUNT_OPTIONS_FIELD: Int = 3

/**
 * What: `data class` is a record. `Boolean?` is true, false or nothing.
 * Why: one question to the provider yields both whether the folder is there and whether it offers creating files.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * type FolderProbe = { answer: FolderAnswer; supportsCreate: boolean | null };
 * ```
 */
internal data class FolderProbe(
    /** Whether the folder is there. */
    val answer: FolderAnswer,
    /** The provider's create flag, or null when it gave none. */
    val supportsCreate: Boolean? = null,
)

/**
 * Asks whether the folder of [treeUri] is there: first the volume it lies on, then the provider.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function probeFolder(app: App, treeUri: URL): FolderProbe
 * ```
 */
internal fun probeFolder(context: Context, treeUri: Uri): FolderProbe {
    // What:     `if (...) { return ... }` leaves early. `FolderProbe(...)` builds the record.
    // Why:      A volume that is not mounted settles the answer by itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (volumeIsAway(app, treeUri)) return { answer: "GONE", supportsCreate: null };
    // ```
    if (volumeIsAway(context, treeUri)) {
        return FolderProbe(FolderAnswer.GONE)
    }
    // What:     `return try { ... } catch (...) { ... }`: in Kotlin `try` is an expression with a value.
    // Why:      Each way of failing is one of the answers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return askProvider(app, treeUri); } catch (e) { return answerOf(e); }
    // ```
    // What:     `LimitedProviderCalls.call(key) { ... }` runs the block on another thread and stops waiting for it
    //           after the limit every file of a provider gets, throwing `FileNotReached`.
    // Why:      A query of another app cannot be interrupted, and one that hangs would hold the message about a
    //           track, and the thread that decides what a failed write means, for good.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return await withTimeout(limitMs, () => answerOfProvider(app, treeUri)); }
    // catch { return { answer: "SILENT" }; }
    // ```
    return try {
        LimitedProviderCalls.call(treeUri.toString()) { answerOfProvider(context, treeUri) }
    } catch (late: FileNotReached) {
        Log.w(FOLDER_ANSWER_LOG_TAG, "the folder did not answer in time", late)
        FolderProbe(FolderAnswer.SILENT)
    }
}

/**
 * Asks the provider, and names what it threw as one of the answers.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function answerOfProvider(app: App, treeUri: URL): FolderProbe
 * ```
 */
private fun answerOfProvider(context: Context, treeUri: Uri): FolderProbe = try {
    askProvider(context, treeUri)
} catch (denied: SecurityException) {
    Log.w(FOLDER_ANSWER_LOG_TAG, "the folder may not be read", denied)
    FolderProbe(FolderAnswer.DENIED)
} catch (gone: FileNotFoundException) {
    Log.w(FOLDER_ANSWER_LOG_TAG, "the folder is not there", gone)
    FolderProbe(FolderAnswer.GONE)
} catch (failure: IllegalArgumentException) {
    unanswered(failure)
} catch (failure: IllegalStateException) {
    unanswered(failure)
} catch (failure: UnsupportedOperationException) {
    unanswered(failure)
}

/**
 * Tells a folder that is gone from one that gave no answer, by what the provider threw.
 *
 * Android's provider wraps "No root for <volume>" and "Missing file" in an IllegalArgumentException.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function unanswered(failure: Error): FolderProbe
 * ```
 */
private fun unanswered(failure: RuntimeException): FolderProbe {
    // What:     `.orEmpty()` turns a missing message into empty text.
    // Why:      The wrapped error is only named in the message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const notFound = (failure.message ?? "").includes("FileNotFoundException");
    // ```
    /** Whether the message names a file that is not there. */
    val notFound: Boolean = failure.message.orEmpty().contains("FileNotFoundException")
    Log.w(FOLDER_ANSWER_LOG_TAG, "the folder did not answer", failure)
    return FolderProbe(if (notFound) FolderAnswer.GONE else FolderAnswer.SILENT)
}

/**
 * Says whether the folder lies on a card or drive the system lists as not mounted.
 *
 * A volume the system does not list at all is left to the provider to answer.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function volumeIsAway(app: App, treeUri: URL): boolean
 * ```
 */
private fun volumeIsAway(context: Context, treeUri: Uri): Boolean {
    // Another provider's ids name no volume.
    if (treeUri.authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
        return false
    }
    // What:     `val` is `const`. `.documentVolume` is the part of the id before its colon.
    // Why:      It is the card's own number, or "primary".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const volume = treeDocumentId.split(":")[0];
    // ```
    /** The volume the folder lies on. */
    val volume: String = treeDocumentPathOf(DocumentsContract.getTreeDocumentId(treeUri)).documentVolume
    if (volume in BUILT_IN_VOLUME_IDS) {
        return false
    }
    // What:     `getSystemService(StorageManager::class.java)` asks Android for the service of that type;
    //           `::class.java` is the type passed as a value.
    // Why:      The service lists the volumes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const storage = app.service(StorageManager);
    // ```
    /** The system's list of volumes. */
    val storage: StorageManager = context.getSystemService(StorageManager::class.java)
    // What:     `firstOrNull { ... }` is `find`; `it` is the item; `?.state` reads the field or gives nothing.
    // Why:      The volume with the folder's number, if the system still lists it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = storage.volumes.find((v) => v.uuid?.toLowerCase() === volume.toLowerCase())?.state;
    // ```
    /** The state of the folder's volume. */
    val state: String = storage.storageVolumes.firstOrNull { it.uuid.equals(volume, ignoreCase = true) }?.state
        ?: return false
    // A card mounted read only is there, and refuses writes.
    return state != Environment.MEDIA_MOUNTED && state != Environment.MEDIA_MOUNTED_READ_ONLY
}

/**
 * Asks the provider for the folder's own row.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function askProvider(app: App, treeUri: URL): FolderProbe
 * ```
 */
private fun askProvider(context: Context, treeUri: Uri): FolderProbe {
    /** The folder's own document, named through the grant on it. */
    val folder: Uri = DocumentsContract.buildDocumentUriUsingTree(treeUri, DocumentsContract.getTreeDocumentId(treeUri))
    // What:     `?: return ...` leaves with that value when the query answers no cursor (no result set).
    // Why:      A provider that is gone or gave up answers nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rows = query(folder, ["flags"]); if (rows === null) return { answer: "SILENT", supportsCreate: null };
    // ```
    /** The provider's answer: the folder's row. */
    val cursor = context.contentResolver.query(
        folder,
        arrayOf(DocumentsContract.Document.COLUMN_FLAGS),
        null,
        null,
        null,
    ) ?: return FolderProbe(FolderAnswer.SILENT)
    // What:     `use { ... }` runs the block and closes the cursor afterwards, also on a throw.
    // Why:      A cursor left open leaks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { ... } finally { rows.close(); }
    // ```
    return cursor.use { open ->
        if (!open.moveToFirst()) {
            FolderProbe(FolderAnswer.GONE)
        } else {
            /** Where the flags stand in the row, or -1. */
            val flagsColumn: Int = open.getColumnIndex(DocumentsContract.Document.COLUMN_FLAGS)
            // What:     `.toLong()` widens a 32-bit number; `and` is the bit operator TS writes `&`.
            // Why:      One bit of the flags offers creating files.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const supportsCreate = column < 0 ? null : (flags & FLAG_DIR_SUPPORTS_CREATE) !== 0;
            // ```
            /** The create flag read from the row. */
            val supportsCreate: Boolean? = if (flagsColumn < 0) {
                null
            } else {
                open.getLong(flagsColumn) and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong() != 0L
            }
            FolderProbe(FolderAnswer.THERE, supportsCreate)
        }
    }
}

/**
 * Whether the card or stick the folder of [treeUri] lies on is mounted read only: Android's volume says so, or the
 * system's table of mounts does.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function volumeIsMountedReadOnly(app: App, treeUri: URL): boolean
 * ```
 */
internal fun volumeIsMountedReadOnly(context: Context, treeUri: Uri): Boolean {
    /** Volume part of the tree's document id, such as `primary` or `1A2B-3C4D`. */
    val volume: String = treeDocumentPathOf(DocumentsContract.getTreeDocumentId(treeUri)).documentVolume
    if (volume in BUILT_IN_VOLUME_IDS) {
        return false
    }
    /** The system's storage service. */
    val storage: StorageManager = context.getSystemService(StorageManager::class.java)
    /** State of the mounted volume, or null when the system lists none with this id. */
    val state: String? = storage.storageVolumes.firstOrNull { it.uuid.equals(volume, ignoreCase = true) }?.state
    if (state == Environment.MEDIA_MOUNTED_READ_ONLY) {
        return true
    }
    // What:     `File(...).readText()` reads a whole small text file; this one the kernel writes, listing every mount.
    // Why:      a card remounted read only after its mount keeps the state "mounted" in the volume list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try { return mountsReadOnly(readFileSync("/proc/self/mounts", "utf8"), volume); } catch { return false; }
    // ```
    return try {
        mountsReadOnly(File("/proc/self/mounts").readText(), volume)
    } catch (expectedFailure: IOException) {
        Log.w(FOLDER_ANSWER_LOG_TAG, "the table of mounts could not be read", expectedFailure)
        false
    }
}

/**
 * Whether [mounts], in the form of `/proc/mounts`, mounts the volume [volume] read only.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function mountsReadOnly(mounts: string, volume: string): boolean
 * ```
 */
internal fun mountsReadOnly(mounts: String, volume: String): Boolean =
    // What:     `lineSequence().any { ... }` asks whether one line passes, like `lines.some`.
    // Why:      a line is `device point type options 0 0`, and `ro` among the options means read only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return mounts.split("\n").some((line) => { const [, point, , options] = line.split(" "); ... });
    // ```
    mounts.lineSequence().any { line ->
        /** Fields of one mount. */
        val fields: List<String> = line.split(' ')
        fields.size > MOUNT_OPTIONS_FIELD &&
            fields[MOUNT_POINT_FIELD].substringAfterLast('/').equals(volume, ignoreCase = true) &&
            (fields[MOUNT_POINT_FIELD].startsWith("/mnt/media_rw/") ||
                fields[MOUNT_POINT_FIELD].startsWith("/storage/")) &&
            "ro" in fields[MOUNT_OPTIONS_FIELD].split(',')
    }

/**
 * Names the chosen folder that [trackUri] lies in, when that folder is gone or its access was taken away; null when
 * it is there, when its provider does not say, or when the track is none of it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function nameOfFolderNotThere(app: App, trackUri: string): string | null
 * ```
 */
internal fun nameOfFolderNotThere(context: Context, trackUri: String): String? {
    // What:     `?: return null` leaves with nothing when there is no chosen folder.
    // Why:      Tracks of the device's own library lie in no chosen folder.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const tree = heldRoot(app); if (tree === null) return null;
    // ```
    /** The chosen folder, also when its access was taken away: a track then fails because of the folder. */
    val tree: Uri = LibraryRoot.rememberedRoot(context) ?: return null
    // A track of the folder is a document below its tree address.
    if (!trackUri.startsWith("$tree/document/")) {
        return null
    }
    // Only a folder known to be gone is blamed: a provider that hangs or refuses leaves the reason unsaid.
    if (LibraryRoot.heldRoot(context) != null && probeFolder(context, tree).answer != FolderAnswer.GONE) {
        return null
    }
    return SafTreeSource.treeFolderNameOf(tree)
}

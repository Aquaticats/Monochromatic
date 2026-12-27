// Real implementations of the track context menu actions that do not move a file: copy the file name, show the folder,
// start shuffle from a track, and read whether the held folder grant can change files. Failures are thrown as
// TrackActionException so the host can show each one in the feedback overlay.

// What:     `package dev.monochromatic.musicplayer` places the menu actions beside the host that calls them.
// Why:      The host calls these functions with the context and the controller, both in this package.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     Imports from `android.content` bring in the context, clipboard, and intent types the actions use.
// Why:      Copy filename writes the clipboard, and show in file manager starts an activity through an intent.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ClipboardManager, Intent } from "android/content";
// ```
import android.content.ClipData
import android.content.ClipboardManager
import android.content.Context
import android.content.Intent
// What: ParcelFileDescriptor is an open file descriptor handed out by Android.
// Why: File details reads the file through the same bounded descriptor open the measuring uses.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FileHandle } from "node:fs/promises";
// ```
import android.os.ParcelFileDescriptor
// What: TrackFileInfo comes from dev.monochromatic.musicplayer.core.
// Why: Keep size available when only the audio read fails.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackFileInfo } from "dev/monochromatic/musicplayer/core";
// ```
import dev.monochromatic.musicplayer.core.TrackFileInfo
import android.net.Uri
// What: toUri comes from androidx.core.net.
// Why: Convert library URI strings using the same Android extension as the track measurement reader.
//
// In TS you'd write (pseudocode):
// ```ts
// import { toUri } from "androidx/core/net";
// ```
import androidx.core.net.toUri
import android.provider.DocumentsContract
import android.provider.MediaStore
import android.util.Log
import dev.monochromatic.musicplayer.core.PlaybackMode
import dev.monochromatic.musicplayer.core.TRASH_SAF_AUTHORITY
import dev.monochromatic.musicplayer.core.TrackActionFailure
// What:     `TrashRoute` names the ways a track can be trashed.
// Why:      the virtual folder's trash choice answers one of them.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { TrashRoute } from "./core/TrackFileOps";
// ```
import dev.monochromatic.musicplayer.core.TrashRoute
import dev.monochromatic.musicplayer.core.authorityOf
import dev.monochromatic.musicplayer.core.trackFileNameOf
// What:     `trashRouteFor` is the pure rule choosing a track's trash route.
// Why:      the virtual folder's trash choice is the only place that calls it for a shown visit.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { trashRouteFor } from "./core/TrackFileOps";
// ```
import dev.monochromatic.musicplayer.core.trashRouteFor
// What:     `writableTreeHolding` finds a writable granted tree holding a document address.
// Why:      a virtual folder offers trash only for songs of a writable storage provider tree.
//
// In TS you'd write (pseudocode):
// ```ts
// // import { writableTreeHolding } from "./core/TrackFileOps";
// ```
import dev.monochromatic.musicplayer.core.writableTreeHolding

// What:     `private const val TRACK_ACTION_TAG: String` names the log lines of this file.
// Why:      The tag separates menu action decisions from the trash flow and the rest of the app.
//
// In TS you'd write (pseudocode):
// ```ts
// const TRACK_ACTION_TAG = "TrackActions";
// ```
/** Tag of the log lines written by the track menu actions. */
private const val TRACK_ACTION_TAG: String = "TrackActions"

// What:     `class TrackActionException` carries one user-visible failure out of a track action.
// Why:      Throwing a typed exception keeps the failure name in the type, so the host maps it to its one message.
//
// In TS you'd write (pseudocode):
// ```ts
// class TrackActionException extends Error { constructor(readonly failure: TrackActionFailure, cause?: unknown) {} }
// ```
/**
 * Failure of one track action, naming which user-visible message applies, with the underlying cause when there is one.
 */
class TrackActionException(
    // What:     `val failure: TrackActionFailure` names the message the host shows.
    // Why:      The host maps this one value to the feedback text, so the failure stays typed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly failure: TrackActionFailure;
    // ```
    /** Which user-visible failure occurred. */
    val failure: TrackActionFailure,
    cause: Throwable? = null,
) : Exception(failure.name, cause)

// What:     `internal fun trackActionFailure(...)` throws the typed failure for one call site.
// Why:      Call sites use it as a value that never returns, so each function keeps few throw statements.
//
// In TS you'd write (pseudocode):
// ```ts
// function trackActionFailure(failure, cause?): never { throw new TrackActionException(failure, cause); }
// ```
/** Throws a track action exception for one failure; the call site reads as a failure value that never returns. */
internal fun trackActionFailure(failure: TrackActionFailure, cause: Throwable? = null): Nothing =
    throw TrackActionException(failure, cause)

// What:     `internal data class TrackMenuTarget` pins the track a menu was opened for.
// Why:      The menu must act on the track it opened for, even if a rescan moves the library index meanwhile. So the
//           track names the song and the index is only where to look first (`rowNow`).
//
// In TS you'd write (pseudocode):
// ```ts
// type TrackMenuTarget = { indexInLibrary: number; track: Track };
// ```
/** Library index and track of the row whose context menu is open. */
internal data class TrackMenuTarget(
    // What:     `val indexInLibrary: Int` is the load-order index the controller plays by.
    // Why:      Play and shuffle look at this index first for the track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // indexInLibrary: number;
    // ```
    /** Load-order index of the track when the menu opened. */
    val indexInLibrary: Int,
    // What:     `val track: Track` is the track itself, with its URI and display path.
    // Why:      Trash and file-system actions use the URI, so they never act on a row index alone.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // track: Track;
    // ```
    /** Track the menu was opened for, with its URI and display path. */
    val track: Track,
)

// What:     `internal fun rowNow(...)` answers the row that holds the menu's song in the list as it is now. `Int?` is a
//           whole number that may be null, TS's `number | null`.
// Why:      another list can arrive while the menu is open, and then the row the menu opened on holds another song.
// Gotcha:   an unchanged row is answered at once; a song that moved or left the list is looked up by its address
//           (`PackedTracks.positionOfUri`), which goes through no more than a few rows.
//
// In TS you'd write (pseudocode):
// ```ts
// function rowNow(controller: PlayerController, target: TrackMenuTarget): number | null {
//   if (controller.uriAt(target.indexInLibrary) === target.track.uri) return target.indexInLibrary;
//   const found = controller.indexOfUri(target.track.uri);
//   return found < 0 ? null : found;
// }
// ```
/** Row that holds the target's track now, found by its URI, or null when the list no longer holds it. */
internal fun rowNow(controller: PlayerController, target: TrackMenuTarget): Int? {
    // The row the menu opened on is looked at first: most often the list is still the same one.
    if (controller.uriAt(target.indexInLibrary) == target.track.uri) {
        return target.indexInLibrary
    }
    /** Where the list holds the track, or -1. */
    val found: Int = controller.indexOfUri(target.track.uri)
    if (found < 0) {
        Log.i(TRACK_ACTION_TAG, "the menu's song left the list; nothing is played")
        return null
    }
    return found
}

// What:     `internal fun copyFilename(...)` places the track's file name on the clipboard.
// Why:      Copy filename is a plain clipboard write, and a failed write must be reported instead of looking copied.
//
// In TS you'd write (pseudocode):
// ```ts
// async function copyFilename(track: Track): Promise<void> { await
//   navigator.clipboard.writeText(trackFileNameOf(track.displayPath)); }
// ```
/** Copies the track's file name to the system clipboard, throwing CLIPBOARD_FAILED when the clipboard refuses. */
internal fun copyFilename(context: Context, track: Track) {
    /** File name of the track, without its folders. */
    val name: String = trackFileNameOf(track.displayPath)
    /** System clipboard service, or null when the device has none. */
    val clipboard: ClipboardManager = context.getSystemService(Context.CLIPBOARD_SERVICE) as? ClipboardManager
        ?: trackActionFailure(TrackActionFailure.CLIPBOARD_FAILED)
    try {
        clipboard.setPrimaryClip(ClipData.newPlainText("File name", name))
    } catch (expectedFailure: SecurityException) {
        Log.w(TRACK_ACTION_TAG, "clipboard write refused", expectedFailure)
        trackActionFailure(TrackActionFailure.CLIPBOARD_FAILED, expectedFailure)
    }
    Log.i(TRACK_ACTION_TAG, "file name copied")
}

// What:     `internal fun showInFileManager(...)` opens the folder that holds the track in a file manager.
// Why:      The folder is reachable only for picked-folder tracks, so the media library refuses with a message.
//
// In TS you'd write (pseudocode):
// ```ts
// function showInFileManager(track: Track): void { window.open(folderUrlOf(track)); }
// ```
/**
 * Opens the folder of a picked-folder track in the system file manager.
 *
 * @throws TrackActionException with FILE_MANAGER_NO_FOLDER for media-library tracks, FILE_MANAGER_OTHER_PROVIDER for
 *     tracks of any other source than the device's storage, or FILE_MANAGER_FAILED when no folder can be confirmed or
 *     no app opens it
 */
internal fun showInFileManager(context: Context, track: Track) {
    /** Provider the track comes from, or null when it is not a content URI. */
    val authority: String? = authorityOf(track.uri)
    if (authority != TRASH_SAF_AUTHORITY) {
        Log.w(TRACK_ACTION_TAG, "show in file manager has no folder for tracks of authority=$authority")
        trackActionFailure(
            if (authority == MediaStore.AUTHORITY) {
                TrackActionFailure.FILE_MANAGER_NO_FOLDER
            } else {
                TrackActionFailure.FILE_MANAGER_OTHER_PROVIDER
            },
        )
    }
    /** URI of the track document under its granted tree. */
    val documentUri: Uri = track.uri.toUri()
    /** Tree URI of the grant that lists the track, built from the document's tree identifier. */
    val treeUri: Uri = try {
        DocumentsContract.buildTreeDocumentUri(TRASH_SAF_AUTHORITY, DocumentsContract.getTreeDocumentId(documentUri))
    } catch (expectedFailure: IllegalArgumentException) {
        Log.w(TRACK_ACTION_TAG, "track URI has no tree", expectedFailure)
        trackActionFailure(TrackActionFailure.FILE_MANAGER_FAILED, expectedFailure)
    }
    /** Document id of the folder that holds the track, confirmed by the provider. */
    val parentId: String = parentIdOf(context = context, treeUri = treeUri, documentUri = documentUri)
        ?: trackActionFailure(TrackActionFailure.FILE_MANAGER_FAILED)
    /** URI of the folder itself, for the file manager to open. */
    val folderUri: Uri = DocumentsContract.buildDocumentUriUsingTree(treeUri, parentId)
    /** Intent that asks any app able to view folders to open the folder with read access. */
    val intent = Intent(Intent.ACTION_VIEW)
        .setDataAndType(folderUri, DocumentsContract.Document.MIME_TYPE_DIR)
        .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    try {
        context.startActivity(intent)
    } catch (expectedFailure: Exception) {
        Log.w(TRACK_ACTION_TAG, "no app opened the folder", expectedFailure)
        trackActionFailure(TrackActionFailure.FILE_MANAGER_FAILED, expectedFailure)
    }
    Log.i(TRACK_ACTION_TAG, "folder opened in file manager")
}

// What:     `internal fun writableGrantCovers(...)` reports whether the held folder grant can still change files.
// Why:      The copy-back needs write access, and the picker grant persisted by the app is read-only in the current
//           build.
//
// In TS you'd write (pseudocode):
// ```ts
// function writableGrantCovers(treeUri: string | null): boolean { return persisted.some(p => p.uri === treeUri &&
//   p.write); }
// ```
/** Returns true when the persisted permissions include write access for the given tree URI. */
internal fun writableGrantCovers(context: Context, treeUri: Uri?): Boolean {
    if (treeUri == null) {
        return false
    }
    /** Persisted permissions the system holds for this app. */
    val permissions = context.contentResolver.persistedUriPermissions
    /** Whether a persisted permission for this tree grants write access. */
    val writable: Boolean = permissions.any { permission ->
        permission.uri.toString() == treeUri.toString() && permission.isWritePermission
    }
    Log.i(TRACK_ACTION_TAG, "writable grant covers tree=$writable")
    return writable
}

/** Returns every granted tree the app may write to, as address texts, so a virtual folder finds each song's own. */
internal fun writableTreeAddresses(context: Context): List<String> =
    context.contentResolver.persistedUriPermissions
        .filter { permission ->
            permission.isReadPermission && permission.isWritePermission && DocumentsContract.isTreeUri(permission.uri)
        }
        .map { permission -> permission.uri.toString() }

/**
 * Chooses the trash route for [trackUri] during the visit that is showing: a song in a storage provider's tree the
 * app may write to takes that folder's copy-back route, and a lent song or a read-only folder has none.
 */
internal fun trashRouteForVisit(context: Context, trackUri: String): TrashRoute {
    /** The writable tree holding the song, or null when no writable storage tree covers it. */
    val tree: String = writableTreeHolding(trackUri, writableTreeAddresses(context)) ?: return TrashRoute.UNAVAILABLE
    return trashRouteFor(trackUri = trackUri, treeUri = tree, writableGrant = true)
}

/** The trash route and tree of one track in the visit or library that is showing. */
internal data class TrashChoice(val route: TrashRoute, val tree: Uri?)

/** Decides the trash route and tree of [trackUri] in one place for the menu and its action. */
internal fun trashChoiceFor(context: Context, controller: PlayerController, trackUri: String): TrashChoice {
    /** The visit that is showing, or null for the person's own library. */
    val visit: OutsideVisit? = controller.visit
    if (visit != null && visit.folder == null) {
        /** The writable tree holding this song, or null when none does. */
        val tree: Uri? = writableTreeHolding(trackUri, writableTreeAddresses(context))?.let { address ->
            Uri.parse(address)
        }
        /** The route the visit's rule gives this song. */
        val route: TrashRoute = trashRouteForVisit(context, trackUri)
        return TrashChoice(route = route, tree = if (route == TrashRoute.UNAVAILABLE) null else tree)
    }
    /** Tree of the held folder grant, or null when no folder is held. */
    val heldTree: Uri? = visit?.folder?.tree ?: LibraryRoot.heldRoot(context)
    /** Whether the held grant can still change files. */
    val writable: Boolean = writableGrantCovers(context = context, treeUri = heldTree)
    return TrashChoice(
        route = trashRouteFor(trackUri = trackUri, treeUri = heldTree?.toString(), writableGrant = writable),
        tree = heldTree,
    )
}

/** Whether the track menu offers Move to trash for [trackUri] while [controller] shows its visit. */
internal fun trashOfferedInVisit(context: Context, controller: PlayerController, trackUri: String): Boolean {
    if (controller.visit == null || controller.visit?.folder != null) {
        return true
    }
    return trashChoiceFor(context, controller, trackUri).route != TrashRoute.UNAVAILABLE
}

// What:     `internal fun shuffleFromHere(...)` starts shuffled playback of the page at the given track.
// Why:      D7 names shuffle from a track, and the page scope is set first so the shuffle follows the visible list.
//
// In TS you'd write (pseudocode):
// ```ts
// function shuffleFromHere(index: number): void { controller.setPlaybackMode("shuffle_page");
//   controller.playIndex(index); }
// ```
/** Sets shuffle over the displayed page, then starts playback at the given library index. */
internal fun shuffleFromHere(controller: PlayerController, indexInLibrary: Int) {
    Log.i(TRACK_ACTION_TAG, "shuffle from here index=$indexInLibrary")
    controller.setPlaybackMode(PlaybackMode.SHUFFLE_PAGE)
    controller.playIndex(indexInLibrary)
}

// What:     `internal fun trackFileSizeBytes(...)` reads the size of one track file from its provider.
// Why:      File details shows the size when the app does not already hold it; the provider call is bounded so a
//           provider that never answers holds nothing.
//
// In TS you'd write (pseudocode):
// ```ts
// async function trackFileSizeBytes(track: Track): Promise<number | null> { /* query OpenableColumns.SIZE */ }
// ```
/** Returns the file size the provider reports for the track, or null when it reports none or the file is gone. */
internal fun trackFileSizeBytes(context: Context, track: Track): Long? {
    if (track.uri.startsWith("/")) {
        /** The file at an absolute path, whose length is its size. */
        val file = java.io.File(track.uri)
        return if (file.isFile) file.length() else null
    }
    return try {
        LimitedProviderCalls.call(track.uri) {
            context.contentResolver.query(
                track.uri.toUri(),
                arrayOf(android.provider.OpenableColumns.SIZE),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst() && !cursor.isNull(0)) cursor.getLong(0) else null
            }
        }
    } catch (expectedFailure: Exception) {
        Log.w(TRACK_ACTION_TAG, "size query failed", expectedFailure)
        null
    }
}

/**
 * What: Reads the modification time of one track file from what the app holds, or asks its provider.
 * Why: File details shows Modified from the library facts the app already holds, with a bounded provider query as
 * fallback; a local path answers from its own file.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function trackModifiedMillis(context: Context, track: Track, held: SongFacts | null): number | null {
 *   if (track.uri.startsWith("/")) return fileStat(track.uri).mtime > 0 ? fileStat(track.uri).mtime : null;
 *   if (held && held.modifiedMs > 0) return held.modifiedMs;
 *   return queryProviderModified(context, track.uri);
 * }
 * ```
 */
private fun trackModifiedMillis(context: Context, track: Track, held: SongFacts?): Long? {
    if (track.uri.startsWith("/")) {
        return java.io.File(track.uri).lastModified().takeIf { millis -> millis > 0L }
    }
    if (held != null && held.modifiedMs > 0L) {
        return held.modifiedMs
    }
    return try {
        LimitedProviderCalls.call(track.uri) {
            /** MediaStore reports seconds in DATE_MODIFIED; providers report milliseconds in last_modified. */
            val isMediaStore: Boolean = track.uri.toUri().authority == MediaStore.AUTHORITY
            /** Column name that provider answers with for this kind of URI. */
            val column: String = if (isMediaStore) {
                MediaStore.Audio.Media.DATE_MODIFIED
            } else {
                DocumentsContract.Document.COLUMN_LAST_MODIFIED
            }
            /** Raw value the provider reports, or null when absent. */
            val raw: Long? = context.contentResolver.query(
                track.uri.toUri(),
                arrayOf(column),
                null,
                null,
                null,
            )?.use { cursor ->
                if (cursor.moveToFirst() && !cursor.isNull(0)) cursor.getLong(0) else null
            }
            if (raw == null || raw <= 0L) {
                null
            } else if (isMediaStore) {
                raw * MILLIS_PER_SECOND
            } else {
                raw
            }
        }
    } catch (expectedFailure: Exception) {
        Log.w(TRACK_ACTION_TAG, "modified time query failed", expectedFailure)
        null
    }
}

/** Milliseconds in one second, the unit MediaStore reports modification times in. */
private const val MILLIS_PER_SECOND: Long = 1000L

/**
 * What: Reads the creation time of a local file where Android knows it.
 * Why: Content providers expose no creation column, so only a file path can answer Created and others stay Unknown.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function trackCreatedMillis(track: Track): number | null {
 *   if (!track.uri.startsWith("/")) return null;
 *   try { return readAttributes(track.uri).creationTime > 0 ? readAttributes(track.uri).creationTime : null; }
 *   catch { return null; }
 * }
 * ```
 */
private fun trackCreatedMillis(track: Track): Long? {
    if (!track.uri.startsWith("/")) {
        return null
    }
    return try {
        /** File attributes including the creation time where the filesystem keeps one. */
        val attributes: java.nio.file.attribute.BasicFileAttributes = java.nio.file.Files.readAttributes(
            java.io.File(track.uri).toPath(),
            java.nio.file.attribute.BasicFileAttributes::class.java,
            java.nio.file.LinkOption.NOFOLLOW_LINKS,
        )
        attributes.creationTime().toMillis().takeIf { millis -> millis > 0L }
    } catch (expectedFailure: Exception) {
        Log.w(TRACK_ACTION_TAG, "creation time could not be read", expectedFailure)
        null
    }
}

/** Extension hint for the shared reader, or empty when the file name has none. */
private fun fileExtensionOf(track: Track): String {
    /** File name shown and used for the extension hint. */
    val name: String = trackFileNameOf(track.displayPath).ifEmpty { track.uri.substringAfterLast('/') }
    return name.substringAfterLast('.', "").lowercase(java.util.Locale.ROOT)
}

/**
 * What: Opens the track through a bounded descriptor, asks the shared Rust package for every fact, and returns what
 * Android knows beside it. The descriptor is closed in every case and no MediaExtractor is used.
 * Why: File details is filled from the one shared reader (D188); a provider that never answers leaves no open
 * descriptor behind, and the dialog still shows the fields the app already holds.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const info = { handle: readFacts(openBounded(track)), sizeBytes: size, modifiedMillis: modified,
 *   createdMillis: created };
 * ```
 */
internal fun readTrackFileInfo(context: Context, track: Track): TrackFileInfo {
    /** Listing facts the app already holds for this track, when a listed track passed through. */
    val held: SongFacts? = HeldTrackFacts.factsOf(track.uri)
    /** File size from the held facts, or a bounded provider query. */
    val sizeBytes: Long? = held?.sizeBytes?.takeIf { bytes -> bytes > 0L }
        ?: trackFileSizeBytes(context, track)?.takeIf { bytes -> bytes >= 0L }
    /** Modification time from the held facts or a bounded provider query. */
    val modifiedMillis: Long? = trackModifiedMillis(context, track, held)
    /** Creation time where Android knows it. */
    val createdMillis: Long? = trackCreatedMillis(track)
    // What: `LimitedProviderCalls.call` bounds the descriptor open and closes a late-arriving descriptor.
    // Why: A provider that never answers must not hold the dialog's read open forever.
    /** Open read-only descriptor for this file, bounded like the measuring's open. */
    val descriptor: ParcelFileDescriptor? = try {
        LimitedProviderCalls.call(
            uri = track.uri,
            discard = { late: ParcelFileDescriptor? -> late?.close() },
        ) {
            if (track.uri.startsWith("/")) {
                ParcelFileDescriptor.open(java.io.File(track.uri), ParcelFileDescriptor.MODE_READ_ONLY)
            } else {
                context.contentResolver.openFileDescriptor(track.uri.toUri(), "r")
            }
        }
    } catch (expectedFailure: Exception) {
        Log.w(TRACK_ACTION_TAG, "Could not open the file details source", expectedFailure)
        null
    }
    if (descriptor == null) {
        return TrackFileInfo(
            handle = 0L,
            sizeBytes = sizeBytes,
            modifiedMillis = modifiedMillis,
            createdMillis = createdMillis,
        )
    }
    // What: `use` closes the descriptor after the native read returns or the bounded call gives up.
    // Why: The descriptor is closed in every case; Rust duplicates it and owns its own copy.
    /** Native facts handle, or zero when the shared reader could not read the header or tags. */
    val handle: Long = descriptor.use { open ->
        try {
            /** Bounded read of the header, tags, picture lines and chapters. */
            val read: Long = LimitedProviderCalls.call(
                uri = track.uri,
                discard = { late: Long -> if (late != 0L) NativeBridge.nativeReleaseAudioFileFacts(late) },
            ) {
                NativeBridge.nativeReadAudioFileFacts(open.fd, fileExtensionOf(track))
            }
            read.takeIf { value -> value != 0L } ?: 0L
        } catch (expectedFailure: Exception) {
            Log.w(TRACK_ACTION_TAG, "Could not read the file details facts", expectedFailure)
            0L
        }
    }
    return TrackFileInfo(
        handle = handle,
        sizeBytes = sizeBytes,
        modifiedMillis = modifiedMillis,
        createdMillis = createdMillis,
    )
}

// Gathers Android facts for a failed write into the chosen folder and answers which notice it is.

// What:     `package dev.monochromatic.musicplayer` places this gathering beside the folder cache it reads.
// Why:      It uses Android's resolver, package manager and storage service while the pure decision stays in core.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` gives the app's resolver, package manager and services.
// Why:      Grant state, provider labels, document flags and free room are all reached through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.net.Uri` names the remembered chosen folder's tree grant.
// Why:      The provider label, document flags and storage volume are looked up from that tree URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.os.StatFs` reports the free bytes of a storage volume directory.
// Why:      The audit found the full-drive text rests on less room left than the failed file needs.
//
// In TS you'd write (pseudocode):
// ```ts
// // Node exposes fs.statfs on recent versions.
// ```
import android.os.StatFs

// What:     `import android.os.storage.StorageManager` lists Android's storage volumes.
// Why:      The chosen folder's volume supplies the directory whose free bytes StatFs measures.
//
// In TS you'd write (pseudocode):
// ```ts
// // No TypeScript equivalent without a native module.
// ```
import android.os.storage.StorageManager

// What:     `import android.provider.DocumentsContract` builds the document URI and reads the create flag.
// Why:      A provider whose folder lacks DIR_SUPPORTS_CREATE is recognized as another app taking no files.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.system.ErrnoException` carries the Linux error number of a failed call.
// Why:      Read-only, input/output, permission, no-space and missing-root errors are classified from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Node errors carry an errno number instead.
// ```
import android.system.ErrnoException

// What:     `import java.io.FileNotFoundException` is the provider's refusal and missing-root exception.
// Why:      The audit saw it for missing roots and for providers refusing creation or writing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FileNotFoundException } from "java/io";
// ```
import java.io.FileNotFoundException

// What:     `import java.io.IOException` is a generic provider I/O failure.
// Why:      A generic I/O error after an earlier write worked means the drive turned read-only.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException

// What:     `import java.io.SyncFailedException` is the full card's fsync failure.
// Why:      The audit saw this exception with the message "sync failed" and no ENOSPC wording.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SyncFailedException } from "java/io";
// ```
import java.io.SyncFailedException

// What:     `import ...Decide...` and the facts types are the pure decision this file feeds.
// Why:      Gathering and deciding stay apart so the decision is tested without Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import { decideReadOnlyFolderWriteFailure } from "./core/ReadOnlyFolderWriteFailure";
// ```
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteErrorKind
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteFailure
import dev.monochromatic.musicplayer.core.ReadOnlyFolderWriteFailureFacts
import dev.monochromatic.musicplayer.core.decideReadOnlyFolderWriteFailure
import dev.monochromatic.musicplayer.core.treeDocumentPathOf

/** Linux errno for a read-only file system. */
private const val ERRNO_READ_ONLY_FILE_SYSTEM: Int = 30

/** Linux errno for an input/output error. */
private const val ERRNO_INPUT_OUTPUT: Int = 5

/** Linux errno for permission denied. */
private const val ERRNO_PERMISSION_DENIED: Int = 13

/** Linux errno for operation not permitted. */
private const val ERRNO_NOT_PERMITTED: Int = 1

/** Linux errno for no space left on device. */
private const val ERRNO_NO_SPACE: Int = 28

/** Linux errno for disk quota exceeded. */
private const val ERRNO_QUOTA_EXCEEDED: Int = 122

/** Linux errno for no such file or directory. */
private const val ERRNO_NO_SUCH_FILE: Int = 2

/** Linux errno for a path that is not a directory. */
private const val ERRNO_NOT_DIRECTORY: Int = 20

/** Volume id Android uses for the device's primary shared storage. */
private const val PRIMARY_VOLUME_ID: String = "primary"

// What:     `fun gatherReadOnlyFolderWriteFailureFacts(...)` reads the Android facts about one failed write.
// Why:      The pure decision takes only these plain values, so every provider and storage detail is read here.
//
// In TS you'd write (pseudocode):
// ```ts
// function gatherReadOnlyFolderWriteFailureFacts(context, errorCode, failure, bytesNeeded, earlierWriteWorked)
//   : ReadOnlyFolderWriteFailureFacts { ... }
// ```
/**
 * Gathers the facts about a failed write into the remembered folder or the media library.
 *
 * @param context any context of this app
 * @param errorCode folder result code from the provider store, or zero when no code is known
 * @param failure caught provider exception when the caller has one, else null
 * @param bytesNeeded bytes the failed file needed, or null when unknown
 * @param earlierWriteWorked whether an earlier write into that folder worked
 * @return gathered facts for [decideReadOnlyFolderWriteFailure]
 */
fun gatherReadOnlyFolderWriteFailureFacts(
    context: Context,
    errorCode: Int,
    failure: Throwable? = null,
    bytesNeeded: Long? = null,
    earlierWriteWorked: Boolean = false,
): ReadOnlyFolderWriteFailureFacts {
    /** Remembered chosen folder tree URI, or null when the library is Android's media library. */
    val remembered: Uri? = LibraryRoot.rememberedRoot(context)
    /** Failure class derived from the code and any exception. */
    val errorKind: ReadOnlyFolderWriteErrorKind = readOnlyFolderWriteErrorKindOf(errorCode, failure)
    /** Name-free system reason that the last text may show. */
    val systemReason: String = readOnlyFolderWriteSystemReasonOf(errorKind, errorCode, failure)
    if (remembered == null) {
        return ReadOnlyFolderWriteFailureFacts(
            chosenFolderRemembered = false,
            chosenFolderGrantHeld = false,
            errorKind = errorKind,
            bytesNeeded = bytesNeeded,
            earlierWriteWorked = earlierWriteWorked,
            systemReason = systemReason,
        )
    }
    /** Whether a live persisted read grant still backs the remembered folder. */
    val grantHeld: Boolean = context.contentResolver.persistedUriPermissions.any { permission ->
        permission.uri == remembered && permission.isReadPermission
    }
    /** Authority of the remembered folder's provider. */
    val authority: String = remembered.authority.orEmpty()
    /** Whether the provider is Android's own external storage provider. */
    val systemStorage: Boolean = authority == EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
    /** Provider's create flag, or null when it could not be read. */
    val supportsCreate: Boolean? = if (grantHeld) {
        readOnlyFolderSupportsCreateOf(context, remembered, errorCode)
    } else {
        null
    }
    /** Provider application's label, or null when no application could be reached. */
    val appName: String? = if (grantHeld) readOnlyFolderProviderAppNameOf(context, authority) else null
    /** Bytes left on the folder's volume, or null when it could not be measured. */
    val bytesAvailable: Long? = if (grantHeld && systemStorage) {
        readOnlyFolderBytesAvailableOf(context, remembered)
    } else {
        null
    }
    return ReadOnlyFolderWriteFailureFacts(
        chosenFolderRemembered = true,
        chosenFolderGrantHeld = grantHeld,
        errorKind = errorKind,
        folderSupportsCreate = if (errorCode == MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED) false else supportsCreate,
        providerIsSystemStorage = systemStorage,
        providerAppName = appName,
        bytesAvailable = bytesAvailable,
        bytesNeeded = bytesNeeded,
        earlierWriteWorked = earlierWriteWorked,
        systemReason = systemReason,
    )
}

// What:     `fun readOnlyFolderWriteFailure(...)` is the one call that gathers and decides.
// Why:      The next task hands it a failed write and gets the situation plus the text input it needs.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderWriteFailure(context, errorCode, failure, bytesNeeded, earlierWriteWorked)
//   : ReadOnlyFolderWriteFailure { return decide(gather(...)); }
// ```
/**
 * Answers why a write into the chosen folder failed, or that the library is the media library.
 *
 * @param context any context of this app
 * @param errorCode folder result code from the provider store, or zero when no code is known
 * @param failure caught provider exception when the caller has one, else null
 * @param bytesNeeded bytes the failed file needed, or null when unknown
 * @param earlierWriteWorked whether an earlier write into that folder worked
 * @return the decided situation with its text input, or chosen-folder-gone
 */
fun readOnlyFolderWriteFailure(
    context: Context,
    errorCode: Int = MUSIC_FOLDER_ERROR_NONE,
    failure: Throwable? = null,
    bytesNeeded: Long? = null,
    earlierWriteWorked: Boolean = false,
): ReadOnlyFolderWriteFailure {
    /** Gathered facts for the failed write. */
    val gathered: ReadOnlyFolderWriteFailureFacts = gatherReadOnlyFolderWriteFailureFacts(
        context = context,
        errorCode = errorCode,
        failure = failure,
        bytesNeeded = bytesNeeded,
        earlierWriteWorked = earlierWriteWorked,
    )
    return decideReadOnlyFolderWriteFailure(gathered)
}

// What:     `private fun readOnlyFolderWriteErrorKindOf(errorCode, failure)` classifies a failure.
// Why:      The decision needs error classes for the turned-read-only drive and missing root, not provider text.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderWriteErrorKindOf(errorCode: number, failure: Throwable | null): Kind { ... }
// ```
/** Classifies the result code and caught exception into the decision's error classes. */
private fun readOnlyFolderWriteErrorKindOf(
    errorCode: Int,
    failure: Throwable?,
): ReadOnlyFolderWriteErrorKind {
    /** Current exception in the cause chain being inspected. */
    var current: Throwable? = failure
    while (current != null) {
        if (current is ErrnoException) {
            when (current.errno) {
                ERRNO_READ_ONLY_FILE_SYSTEM -> return ReadOnlyFolderWriteErrorKind.READ_ONLY_FILE_SYSTEM
                ERRNO_INPUT_OUTPUT -> return ReadOnlyFolderWriteErrorKind.INPUT_OUTPUT
                ERRNO_PERMISSION_DENIED, ERRNO_NOT_PERMITTED -> return ReadOnlyFolderWriteErrorKind.PERMISSION_DENIED
                ERRNO_NO_SPACE, ERRNO_QUOTA_EXCEEDED -> return ReadOnlyFolderWriteErrorKind.STORAGE_FULL
                ERRNO_NO_SUCH_FILE, ERRNO_NOT_DIRECTORY -> return ReadOnlyFolderWriteErrorKind.MISSING_FOLDER
            }
        }
        if (current is SyncFailedException) {
            return ReadOnlyFolderWriteErrorKind.STORAGE_FULL
        }
        current = current.cause
    }
    if (failure is FileNotFoundException) {
        /** Message of the missing-file exception, used only to recognize a missing root. */
        val message: String = failure.message.orEmpty()
        if (message.contains("No root") || message.contains("not found")) {
            return ReadOnlyFolderWriteErrorKind.MISSING_FOLDER
        }
        return ReadOnlyFolderWriteErrorKind.REFUSED_WRITE
    }
    if (failure is UnsupportedOperationException || failure is SecurityException
        || failure is IllegalArgumentException || failure is IllegalStateException
    ) {
        return ReadOnlyFolderWriteErrorKind.REFUSED_WRITE
    }
    if (failure is IOException) {
        return ReadOnlyFolderWriteErrorKind.INPUT_OUTPUT
    }
    return when (errorCode) {
        MUSIC_FOLDER_ERROR_MISSING_FOLDER -> ReadOnlyFolderWriteErrorKind.MISSING_FOLDER
        MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED -> ReadOnlyFolderWriteErrorKind.CREATE_UNSUPPORTED
        MUSIC_FOLDER_ERROR_REFUSED_WRITE -> ReadOnlyFolderWriteErrorKind.REFUSED_WRITE
        MUSIC_FOLDER_ERROR_FULL_CARD -> ReadOnlyFolderWriteErrorKind.STORAGE_FULL
        MUSIC_FOLDER_ERROR_IO -> ReadOnlyFolderWriteErrorKind.INPUT_OUTPUT
        else -> ReadOnlyFolderWriteErrorKind.OTHER
    }
}

// What:     `private fun readOnlyFolderWriteSystemReasonOf(...)` returns a reason with no folder or track name.
// Why:      Provider messages can name the folder or a track, so the reason is a fixed platform wording instead.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderWriteSystemReasonOf(kind: Kind, errorCode: number, failure: Throwable | null): string { ... }
// ```
/** Returns a name-free plain reason for the notice's last text. */
private fun readOnlyFolderWriteSystemReasonOf(
    errorKind: ReadOnlyFolderWriteErrorKind,
    errorCode: Int,
    failure: Throwable?,
): String {
    /** Current exception in the cause chain checked for a sync failure. */
    var current: Throwable? = failure
    while (current != null) {
        if (current is SyncFailedException) {
            return "sync failed"
        }
        current = current.cause
    }
    if (errorCode == MUSIC_FOLDER_ERROR_FULL_CARD && errorKind == ReadOnlyFolderWriteErrorKind.STORAGE_FULL) {
        return "sync failed"
    }
    return when (errorKind) {
        ReadOnlyFolderWriteErrorKind.READ_ONLY_FILE_SYSTEM -> "Read-only file system"
        ReadOnlyFolderWriteErrorKind.INPUT_OUTPUT -> "Input/output error"
        ReadOnlyFolderWriteErrorKind.STORAGE_FULL -> "No space left on device"
        ReadOnlyFolderWriteErrorKind.PERMISSION_DENIED -> "Permission denied"
        ReadOnlyFolderWriteErrorKind.CREATE_UNSUPPORTED -> "The provider does not offer adding files"
        ReadOnlyFolderWriteErrorKind.MISSING_FOLDER -> "No such file or directory"
        ReadOnlyFolderWriteErrorKind.REFUSED_WRITE, ReadOnlyFolderWriteErrorKind.OTHER ->
            "The provider refused the file"
    }
}

// What:     `private fun readOnlyFolderSupportsCreateOf(...)` reads the folder's create flag.
// Why:      The audit saw the missing DIR_SUPPORTS_CREATE flag identify a provider that takes no new files.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderSupportsCreateOf(context, treeUri, errorCode): boolean | null { ... }
// ```
/** Reads whether the remembered folder advertises creating files, or null when unknown. */
private fun readOnlyFolderSupportsCreateOf(
    context: Context,
    treeUri: Uri,
    errorCode: Int,
): Boolean? {
    if (errorCode == MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED) {
        return false
    }
    return try {
        /** Document URI of the remembered tree's root document. */
        val documentUri: Uri = DocumentsContract.buildDocumentUriUsingTree(
            treeUri,
            DocumentsContract.getTreeDocumentId(treeUri),
        )
        /** Cursor answering the folder's own flags row, or null when the provider gave none. */
        val cursor = context.contentResolver.query(
            documentUri,
            arrayOf(DocumentsContract.Document.COLUMN_FLAGS),
            null,
            null,
            null,
        ) ?: return null
        cursor.use { open ->
            if (!open.moveToFirst()) {
                return null
            }
            /** Column index of the flags column, or -1 when absent. */
            val flagsColumn: Int = open.getColumnIndex(DocumentsContract.Document.COLUMN_FLAGS)
            if (flagsColumn < 0) {
                return null
            }
            /** Document flags of the chosen folder. */
            val flags: Long = if (open.isNull(flagsColumn)) 0L else open.getLong(flagsColumn)
            return (flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) != 0L
        }
    } catch (caught: SecurityException) {
        logMusicFolderFailure("readOnlyFolderSupportsCreate", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: IllegalArgumentException) {
        logMusicFolderFailure("readOnlyFolderSupportsCreate", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: IllegalStateException) {
        logMusicFolderFailure("readOnlyFolderSupportsCreate", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: UnsupportedOperationException) {
        logMusicFolderFailure("readOnlyFolderSupportsCreate", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    }
}

// What:     `private fun readOnlyFolderProviderAppNameOf(context, authority)` resolves the provider's app label.
// Why:      The audit names the other app from resolveContentProvider and its application's label.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderProviderAppNameOf(context, authority): string | null { ... }
// ```
/** Returns the provider application's non-blank label, or null when no application could be reached. */
private fun readOnlyFolderProviderAppNameOf(context: Context, authority: String): String? {
    if (authority.isEmpty()) {
        return null
    }
    return try {
        /** Provider info Android resolves for the authority, or null when none is registered. */
        val providerInfo = context.packageManager.resolveContentProvider(authority, 0) ?: return null
        /** Application info of that provider, or null when it carries none. */
        val applicationInfo = providerInfo.applicationInfo ?: return null
        /** Label Android shows for the provider's application, trimmed. */
        val label: String = context.packageManager.getApplicationLabel(applicationInfo).toString().trim()
        if (label.isEmpty()) null else label
    } catch (caught: SecurityException) {
        logMusicFolderFailure("readOnlyFolderProviderAppName", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: IllegalArgumentException) {
        logMusicFolderFailure("readOnlyFolderProviderAppName", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: IllegalStateException) {
        logMusicFolderFailure("readOnlyFolderProviderAppName", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: UnsupportedOperationException) {
        logMusicFolderFailure("readOnlyFolderProviderAppName", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    }
}

// What:     `private fun readOnlyFolderBytesAvailableOf(context, treeUri)` measures free bytes on the volume.
// Why:      The full-drive text is selected only when the volume has less room left than the failed file needs.
//
// In TS you'd write (pseudocode):
// ```ts
// function readOnlyFolderBytesAvailableOf(context, treeUri): number | null { ... }
// ```
/** Returns the available bytes of the chosen folder's volume, or null when it could not be measured. */
private fun readOnlyFolderBytesAvailableOf(context: Context, treeUri: Uri): Long? {
    return try {
        /** Document id of the chosen tree root. */
        val documentId: String = DocumentsContract.getTreeDocumentId(treeUri)
        /** Volume id before the document id's colon. */
        val volumeId: String = treeDocumentPathOf(documentId).documentVolume
        /** System storage service that lists the storage volumes. */
        val storageManager: StorageManager = context.getSystemService(StorageManager::class.java) ?: return null
        /** Storage volume matching that volume id, or null when it is not a listed volume. */
        val volume = storageManager.storageVolumes.firstOrNull { candidate ->
            if (volumeId == PRIMARY_VOLUME_ID) {
                candidate.isPrimary
            } else {
                candidate.uuid?.equals(volumeId, ignoreCase = true) == true ||
                    candidate.directory?.name?.equals(volumeId, ignoreCase = true) == true
            }
        } ?: return null
        /** Directory of that volume, or null when Android gives none. */
        val directory = volume.directory ?: return null
        StatFs(directory.path).availableBytes
    } catch (caught: SecurityException) {
        logMusicFolderFailure("readOnlyFolderBytesAvailable", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: IllegalArgumentException) {
        logMusicFolderFailure("readOnlyFolderBytesAvailable", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: IllegalStateException) {
        logMusicFolderFailure("readOnlyFolderBytesAvailable", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    } catch (caught: UnsupportedOperationException) {
        logMusicFolderFailure("readOnlyFolderBytesAvailable", MUSIC_FOLDER_ERROR_NONE, caught)
        null
    }
}

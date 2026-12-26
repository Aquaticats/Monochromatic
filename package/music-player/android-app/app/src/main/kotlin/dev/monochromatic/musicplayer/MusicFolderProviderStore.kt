// Document-provider calls behind the music-folder cache: listing, descriptors, create, rename and delete.

// What:     `package dev.monochromatic.musicplayer` places this store beside the cache facade that delegates to it.
// Why:      the JNI bridge calls the facade, while every provider detail stays in this one file.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.ContentResolver` performs the query and file operations against providers.
// Why:      all provider access flows through the resolver obtained from the app context.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ContentResolver } from "android/content";
// ```
import android.content.ContentResolver

// What:     `import android.database.Cursor` reads rows returned by a provider query.
// Why:      child lookup, document metadata and cache listing read columns from one cursor per query.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Cursor } from "android/database";
// ```
import android.database.Cursor

// What:     `import android.net.Uri` addresses one document tree or document through a provider.
// Why:      each query, create, rename and delete call names its target by URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.os.ParcelFileDescriptor` wraps one open file descriptor for a provider document.
// Why:      Rust needs a detached raw descriptor that lives only for the one read or write call.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ParcelFileDescriptor } from "android/os";
// ```
import android.os.ParcelFileDescriptor

// What:     `import android.provider.DocumentsContract` builds URIs and calls the provider's document actions.
// Why:      its constants and helpers name the exact columns and methods every provider understands.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.system.ErrnoException` carries a Linux error number from a provider call.
// Why:      full-card and missing-folder failures arrive as errno values 28/122 and 2/20 on Android.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ErrnoException } from "android/system";
// ```
import android.system.ErrnoException

// What:     `import java.io.FileNotFoundException` signals a missing folder or a provider refused operation.
// Why:      Android's audits show it for missing roots and for providers that refuse creation or writing.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FileNotFoundException } from "java/io";
// ```
import java.io.FileNotFoundException

// What:     `import java.io.IOException` covers ordinary input/output failures from provider calls.
// Why:      a generic provider I/O failure maps to the distinct unexpected-I/O result code.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IOException } from "java/io";
// ```
import java.io.IOException

// What:     `import java.io.SyncFailedException` signals that forcing a full card failed at sync time.
// Why:      Android's audit shows a full card raises only this exception when the bytes are forced.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SyncFailedException } from "java/io";
// ```
import java.io.SyncFailedException

// What:     `import ...CACHE_FOLDER_NAME` is the hidden folder name the cache lives in.
// Why:      folder creation, child lookup and name checks all use that one constant.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CACHE_FOLDER_NAME } from "./MusicFolderCacheResults";
// ```
import dev.monochromatic.musicplayer.CACHE_FOLDER_NAME

/** Linux errno for no space left on device. */
private const val ERRNO_NO_SPACE: Int = 28

/** Linux errno for disk quota exceeded. */
private const val ERRNO_QUOTA_EXCEEDED: Int = 122

/** Linux errno for no such file or directory. */
private const val ERRNO_NO_SUCH_FILE: Int = 2

/** Linux errno for a path that is not a directory. */
private const val ERRNO_NOT_DIRECTORY: Int = 20

/** Nanoseconds in one millisecond, the unit of the provider's last-modified column. */
private const val NANOS_PER_MILLISECOND: Long = 1_000_000L

/** MIME type requested for one new cache file. */
private const val CACHE_FILE_MIME_TYPE: String = "application/octet-stream"

/**
 * Provider-backed cache folder operations over one resolved base folder and cache folder.
 *
 * What:
 * `class MusicFolderProviderStore` owns the resolver, fallback descriptors and the resolved base and cache ids.
 * Why:
 * the facade delegates every DocumentsContract call here so provider failures and logging stay in one place.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderProviderStore {
 *   private resolver: ContentResolver;
 *   baseTreeUri!: Uri;
 *   baseDocumentId = "";
 *   cacheDocumentId: string | null = null;
 *   fallbackDescriptors: ParcelFileDescriptor[] = [];
 *   // methods below
 * }
 * ```
 *
 * @param resolver content resolver that reaches the document provider
 */
internal class MusicFolderProviderStore(
    /** Resolver used for every query, descriptor, create, rename and delete call. */
    private val resolver: ContentResolver,
    /** Where a caught exception is kept for Rust. */
    private val failures: MusicFolderCaughtFailure = MusicFolderCaughtFailure(),
) {
    /** Tree URI of the folder the cache is resolved under. */
    lateinit var baseTreeUri: Uri

    /** Document id of the folder the cache is resolved under. */
    var baseDocumentId: String = ""

    /** Document id of the existing hidden cache folder, or null before the first write creates it. */
    var cacheDocumentId: String? = null

    /**
     * Document ids of cache files this store found or made, by file name.
     *
     * What:
     * `fileDocumentIds` maps each cache file name to the document id last found or made for it.
     * Why:
     * one write checks, opens and closes the same file through several calls, and one child lookup per name is
     * enough until the folder changes or a provider call shows the remembered id is gone.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const fileDocumentIds = new Map<string, string>();
     * ```
     */
    private val fileDocumentIds: MutableMap<String, String> = mutableMapOf()

    /** Host-test descriptor wrappers kept alive when the framework shim cannot detach them. */
    private val fallbackDescriptors: MutableList<ParcelFileDescriptor> = mutableListOf()

    /**
     * Stores the base folder and existing cache folder chosen for this cache instance.
     *
     * What:
     * `setResolved` copies the three values of [resolved] into this store.
     * Why:
     * every later provider call addresses the chosen base tree and its cache document.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * store.baseTreeUri = resolved.treeUri;
     * store.baseDocumentId = resolved.baseDocumentId;
     * store.cacheDocumentId = resolved.cacheDocumentId;
     * ```
     *
     * @param resolved chosen base tree URI, base document id and hidden cache id or null
     */
    fun setResolved(resolved: ResolvedCacheBase) {
        // Another folder can give a file name another document id, so no remembered id carries over.
        fileDocumentIds.clear()
        baseTreeUri = resolved.treeUri
        baseDocumentId = resolved.baseDocumentId
        cacheDocumentId = resolved.cacheDocumentId
    }

    /**
     * Finds one named child of a folder through the provider's child query.
     *
     * What:
     * `findChild` queries the folder's children and returns the matching document id or a failure code.
     * Why:
     * open, append, rename and delete each need the document id of a named cache file.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * findChild(treeUri: Uri, parentId: string, name: string, directoryOnly: boolean): ChildLookup { ... }
     * ```
     *
     * @param treeUri tree URI whose authority and tree grant address the folder
     * @param parentId document id of the folder whose children are queried
     * @param name display name to look for
     * @param directoryOnly true for the hidden cache folder, false for a cache file
     */
    fun findChild(
        treeUri: Uri,
        parentId: String,
        name: String,
        directoryOnly: Boolean,
    ): ChildLookup {
        /** URI asking the provider for the parent folder's children. */
        val childrenUri: Uri =
            DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentId)
        /** Columns every child query asks the provider to return. */
        val projection: Array<String> = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        /** Result of the child query, already mapped and logged on failure. */
        val queryAttempt: ProviderAttempt<Cursor?> = attemptProvider("findChild", query = true) {
            resolver.query(childrenUri, projection, null, null, null)
        }
        if (queryAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return ChildLookup(queryAttempt.errorCode, null)
        }
        /** Cursor returned by the provider, or null when the folder is gone. */
        val cursor: Cursor = queryAttempt.value
            ?: return ChildLookup(MUSIC_FOLDER_ERROR_MISSING_FOLDER, null)
        cursor.use { open ->
            /** Column index of the child's document id, or -1 when the provider omitted it. */
            val idColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
            /** Column index of the child's display name, or -1 when the provider omitted it. */
            val nameColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            /** Column index of the child's MIME type, or -1 when the provider omitted it. */
            val mimeColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            // Without ids or names no child can be found, which is not the same as there being none.
            if (idColumn < 0 || nameColumn < 0) {
                return ChildLookup(MUSIC_FOLDER_ERROR_IO, null)
            }
            while (open.moveToNext()) {
                /** Matching child's document id for this row, or null when the row does not match. */
                val childId: String? =
                    matchingChildId(open, idColumn, nameColumn, mimeColumn, name, directoryOnly)
                if (childId != null) {
                    return ChildLookup(MUSIC_FOLDER_ERROR_NONE, childId)
                }
            }
        }
        return ChildLookup(MUSIC_FOLDER_ERROR_NONE, null)
    }

    /**
     * Finds a child without surfacing provider failures, used while resolving the folder.
     *
     * What:
     * `findChildLenient` turns any lookup failure or missing child into null.
     * Why:
     * resolution tries older grants whose folders may be gone before it settles on the opened folder.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const lookup = findChild(treeUri, parentId, name, directoryOnly);
     * return lookup.errorCode === 0 && lookup.documentId !== null ? lookup.documentId : null;
     * ```
     *
     * @param treeUri tree URI whose authority and tree grant address the folder
     * @param parentId document id of the folder whose children are queried
     * @param name display name to look for
     * @param directoryOnly true for a folder, false for a file
     */
    fun findChildLenient(
        treeUri: Uri,
        parentId: String,
        name: String,
        directoryOnly: Boolean,
    ): String? {
        /** Outcome of the provider child lookup. */
        val lookup: ChildLookup = findChild(treeUri, parentId, name, directoryOnly)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return null
        }
        if (lookup.documentId == null) {
            return null
        }
        return lookup.documentId
    }

    /**
     * Returns the document id of a row whose name and kind match the asked child.
     *
     * What:
     * `matchingChildId` reads one cursor row and returns its document id only when name and directory flag match.
     * Why:
     * a folder lookup must not accept a file of the same name and a file lookup must not accept a folder.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function matchingChildId(cursor, idCol, nameCol, mimeCol, name, directoryOnly): string | null {
     *   const childName = cursor.getString(nameCol);
     *   if (childName === null || childName !== name) return null;
     *   if (mimeCol >= 0 && (cursor.getString(mimeCol) === MIME_TYPE_DIR) !== directoryOnly) return null;
     *   return cursor.getString(idCol);
     * }
     * ```
     */
    private fun matchingChildId(
        cursor: Cursor,
        idColumn: Int,
        nameColumn: Int,
        mimeColumn: Int,
        name: String,
        directoryOnly: Boolean,
    ): String? {
        /** Display name of the current row, or null when absent. */
        val childName: String? = cursor.getString(nameColumn)
        if (childName == null || childName != name) {
            return null
        }
        // A provider that leaves the MIME column out does not say which kind a row is; the name then decides,
        // since the app's own names are unlike anything a person gives a folder or a file.
        if (mimeColumn >= 0) {
            /** Whether the current row is a folder. */
            val isDirectory: Boolean = cursor.getString(mimeColumn) == DocumentsContract.Document.MIME_TYPE_DIR
            if (isDirectory != directoryOnly) {
                return null
            }
        }
        return cursor.getString(idColumn)
    }

    /**
     * Reads one document's own row.
     *
     * What:
     * `documentInfo` queries one document's display name, MIME type and flags.
     * Why:
     * creation support and created-name guards read those fields from the document the provider returned.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function documentInfo(treeUri: Uri, documentId: string): DocumentInfo { ... }
     * ```
     *
     * @param treeUri tree URI whose authority and tree grant address the folder
     * @param documentId document id of the document to read
     */
    fun documentInfo(treeUri: Uri, documentId: String): DocumentInfo {
        /** URI addressing the one document row through the tree grant. */
        val uri: Uri =
            DocumentsContract.buildDocumentUriUsingTree(treeUri, documentId)
        /** Columns asked of the provider for one document row. */
        val projection: Array<String> = arrayOf(
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_FLAGS,
        )
        /** Result of the document query, already mapped and logged on failure. */
        val queryAttempt: ProviderAttempt<Cursor?> = attemptProvider("documentInfo", query = true) {
            resolver.query(uri, projection, null, null, null)
        }
        if (queryAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return DocumentInfo(queryAttempt.errorCode, "", "", 0L)
        }
        /** Cursor returned by the provider, or null when the document is gone. */
        val cursor: Cursor = queryAttempt.value
            ?: return DocumentInfo(MUSIC_FOLDER_ERROR_MISSING_FOLDER, "", "", 0L)
        cursor.use { open ->
            if (!open.moveToFirst()) {
                return DocumentInfo(MUSIC_FOLDER_ERROR_MISSING_FOLDER, "", "", 0L)
            }
            /** Column index of the display name, or -1 when the provider omitted it. */
            val nameColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            /** Column index of the MIME type, or -1 when the provider omitted it. */
            val mimeColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            /** Column index of the flags, or -1 when the provider omitted them. */
            val flagsColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_FLAGS)
            /** Display name, or empty text when the row has none. */
            val name: String =
                if (nameColumn >= 0) open.getString(nameColumn) ?: "" else ""
            /** MIME type, or empty text when the row has none. */
            val mime: String =
                if (mimeColumn >= 0) open.getString(mimeColumn) ?: "" else ""
            /** Document flags, or zero when the row has none. */
            val flags: Long =
                if (flagsColumn >= 0) open.getLong(flagsColumn) else 0L
            return DocumentInfo(MUSIC_FOLDER_ERROR_NONE, name, mime, flags)
        }
    }

    /**
     * Looks for a cache folder made since the folder was resolved, by another device or an earlier owner.
     * Creating a second one beside it would get it a changed name.
     */
    private fun noticeCacheFolder() {
        if (cacheDocumentId != null) {
            return
        }
        try {
            /** Document id of a cache folder found after resolving, or null when none exists. */
            val found: String? = findChildLenient(baseTreeUri, baseDocumentId, CACHE_FOLDER_NAME, directoryOnly = true)
            if (found != null) {
                fileDocumentIds.clear()
            }
            cacheDocumentId = found
        } catch (failure: IllegalArgumentException) {
            // A provider that leaves the name columns out cannot be searched; the folder counts as absent.
            logMusicFolderFailure("noticeCacheFolder", MUSIC_FOLDER_ERROR_IO, failure)
        }
    }

    /**
     * Lists the cache folder's files, answering empty when no cache exists yet.
     *
     * What:
     * `list` returns names, sizes and nanosecond modification times of the cache folder's files.
     * Why:
     * the shared library reads only the device's own files on a launch and scans other devices' names later.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function list(): MusicFolderListResult { ... }
     * ```
     */
    fun list(): MusicFolderListResult {
        /** Answer carrying the error code and parallel name, size and time arrays. */
        val result = MusicFolderListResult()
        if (cacheDocumentId == null) {
            /** Row of the base folder, read to report a missing opened folder. */
            val baseInfo: DocumentInfo = documentInfo(baseTreeUri, baseDocumentId)
            if (baseInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
                result.errorCode = baseInfo.errorCode
                return result
            }
            noticeCacheFolder()
        }
        /** Existing hidden cache folder id, or null before the first write. */
        val cacheId: String = cacheDocumentId ?: return result
        /** URI asking the provider for the hidden cache folder's children. */
        val childrenUri: Uri =
            DocumentsContract.buildChildDocumentsUriUsingTree(baseTreeUri, cacheId)
        /** Columns asked for every file in the cache folder. */
        val projection: Array<String> = arrayOf(
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_SIZE,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED,
        )
        /** Result of the listing query, already mapped and logged on failure. */
        val queryAttempt: ProviderAttempt<Cursor?> = attemptProvider("list", query = true) {
            resolver.query(childrenUri, projection, null, null, null)
        }
        if (queryAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            result.errorCode = queryAttempt.errorCode
            return result
        }
        /** Cursor returned by the provider, or null when the cache folder is gone. */
        val cursor: Cursor = queryAttempt.value
            ?: run {
                result.errorCode = MUSIC_FOLDER_ERROR_MISSING_FOLDER
                return result
            }
        /** File names collected in provider order. */
        val names: MutableList<String> = mutableListOf()
        /** Byte sizes collected in provider order. */
        val sizes: MutableList<Long> = mutableListOf()
        /** Nanosecond modification times collected in provider order. */
        val modified: MutableList<Long> = mutableListOf()
        cursor.use { open ->
            // `getColumnIndex` answers -1 for a column the provider left out, where `OrThrow` threw across JNI.
            /** Column index of the display name, or -1. */
            val nameColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            /** Column index of the MIME type, or -1. */
            val mimeColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            /** Column index of the byte size, or -1. */
            val sizeColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_SIZE)
            /** Column index of the millisecond modification time, or -1. */
            val modifiedColumn: Int =
                open.getColumnIndex(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
            // Files without names cannot be listed; an empty list would say there are none.
            if (nameColumn < 0) {
                result.errorCode = MUSIC_FOLDER_ERROR_IO
                return result
            }
            while (open.moveToNext()) {
                /** MIME type of this row, or null when the provider gave none. */
                val mime: String? = if (mimeColumn >= 0) open.getString(mimeColumn) else null
                if (mime != DocumentsContract.Document.MIME_TYPE_DIR) {
                    /** Display name of this row, skipped when absent. */
                    val name: String? = open.getString(nameColumn)
                    if (name != null) {
                        /** Byte size of this file, zero when the provider gave none. */
                        val size: Long =
                            if (sizeColumn < 0 || open.isNull(sizeColumn)) 0L else open.getLong(sizeColumn)
                        /** Millisecond time of this file, zero when the provider gave none. */
                        val millis: Long =
                            if (modifiedColumn < 0 || open.isNull(modifiedColumn)) 0L else open.getLong(modifiedColumn)
                        names.add(name)
                        sizes.add(size)
                        modified.add(millis * NANOS_PER_MILLISECOND)
                    }
                }
            }
        }
        result.names = names.toTypedArray()
        result.sizes = sizes.toLongArray()
        result.modifiedNanos = modified.toLongArray()
        return result
    }

    /**
     * Opens one cache file read-only and hands its detached descriptor to Rust, or a negative code.
     *
     * What:
     * `openRead` resolves the named file and opens its descriptor in mode `r`.
     * Why:
     * the shared library reads the device's own files through one opened handle per read.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function openRead(name: string): number { return openExistingFile(name, "r"); }
     * ```
     *
     * @param name file name inside the hidden cache folder
     */
    fun openRead(name: String): Long {
        return openExistingFile(name, "r")
    }

    /**
     * Opens one existing cache file for reading and writing and hands its detached descriptor to Rust.
     *
     * What:
     * `openAppend` resolves the named file and opens its descriptor in mode `rw`.
     * Why:
     * appended records need an existing file opened read-write for the one write moment.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function openAppend(name: string): number { return openExistingFile(name, "rw"); }
     * ```
     *
     * @param name file name inside the hidden cache folder
     */
    fun openAppend(name: String): Long {
        return openExistingFile(name, "rw")
    }

    /**
     * Opens one existing named cache file with the given descriptor mode.
     *
     * What:
     * `openExistingFile` checks for the cache folder and file, then opens and detaches its descriptor.
     * Why:
     * read and append share the lookup and missing-file error mapping while differing only in mode.
     */
    private fun openExistingFile(name: String, mode: String): Long {
        /** Id the file had at an earlier call, or null when nothing is remembered. */
        val remembered: String? = fileDocumentIds[name]
        /** Descriptor answer under the remembered id, negative on failure, or null when none was asked for. */
        val answered: Long? = remembered?.let { id -> openDescriptor(id, mode) }
        if (answered != null && answered >= 0L) {
            return answered
        }
        // Somebody may have removed or replaced the file since, so it is looked up anew before anything is said:
        // a file that is gone is made again, while a folder that refuses to be written is told to the person.
        fileDocumentIds.remove(name)
        /** Outcome of asking the provider for the named file. */
        val lookup: ChildLookup = findFileId(name)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -lookup.errorCode.toLong()
        }
        /** Document id of the named file, or null when absent. */
        val childId: String = lookup.documentId
            ?: return -MUSIC_FOLDER_ERROR_MISSING_FILE.toLong()
        // The same file refused under the same id: its first answer says why, and it is not asked twice.
        return if (answered != null && childId == remembered) answered else openDescriptor(childId, mode)
    }

    /**
     * Finds one cache file's document id, answering a remembered id without a provider query.
     *
     * What:
     * `findFileId` returns the remembered id of [name] or queries the hidden folder's children once.
     * Why:
     * a write checks and opens its file more than once, and one child lookup per file name is enough.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function findFileId(name: string): ChildLookup {
     *   const remembered = fileDocumentIds.get(name);
     *   if (remembered !== undefined) return { errorCode: 0, documentId: remembered };
     *   const cacheId = cacheDocumentId;
     *   if (cacheId === null) return { errorCode: MUSIC_FOLDER_ERROR_MISSING_FILE, documentId: null };
     *   const lookup = findChild(baseTreeUri, cacheId, name, false);
     *   if (lookup.errorCode === 0 && lookup.documentId !== null) fileDocumentIds.set(name, lookup.documentId);
     *   return lookup;
     * }
     * ```
     *
     * @param name file name inside the hidden cache folder
     */
    private fun findFileId(name: String): ChildLookup {
        /** Remembered document id of this file name, or null when none was kept. */
        val remembered: String? = fileDocumentIds[name]
        if (remembered != null) {
            return ChildLookup(MUSIC_FOLDER_ERROR_NONE, remembered)
        }
        /** Existing hidden cache folder id, or null when no cache exists yet. */
        val cacheId: String = cacheDocumentId
            ?: return ChildLookup(MUSIC_FOLDER_ERROR_MISSING_FILE, null)
        /** Outcome of looking up the named file in the hidden cache folder. */
        val lookup: ChildLookup =
            findChild(baseTreeUri, cacheId, name, directoryOnly = false)
        if (lookup.errorCode == MUSIC_FOLDER_ERROR_NONE && lookup.documentId != null) {
            fileDocumentIds[name] = lookup.documentId
        }
        return lookup
    }

    /**
     * Opens one document's descriptor and closes the wrapper on every failure path.
     *
     * What:
     * `openDescriptor` obtains a `ParcelFileDescriptor`, detaches its raw descriptor, and closes it on failure.
     * Why:
     * Rust owns the raw descriptor only after detach, and a half-open descriptor would leak on an error.
     */
    private fun openDescriptor(documentId: String, mode: String): Long {
        /** URI addressing one document through the base tree grant. */
        val uri: Uri =
            DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, documentId)
        /** Result of opening the descriptor, already mapped and logged on failure. */
        val openAttempt: ProviderAttempt<ParcelFileDescriptor?> =
            attemptProvider("openDescriptor", query = false) {
                resolver.openFileDescriptor(uri, mode)
            }
        if (openAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -openAttempt.errorCode.toLong()
        }
        /** Open descriptor wrapper returned by the provider, or null when none was given. */
        val descriptor: ParcelFileDescriptor = openAttempt.value
            ?: return -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong()
        /** Result of detaching the raw descriptor, already mapped and logged on failure. */
        val detachAttempt: ProviderAttempt<Long> = attemptProvider("openDescriptor", query = false) {
            try {
                descriptor.detachFd().toLong()
            } catch (linkage: LinkageError) {
                // Robolectric's older framework shim cannot detach a descriptor; keep the wrapper alive on the host.
                logMusicFolderFailure("openDescriptor.detach", MUSIC_FOLDER_ERROR_NONE, linkage)
                fallbackDescriptors.add(descriptor)
                descriptor.fd.toLong()
            }
        }
        if (detachAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            try {
                descriptor.close()
            } catch (closeFailure: IOException) {
                logMusicFolderFailure("openDescriptor.close", detachAttempt.errorCode, closeFailure)
            } catch (closeFailure: SecurityException) {
                logMusicFolderFailure("openDescriptor.close", detachAttempt.errorCode, closeFailure)
            }
            return -detachAttempt.errorCode.toLong()
        }
        return detachAttempt.value ?: -MUSIC_FOLDER_ERROR_IO.toLong()
    }

    /**
     * Makes the hidden cache folder under the base folder when it does not exist yet.
     *
     * What:
     * `ensureCacheFolder` checks creation support, creates the hidden folder and checks the name the provider gave it.
     * Why:
     * the first write creates the single hidden folder and refuses a provider that renamed it.
     */
    private fun ensureCacheFolder(): Int {
        if (cacheDocumentId != null) {
            return MUSIC_FOLDER_ERROR_NONE
        }
        /** Row of the base folder whose creation support is checked. */
        val baseInfo: DocumentInfo = documentInfo(baseTreeUri, baseDocumentId)
        if (baseInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return baseInfo.errorCode
        }
        // Another device or an earlier owner may have made it since the folder was resolved.
        noticeCacheFolder()
        if (cacheDocumentId != null) {
            return MUSIC_FOLDER_ERROR_NONE
        }
        if ((baseInfo.flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) == 0L) {
            return MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED
        }
        /** URI of the base folder under which the hidden folder is created. */
        val parentUri: Uri =
            DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, baseDocumentId)
        /** Result of creating the hidden folder, already mapped and logged on failure. */
        val createAttempt: ProviderAttempt<Uri?> = attemptProvider("createCacheFolder", query = false) {
            DocumentsContract.createDocument(
                resolver,
                parentUri,
                DocumentsContract.Document.MIME_TYPE_DIR,
                CACHE_FOLDER_NAME,
            )
        }
        if (createAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return createAttempt.errorCode
        }
        /** URI the provider returned for the created hidden folder, or null when it refused. */
        val created: Uri = createAttempt.value
            ?: return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        /** Document id of the created hidden folder. */
        val createdId: String = DocumentsContract.getDocumentId(created)
        /** Row of the created hidden folder whose name is checked. */
        val createdInfo: DocumentInfo = documentInfo(baseTreeUri, createdId)
        if (createdInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return createdInfo.errorCode
        }
        if (createdInfo.name != CACHE_FOLDER_NAME) {
            deleteDocumentQuietly(created)
            return MUSIC_FOLDER_ERROR_RENAMED_FILE
        }
        fileDocumentIds.clear()
        cacheDocumentId = createdId
        return MUSIC_FOLDER_ERROR_NONE
    }

    /**
     * Creates one new cache file under [name] and hands its detached descriptor to Rust, or a negative code.
     *
     * What:
     * `createFile` ensures the hidden folder, checks creation support, creates the named file and verifies its name.
     * Why:
     * a provider that renames creations must be refused and the wrongly named file removed.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function createFile(name: string): number { ... }
     * ```
     *
     * @param name file name to create inside the hidden cache folder
     */
    fun createFile(name: String): Long {
        /** Result code of ensuring the hidden cache folder exists. */
        val ensured: Int = ensureCacheFolder()
        if (ensured != MUSIC_FOLDER_ERROR_NONE) {
            return -ensured.toLong()
        }
        /** Document id of the hidden cache folder, or null when it could not be resolved. */
        val cacheId: String = cacheDocumentId
            ?: return -MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong()
        /** Row of the hidden cache folder whose creation support is checked. */
        val cacheInfo: DocumentInfo = documentInfo(baseTreeUri, cacheId)
        if (cacheInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -cacheInfo.errorCode.toLong()
        }
        if ((cacheInfo.flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) == 0L) {
            return -MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED.toLong()
        }
        /** URI of the hidden cache folder under which the file is created. */
        val parentUri: Uri =
            DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, cacheId)
        /** Result of creating the named cache file, already mapped and logged on failure. */
        val createAttempt: ProviderAttempt<Uri?> = attemptProvider("createFile", query = false) {
            DocumentsContract.createDocument(
                resolver,
                parentUri,
                CACHE_FILE_MIME_TYPE,
                name,
            )
        }
        if (createAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -createAttempt.errorCode.toLong()
        }
        /** URI the provider returned for the created file, or null when it refused. */
        val created: Uri = createAttempt.value
            ?: return -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong()
        /** Document id of the created file. */
        val createdId: String = DocumentsContract.getDocumentId(created)
        /** Row of the created file whose name is checked. */
        val createdInfo: DocumentInfo = documentInfo(baseTreeUri, createdId)
        if (createdInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            deleteDocumentQuietly(created)
            return -createdInfo.errorCode.toLong()
        }
        if (createdInfo.name != name) {
            deleteDocumentQuietly(created)
            return -MUSIC_FOLDER_ERROR_RENAMED_FILE.toLong()
        }
        /** Descriptor answer for the created file, negative on failure. */
        val opened: Long = openDescriptor(createdId, "rw")
        if (opened < 0L) {
            deleteDocumentQuietly(created)
        } else {
            fileDocumentIds[name] = createdId
        }
        return opened
    }

    /**
     * Renames one cache file to a name nobody uses, failing when the provider gives another name.
     *
     * What:
     * `renameFile` refuses an existing target, renames the file and checks the provider kept the asked name.
     * Why:
     * Android's audit shows a rename over an existing file becomes "name (1)", so both checks are needed.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function renameFile(fromName: string, toName: string): number { ... }
     * ```
     *
     * @param fromName current file name inside the hidden cache folder
     * @param toName unused target file name
     */
    fun renameFile(fromName: String, toName: String): Int {
        if (cacheDocumentId == null) {
            return MUSIC_FOLDER_ERROR_MISSING_FILE
        }
        /** Outcome of looking up the source file. */
        val fromLookup: ChildLookup = findFileId(fromName)
        if (fromLookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return fromLookup.errorCode
        }
        /** Document id of the source file, or null when missing. */
        val fromId: String = fromLookup.documentId
            ?: return MUSIC_FOLDER_ERROR_MISSING_FILE
        /** Outcome of looking up the target name. */
        val toLookup: ChildLookup = findFileId(toName)
        if (toLookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return toLookup.errorCode
        }
        if (toLookup.documentId != null) {
            return MUSIC_FOLDER_ERROR_ALREADY_EXISTS
        }
        /** URI addressing the source file through the base tree grant. */
        val fromUri: Uri =
            DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, fromId)
        /** Result of renaming the file, already mapped and logged on failure. */
        val renameAttempt: ProviderAttempt<Uri?> = attemptProvider("renameFile", query = false) {
            DocumentsContract.renameDocument(resolver, fromUri, toName)
        }
        if (renameAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return renameAttempt.errorCode
        }
        /** URI the provider returned for the renamed file, or null when it refused. */
        val renamed: Uri = renameAttempt.value
            ?: return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        // The source name no longer names the file after a successful rename.
        fileDocumentIds.remove(fromName)
        /** Document id of the renamed file. */
        val renamedId: String = DocumentsContract.getDocumentId(renamed)
        /** Row of the renamed file whose name is checked. */
        val renamedInfo: DocumentInfo = documentInfo(baseTreeUri, renamedId)
        if (renamedInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return renamedInfo.errorCode
        }
        if (renamedInfo.name != toName) {
            deleteDocumentQuietly(renamed)
            return MUSIC_FOLDER_ERROR_RENAMED_FILE
        }
        fileDocumentIds[toName] = renamedId
        return MUSIC_FOLDER_ERROR_NONE
    }

    /**
     * Deletes one cache file through the document provider.
     *
     * What:
     * `deleteFile` resolves the named file and asks the provider to delete it.
     * Why:
     * the shared library deletes older numbered files only after the new one was read back whole.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function deleteFile(name: string): number { ... }
     * ```
     *
     * @param name file name inside the hidden cache folder
     */
    fun deleteFile(name: String): Int {
        /** Outcome of looking up the named file, remembered or asked of the provider once. */
        val lookup: ChildLookup = findFileId(name)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return lookup.errorCode
        }
        /** Document id of the named file, or null when missing. */
        val childId: String = lookup.documentId
            ?: return MUSIC_FOLDER_ERROR_MISSING_FILE
        /** URI addressing the named file through the base tree grant. */
        val uri: Uri =
            DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, childId)
        /** Result of the provider delete call, already mapped and logged on failure. */
        val deleteAttempt: ProviderAttempt<Boolean> = attemptProvider("deleteFile", query = false) {
            DocumentsContract.deleteDocument(resolver, uri)
        }
        // Whatever the delete answered, ask the provider for this name again next time.
        fileDocumentIds.remove(name)
        if (deleteAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return deleteAttempt.errorCode
        }
        if (deleteAttempt.value != true) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        return MUSIC_FOLDER_ERROR_NONE
    }

    /**
     * Deletes a document just created when its name was changed or its descriptor could not open.
     *
     * What:
     * `deleteDocumentQuietly` asks the provider to delete one URI and logs any caught failure.
     * Why:
     * cleanup after a failed create must not replace the original error while still reporting its own failure.
     */
    private fun deleteDocumentQuietly(uri: Uri) {
        /** Result of the cleanup delete, ignored after logging a failure. */
        val cleanupAttempt: ProviderAttempt<Boolean> = attemptProvider("deleteDocumentQuietly", query = false) {
            DocumentsContract.deleteDocument(resolver, uri)
        }
        if (cleanupAttempt.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return
        }
    }

    /**
     * Runs one provider call and maps any documented provider exception to a result code.
     *
     * What:
     * `attemptProvider` catches the exceptions Android's document providers really throw, logs each caught value
     * by class and operation, and returns the call value with a mapped result code.
     * Why:
     * one place owns exception classification and logging, so no provider message reaches the log.
     */
    private inline fun <T> attemptProvider(
        operation: String,
        query: Boolean,
        block: () -> T,
    ): ProviderAttempt<T> {
        return try {
            ProviderAttempt(block(), MUSIC_FOLDER_ERROR_NONE)
        } catch (failure: FileNotFoundException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: SyncFailedException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: ErrnoException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: UnsupportedOperationException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: SecurityException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: IllegalArgumentException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: IllegalStateException) {
            failedProviderCall(operation, query, failure)
        } catch (failure: IOException) {
            failedProviderCall(operation, query, failure)
        }
    }

    /**
     * Maps and logs one caught provider failure and returns its failed attempt.
     *
     * What:
     * `failedProviderCall` classifies [failure], logs its class and returns a failed [ProviderAttempt].
     * Why:
     * every catch in `attemptProvider` shares the same classification and logging without swallowing the failure.
     */
    private fun <T> failedProviderCall(
        operation: String,
        query: Boolean,
        failure: Exception,
    ): ProviderAttempt<T> {
        /** Mapped folder result code for the caught failure. */
        val code: Int = classifyException(failure, query)
        // A failed cleanup after a failure is not the cause.
        if (operation != "deleteDocumentQuietly") {
            failures.record(failure)
        }
        logMusicFolderFailure(operation, code, failure)
        return ProviderAttempt(null, code)
    }

    /**
     * Maps a provider exception to one of the distinct folder error codes.
     *
     * What:
     * `classifyException` walks the cause chain for full-card and missing-folder signs, then maps the outer class.
     * Why:
     * the shared library shows different notices for a full card, a missing folder, a refused write and I/O errors.
     */
    private fun classifyException(failure: Exception, query: Boolean): Int {
        /** Current exception in the cause chain being inspected. */
        var current: Throwable? = failure
        while (current != null) {
            if (current is SyncFailedException) {
                return MUSIC_FOLDER_ERROR_FULL_CARD
            }
            if (current is ErrnoException) {
                if (current.errno == ERRNO_NO_SPACE || current.errno == ERRNO_QUOTA_EXCEEDED) {
                    return MUSIC_FOLDER_ERROR_FULL_CARD
                }
                if (current.errno == ERRNO_NO_SUCH_FILE || current.errno == ERRNO_NOT_DIRECTORY) {
                    return MUSIC_FOLDER_ERROR_MISSING_FOLDER
                }
            }
            /** Message of the current exception, used only to recognize full-card wording. */
            val message: String = current.message ?: ""
            if (message.contains("ENOSPC") || message.contains("EDQUOT")
                || message.contains("No space left") || message.contains("Disk quota")
            ) {
                return MUSIC_FOLDER_ERROR_FULL_CARD
            }
            current = current.cause
        }
        if (failure is FileNotFoundException) {
            /** Message of the outer missing-file exception, used only to recognize a missing root. */
            val message: String = failure.message ?: ""
            if (query || message.contains("No root") || message.contains("not found")) {
                return MUSIC_FOLDER_ERROR_MISSING_FOLDER
            }
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        if (failure is UnsupportedOperationException || failure is SecurityException) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        if (failure is IllegalArgumentException || failure is IllegalStateException) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        return MUSIC_FOLDER_ERROR_IO
    }
}

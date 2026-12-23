@file:Suppress("RequireKDoc", "TooGenericExceptionCaught", "SwallowedException", "MagicNumber", "LoopWithTooManyJumpStatements", "MaxLineLength")
// Android's folder-grant implementation of the music-folder cache operations.
// Kotlin owns the document-provider calls and private app files; Rust owns the record format and
// receives descriptors for the one read or write moment of each call.

package dev.monochromatic.musicplayer

import android.content.Context
import android.net.Uri
import android.os.ParcelFileDescriptor
import android.provider.DocumentsContract
import android.util.Log
import dev.monochromatic.musicplayer.core.EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY
import dev.monochromatic.musicplayer.core.isUnderFolder
import dev.monochromatic.musicplayer.core.treeDocumentPathOf
import java.io.File
import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.nio.file.Files
import java.nio.file.StandardCopyOption
import java.security.SecureRandom

/**
 * Hidden folder every library cache lives in; the same name the desktop app uses.
 */
internal const val CACHE_FOLDER_NAME: String = ".monochromatic-music-player"

/**
 * App-private folder holding this installation's writer number and notes.
 */
internal const val MUSIC_FOLDER_APP_FOLDER_NAME: String = "music-folder-library"

/** Result code for success. */
internal const val MUSIC_FOLDER_ERROR_NONE: Int = 0
/** Result code for a missing opened or cache folder. */
internal const val MUSIC_FOLDER_ERROR_MISSING_FOLDER: Int = 1
/** Result code for a missing cache file. */
internal const val MUSIC_FOLDER_ERROR_MISSING_FILE: Int = 2
/** Result code for a provider whose folder flags do not offer file creation. */
internal const val MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED: Int = 3
/** Result code for a write the provider refused. */
internal const val MUSIC_FOLDER_ERROR_REFUSED_WRITE: Int = 4
/** Result code for a full card or exceeded quota. */
internal const val MUSIC_FOLDER_ERROR_FULL_CARD: Int = 5
/** Result code for a provider that gave a file another name than asked. */
internal const val MUSIC_FOLDER_ERROR_RENAMED_FILE: Int = 6
/** Result code for a rename target that already exists. */
internal const val MUSIC_FOLDER_ERROR_ALREADY_EXISTS: Int = 7
/** Result code for an app-folder key outside the safe alphabet. */
internal const val MUSIC_FOLDER_ERROR_INVALID_KEY: Int = 8
/** Result code for an unexpected input/output failure. */
internal const val MUSIC_FOLDER_ERROR_IO: Int = 9

/** JNI-readable listing result. */
class MusicFolderListResult {
    /** Result code of the listing. */
    @JvmField var errorCode: Int = MUSIC_FOLDER_ERROR_NONE
    /** File names in the cache folder. */
    @JvmField var names: Array<String> = emptyArray()
    /** Byte sizes matching [names]. */
    @JvmField var sizes: LongArray = longArrayOf()
    /** Modification times in nanoseconds matching [names]. */
    @JvmField var modifiedNanos: LongArray = longArrayOf()
}

/** JNI-readable byte-array result. */
class MusicFolderBytesResult {
    /** Result code of the read. */
    @JvmField var errorCode: Int = MUSIC_FOLDER_ERROR_NONE
    /** Bytes read, or null when the note is absent. */
    @JvmField var bytes: ByteArray? = null
}

/** JNI-readable 64-bit value result. */
class MusicFolderLongResult {
    /** Result code of the call. */
    @JvmField var errorCode: Int = MUSIC_FOLDER_ERROR_NONE
    /** Value the call answered. */
    @JvmField var value: Long = 0L
}

/** One child lookup outcome. */
private class ChildLookup(
    /** Result code, zero when the query itself succeeded. */
    val errorCode: Int,
    /** Document id when found. */
    val documentId: String?,
)

/** One document metadata query outcome. */
private class DocumentInfo(
    /** Result code, zero when the row was read. */
    val errorCode: Int,
    /** Display name of the document. */
    val name: String,
    /** MIME type of the document. */
    val mime: String,
    /** Document flags. */
    val flags: Long,
)

/**
 * Document-provider and app-private-file operations for one opened music folder.
 */
class MusicFolderCache(
    /** Application context whose resolver reaches the document provider and whose filesDir holds notes. */
    context: Context,
    /** Tree URI of the folder the app remembered choosing. */
    private val openedTreeUri: Uri,
    /** Persisted tree grants the app holds when this cache is resolved. */
    grants: List<Uri> = context.contentResolver.persistedUriPermissions.map { permission -> permission.uri },
) {
    /** Application context kept for resolver and filesDir use. */
    private val appContext: Context = context.applicationContext
    /** Document ids whose contents this store may write into. */
    private val resolver = appContext.contentResolver
    /** Tree URI of the topmost granted folder holding the cache, or the opened folder itself. */
    private var baseTreeUri: Uri = openedTreeUri
    /** Document id of the folder the cache is resolved under. */
    internal var resolvedBaseDocumentId: String = DocumentsContract.getTreeDocumentId(openedTreeUri)
        private set
    /** Document id of the existing hidden cache folder, or null before the first write creates it. */
    internal var resolvedCacheDocumentId: String? = null
        private set

    /** App-private folder holding notes and the writer number. */
    private val appFolder: File = File(appContext.filesDir, MUSIC_FOLDER_APP_FOLDER_NAME)
    /** Random source for fresh writer numbers. */
    private val random = SecureRandom()
    /** Host-test descriptor wrappers kept alive when the framework shim cannot detach them. */
    private val fallbackDescriptors: MutableList<ParcelFileDescriptor> = mutableListOf()

    init {
        val resolved = resolveBase(grants)
        baseTreeUri = resolved.first
        resolvedBaseDocumentId = DocumentsContract.getTreeDocumentId(baseTreeUri)
        resolvedCacheDocumentId = resolved.second
    }

    /** Resolves the base folder and the existing hidden cache folder, topmost first. */
    private fun resolveBase(grants: List<Uri>): Pair<Uri, String?> {
        val openedId = DocumentsContract.getTreeDocumentId(openedTreeUri)
        val openedPath = treeDocumentPathOf(openedId)
        val candidates: MutableList<Pair<Uri, String>> = mutableListOf()
        if (openedTreeUri.authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
            candidates.add(openedTreeUri to openedId)
        } else {
            val seen = mutableSetOf<String>()
            for (grant in grants) {
                if (grant.authority != EXTERNAL_STORAGE_DOCUMENTS_AUTHORITY) {
                    continue
                }
                val grantId = DocumentsContract.getTreeDocumentId(grant)
                val grantPath = treeDocumentPathOf(grantId)
                if (grantPath.documentVolume != openedPath.documentVolume) {
                    continue
                }
                if (!isUnderFolder(openedPath.folderParts, grantPath.folderParts)) {
                    continue
                }
                if (seen.add(grantId)) {
                    candidates.add(grant to grantId)
                }
            }
            if (seen.add(openedId)) {
                candidates.add(openedTreeUri to openedId)
            }
            candidates.sortBy { pair -> treeDocumentPathOf(pair.second).folderParts.size }
        }
        for ((treeUri, documentId) in candidates) {
            val cache = findChildLenient(treeUri, documentId, CACHE_FOLDER_NAME, directoryOnly = true)
            if (cache != null) {
                return treeUri to cache
            }
        }
        return openedTreeUri to null
    }

    /** Finds a child without surfacing provider failures, used while resolving the folder. */
    private fun findChildLenient(
        treeUri: Uri,
        parentId: String,
        name: String,
        directoryOnly: Boolean,
    ): String? {
        val lookup = findChild(treeUri, parentId, name, directoryOnly)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return null
        }
        if (lookup.documentId == null) {
            return null
        }
        return lookup.documentId
    }

    /** Finds one named child of a folder through the provider's child query. */
    private fun findChild(
        treeUri: Uri,
        parentId: String,
        name: String,
        directoryOnly: Boolean,
    ): ChildLookup {
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(treeUri, parentId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DOCUMENT_ID,
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
        )
        val cursor = try {
            resolver.query(childrenUri, projection, null, null, null)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = true)
            logFailure("findChild", code)
            return ChildLookup(code, null)
        } ?: return ChildLookup(MUSIC_FOLDER_ERROR_MISSING_FOLDER, null)
        cursor.use { open ->
            val idColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DOCUMENT_ID)
            val nameColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            val mimeColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_MIME_TYPE)
            while (open.moveToNext()) {
                val childName = open.getString(nameColumn) ?: continue
                if (childName != name) {
                    continue
                }
                val mime = open.getString(mimeColumn)
                val isDirectory = mime == DocumentsContract.Document.MIME_TYPE_DIR
                if (directoryOnly && !isDirectory) {
                    continue
                }
                if (!directoryOnly && isDirectory) {
                    continue
                }
                val childId = open.getString(idColumn) ?: continue
                return ChildLookup(MUSIC_FOLDER_ERROR_NONE, childId)
            }
        }
        return ChildLookup(MUSIC_FOLDER_ERROR_NONE, null)
    }

    /** Reads one document's own row. */
    private fun documentInfo(treeUri: Uri, documentId: String): DocumentInfo {
        val uri = DocumentsContract.buildDocumentUriUsingTree(treeUri, documentId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_FLAGS,
        )
        val cursor = try {
            resolver.query(uri, projection, null, null, null)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = true)
            logFailure("documentInfo", code)
            return DocumentInfo(code, "", "", 0L)
        } ?: return DocumentInfo(MUSIC_FOLDER_ERROR_MISSING_FOLDER, "", "", 0L)
        cursor.use { open ->
            if (!open.moveToFirst()) {
                return DocumentInfo(MUSIC_FOLDER_ERROR_MISSING_FOLDER, "", "", 0L)
            }
            val nameColumn = open.getColumnIndex(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            val mimeColumn = open.getColumnIndex(DocumentsContract.Document.COLUMN_MIME_TYPE)
            val flagsColumn = open.getColumnIndex(DocumentsContract.Document.COLUMN_FLAGS)
            val name = if (nameColumn >= 0) open.getString(nameColumn) ?: "" else ""
            val mime = if (mimeColumn >= 0) open.getString(mimeColumn) ?: "" else ""
            val flags = if (flagsColumn >= 0) open.getLong(flagsColumn) else 0L
            return DocumentInfo(MUSIC_FOLDER_ERROR_NONE, name, mime, flags)
        }
    }

    /** Lists the cache folder's files, answering empty when no cache exists yet. */
    fun list(): MusicFolderListResult {
        val result = MusicFolderListResult()
        val cacheId = resolvedCacheDocumentId
        if (cacheId == null) {
            val baseInfo = documentInfo(baseTreeUri, resolvedBaseDocumentId)
            if (baseInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
                result.errorCode = baseInfo.errorCode
                return result
            }
            return result
        }
        val childrenUri = DocumentsContract.buildChildDocumentsUriUsingTree(baseTreeUri, cacheId)
        val projection = arrayOf(
            DocumentsContract.Document.COLUMN_DISPLAY_NAME,
            DocumentsContract.Document.COLUMN_MIME_TYPE,
            DocumentsContract.Document.COLUMN_SIZE,
            DocumentsContract.Document.COLUMN_LAST_MODIFIED,
        )
        val cursor = try {
            resolver.query(childrenUri, projection, null, null, null)
        } catch (failure: Exception) {
            result.errorCode = classifyException(failure, query = true)
            logFailure("list", result.errorCode)
            return result
        } ?: run {
            result.errorCode = MUSIC_FOLDER_ERROR_MISSING_FOLDER
            return result
        }
        val names = mutableListOf<String>()
        val sizes = mutableListOf<Long>()
        val modified = mutableListOf<Long>()
        cursor.use { open ->
            val nameColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_DISPLAY_NAME)
            val mimeColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_MIME_TYPE)
            val sizeColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_SIZE)
            val modifiedColumn = open.getColumnIndexOrThrow(DocumentsContract.Document.COLUMN_LAST_MODIFIED)
            while (open.moveToNext()) {
                val mime = open.getString(mimeColumn)
                if (mime == DocumentsContract.Document.MIME_TYPE_DIR) {
                    continue
                }
                val name = open.getString(nameColumn) ?: continue
                val size = if (open.isNull(sizeColumn)) 0L else open.getLong(sizeColumn)
                val millis = if (open.isNull(modifiedColumn)) 0L else open.getLong(modifiedColumn)
                names.add(name)
                sizes.add(size)
                modified.add(millis * 1_000_000L)
            }
        }
        result.names = names.toTypedArray()
        result.sizes = sizes.toLongArray()
        result.modifiedNanos = modified.toLongArray()
        return result
    }

    /** Opens one cache file read-only and hands its detached descriptor to Rust, or a negative code. */
    fun openRead(name: String): Long {
        val cacheId = resolvedCacheDocumentId ?: return -MUSIC_FOLDER_ERROR_MISSING_FILE.toLong()
        val lookup = findChild(baseTreeUri, cacheId, name, directoryOnly = false)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -lookup.errorCode.toLong()
        }
        val childId = lookup.documentId ?: return -MUSIC_FOLDER_ERROR_MISSING_FILE.toLong()
        return openDescriptor(childId, "r")
    }

    /** Opens one existing cache file for reading and writing and hands its detached descriptor to Rust. */
    fun openAppend(name: String): Long {
        val cacheId = resolvedCacheDocumentId ?: return -MUSIC_FOLDER_ERROR_MISSING_FILE.toLong()
        val lookup = findChild(baseTreeUri, cacheId, name, directoryOnly = false)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -lookup.errorCode.toLong()
        }
        val childId = lookup.documentId ?: return -MUSIC_FOLDER_ERROR_MISSING_FILE.toLong()
        return openDescriptor(childId, "rw")
    }

    /** Opens one document's descriptor and closes the wrapper on every failure path. */
    private fun openDescriptor(documentId: String, mode: String): Long {
        val uri = DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, documentId)
        val descriptor: ParcelFileDescriptor? = try {
            resolver.openFileDescriptor(uri, mode)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = false)
            logFailure("openDescriptor", code)
            return -code.toLong()
        }
        if (descriptor == null) {
            return -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong()
        }
        return try {
            try {
                descriptor.detachFd().toLong()
            } catch (linkage: LinkageError) {
                // Robolectric's older framework shim cannot detach a descriptor; keep the wrapper alive on the host.
                fallbackDescriptors.add(descriptor)
                descriptor.fd.toLong()
            }
        } catch (failure: Exception) {
            val code = classifyException(failure, query = false)
            logFailure("openDescriptor", code)
            try {
                descriptor.close()
            } catch (ignored: Exception) {
                // The descriptor wrapper is already failing; nothing else can close it here.
            }
            -code.toLong()
        }
    }

    /** Makes the hidden cache folder under the base folder when it does not exist yet. */
    private fun ensureCacheFolder(): Int {
        if (resolvedCacheDocumentId != null) {
            return MUSIC_FOLDER_ERROR_NONE
        }
        val baseInfo = documentInfo(baseTreeUri, resolvedBaseDocumentId)
        if (baseInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return baseInfo.errorCode
        }
        if ((baseInfo.flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) == 0L) {
            return MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED
        }
        val parentUri = DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, resolvedBaseDocumentId)
        val created: Uri? = try {
            DocumentsContract.createDocument(resolver, parentUri, DocumentsContract.Document.MIME_TYPE_DIR, CACHE_FOLDER_NAME)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = false)
            logFailure("createCacheFolder", code)
            return code
        }
        if (created == null) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        val createdId = DocumentsContract.getDocumentId(created)
        val createdInfo = documentInfo(baseTreeUri, createdId)
        if (createdInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return createdInfo.errorCode
        }
        if (createdInfo.name != CACHE_FOLDER_NAME) {
            deleteDocumentQuietly(created)
            return MUSIC_FOLDER_ERROR_RENAMED_FILE
        }
        resolvedCacheDocumentId = createdId
        return MUSIC_FOLDER_ERROR_NONE
    }

    /** Creates one new cache file under [name] and hands its detached descriptor to Rust, or a negative code. */
    fun createFile(name: String): Long {
        val ensured = ensureCacheFolder()
        if (ensured != MUSIC_FOLDER_ERROR_NONE) {
            return -ensured.toLong()
        }
        val cacheId = resolvedCacheDocumentId ?: return -MUSIC_FOLDER_ERROR_MISSING_FOLDER.toLong()
        val cacheInfo = documentInfo(baseTreeUri, cacheId)
        if (cacheInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return -cacheInfo.errorCode.toLong()
        }
        if ((cacheInfo.flags and DocumentsContract.Document.FLAG_DIR_SUPPORTS_CREATE.toLong()) == 0L) {
            return -MUSIC_FOLDER_ERROR_CREATE_UNSUPPORTED.toLong()
        }
        val parentUri = DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, cacheId)
        val created: Uri? = try {
            DocumentsContract.createDocument(resolver, parentUri, "application/octet-stream", name)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = false)
            logFailure("createFile", code)
            return -code.toLong()
        }
        if (created == null) {
            return -MUSIC_FOLDER_ERROR_REFUSED_WRITE.toLong()
        }
        val createdId = DocumentsContract.getDocumentId(created)
        val createdInfo = documentInfo(baseTreeUri, createdId)
        if (createdInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            deleteDocumentQuietly(created)
            return -createdInfo.errorCode.toLong()
        }
        if (createdInfo.name != name) {
            deleteDocumentQuietly(created)
            return -MUSIC_FOLDER_ERROR_RENAMED_FILE.toLong()
        }
        val opened = openDescriptor(createdId, "rw")
        if (opened < 0) {
            deleteDocumentQuietly(created)
        }
        return opened
    }

    /** Renames one cache file to a name nobody uses, failing when the provider gives another name. */
    fun renameFile(fromName: String, toName: String): Int {
        val cacheId = resolvedCacheDocumentId ?: return MUSIC_FOLDER_ERROR_MISSING_FILE
        val fromLookup = findChild(baseTreeUri, cacheId, fromName, directoryOnly = false)
        if (fromLookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return fromLookup.errorCode
        }
        val fromId = fromLookup.documentId ?: return MUSIC_FOLDER_ERROR_MISSING_FILE
        val toLookup = findChild(baseTreeUri, cacheId, toName, directoryOnly = false)
        if (toLookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return toLookup.errorCode
        }
        if (toLookup.documentId != null) {
            return MUSIC_FOLDER_ERROR_ALREADY_EXISTS
        }
        val fromUri = DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, fromId)
        val renamed: Uri? = try {
            DocumentsContract.renameDocument(resolver, fromUri, toName)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = false)
            logFailure("renameFile", code)
            return code
        }
        if (renamed == null) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        val renamedId = DocumentsContract.getDocumentId(renamed)
        val renamedInfo = documentInfo(baseTreeUri, renamedId)
        if (renamedInfo.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return renamedInfo.errorCode
        }
        if (renamedInfo.name != toName) {
            deleteDocumentQuietly(renamed)
            return MUSIC_FOLDER_ERROR_RENAMED_FILE
        }
        return MUSIC_FOLDER_ERROR_NONE
    }

    /** Deletes one cache file through the document provider. */
    fun deleteFile(name: String): Int {
        val cacheId = resolvedCacheDocumentId ?: return MUSIC_FOLDER_ERROR_MISSING_FILE
        val lookup = findChild(baseTreeUri, cacheId, name, directoryOnly = false)
        if (lookup.errorCode != MUSIC_FOLDER_ERROR_NONE) {
            return lookup.errorCode
        }
        val childId = lookup.documentId ?: return MUSIC_FOLDER_ERROR_MISSING_FILE
        val uri = DocumentsContract.buildDocumentUriUsingTree(baseTreeUri, childId)
        val deleted: Boolean = try {
            DocumentsContract.deleteDocument(resolver, uri)
        } catch (failure: Exception) {
            val code = classifyException(failure, query = false)
            logFailure("deleteFile", code)
            return code
        }
        if (!deleted) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        return MUSIC_FOLDER_ERROR_NONE
    }

    /** Deletes a document we just created when its name was changed or its descriptor could not open. */
    private fun deleteDocumentQuietly(uri: Uri) {
        try {
            DocumentsContract.deleteDocument(resolver, uri)
        } catch (ignored: Exception) {
            // Cleanup after a failed create must not replace the original error.
        }
    }

    /** Maps a provider exception to one of the distinct folder error codes. */
    private fun classifyException(failure: Exception, query: Boolean): Int {
        var current: Throwable? = failure
        while (current != null) {
            if (current is java.io.SyncFailedException) {
                return MUSIC_FOLDER_ERROR_FULL_CARD
            }
            if (current is android.system.ErrnoException) {
                if (current.errno == 28 || current.errno == 122) {
                    return MUSIC_FOLDER_ERROR_FULL_CARD
                }
                if (current.errno == 2 || current.errno == 20) {
                    return MUSIC_FOLDER_ERROR_MISSING_FOLDER
                }
            }
            val message = current.message ?: ""
            if (message.contains("ENOSPC") || message.contains("EDQUOT") ||
                message.contains("No space left") || message.contains("Disk quota")
            ) {
                return MUSIC_FOLDER_ERROR_FULL_CARD
            }
            current = current.cause
        }
        if (failure is FileNotFoundException) {
            val message = failure.message ?: ""
            if (query || message.contains("No root") || message.contains("not found")) {
                return MUSIC_FOLDER_ERROR_MISSING_FOLDER
            }
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        if (failure is UnsupportedOperationException || failure is SecurityException) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        if (failure is IllegalArgumentException) {
            return MUSIC_FOLDER_ERROR_REFUSED_WRITE
        }
        return MUSIC_FOLDER_ERROR_IO
    }

    /** Writes one operational failure line without provider words or file names. */
    private fun logFailure(operation: String, code: Int) {
        Log.w(LOG_TAG, "provider operation $operation failed with code $code")
    }

    /** Reads one note from the app's own folder. */
    @Synchronized
    fun readNote(key: String): MusicFolderBytesResult {
        val result = MusicFolderBytesResult()
        if (!isSafeKey(key)) {
            result.errorCode = MUSIC_FOLDER_ERROR_INVALID_KEY
            return result
        }
        val file = File(appFolder, "note-$key")
        if (!file.isFile) {
            return result
        }
        return try {
            result.bytes = file.readBytes()
            result
        } catch (failure: Exception) {
            result.errorCode = MUSIC_FOLDER_ERROR_IO
            result
        }
    }

    /** Replaces one note whole through a temporary file and an atomic move. */
    @Synchronized
    fun writeNote(key: String, bytes: ByteArray): Int {
        if (!isSafeKey(key)) {
            return MUSIC_FOLDER_ERROR_INVALID_KEY
        }
        if (!appFolder.isDirectory && !appFolder.mkdirs()) {
            return MUSIC_FOLDER_ERROR_IO
        }
        val target = File(appFolder, "note-$key")
        val temp = File(appFolder, "note-$key.tmp")
        return try {
            FileOutputStream(temp).use { stream ->
                stream.write(bytes)
                stream.flush()
                stream.fd.sync()
            }
            Files.move(
                temp.toPath(),
                target.toPath(),
                StandardCopyOption.REPLACE_EXISTING,
                StandardCopyOption.ATOMIC_MOVE,
            )
            MUSIC_FOLDER_ERROR_NONE
        } catch (failure: Exception) {
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        }
    }

    /** Deletes one note, accepting an already absent note. */
    @Synchronized
    fun deleteNote(key: String): Int {
        if (!isSafeKey(key)) {
            return MUSIC_FOLDER_ERROR_INVALID_KEY
        }
        val file = File(appFolder, "note-$key")
        if (!file.exists()) {
            return MUSIC_FOLDER_ERROR_NONE
        }
        return if (file.delete()) MUSIC_FOLDER_ERROR_NONE else MUSIC_FOLDER_ERROR_IO
    }

    /** Returns the writer number this installation holds, making and persisting one when absent. */
    @Synchronized
    fun writerNumber(): MusicFolderLongResult {
        val result = MusicFolderLongResult()
        val existing = readWriterNumberFile()
        if (existing != null) {
            result.value = existing
            return result
        }
        val made = makeWriterNumber(previous = null)
        result.errorCode = persistWriterNumber(made)
        if (result.errorCode == MUSIC_FOLDER_ERROR_NONE) {
            result.value = made
        }
        return result
    }

    /** Makes and persists a new writer number different from the one held now. */
    @Synchronized
    fun takeNewWriterNumber(): MusicFolderLongResult {
        val result = MusicFolderLongResult()
        val previous = readWriterNumberFile()
        val made = makeWriterNumber(previous = previous)
        result.errorCode = persistWriterNumber(made)
        if (result.errorCode == MUSIC_FOLDER_ERROR_NONE) {
            result.value = made
        }
        return result
    }

    /** Reads the persisted writer number, or null when absent or damaged. */
    private fun readWriterNumberFile(): Long? {
        val file = File(appFolder, "writer-number")
        if (!file.isFile) {
            return null
        }
        return try {
            val text = file.readText().trim()
            if (text.length != 16) {
                return null
            }
            val value = text.toLong(16)
            if (value == 0L) null else value
        } catch (failure: Exception) {
            null
        }
    }

    /** Draws a fresh nonzero positive writer number different from [previous]. */
    private fun makeWriterNumber(previous: Long?): Long {
        while (true) {
            val value = random.nextLong() and Long.MAX_VALUE
            if (value != 0L && value != previous) {
                return value
            }
        }
    }

    /** Persists one writer number atomically in the app's own folder. */
    private fun persistWriterNumber(number: Long): Int {
        if (!appFolder.isDirectory && !appFolder.mkdirs()) {
            return MUSIC_FOLDER_ERROR_IO
        }
        val temp = File(appFolder, "writer-number.tmp")
        val target = File(appFolder, "writer-number")
        return try {
            FileOutputStream(temp).use { stream ->
                stream.write(String.format("%016x", number).toByteArray(Charsets.US_ASCII))
                stream.flush()
                stream.fd.sync()
            }
            Files.move(
                temp.toPath(),
                target.toPath(),
                StandardCopyOption.REPLACE_EXISTING,
                StandardCopyOption.ATOMIC_MOVE,
            )
            MUSIC_FOLDER_ERROR_NONE
        } catch (failure: Exception) {
            temp.delete()
            MUSIC_FOLDER_ERROR_IO
        }
    }

    /** Whether a note key uses only the alphabet the shared logic writes. */
    private fun isSafeKey(key: String): Boolean {
        if (key.isEmpty()) {
            return false
        }
        for (character in key) {
            val allowed = character in 'a'..'z' || character in 'A'..'Z' || character in '0'..'9' || character == '-'
            if (!allowed) {
                return false
            }
        }
        return true
    }

    /** Companion holding the log tag and the remembered-folder constructor. */
    companion object {
        /** Logcat tag of this store's failure lines. */
        private const val LOG_TAG: String = "MusicFolderCache"

        /** Builds a store for the folder the app remembered choosing, or null when none is remembered. */
        fun forRememberedFolder(context: Context): MusicFolderCache? {
            val opened = LibraryRoot.rememberedRoot(context) ?: return null
            return MusicFolderCache(context, opened)
        }
    }
}

// Android's folder-grant facade for the music-folder cache and app-folder operations.

// What:     `package dev.monochromatic.musicplayer` places the cache facade beside the JNI bridge that calls it.
// Why:      Kotlin owns provider and private-file calls while Rust reaches this public class through JNI.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` gives the app's resolver and private files directory.
// Why:      the cache needs provider access and the app-private folder holding notes and the writer number.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.net.Uri` names the opened folder's tree grant.
// Why:      the remembered folder is passed in and kept as the fallback base tree URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.provider.DocumentsContract` reads the document id of the opened tree URI.
// Why:      the base folder's document id is part of the resolved state the tests and operations inspect.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import java.io.File` names the app-private folder holding notes and the writer number.
// Why:      app files live under the context's files directory in one named folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { File } from "java/io";
// ```
import java.io.File

// What:     `import ...CACHE_FOLDER_NAME` is the hidden cache folder lookup name.
// Why:      base resolution asks every candidate folder whether it holds that hidden folder.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CACHE_FOLDER_NAME } from "./MusicFolderCacheResults";
// ```
import dev.monochromatic.musicplayer.CACHE_FOLDER_NAME

// What:     `import ...MUSIC_FOLDER_APP_FOLDER_NAME` names the app-private folder beside the cache files.
// Why:      notes and the writer number stay under that folder in the app's private storage.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MUSIC_FOLDER_APP_FOLDER_NAME } from "./MusicFolderCacheResults";
// ```
import dev.monochromatic.musicplayer.MUSIC_FOLDER_APP_FOLDER_NAME

/**
 * Document-provider and app-private-file operations for one opened music folder.
 *
 * What:
 * `class MusicFolderCache` resolves the base folder and delegates cache and app-folder calls to role-specific stores.
 * Why:
 * the Rust bridge calls one stable JNI-visible class while provider calls and private files stay in their own files.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderCache {
 *   resolvedBaseDocumentId: string;
 *   resolvedCacheDocumentId: string | null;
 *   constructor(context: Context, openedTreeUri: Uri, grants?: TreeGrant[]) { ... }
 *   // delegating methods below
 * }
 * ```
 *
 * @param context application context whose resolver reaches the document provider and whose filesDir holds notes
 * @param openedTreeUri tree URI of the folder the app remembered choosing
 * @param grants persisted tree grants the app holds when this cache is resolved
 */
class MusicFolderCache(
    /** Application context whose resolver reaches the document provider and whose filesDir holds notes. */
    context: Context,
    /** Tree URI of the folder the app remembered choosing. */
    private val openedTreeUri: Uri,
    /** Persisted tree grants with their write permission bits when this cache is resolved. */
    grants: List<TreeGrant> = context.contentResolver.persistedUriPermissions.map { permission ->
        TreeGrant(permission.uri, permission.isWritePermission)
    },
) {
    /** Application context kept for resolver and filesDir use. */
    private val appContext: Context = context.applicationContext

    /** Provider-backed cache folder operations over the resolved base folder. */
    private val providerStore: MusicFolderProviderStore

    /** App-private note and writer-number files. */
    private val appFiles: MusicFolderAppFiles =
        MusicFolderAppFiles(File(appContext.filesDir, MUSIC_FOLDER_APP_FOLDER_NAME))

    /** Document id of the folder the cache is resolved under. */
    internal val resolvedBaseDocumentId: String

    /** Document id of the existing hidden cache folder, or null before the first write creates it. */
    internal val resolvedCacheDocumentId: String?
        get() = providerStore.cacheDocumentId

    init {
        /** Provider store created before base resolution so candidate folders can be queried. */
        val store = MusicFolderProviderStore(appContext.contentResolver)
        /** Chosen base tree URI, base document id and existing hidden cache id. */
        val resolved: ResolvedCacheBase = resolveCacheBase(openedTreeUri, grants) { treeUri, parentId ->
            store.findChildLenient(treeUri, parentId, CACHE_FOLDER_NAME, directoryOnly = true)
        }
        store.setResolved(resolved)
        providerStore = store
        resolvedBaseDocumentId = resolved.baseDocumentId
    }

    /**
     * Lists the cache folder's files, answering empty when no cache exists yet.
     *
     * What:
     * `list` delegates one cache folder listing to the provider store.
     * Why:
     * the Rust bridge reads the device's own files through this call at launch.
     */
    fun list(): MusicFolderListResult = providerStore.list()

    /**
     * Opens one cache file read-only and hands its detached descriptor to Rust, or a negative code.
     *
     * What:
     * `openRead` delegates reading one named cache file to the provider store.
     * Why:
     * the Rust bridge needs one short-lived raw descriptor for a positioned read.
     *
     * @param name file name inside the hidden cache folder
     */
    fun openRead(name: String): Long = providerStore.openRead(name)

    /**
     * Opens one existing cache file for reading and writing and hands its detached descriptor to Rust.
     *
     * What:
     * `openAppend` delegates opening one named cache file in read-write mode to the provider store.
     * Why:
     * appended records need one short-lived raw descriptor opened read-write.
     *
     * @param name file name inside the hidden cache folder
     */
    fun openAppend(name: String): Long = providerStore.openAppend(name)

    /**
     * Creates one new cache file under [name] and hands its detached descriptor to Rust, or a negative code.
     *
     * What:
     * `createFile` delegates folder creation, file creation and name checks to the provider store.
     * Why:
     * the Rust bridge creates numbered cache files inside the hidden folder through this call.
     *
     * @param name file name to create inside the hidden cache folder
     */
    fun createFile(name: String): Long = providerStore.createFile(name)

    /**
     * Renames one cache file to a name nobody uses, failing when the provider gives another name.
     *
     * What:
     * `renameFile` delegates the target-exists and renamed-name guards to the provider store.
     * Why:
     * the Rust bridge renames a temporary file to its final numbered name through this call.
     *
     * @param fromName current file name inside the hidden cache folder
     * @param toName unused target file name
     */
    fun renameFile(fromName: String, toName: String): Int = providerStore.renameFile(fromName, toName)

    /**
     * Deletes one cache file through the document provider.
     *
     * What:
     * `deleteFile` delegates deleting one named cache file to the provider store.
     * Why:
     * the Rust bridge deletes an older numbered file after reading back the new one.
     *
     * @param name file name inside the hidden cache folder
     */
    fun deleteFile(name: String): Int = providerStore.deleteFile(name)

    /**
     * Reads one note from the app's own folder.
     *
     * What:
     * `readNote` delegates reading one app-private note to the app files store.
     * Why:
     * the Rust bridge reads its notes by key without mixing them into the music folder.
     *
     * @param key note key using only the safe alphabet
     */
    fun readNote(key: String): MusicFolderBytesResult = appFiles.readNote(key)

    /**
     * Replaces one note whole through a temporary file and an atomic move.
     *
     * What:
     * `writeNote` delegates storing one app-private note to the app files store.
     * Why:
     * the Rust bridge keeps its notes atomically in the app's own folder.
     *
     * @param key note key using only the safe alphabet
     * @param bytes complete note bytes to store
     */
    fun writeNote(key: String, bytes: ByteArray): Int = appFiles.writeNote(key, bytes)

    /**
     * Deletes one note, accepting an already absent note.
     *
     * What:
     * `deleteNote` delegates deleting one app-private note to the app files store.
     * Why:
     * the Rust bridge deletes notes after taking over their contents.
     *
     * @param key note key using only the safe alphabet
     */
    fun deleteNote(key: String): Int = appFiles.deleteNote(key)

    /**
     * Returns the writer number this installation holds, making and persisting one when absent.
     *
     * What:
     * `writerNumber` delegates reading or creating the installation writer number to the app files store.
     * Why:
     * every cache file name carries this installation's stable number.
     */
    fun writerNumber(): MusicFolderLongResult = appFiles.writerNumber()

    /**
     * Makes and persists a new writer number different from the one held now.
     *
     * What:
     * `takeNewWriterNumber` delegates drawing and persisting a fresh writer number to the app files store.
     * Why:
     * a changed own cache file starts a new numbered file under a new writer number.
     */
    fun takeNewWriterNumber(): MusicFolderLongResult = appFiles.takeNewWriterNumber()

    /** Native worker handle, created on first use and zero before. */
    @Volatile
    private var nativeHandle: Long = 0L

    /** Native handle of the library worker, creating it on first use. */
    @Synchronized
    private fun handle(): Long {
        if (nativeHandle == 0L) {
            nativeHandle = NativeBridge.nativeMusicFolderCacheCreate(this)
        }
        return nativeHandle
    }

    /** Waits for the worker to open this device's cache file and returns its list and levels. */
    fun openAnswer(): MusicFolderOpenResult = NativeBridge.nativeMusicFolderWaitOpen(handle()) ?: MusicFolderOpenResult().also { result ->
        result.errorCode = MUSIC_FOLDER_ERROR_IO
    }

    /** Sends one unseen walk's observed files to the worker as a look. */
    fun look(paths: List<String>, sizes: LongArray, times: LongArray, ended: Boolean) {
        NativeBridge.nativeMusicFolderLook(handle(), paths.toTypedArray(), sizes, times, ended)
    }

    /** Waits for the next worker event, or answers null when none is ready. */
    fun nextEvent(nonBlocking: Boolean): MusicFolderLookResult? =
        NativeBridge.nativeMusicFolderEvent(handle(), nonBlocking)

    /** Sends one facts flush request to the worker. */
    fun flush() {
        NativeBridge.nativeMusicFolderFlush(handle())
    }

    /** Releases the native worker handle without waiting for a hung provider. */
    @Synchronized
    fun close() {
        if (nativeHandle != 0L) {
            NativeBridge.nativeMusicFolderCacheRelease(nativeHandle)
            nativeHandle = 0L
        }
    }

    /** Builds the track URI of one path below the opened folder, as the walk gives it. */
    fun trackUriOf(relativePath: String): String {
        val documentId: String = DocumentsContract.getTreeDocumentId(openedTreeUri) + "/" + relativePath
        return DocumentsContract.buildDocumentUriUsingTree(openedTreeUri, documentId).toString()
    }

    /** Companion holding the remembered-folder constructor. */
    companion object {
        /**
         * Builds a store for the folder the app remembered choosing, or null when none is remembered.
         *
         * What:
         * `forRememberedFolder` reads the saved root URI and constructs the facade with live persisted grants.
         * Why:
         * the app remembers its own chosen folder separately from Android's grant list.
         */
        fun forRememberedFolder(context: Context): MusicFolderCache? {
            /** Remembered opened folder URI, or null when none was saved. */
            val opened: Uri = LibraryRoot.rememberedRoot(context) ?: return null
            return MusicFolderCache(context = context, openedTreeUri = opened)
        }
    }
}

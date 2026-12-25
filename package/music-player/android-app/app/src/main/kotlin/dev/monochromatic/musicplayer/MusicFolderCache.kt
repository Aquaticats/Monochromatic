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

// What:     `import android.provider.DocumentsContract` reads the document id out of a tree URI.
// Why:      the opened folder's id is needed without asking the provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import { DocumentsContract } from "android/provider";
// ```
import android.provider.DocumentsContract

// What:     `import android.system.ErrnoException` is Android's exception for a Linux error number.
// Why:      an error Rust met on an open file reaches the app as the exception it would have caught itself.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ErrnoException } from "android/system";
// ```
import android.system.ErrnoException

// What:     `import dev.monochromatic.musicplayer.core.FolderWalkResult` is what one walk of the opened folder found.
// Why:      look() takes the walk as it is.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult
// What:     `WalkedFile` is one file of a walk.
// Why:      A run of them is read before it crosses into Rust.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { WalkedFile } from './core/FolderWalkResult';
// ```
import dev.monochromatic.musicplayer.core.WalkedFile

// What:     `import java.security.MessageDigest` computes a fixed-length fingerprint of some bytes.
// Why:      notes of different folders get different names without folder names in them.
//
// In TS you'd write (pseudocode):
// ```ts
// import { createHash } from "node:crypto";
// ```
import java.security.MessageDigest

/** Nanoseconds in one millisecond: the walk gives milliseconds, the cache file holds nanoseconds. */
private const val NANOS_IN_ONE_MILLISECOND: Long = 1_000_000L

/** Bytes of the folder's fingerprint kept in note names; enough that two folders never share one. */
private const val NOTE_PREFIX_BYTES: Int = 16

/**
 * The native calls behind [MusicFolderCache].
 *
 * What:
 * `interface MusicFolderNativeCalls` lists what the facade asks Rust; a TS `interface` is the same idea.
 * Why:
 * host tests have no native library, so they put a stand-in here.
 */
interface MusicFolderNativeCalls {
    /** Makes a native owner and returns its number, or 0; asks no provider. */
    fun create(store: MusicFolderCache): Long

    /** Closes the owner; safe while another thread waits, and safe twice. */
    fun release(handle: Long)

    /** Waits for the next answer, or null when none can come. */
    fun nextEvent(handle: Long): MusicFolderEventResult?

    /** Starts gathering the files of one walk; [look] or [dropLookFiles] ends it. */
    fun newLookFiles(): Long

    /** Adds a run of files, with times in nanoseconds; false when it was not taken. */
    fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean

    /** Sends the gathered files as one walk, and takes them. */
    fun look(handle: Long, files: Long, ended: Boolean)

    /** Lets go gathered files that are not sent. */
    fun dropLookFiles(files: Long)

    /** Asks for what waits to be written. */
    fun flush(handle: Long)

    /** Sends one measured level. */
    fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel)

    /** Sends the last track and position. */
    fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long)
}

/** Files of a walk one call carries across: at 512 the arrays of a run are some tens of kilobytes. */
private const val LOOK_FILES_BATCH: Int = 512

/**
 * One level the app measured, with what it knows about the file.
 *
 * What:
 * `data class` is a record of named values, like a TS object type.
 * Why:
 * the values travel together from the measurer to Rust.
 *
 * @property trackUri address of the measured track
 * @property sizeBytes file length
 * @property modifiedMs modification time in milliseconds; a time cut to whole seconds is matched with the walk's
 * @property durationSeconds decoded length
 * @property gain constant gain to apply
 * @property measuredPeak peak the gain came from
 * @property kind rank byte: 0 estimate from parts, 1 whole scan of a short track, 2 exact whole scan
 * @property content content identity read while measuring, for the private cache; null when it could not be read
 */
data class MusicFolderMeasuredLevel(
    val trackUri: String,
    val sizeBytes: Long,
    val modifiedMs: Long,
    val durationSeconds: Double,
    val gain: Float,
    val measuredPeak: Float,
    val kind: Byte,
    val content: ContentIdentity? = null,
)

/** The 128-bit name of a file's content, in two halves; the private cache names files by it. */
data class ContentIdentity(
    /** Upper 64 bits. */
    val high: Long,
    /** Lower 64 bits. */
    val low: Long,
)

/** The calls into the native library. */
object RustMusicFolderCalls : MusicFolderNativeCalls {
    /** Makes the owner in Rust. */
    override fun create(store: MusicFolderCache): Long = NativeBridge.nativeMusicFolderCacheCreate(store)

    /** Closes the owner in Rust. */
    override fun release(handle: Long) {
        NativeBridge.nativeMusicFolderCacheRelease(handle)
    }

    /** Waits in Rust for the next answer. */
    override fun nextEvent(handle: Long): MusicFolderEventResult? = NativeBridge.nativeMusicFolderEvent(handle)

    /** Starts gathering in Rust. */
    override fun newLookFiles(): Long = NativeBridge.nativeMusicFolderNewLookFiles()

    /** Hands a run of the walk to Rust. */
    override fun addLookFiles(files: Long, paths: Array<String>, sizes: LongArray, timesNanos: LongArray): Boolean =
        NativeBridge.nativeMusicFolderAddLookFiles(files, paths, sizes, timesNanos)

    /** Hands the walk to Rust. */
    override fun look(handle: Long, files: Long, ended: Boolean) {
        NativeBridge.nativeMusicFolderLook(handle, files, ended)
    }

    /** Frees a gathered walk. */
    override fun dropLookFiles(files: Long) {
        NativeBridge.nativeMusicFolderDropLookFiles(files)
    }

    /** Asks Rust to write what waits. */
    override fun flush(handle: Long) {
        NativeBridge.nativeMusicFolderFlush(handle)
    }

    /** Hands one level to Rust, its time in nanoseconds. */
    override fun recordMeasured(handle: Long, level: MusicFolderMeasuredLevel) {
        NativeBridge.nativeMusicFolderRecordMeasured(
            handle,
            level.trackUri,
            level.sizeBytes,
            nanosOfMillis(level.modifiedMs),
            level.durationSeconds,
            level.gain,
            level.measuredPeak,
            level.kind,
        )
    }

    /** Hands the place to Rust. */
    override fun writeListeningState(handle: Long, trackUri: String, positionSeconds: Double, writtenAtNanos: Long) {
        NativeBridge.nativeMusicFolderWriteListeningState(handle, trackUri, positionSeconds, writtenAtNanos)
    }
}

/**
 * Converts a provider's milliseconds into the cache file's nanoseconds, holding absurd values at the ends.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const nanosOfMillis = (ms: bigint) => clamp(ms, MIN, MAX) * 1_000_000n;
 * ```
 */
internal fun nanosOfMillis(millis: Long): Long =
    millis.coerceIn(Long.MIN_VALUE / NANOS_IN_ONE_MILLISECOND, Long.MAX_VALUE / NANOS_IN_ONE_MILLISECOND) *
        NANOS_IN_ONE_MILLISECOND

/**
 * The library in one opened music folder, and the provider operations Rust asks of it.
 *
 * What:
 * `class MusicFolderCache` is the one object the app uses for the cache in the music folder.
 * A native owner behind it has its own thread; that thread calls back into this class to reach the folder.
 *
 * How the app uses it:
 * - Make one. Making one asks no provider and never waits, so the main thread may do it.
 * - [start] opens it. One thread made for it calls [nextEvent] in a loop until it returns null.
 * - [look], [recordMeasured], [writeListeningState] and [flush] send and return at once.
 *   Measured levels are held until [flush] (call it when measuring pauses) or the next look.
 * - [close] is allowed at any time, from any thread, more than once. A waiting [nextEvent] returns null,
 *   later calls do nothing, and the owner's thread writes what was sent before it ends.
 *
 * There is one owner per process and folder. A second object for the same cache folder (also reached through
 * another opened folder below it) is harmless but idle: it opens only after the first one was closed and has
 * finished writing, because both would write under one writer number into one file.
 *
 * The functions named after provider operations ([list] to [takeCaughtFailure]) are for Rust, which calls them
 * from the owner's threads only; the app does not.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class MusicFolderCache {
 *   start(): void; nextEvent(): Event | null; look(walk: FolderWalkResult): void; close(): void; // and so on
 * }
 * ```
 *
 * @param context application context whose resolver reaches the document provider and whose filesDir holds notes
 * @param openedTreeUri tree URI of the folder the app remembered choosing
 * @param grants persisted tree grants, or null to read them when the folder is first resolved
 * @param native the calls into Rust
 */
class MusicFolderCache(
    context: Context,
    /** Tree URI of the folder the app remembered choosing. */
    private val openedTreeUri: Uri,
    /** Persisted tree grants with their write permission bits, when the caller supplies them. */
    private val grants: List<TreeGrant>? = null,
    /** The calls into Rust. */
    private val native: MusicFolderNativeCalls = RustMusicFolderCalls,
) {
    /** Application context kept for resolver and filesDir use. */
    private val appContext: Context = context.applicationContext

    /** The exception the running provider operation caught, for Rust to take. */
    private val failures = MusicFolderCaughtFailure()

    /** App-private note and writer-number files. */
    private val appFiles: MusicFolderAppFiles =
        MusicFolderAppFiles(File(appContext.filesDir, MUSIC_FOLDER_APP_FOLDER_NAME), failures = failures)

    /** Track addresses and paths below the opened folder; made without asking a provider. */
    private val trackPaths: MusicFolderPaths =
        MusicFolderPaths(openedTreeUri, DocumentsContract.getTreeDocumentId(openedTreeUri))

    /** The provider store before the folder is resolved. */
    private val unresolvedStore: MusicFolderProviderStore =
        MusicFolderProviderStore(appContext.contentResolver, failures)

    // What:     `by lazy { ... }` computes the value at the first read, once, also with several threads reading.
    // Why:      finding the folder that holds the cache asks the provider, which may hang; it must happen on the
    //           owner's thread at its first question, never in the constructor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get resolved() { return this.#resolved ??= resolve(); }
    // ```
    /** The folder the cache lies under, found at first use. */
    private val resolved: ResolvedCacheBase by lazy {
        /** Grants given by the caller, or the ones Android persists now. */
        val held: List<TreeGrant> = grants ?: appContext.contentResolver.persistedUriPermissions.map { permission ->
            TreeGrant(permission.uri, permission.isWritePermission)
        }
        /** Chosen base tree URI, base document id and existing hidden cache id. */
        val found: ResolvedCacheBase = resolveCacheBase(openedTreeUri, held) { treeUri, parentId ->
            unresolvedStore.findChildLenient(treeUri, parentId, CACHE_FOLDER_NAME, directoryOnly = true)
        }
        unresolvedStore.setResolved(found)
        found
    }

    /** Provider-backed cache folder operations over the resolved base folder. */
    private val providerStore: MusicFolderProviderStore
        get() {
            resolved
            return unresolvedStore
        }

    /** Translation between the opened folder's paths and the cache folder's; asks the provider at first use. */
    private val cachePaths: MusicFolderPaths by lazy { MusicFolderPaths(openedTreeUri, resolved.baseDocumentId) }

    /** Document id of the folder the cache is resolved under; asks the provider at first use. */
    internal val resolvedBaseDocumentId: String
        get() = resolved.baseDocumentId

    /** Document id of the existing hidden cache folder, or null before the first write creates it. */
    internal val resolvedCacheDocumentId: String?
        get() = providerStore.cacheDocumentId

    /** Start of this folder's note names, so two folders never read each other's notes. */
    private val notePrefix: String by lazy {
        MessageDigest.getInstance("SHA-256")
            .digest(folderKey().toByteArray(Charsets.UTF_8))
            .take(NOTE_PREFIX_BYTES)
            .joinToString("") { byte -> "%02x".format(byte) } + "-"
    }

    /** Native owner's number, or zero before it is made and after closing. */
    private var nativeHandle: Long = 0L

    /** Whether [close] was called; closed stays closed. */
    private var closed: Boolean = false

    /** The native owner's number, making the owner at first use, or zero once closed. */
    @Synchronized
    private fun handle(): Long {
        if (closed) {
            return 0L
        }
        if (nativeHandle == 0L) {
            nativeHandle = native.create(this)
        }
        return nativeHandle
    }

    /** Runs [send] with the owner's number unless the facade is closed or no owner could be made. */
    private inline fun withOwner(send: (Long) -> Unit) {
        /** The owner's number, or zero. */
        val owner: Long = handle()
        if (owner != 0L) {
            send(owner)
        }
    }

    /** Starts opening the cache; returns at once. */
    fun start() {
        handle()
    }

    /**
     * Waits for the next answer, and returns null once this was closed or the owner ended; after null none comes.
     *
     * Exactly one thread, made for it, calls this in a loop. It blocks, so never call it from the main thread.
     */
    fun nextEvent(): MusicFolderEventResult? {
        /** The owner's number, or zero once closed. */
        val owner: Long = handle()
        if (owner == 0L) {
            return null
        }
        /** The answer, or null when none can come. */
        val event: MusicFolderEventResult = native.nextEvent(owner) ?: return null
        if (event.failure == null && event.errno != 0) {
            // Rust met the error on an open file, so Kotlin caught no exception: make the one it would have been.
            event.failure = ErrnoException("write", event.errno)
        }
        return event
    }

    /**
     * Takes the pairs of track URI and path an earlier walk found, so that an opaque provider's tracks can be named
     * before the next walk answers. A path a walk of this opening already showed keeps its newer address.
     */
    fun remember(tracks: List<Pair<String, String>>) {
        // `(uri, path)` takes each pair apart.
        if (tracks is PackedFileList) {
            trackPaths.rememberRows(tracks.tracks, whole = false)
            return
        }
        for ((uri, path) in tracks) {
            if (trackPaths.trackUriOfOpenedPath(path) == null) {
                trackPaths.rememberWalkTrack(path, uri)
            }
        }
    }

    /**
     * Sends one walk of the opened folder, with its times as the provider gave them.
     *
     * The answer holds the levels after the look, after taking over other devices' files and after one write.
     * A walk that is not whole marks no file as gone.
     */
    fun look(walk: FolderWalkResult) {
        /** The walk's rows when it has them packed, which the addresses are then read from. */
        val walked: PackedTracks? = walk.tracks.packedRows()
        if (walked != null) {
            trackPaths.rememberRows(walked, whole = walk.complete)
        } else {
            for (track in walk.tracks) {
                trackPaths.rememberWalkTrack(track.displayPath, track.uri)
            }
        }
        withOwner { owner -> sendLook(owner, walk) }
    }

    /**
     * Carries the files of [walk] across a run of at most [LOOK_FILES_BATCH] at a time: a walk can be the whole
     * library, and its paths are made when read.
     */
    private fun sendLook(owner: Long, walk: FolderWalkResult) {
        /** Address of what is gathered on the native side. */
        val gathered: Long = native.newLookFiles()
        /** Whether the gathered files were handed over, which takes them. */
        var sent = false
        try {
            /** Whether every run was taken. */
            var taken = true
            for (from in walk.files.indices step LOOK_FILES_BATCH) {
                /** The files of this run, each read once. */
                val files: Array<WalkedFile> =
                    Array(minOf(LOOK_FILES_BATCH, walk.files.size - from)) { at -> walk.files[from + at] }
                taken = native.addLookFiles(
                    gathered,
                    Array(files.size) { at -> files[at].pathBelowFolder },
                    LongArray(files.size) { at -> files[at].sizeBytes },
                    LongArray(files.size) { at -> nanosOfMillis(files[at].modifiedMs) },
                ) && taken
            }
            // A walk with a run missing would take those files for gone.
            if (taken) {
                sent = true
                native.look(owner, gathered, walk.complete)
            }
        } finally {
            if (!sent) {
                native.dropLookFiles(gathered)
            }
        }
    }

    /** Holds one measured level for the next write; no answer comes. */
    fun recordMeasured(level: MusicFolderMeasuredLevel) {
        withOwner { owner -> native.recordMeasured(owner, level) }
    }

    /**
     * Writes the last track and position into this device's listening-state file; the answer comes as an event.
     *
     * @param trackUri address of the track
     * @param positionSeconds playback position
     * @param writtenAtNanos the caller's time, in nanoseconds since 1970
     */
    fun writeListeningState(trackUri: String, positionSeconds: Double, writtenAtNanos: Long) {
        withOwner { owner -> native.writeListeningState(owner, trackUri, positionSeconds, writtenAtNanos) }
    }

    /** Writes what waits; the answer comes as an event. */
    fun flush() {
        withOwner { owner -> native.flush(owner) }
    }

    /** Closes for good, without waiting for the provider. Any thread, any number of times. */
    @Synchronized
    fun close() {
        closed = true
        if (nativeHandle != 0L) {
            native.release(nativeHandle)
            nativeHandle = 0L
        }
    }

    /** Remembers one walk track so an opaque provider's URI can be found from its relative path. */
    fun rememberWalkTrack(relativePath: String, trackUri: String) {
        trackPaths.rememberWalkTrack(relativePath, trackUri)
    }

    /** Builds the track URI of one path below the opened folder, as the walk gives it. */
    /** See [MusicFolderPaths.readFrom]. */
    internal fun appHolds(rows: PackedTracks) {
        trackPaths.readFrom(rows)
    }

    /** Address of the track an opened answer names by [relativePath]; null while no listing has given one. */
    fun trackUriOf(relativePath: String): String? = trackPaths.trackUriOfOpenedPath(relativePath)

    /** Returns the path below the opened folder of one track URI, or null when it lies outside; asks no provider. */
    fun openedPathOfTrackUri(trackUri: String): String? = trackPaths.openedPathOfTrackUri(trackUri)

    /** Strips the cache-root prefix from one path; asks the provider at first use. */
    fun openedPathOfCachePath(cachePath: String): String? = cachePaths.openedPathOfCachePath(cachePath)

    /** Prefixes one path below the opened folder; asks the provider at first use. */
    fun cachePathOfOpenedPath(openedPath: String): String = cachePaths.cachePathOfOpenedPath(openedPath)

    /** Builds the track URI of one path below the cache root; asks the provider at first use. */
    fun trackUriOfCachePath(cachePath: String): String? =
        openedPathOfCachePath(cachePath)?.let { openedPath -> trackUriOf(openedPath) }

    /** Returns the cache-root path of one track URI; asks the provider at first use. */
    fun cachePathOfTrackUri(trackUri: String): String? =
        openedPathOfTrackUri(trackUri)?.let { openedPath -> cachePathOfOpenedPath(openedPath) }

    //region Operations Rust asks of this class, on the owner's threads only.

    /** Names the folder holding the cache: its provider and document id. Asks the provider at first use. */
    fun folderKey(): String = "${resolved.treeUri.authority}\n${resolved.baseDocumentId}"

    /** The opened folder's path below the folder holding the cache, or empty. Asks the provider at first use. */
    fun openedPrefix(): String = cachePaths.openedPrefix

    /** Hands Rust the exception the last operation caught, once. */
    fun takeCaughtFailure(): Throwable? = failures.take()

    /** Lists the cache folder's files. */
    fun list(): MusicFolderListResult = failures.during { providerStore.list() }

    /** Opens one cache file read-only and hands over its descriptor, or a negative code. */
    fun openRead(name: String): Long = failures.during { providerStore.openRead(name) }

    /** Opens one cache file for reading and writing and hands over its descriptor, or a negative code. */
    fun openAppend(name: String): Long = failures.during { providerStore.openAppend(name) }

    /** Creates one cache file and hands over its descriptor, or a negative code. */
    fun createFile(name: String): Long = failures.during { providerStore.createFile(name) }

    /** Renames one cache file to a name nobody uses. */
    fun renameFile(fromName: String, toName: String): Int =
        failures.during { providerStore.renameFile(fromName, toName) }

    /** Deletes one cache file. */
    fun deleteFile(name: String): Int = failures.during { providerStore.deleteFile(name) }

    /** Reads one note of this folder from the app's own folder. */
    fun readNote(key: String): MusicFolderBytesResult = failures.during { appFiles.readNote(notePrefix + key) }

    /** Replaces one note of this folder whole. */
    fun writeNote(key: String, bytes: ByteArray): Int = failures.during { appFiles.writeNote(notePrefix + key, bytes) }

    /** Deletes one note of this folder; an absent one is fine. */
    fun deleteNote(key: String): Int = failures.during { appFiles.deleteNote(notePrefix + key) }

    /** The writer number this installation holds. */
    fun writerNumber(): MusicFolderLongResult = failures.during { appFiles.writerNumber() }

    /** Draws and keeps a new writer number. */
    fun takeNewWriterNumber(): MusicFolderLongResult = failures.during { appFiles.takeNewWriterNumber() }

    //endregion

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

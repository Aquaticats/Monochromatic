// The one owner of the music folder's library in this process, and what connects it to the app.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the application, the service and the folder walk share one owner.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` gives preferences, grants and the resolver.
// Why:      the owner reads the remembered folder through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Uri` is a parsed address.
// Why:      the folder's provider is read from it.
//
// In TS you'd write (pseudocode):
// ```ts
// // the built-in URL
// ```
import android.net.Uri

// What:     `File` names a path on the device's disk.
// Why:      the held lists lie in the app's own storage.
//
// In TS you'd write (pseudocode):
// ```ts
// import * as path from 'node:path';
// ```
import java.io.File

// What:     `CompletableDeferred<T>` is a promise made resolved or resolved later.
// Why:      a folder without a list answers at once.
//
// In TS you'd write (pseudocode):
// ```ts
// Promise.resolve([]);
// ```
import kotlinx.coroutines.CompletableDeferred

// What:     `Deferred<T>` is a promise of a value.
// Why:      the list arrives when the folder answers.
//
// In TS you'd write (pseudocode):
// ```ts
// type Deferred<T> = Promise<T>;
// ```
import kotlinx.coroutines.Deferred

// What:     `toUri` parses a text into an address.
// Why:      the owner keeps folders as text.
//
// In TS you'd write (pseudocode):
// ```ts
// (text: string) => new URL(text);
// ```
import androidx.core.net.toUri
// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `FolderPlace` is the last track and position of a folder.
// Why:      The folder's answer carries one and the owner hands it to whoever asks.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderPlace } from "./core/LastPlace";
// ```
import dev.monochromatic.musicplayer.core.FolderPlace

// What:     `Executors` makes thread pools.
// Why:      folder switches run one after another on one thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // a serial task queue
// ```
import java.util.concurrent.Executors

/** Folder of the app's own storage that holds each folder's list. */
private const val HELD_LISTS_FOLDER_NAME: String = "music-folder-lists"

/**
 * What:
 * `object` is a single instance, as a module-level constant is.
 * Why:
 * the table of gains lives in the native service, reached here.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const nativeMusicFolderGains: MusicFolderGains = { set, forget };
 * ```
 */
private class NativeMusicFolderGains(private val context: Context) : MusicFolderGains {
    /** Queues the levels into the native table. */
    override fun set(levels: List<Pair<String, MusicFolderLevel>>) {
        /** Native cache service; making it asks neither the folder nor the key store. */
        val handle: Long = TruePeakGain.handle(context)
        if (handle == 0L) {
            return
        }
        NativeBridge.nativeSetMusicFolderLevels(
            handle,
            Array(levels.size) { index -> levels[index].first },
            FloatArray(levels.size) { index -> levels[index].second.gain },
            ByteArray(levels.size) { index -> levels[index].second.kind },
        )
    }

    /** Queues the removal of levels that no longer count. */
    override fun forget(uris: List<String>) {
        /** Native cache service. */
        val handle: Long = TruePeakGain.handle(context)
        if (handle != 0L) {
            NativeBridge.nativeForgetMusicFolderLevels(handle, uris.toTypedArray())
        }
    }
}

/**
 * What:
 * `object` holding the process's single owner, made on first use.
 * Why:
 * two owners would write one file from two places.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * let owner: MusicFolderOwner | undefined;
 * function ownerOf(context: Context): MusicFolderOwner;
 * ```
 */
object MusicFolderProcessOwner {
    /** The owner once made. */
    private var owner: MusicFolderOwner? = null

    /** The teller of how writing goes, once made. */
    private var notices: MusicFolderNotices? = null

    /** One thread for keeping refused levels privately. */
    private val keeping = Executors.newSingleThreadExecutor { task ->
        Thread(task, "music-folder-keep").also { thread -> thread.isDaemon = true }
    }

    /** Puts a test's owner in the place of the process's one; null brings the real one back. */
    @Synchronized
    internal fun replaceForTests(stand: MusicFolderOwner?) {
        owner = stand
    }

    /** The one owner; making it asks nothing. */
    @Synchronized
    internal fun of(context: Context): MusicFolderOwner {
        owner?.let { made -> return made }
        /** Context that lives as long as the process. */
        val app: Context = context.applicationContext
        /** Teller of writes for this owner. */
        val teller = MusicFolderNotices(app)
        notices = teller
        /** What the process knows about the folder's file. */
        val known = MusicFolderKnownLevels()
        // The rows on screen read their length and peak again.
        known.changed = { uris -> MeasureInvalidation.report(uris) }
        /** The owner being made. */
        val made = MusicFolderOwner(
            facadeFor = { folder -> MusicFolderCacheFacade(app, folder.toUri()) },
            gains = NativeMusicFolderGains(app),
            writes = teller,
            known = known,
            // Left out of Android's backup: another device's provider hands out other addresses.
            heldLists = MusicFolderHeldListFiles(
                directory = File(app.noBackupFilesDir, HELD_LISTS_FOLDER_NAME),
                // The key the private cache uses, as for the saved selection and the sweep ledger; only a folder
                // that does not hold its own facts file seals its kept list, so the cache is awake by then.
                seal = { clear -> sealHeldList(app, clear) },
                unseal = { sealed -> unsealHeldList(app, sealed) },
            ),
            heldWork = Executors.newSingleThreadExecutor { task ->
                Thread(task, "music-folder-held").also { thread -> thread.isDaemon = true }
            },
            stillToWrite = { folder, held -> MusicFolderMeasuring.stillToWrite(app, folder, held) },
            wrote = MusicFolderMeasuring::written,
            notWritten = { uris ->
                // Reading the files again must not hold up the thread that reads the folder's answers.
                keeping.execute { MusicFolderMeasuring.keepNotWritten(app, uris) }
            },
            control = Executors.newSingleThreadExecutor { task ->
                Thread(task, "music-folder-owner").also { thread -> thread.isDaemon = true }
            },
        )
        // The private cache serves this folder now, so it learns the tracks the screen showed and seals its list.
        known.becamePrivate = { folder ->
            MusicFolderPrivateViews.register(app)
            made.dropHeldList(folder)
        }
        owner = made
        return made
    }

    // What:     sets the controller's hook; `{ list -> ... }` is an arrow function.
    // Why:      what is known of the folder's tracks stands in the columns of the list the app holds, so whoever keeps
    //           it has to be told which list that is and whether it is whole.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // controller.onListInstalled = (list) => ownerOf(context).known.adopt(list, !controller.loadingList);
    // ```
    /** Has the levels of the folder's tracks kept in whichever list [controller] holds. */
    internal fun keepLevelsInTheList(context: Context, controller: PlayerController) {
        controller.onListInstalled = { list -> of(context).known.adopt(list, whole = !controller.loadingList) }
    }

    /** Suspends until what was asked of the owner's thread before this call is done. */
    suspend fun afterQueued(context: Context) {
        /** Completed on the owner's thread. */
        val reached: CompletableDeferred<Unit> = CompletableDeferred()
        of(context).afterFollowing { reached.complete(Unit) }
        reached.await()
    }

    /** Writes the levels that wait for the remembered folder, off the caller's thread. Returns at once. */
    fun writeWaiting(context: Context) {
        /** Context that lives as long as the process. */
        val app: Context = context.applicationContext
        /** Folder the levels belong to, or nothing to do. */
        val folder: String = LibraryRoot.heldRoot(app)?.toString() ?: return
        keeping.execute { MusicFolderMeasuring.settle(app, folder) }
    }

    /** Opens the remembered folder, or closes the open one when none is remembered. Returns at once. */
    fun followRememberedFolder(context: Context) {
        of(context).follow(kept = { LibraryRoot.rememberedRoot(context)?.toString() }) {
            LibraryRoot.heldRoot(context)?.toString()
        }
    }

    /**
     * List of [folder] as pairs of track URI and path, for every provider: the one the app holds, or else the one of
     * the folder's file. It never resolves while the folder hangs and the app holds none.
     */
    fun fileListOf(context: Context, folder: Uri): Deferred<List<Pair<String, String>>> =
        of(context).listOf(folder.toString())

    /** Size and time by path as the folder's file gave them with its list; see [MusicFolderOwner.takeFileFacts]. */
    internal fun fileFactsOf(context: Context, folder: Uri): Map<String, FileFacts> =
        of(context).takeFileFacts(folder.toString())

    /**
     * What:     the packed rows of the folder's kept list, once the start's one read gives them, or null when none.
     * Why:      the measuring service waits for that same read instead of walking the folder a second time.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * heldRowsOf(context: Context, folder: Uri): Promise<PackedTracks | undefined> {
     *   return of(context).heldRowsOf(folder.toString());
     * }
     * ```
     */
    internal fun heldRowsOf(context: Context, folder: Uri): Deferred<PackedTracks?> =
        of(context).heldRowsOf(folder.toString())

    /** Tells about Android's media library, unless a chosen folder has gone. Returns at once. */
    fun mediaLibraryOpened(context: Context) {
        /** Context that lives as long as the process. */
        val app: Context = context.applicationContext
        of(app).afterFollowing {
            if (mediaLibraryIsToBeTold(app)) {
                notices?.mediaLibraryOpened()
            }
        }
    }

    /** Hands a walk of [folder] to the library when it is the remembered folder. Returns at once. */
    fun walked(context: Context, folder: String, walk: FolderWalkResult) {
        of(context).offerWalk(folder, walk) { LibraryRoot.rememberedRoot(context)?.toString() }
    }

    /** The last track and position the folder's file holds, resolved once it answered. */
    fun lastPlaceOf(context: Context, folder: String): Deferred<FolderPlace?> = of(context).lastPlaceOf(folder)

    /** Writes the last track and position into the folder when it is the open one. Returns at once. */
    fun keepPlace(context: Context, folder: String, trackUri: String, positionSecs: Double, writtenAtNanos: Long) {
        of(context).keepPlace(folder, trackUri, positionSecs, writtenAtNanos)
    }
}

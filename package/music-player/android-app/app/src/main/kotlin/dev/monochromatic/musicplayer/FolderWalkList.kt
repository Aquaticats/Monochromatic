// What one walk of a chosen folder keeps of the songs it finds: rows in a packed list, and the batch that has not
// been handed over yet. Rows of the list and entries about files are made when somebody asks for one.

package dev.monochromatic.musicplayer

// What:     `import ...FolderWalkResult` brings in the value one walk answers with.
// Why:      [FolderWalkList.result] builds it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `import ...LIBRARY_BATCH_SIZE` brings in how many songs one streamed batch holds.
// Why:      the walk hands songs over at that count.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LIBRARY_BATCH_SIZE } from "./core/LibraryDeltaGate";
// ```
import dev.monochromatic.musicplayer.core.LIBRARY_BATCH_SIZE

// What:     `import ...TrackSignatures` brings in the process-wide record of each address's signature.
// Why:      it holds one string for each address, and a row made later carries that string rather than a copy.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures

// What:     `import ...WalkedFile` brings in one file's path, size and time.
// Why:      the folder's own file is written from those, and they are read back out of the packed list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WalkedFile } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.WalkedFile

// What:     `import kotlinx.coroutines.Dispatchers` brings in the named thread pools coroutines run on;
//           `Dispatchers.Default` is the one for computing.
// Why:      making every row of a large list takes long enough to be kept off the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: a Worker, so there is nothing to import.
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.withContext` brings in "run this block on that pool and wait for it".
// Why:      [withPlainLists] moves to [Dispatchers] with it.
//
// In TS you'd write (pseudocode):
// ```ts
// const rows = await runInWorker(() => [...tracks]);
// ```
import kotlinx.coroutines.withContext

/**
 * What:
 *     `class ... : AbstractList<Track>()` is a read-only list that is only its `size` and its `get`;
 *     Kotlin derives the rest (iteration, `map`, equality). Its siblings are `ArrayList`, which holds every
 *     element, and `MutableList`, which can be written.
 * Why:
 *     Everything that takes a `List<Track>` keeps working, and no `Track` is held for a song.
 * Gotcha:
 *     `list[0]` makes a new object at each call.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const walkedTracks = new Proxy([], { get: (_, i) => ({ uri: packed.uriAt(i), displayPath: packed.pathAt(i) }) });
 * ```
 */
private class WalkedTracks(private val packed: PackedTracks) : AbstractList<Track>() {
    /** Songs the walk found. */
    override val size: Int get() = packed.size

    /** The row of one song, in path order, under the one string held for its address. */
    override fun get(index: Int): Track =
        Track(uri = TrackSignatures.sharedUri(packed.uriAt(index)), displayPath = packed.pathAt(index))
}

/** The walk's files, read out of the same packed rows, so that no second list of the songs exists. */
private class WalkedFiles(private val packed: PackedTracks) : AbstractList<WalkedFile>() {
    /** Songs the walk found. */
    override val size: Int get() = packed.size

    /** Path below the walked folder, size and provider time of one song. */
    override fun get(index: Int): WalkedFile = WalkedFile(
        pathBelowFolder = packed.pathAt(index),
        sizeBytes = packed.sizeBytesAt(index),
        modifiedMs = packed.modifiedMsAt(index),
    )
}

/**
 * What:
 *     `suspend fun FolderWalkResult.withPlainLists()` adds a method to [FolderWalkResult] from outside it.
 *     `suspend` marks a function that may wait without blocking its thread (TS `async`).
 *     `copy(...)` is the same value with the named fields replaced, and `toList()` builds every row once.
 * Why:
 *     A caller that keeps the rows, or reads them several times on the main thread, pays for them once, on
 *     a computing thread, and holds the plain list it held before the walk packed its rows. The files are
 *     dropped with the packed rows, since such a caller reads none: the folder's own file has been told already.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function withPlainLists(walk: FolderWalkResult): Promise<FolderWalkResult>
 * ```
 */
internal suspend fun FolderWalkResult.withPlainLists(): FolderWalkResult =
    withContext(Dispatchers.Default) { copy(tracks = tracks.toList(), files = emptyList()) }

/**
 * What:
 *     `class FolderWalkList` collects one walk's songs. `onBatch` is an optional callback
 *     (`(suspend (List<Track>) -> Unit)?`: a function that may wait, or `null`), and `unit` is the storage
 *     the songs are cached under.
 * Why:
 *     The walk adds each song here instead of to a list of `Track` objects.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class FolderWalkList { add(song): Promise<void>; handOverRest(): Promise<void>; result(complete): FolderWalkResult }
 * ```
 */
internal class FolderWalkList(
    private val unit: String,
    private val onBatch: (suspend (List<Track>) -> Unit)?,
) {
    /**
     * What:
     *     `PackedTracksBuilder()` makes the growing form of the packed list: a few large arrays, not one object
     *     for each song.
     * Why:
     *     It is the one place the walk keeps what it found.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const builder = new PackedTracksBuilder();
     * ```
     */
    private val builder = PackedTracksBuilder()

    /**
     * What:
     *     `ArrayList<Track>()` is an empty growable list (its sibling `List<Track>` is read-only).
     *     `var`, unlike `val`, lets the name be given a new list.
     * Why:
     *     The songs found since the last batch, at most one batch of them; it stays empty without [onBatch].
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let batch: Track[] = [];
     * ```
     */
    private var batch = ArrayList<Track>()

    /** Songs added so far. */
    var size: Int = 0
        private set

    /**
     * Adds one song, and hands a batch over when it is full. [uri] is the string [TrackSignatures] holds.
     * [name] is the provider's own file name, which may differ from the last part of [displayPath].
     */
    suspend fun add(uri: String, displayPath: String, sizeBytes: Long, modifiedMs: Long, name: String) {
        builder.add(uri, displayPath, sizeBytes, modifiedMs, name, unit)
        size += 1
        if (onBatch != null) {
            batch.add(Track(uri = uri, displayPath = displayPath))
            if (batch.size >= LIBRARY_BATCH_SIZE) {
                handOverRest()
            }
        }
    }

    /** Hands over the songs no batch carried yet, however few. */
    suspend fun handOverRest() {
        // What:     `val receiver = onBatch ?: return` takes the callback, or leaves the function when it is
        //           `null` (`?:` is TS's `??`).
        // Why:      a walk without a receiver streams nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (onBatch === null) return;
        // ```
        /** The callback of a streaming walk. */
        val receiver: suspend (List<Track>) -> Unit = onBatch ?: return
        if (batch.isEmpty()) {
            return
        }
        /** The batch given away; the walk starts a new one and keeps no reference to this one. */
        val full: List<Track> = batch
        batch = ArrayList()
        receiver(full)
    }

    /**
     * What:
     *     `builder.snapshot()` answers the rows added so far as a list sorted by path, in code point order.
     * Why:
     *     The walk answers its songs and its files as two views of those rows.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const packed = builder.snapshot();
     * return { tracks: walkedTracks(packed), files: walkedFiles(packed), complete };
     * ```
     */
    fun result(complete: Boolean): FolderWalkResult {
        /** The sorted rows, shared by both views. */
        val packed: PackedTracks = builder.snapshot()
        return FolderWalkResult(tracks = WalkedTracks(packed), files = WalkedFiles(packed), complete = complete)
    }
}

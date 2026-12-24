// What one walk of a chosen folder keeps of the songs it finds: rows in a packed list, which batches, the walk's
// answer and the files it lists all read. A row or an entry about a file is made when somebody asks for one.

package dev.monochromatic.musicplayer

// What:     `import ...FolderWalkResult` brings in the value one walk answers with.
// Why:      [FolderWalkList.result] builds it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `import ...ListedDifference` brings in how a walk's answer differs from the list it compared with.
// Why:      [FolderWalkList.result] says it for a walk of a folder that is listed already.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ListedDifference } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.ListedDifference

// What:     `import ...WalkedFile` brings in one file's path, size and time.
// Why:      the folder's own file is written from those, and they are read back out of the packed list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WalkedFile } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.WalkedFile

/** The walk's files, read out of the same packed rows, so that no second list of the songs exists. */
private class WalkedFiles(override val size: Int, private val sorted: Lazy<PackedTracks>) : AbstractList<WalkedFile>() {
    /** Path below the walked folder, size and provider time of one song. */
    override fun get(index: Int): WalkedFile {
        /** The sorted rows. */
        val packed: PackedTracks = sorted.value
        return WalkedFile(
            pathBelowFolder = packed.pathAt(index),
            sizeBytes = packed.sizeBytesAt(index),
            modifiedMs = packed.modifiedMsAt(index),
        )
    }
}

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
    listed: PackedTracks? = null,
) {
    /** The comparison with the list this folder has already, or null when the walk collects the whole list. */
    private val rescan: FolderRescanList? =
        if (listed == null || onBatch != null) null else FolderRescanList(listed, unit)

    /** The list compared with, as the walk's answer names it. */
    private val comparedWith: PackedTracks? = if (rescan == null) null else listed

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

    /** Hands the gathered rows over in batches. */
    private val handing = HandedRows(builder, onBatch)

    /** Songs added so far. */
    var size: Int = 0
        private set

    /**
     * Adds one song, and hands a batch over when it is full.
     * [name] is the provider's own file name, which may differ from the last part of [displayPath].
     */
    suspend fun add(uri: String, displayPath: String, sizeBytes: Long, modifiedMs: Long, name: String) {
        size += 1
        if (rescan != null) {
            rescan.add(uri, displayPath, sizeBytes, modifiedMs, name)
            return
        }
        builder.add(uri, displayPath, sizeBytes, modifiedMs, name, unit)
        handing.afterAdding(size)
    }

    /** Hands over the songs no batch carried yet, however few. */
    suspend fun handOverRest() {
        handing.rest(size)
    }

    // What:     `lazy { ... }` wraps a value that is computed at the first `.value`, once.
    // Why:      a streaming walk's receiver sorts the rows itself, so the walk's answer is sorted only when somebody
    //           reads a song of it. A walk without a receiver is read at once, and is sorted here, off the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const packed = once(() => builder.snapshot()); if (onBatch === null) packed();
    // ```
    /** The walk's songs and its files as two views of the rows it added, sorted by path in code point order. */
    fun result(complete: Boolean): FolderWalkResult {
        if (rescan != null) {
            /** What differs, worked out off the main thread. */
            val rescanned: Rescanned = rescan.result(complete)
            /** The list after the walk. */
            val listed = LibraryRows(rescanned.listed)
            /** The songs the walk found. */
            val found = if (rescanned.found === rescanned.listed) listed else LibraryRows(rescanned.found)
            return FolderWalkResult(
                tracks = listed,
                files = WalkedFiles(found.size, lazyOf(rescanned.found)),
                complete = complete,
                difference = ListedDifference(
                    comparedWith = LibraryRows(comparedWith!!),
                    found = found,
                    added = rescanned.added,
                    gone = rescanned.gone,
                ),
            )
        }
        /** The sorted rows, shared by both views. */
        val packed: Lazy<PackedTracks> = lazy { builder.snapshot() }
        if (onBatch == null) {
            packed.value
        }
        /** The songs, as a view of those rows. */
        val tracks = LibraryRows(size, packed)
        return FolderWalkResult(tracks = tracks, files = WalkedFiles(size, packed), complete = complete)
    }
}

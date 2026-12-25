// The first list of a chosen folder the media index has nothing for: the list in the folder's file or the walk.

// What:     `package dev.monochromatic.musicplayer` is the namespace of the app's own classes.
// Why:      the launch asks for the first list here.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `compareByCodePoint` orders two texts by their characters' numbers.
// Why:      every list of the app is ordered that way.
//
// In TS you'd write (pseudocode):
// ```ts
// import { compareByCodePoint } from "./core/Pagination";
// ```
import dev.monochromatic.musicplayer.core.compareByCodePoint

// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      a walk is handed to the folder's library so the file in the folder follows what is there.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `CoroutineScope` bounds how long a started task lives.
// Why:      the walk must not be a child of the launch, which would wait for it.
//
// In TS you'd write (pseudocode):
// ```ts
// const controller = new AbortController();
// ```
import kotlinx.coroutines.CoroutineScope

// What:     `Dispatchers` names the threads tasks run on.
// Why:      a large list is packed off the screen's thread.
//
// In TS you'd write (pseudocode):
// ```ts
// new Worker("./pack.js");
// ```
import kotlinx.coroutines.Dispatchers

// What:     `withContext` runs a block on other threads and waits for its value.
// Why:      the caller goes on with the packed list.
//
// In TS you'd write (pseudocode):
// ```ts
// await runInWorker(work);
// ```
import kotlinx.coroutines.withContext

// What:     `Deferred<T>` is a promise of a value.
// Why:      the file's list arrives when the folder answers.
//
// In TS you'd write (pseudocode):
// ```ts
// type Deferred<T> = Promise<T>;
// ```
import kotlinx.coroutines.Deferred

// What:     `async` starts a task and returns its promise.
// Why:      the walk runs while the file's list is awaited.
//
// In TS you'd write (pseudocode):
// ```ts
// const walking = walk();
// ```
import kotlinx.coroutines.async

// What:     `select` takes whichever of several promises resolves first.
// Why:      neither the file nor the walk may hold the other up.
//
// In TS you'd write (pseudocode):
// ```ts
// await Promise.race([list, walking]);
// ```
import kotlinx.coroutines.selects.select

// What:     `Mutex` lets one task at a time through a block.
// Why:      a walk batch and the stand-in decision must not interleave, or both would be listed.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: JavaScript runs one task at a time
// ```
import kotlinx.coroutines.sync.Mutex

// What:     `withLock` holds the mutex for the block.
// Why:      the lock is let go however the block ends.
//
// In TS you'd write (pseudocode):
// ```ts
// // try { lock(); } finally { unlock(); }
// ```
import kotlinx.coroutines.sync.withLock

// What:     `class` of the two things the launch needs to know.
// Why:      a list from the file is followed by a walk, as an index listing is.
//
// In TS you'd write (pseudocode):
// ```ts
// type FirstListOfFolder = { listing: FolderWalkResult; fromFile: boolean; takesPlace: boolean };
// ```
/** The first list of a folder and where it came from. */
internal class FirstListOfFolder(
    /** The tracks listed first. */
    val listing: FolderWalkResult,
    /** Whether they came from the folder's file, so that the walk still has to follow. */
    val fromFile: Boolean,
    /** Whether the list replaces rows the walk has shown, so that the screen must keep its place in it. */
    val takesPlace: Boolean = false,
)

/**
 * What:
 * the file's pairs of address and path, sorted by path and packed with what the file holds of each. A path without
 * facts stays without size, time and unit, which every asker takes for not known yet.
 * Why:
 * size, time and unit are what says which file a row is: with them nothing is asked of the folder or measured again
 * before the walk has read it.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function rowsOfFileList(pairs: [string, string][], facts: Map<string, FileFacts>, unit: string): Track[];
 * ```
 */
internal fun rowsOfFileList(
    pairs: List<Pair<String, String>>,
    facts: Map<String, FileFacts>,
    unit: String,
): List<Track> {
    // What:     `is` checks the type at run time, like `instanceof`, and Kotlin then treats `pairs` as that type.
    // Why:      The folder's owner packed this list already, so the app holds the same rows and builds nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pairs instanceof PackedFileList) return new LibraryRows(pairs.tracks);
    // ```
    if (pairs is PackedFileList && (pairs.factsInRows || facts.isEmpty())) {
        return LibraryRows(pairs.tracks)
    }
    /** Columns being filled. */
    val rows = PackedTracksBuilder()
    rows.knowsUnit(unit)
    for ((uri, path) in pairs.sortedWith { left, right -> compareByCodePoint(left.second, right.second) }) {
        /** What the file holds of this path. */
        val held: FileFacts? = facts[path]
        rows.add(
            uri = uri,
            displayPath = path,
            sizeBytes = held?.sizeBytes ?: 0L,
            modifiedMs = held?.modifiedMs ?: 0L,
            unit = if (held == null) "" else unit,
        )
    }
    return LibraryRows(rows.snapshot())
}

/**
 * What:
 * `class ShownByWalk` remembers which rows the walk showed before the file's list answered, holding the last
 * batch's rows of a row-handed walk instead of every batch.
 * Why:
 * every batch of a row-handed walk is a view of rows that hold all songs added before it, so the last batch already
 * covers them all; keeping every batch kept a folder table copy for each batch until the whole list was walked.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * class ShownByWalk {
 *   private latest?: { rows: PackedRows; to: number };
 *   private batches?: Track[][];
 *   private any = false;
 *   add(batch: Track[]): void { ... }
 *   lists(): Track[][] { ... }
 *   get isEmpty(): boolean { return !this.any; }
 * }
 * ```
 */
private class ShownByWalk {
    /** Rows of the last batch whose rows hold every row shown so far, or null before one or in a list of batches. */
    private var latestRows: PackedRows? = null

    /** How many rows the latest snapshot holds, which is the place after the last shown row. */
    private var latestTo: Int = 0

    /** The batches themselves, when they are not one row-handed sequence; null while they are. */
    private var batches: MutableList<List<Track>>? = null

    /** Whether any batch was shown. */
    private var shownAny: Boolean = false

    /** Whether no batch was shown. */
    val isEmpty: Boolean get() = !shownAny

    /** Remembers one shown [batch]. */
    fun add(batch: List<Track>) {
        shownAny = true
        /** The batches kept one by one, or null while the last batch's rows cover all. */
        val kept: MutableList<List<Track>>? = batches
        if (kept != null) {
            kept.add(batch)
            return
        }
        // What:     `batch as? RowBatch` gives the batch as a range of rows when it is one, otherwise null.
        // Why:      the folder walk hands ranges of its growing list, and a row range after the rows shown covers
        //           every row from zero, so only its latest snapshot is kept.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const rowBatch = batch instanceof RowBatch ? batch : undefined;
        // ```
        val rowBatch: RowBatch? = batch as? RowBatch
        if (rowBatch != null && rowBatch.from == latestTo && rowBatch.rows.count == rowBatch.to) {
            latestRows = rowBatch.rows
            latestTo = rowBatch.to
            return
        }
        /** The batches kept one by one from now on. */
        val list: MutableList<List<Track>> = ArrayList<List<Track>>()
        /** The snapshot of the rows shown before this batch, or null before one was shown. */
        val rows: PackedRows? = latestRows
        if (rows != null) {
            list.add(AddedRows(rows = rows, from = 0, to = latestTo))
        }
        list.add(batch)
        batches = list
        latestRows = null
        latestTo = 0
    }

    /** Tracks shown that [listed] does not hold, as pairs of address and path, in the order shown. */
    fun missingFrom(listed: List<Track>): List<Pair<String, String>> {
        /** The batches kept one by one, or null when the latest snapshot covers all. */
        val kept: MutableList<List<Track>>? = batches
        if (kept != null) {
            return shownButNotListed(listed, kept)
        }
        /** The snapshot covering every shown row, or null when none was shown. */
        val rows: PackedRows? = latestRows
        if (rows == null) {
            return emptyList()
        }
        // What:     `listed.packedRows()` gives the columns behind a packed list, or null for a list of records.
        // Why:      `positionOfPath` searches those columns without making a row at each step.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packed = listed instanceof LibraryRows ? listed.packed : undefined;
        // ```
        /** The packed list behind [listed], or null when it holds records. */
        val packed: PackedTracks? = listed.packedRows()
        /** The rows the list lacks. */
        val missing: MutableList<Pair<String, String>> = mutableListOf()
        // What:     `0 until latestTo` is every shown place; the snapshot also holds rows no batch showed yet.
        // Why:      only the rows the screen showed can have been lost by the file's list taking their place.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (let place = 0; place < latestTo; place += 1) { ... }
        // ```
        for (place in 0 until latestTo) {
            /** The path of the shown row. */
            val path: String = rows.path(place)
            /** Where [listed] holds this path, negative when it does not. */
            val at: Int = if (packed != null) {
                packed.positionOfPath(path)
            } else {
                listed.binarySearch { held -> compareByCodePoint(held.displayPath, path) }
            }
            if (at < 0) {
                missing.add(rows.uri(place) to path)
            }
        }
        return missing
    }
}

/**
 * What:
 * the rows the walk showed that the file's list does not hold, as pairs of address and path. `binarySearch` finds a
 * value in a sorted list by halving it and answers a negative number when the value is not there.
 * Why:
 * a song added since the file was written must not leave the screen, nor stop playing, when the file's list takes the
 * walk's place. The walk showed few rows, so each is looked up instead of building a set of the whole list.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function shownButNotListed(listed: Track[], shown: Track[][]): [string, string][];
 * ```
 */
private fun shownButNotListed(listed: List<Track>, shown: List<List<Track>>): List<Pair<String, String>> {
    /** The rows the list lacks. */
    val missing: MutableList<Pair<String, String>> = mutableListOf()
    /** The packed list behind [listed], or null when it holds records. */
    val packed: PackedTracks? = listed.packedRows()
    for (batch in shown) {
        for (track in batch) {
            /** Where the list holds this path, negative when it does not. */
            val at: Int = if (packed != null) {
                packed.positionOfPath(track.displayPath)
            } else {
                listed.binarySearch { held -> compareByCodePoint(held.displayPath, track.displayPath) }
            }
            if (at < 0) {
                missing.add(track.uri to track.displayPath)
            }
        }
    }
    return missing
}

/**
 * What:     the file's list in the columns the app holds its library in, with [missing] rows after its rows.
 * Why:      a shown song the kept list lacks joins the list without copying its million rows out as pairs.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function rowsOfFileListWithMissing(answered, listed, missing, facts, unit): List<Track>
 * ```
 */
private fun rowsOfFileListWithMissing(
    answered: List<Pair<String, String>>,
    listed: List<Track>,
    missing: List<Pair<String, String>>,
    facts: Map<String, FileFacts>,
    unit: String,
): List<Track> {
    /** The kept list's packed rows, when the file answered with them. */
    val packed: PackedTracks? = listed.packedRows()
    /** The file's list, when it is the packed list the owner holds. */
    val packedFile: PackedFileList? = answered as? PackedFileList
    if (
        packed != null && packedFile != null && packed.order.size == packed.rows.count &&
            (packedFile.factsInRows || facts.isEmpty())
    ) {
        /** A builder that goes on from the kept list's rows and copies no full block of them. */
        val rows = PackedTracksBuilder()
        rows.continueFrom(packed.rows)
        for ((uri, path) in missing) {
            /** What the file holds of this new path, or null. */
            val held: FileFacts? = facts[path]
            rows.add(
                uri = uri,
                displayPath = path,
                sizeBytes = held?.sizeBytes ?: 0L,
                modifiedMs = held?.modifiedMs ?: 0L,
                unit = if (held == null) "" else unit,
            )
        }
        /** The kept rows with the added ones after them. */
        val added: PackedRows = rows.rowsAdded()
        /** The path order with the added rows merged in. */
        val order: IntArray = orderWith(added, packed.order, added.count)
        return LibraryRows(PackedTracks(added, order))
    }
    return rowsOfFileList(answered + missing, facts, unit)
}

/**
 * What:
 * `suspend fun` is an async function. The walk and the file's read run side by side and nothing waits for the file:
 * the walk's tracks are shown as they come. When the file's list arrives with a track before the walk has finished, it
 * takes the place of what the walk has shown, with any shown track it lacks, and the walk is ended. A walk that
 * finishes first is the answer, and so is the walk's when the file holds no track.
 * Why:
 * the first rows come as early as without a kept list, and the whole list as soon as the kept list is read.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function firstListOfFolder(scope, fileList, walk, onBatch): Promise<FirstListOfFolder>;
 * ```
 */
internal suspend fun firstListOfFolder(
    walkScope: CoroutineScope,
    fileList: Deferred<List<Pair<String, String>>>,
    walk: suspend (suspend (List<Track>) -> Unit) -> FolderWalkResult,
    // What:     a function that gives the facts when called.
    // Why:      they are there only once the list is, and are taken then.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // factsOfFile: () => Map<string, FileFacts> = () => new Map()
    // ```
    factsOfFile: () -> Map<String, FileFacts> = { emptyMap() },
    // The folder the rows belong to, as a walk of it names it.
    unit: String = "",
    onBatch: suspend (List<Track>) -> Unit,
): FirstListOfFolder {
    /** Guards the two values below. */
    val gate = Mutex()
    /** The rows of the walk that are shown, kept as the last row batch rather than one view for each batch. */
    val walkShown = ShownByWalk()
    /** Whether the file's list has taken over. */
    var fileShown = false
    /** The walk, outside the launch's own tasks. */
    val walking: Deferred<FolderWalkResult> = walkScope.async {
        walk { batch ->
            gate.withLock {
                if (!fileShown) {
                    walkShown.add(batch)
                    onBatch(batch)
                }
            }
        }
    }
    try {
        /** Tracks of the file, or null when the walk finished first. */
        val answered: List<Pair<String, String>>? = select {
            fileList.onAwait { pairs -> pairs }
            walking.onAwait { null }
        }
        if (answered.isNullOrEmpty()) {
            return FirstListOfFolder(walking.await(), false)
        }
        /** Size and time by path, which the owner hands out only once. */
        val facts: Map<String, FileFacts> = factsOfFile()
        // What:     `withContext(Dispatchers.Default)` runs the block on a thread for computing and comes back.
        // Why:      sorting and packing a large list would hold the screen up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // let listed = await inWorker(() => packed(answered));
        // ```
        /** The file's list in the columns the app holds its library in. */
        var listed: List<Track> = withContext(Dispatchers.Default) { rowsOfFileList(answered, facts, unit) }
        // From here on the walk shows nothing more, so what it has shown no longer changes.
        gate.withLock { fileShown = true }
        if (walkShown.isEmpty) {
            onBatch(listed)
        } else {
            /** Tracks on the screen that the file does not know. */
            val missing: List<Pair<String, String>> = walkShown.missingFrom(listed)
            if (missing.isNotEmpty()) {
                /** The file's list before the shown songs are added to it. */
                val fromFile: List<Track> = listed
                listed = withContext(Dispatchers.Default) {
                    rowsOfFileListWithMissing(answered, fromFile, missing, facts, unit)
                }
            }
        }
        return FirstListOfFolder(
            listing = FolderWalkResult(tracks = listed, files = emptyList(), complete = true),
            fromFile = true,
            takesPlace = !walkShown.isEmpty,
        )
    } finally {
        // Ends the walk that is no longer wanted; without effect on a finished one.
        walking.cancel()
    }
}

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

// What:     `withTimeoutOrNull` runs a block and gives it up after a time.
// Why:      a file that never answers must not keep the walk's tracks from the screen.
//
// In TS you'd write (pseudocode):
// ```ts
// const answer = await Promise.race([work, sleep(millis)]);
// ```
import kotlinx.coroutines.withTimeoutOrNull

// What:     `class` of the two things the launch needs to know.
// Why:      a list from the file is followed by a walk, as an index listing is.
//
// In TS you'd write (pseudocode):
// ```ts
// type FirstListOfFolder = { listing: FolderWalkResult; fromFile: boolean };
// ```
/** The first list of a folder and where it came from. */
internal class FirstListOfFolder(
    /** The tracks listed first. */
    val listing: FolderWalkResult,
    /** Whether they came from the folder's file, so that the walk still has to follow. */
    val fromFile: Boolean,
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
    if (pairs is PackedFileList) {
        return LibraryRows(pairs.tracks)
    }
    /** Columns being filled. */
    val rows = PackedTracksBuilder()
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
 * `suspend fun` is an async function. It answers the file's list when that holds a track and arrives before the walk
 * has shown anything, and the walk's result in every other case. The walk's first tracks are held back until the file
 * answered, for [fileWaitMillis] at most.
 * Why:
 * a folder that holds a file is listed whole at once, although the walk reads its first folder before a large file is
 * read. A folder whose file hangs is walked and shown as it comes once the wait is over.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function firstListOfFolder(scope, fileList, walk, onBatch, fileWaitMillis): Promise<FirstListOfFolder>;
 * ```
 */
internal suspend fun firstListOfFolder(
    walkScope: CoroutineScope,
    fileList: Deferred<List<Pair<String, String>>>,
    walk: suspend (suspend (List<Track>) -> Unit) -> FolderWalkResult,
    // The limit every per-file call of the app has: a file that takes longer is gone past.
    fileWaitMillis: Long = FILE_ANSWER_LIMIT_MS,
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
    /** Guards the two flags below. */
    val gate = Mutex()
    /** Whether the walk has shown tracks. */
    var walkShowed = false
    /** Whether the file's list is shown in its place. */
    var fileShown = false
    /** The walk, outside the launch's own tasks. */
    val walking: Deferred<FolderWalkResult> = walkScope.async {
        walk { batch ->
            // What:     `join` waits until the promise is resolved; `withTimeoutOrNull` gives up after the time.
            // Why:      tracks shown now would take the place of the file's whole list.
            // Gotcha:   giving up cancels only this waiting, never the file's read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // await Promise.race([fileList, sleep(fileWaitMillis)]);
            // ```
            withTimeoutOrNull(fileWaitMillis) { fileList.join() }
            gate.withLock {
                // `getCompleted` reads a resolved promise's value without waiting.
                /** Whether the file has answered with tracks, which then stand in the walk's place. */
                val listWaits: Boolean = fileList.isCompleted && fileList.getCompleted().isNotEmpty()
                if (!fileShown && (walkShowed || !listWaits)) {
                    walkShowed = true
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
        // What:     `withContext(Dispatchers.Default)` runs the block on a thread for computing and comes back.
        // Why:      sorting and packing a large list would hold the screen up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const listed = await inWorker(() => packed(answered));
        // ```
        /** The file's list in the columns the app holds its library in. */
        val listed: List<Track>? = answered?.let { pairs ->
            withContext(Dispatchers.Default) { rowsOfFileList(pairs, factsOfFile(), unit) }
        }
        if (!listed.isNullOrEmpty()) {
            /** Whether the file's list is the first one. */
            val stands: Boolean = gate.withLock {
                if (!walkShowed) {
                    fileShown = true
                    onBatch(listed)
                }
                fileShown
            }
            if (stands) {
                return FirstListOfFolder(FolderWalkResult(tracks = listed, files = emptyList(), complete = true), true)
            }
        }
        return FirstListOfFolder(walking.await(), false)
    } finally {
        // Ends the walk that is no longer wanted; without effect on a finished one.
        walking.cancel()
    }
}

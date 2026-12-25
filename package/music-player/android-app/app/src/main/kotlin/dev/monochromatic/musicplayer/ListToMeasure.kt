// The one list a sweep measures: the app's own rows when it holds them, else the listing the caller read. Both
// sweeps pick their list through this, so neither keeps a second list beside the one the app already holds.

// What:     `package dev.monochromatic.musicplayer` puts these declarations in the app's one namespace.
// Why:      the service, the background run and the folder's owner share these internal names.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

// What:     `Context` is Android's handle to the running app.
// Why:      the held list is asked of the process's folder owner through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android/content";
// ```
import android.content.Context

// What:     `Handler` and `Looper` reach the main thread's message queue.
// Why:      the finished-walk gate is touched on the main thread alone and is asked from the sweep's thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Handler, Looper } from "android/os";
// ```
import android.os.Handler
import android.os.Looper

// What:     `MediaStoreMark` is the media index version and generation pair.
// Why:      a held list is whole only when a complete look confirmed it at this mark.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { MediaStoreMark } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.MediaStoreMark

// What:     `SweepLook` is the stored folder and mark of the last complete look.
// Why:      comparing it with the folder's mark confirms or refuses the held list.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { SweepLook } from "./core/SweepLook";
// ```
import dev.monochromatic.musicplayer.core.SweepLook

// What:     `lookIsCurrent` compares a stored look's folder and mark with the one read now.
// Why:      a held list is whole only when that comparison is true.
//
// In TS you'd write (pseudocode):
// ```ts
// import { lookIsCurrent } from "./core/SweepLook";
// ```
import dev.monochromatic.musicplayer.core.lookIsCurrent

// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      the service walks only when the app holds no list, and keeps the walk's completeness then.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `FolderWalkGate` remembers the app's own finished folder walk and the rows it left.
// Why:      a held list is also whole when that walk is at the mark read now and brought those rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkGate } from "./core/FolderWalkGate";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkGate

// What:     `SweepList` pairs the songs a sweep measures with whether they are a whole look.
// Why:      a held list is whole only when a complete look confirmed it at the folder's mark.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepList = { readonly tracks: readonly Track[]; readonly complete: boolean };
// ```
/** The songs one sweep measures, with whether they are a whole look. */
internal class SweepList(
    // What:     `List<Track>` is a read-only list whose entries are made only when read.
    // Why:      the app's packed list is read through a view that keeps no row objects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly tracks: readonly Track[];
    // ```
    /** Songs to measure, in path order. */
    val tracks: List<Track>,
    // What:     `Boolean` is true or false; here true only for a whole look.
    // Why:      registers views and records the folder's mark only on a whole look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly complete: boolean;
    // ```
    /** Whether the list is a whole look of the source. */
    val complete: Boolean,
)

/**
 * The rows the app holds for its library, or null when it holds no list.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const heldSweepList = (context: Context) => ownerOf(context).known.listHeld();
 * ```
 */
internal fun heldSweepList(context: Context): PackedTracks? =
    MusicFolderProcessOwner.of(context).known.listHeld()

/**
 * The list to measure: the app's held rows when [fresh] names the same signed files, and [fresh] otherwise. Without
 * a [fresh] listing there is nothing to measure, whatever the app holds: the folder left or its grant did.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function listToMeasure(held: PackedTracks | undefined, fresh: readonly Track[] | undefined) {
 *   if (fresh === undefined) return undefined;
 *   if (held === undefined) return fresh;
 *   const listing = fresh.packedRows();
 *   if (listing === undefined || listing === held) return fresh;
 *   return held.holdsTheSameSignedFiles(listing) ? new LibraryRows(held) : fresh;
 * }
 * ```
 *
 * @param held rows the app holds, or null when it holds none
 * @param fresh a listing just read, or null when the caller read none
 * @return the list to measure, or null when the fresh listing was null
 */
internal fun listToMeasure(held: PackedTracks?, fresh: List<Track>?): List<Track>? {
    if (fresh == null) {
        return null
    }
    if (held == null) {
        return fresh
    }
    // What:     `fresh.packedRows()` reads the columns behind the listing, or null for plain records.
    // Why:      comparing signatures walks the columns directly and builds no row for a song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const listing = fresh.packedRows();
    // ```
    /** Columns behind the fresh listing, or null when it has none. */
    val listing: PackedTracks = fresh.packedRows() ?: return fresh
    if (listing === held) {
        return fresh
    }
    // What:     `holdsTheSameSignedFiles` compares addresses, paths, sizes and times row by row.
    // Why:      only an identical listing may hand back the app's rows instead of the fresh one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return held.holdsTheSameSignedFiles(listing) ? new LibraryRows(held) : fresh;
    // ```
    return if (held.holdsTheSameSignedFiles(listing)) LibraryRows(held) else fresh
}

/**
 * Answers whether [held] is a whole look confirmed by [lastLook] at [chosenKey] and [chosenMark].
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const heldListIsWhole = (held, chosenKey, chosenMark, lastLook, finishedRows) =>
 *   held !== undefined && chosenKey !== undefined && chosenMark !== undefined
 *     && (lookIsCurrent(lastLook, chosenKey, chosenMark)
 *       || finishedRows(chosenKey, chosenMark) === held);
 * ```
 *
 * The identity check `finishedRows(chosenKey, chosenMark) === held` is what stops a pass from finding the new mark
 * beside the old rows: the app records its finished walk before the asynchronous adoption of the walk's rows ends.
 *
 * @param held rows the app holds, or null when it holds none
 * @param chosenKey chosen folder tree URI text, or null without one
 * @param chosenMark media index mark read before the list, or null
 * @param lastLook stored look of the last complete look, or null
 * @param finishedRows rows the app's own finished walk at that mark left; asked on the main thread
 * @return whether the held rows are confirmed whole at the mark read now
 */
internal fun heldListIsWhole(
    held: PackedTracks?,
    chosenKey: String?,
    chosenMark: MediaStoreMark?,
    lastLook: SweepLook?,
    finishedRows: (String, MediaStoreMark) -> Any? = ::finishedWalkRowsOnMain,
): Boolean = held != null && chosenKey != null && chosenMark != null &&
    (lookIsCurrent(lastLook, chosenKey, chosenMark) || finishedRows(chosenKey, chosenMark) === held)

/**
 * Answers the rows the app's own finished walk at [mark] left, asking on the main thread when called elsewhere.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * const finishedWalkRowsOnMain = (folderKey, mark) =>
 *   onMain ? FolderWalkGate.finishedRows(folderKey, mark)
 *     : runAndWait(post, () => answer = FolderWalkGate.finishedRows(folderKey, mark));
 * ```
 *
 * @param folderKey text of the granted folder tree URI
 * @param mark media index version and generation read now
 */
internal fun finishedWalkRowsOnMain(folderKey: String, mark: MediaStoreMark): Any? {
    if (Looper.myLooper() == Looper.getMainLooper()) {
        return FolderWalkGate.finishedRows(folderKey, mark)
    }
    /** Answer the main thread fills in before the wait ends. */
    var answer: Any? = null
    runAndWait(
        post = { work -> Handler(Looper.getMainLooper()).post(work) },
        work = { answer = FolderWalkGate.finishedRows(folderKey, mark) },
    )
    return answer
}

/**
 * The list a sweep measures: the app's held rows when it holds them, else the walk [walk] answers.
 *
 * The held rows are whole only when [wholeLookConfirmed] says a whole look confirmed them at the mark
 * read now; otherwise the pass measures them without recording the folder's mark or registering views.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function theListToMeasure(held, wholeLookConfirmed, walk) {
 *   if (held !== undefined) return { tracks: new LibraryRows(held), complete: wholeLookConfirmed };
 *   const loaded = await walk();
 *   return { tracks: loaded.tracks, complete: loaded.complete };
 * }
 * ```
 *
 * @param held rows the app holds, or null when it holds none
 * @param wholeLookConfirmed whether a whole look confirmed the held rows at the mark read now
 * @param walk reads the library when the app holds no list
 */
internal suspend fun theListToMeasure(
    held: PackedTracks?,
    wholeLookConfirmed: Boolean,
    walk: suspend () -> FolderWalkResult,
): SweepList {
    if (held != null) {
        // What:     `LibraryRows(held)` gives a view of the app's rows as <Track>.
        // Why:      the service reads the list through Track without copying its rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { tracks: new LibraryRows(held), complete: wholeLookConfirmed };
        // ```
        /** View of the app's held rows as the tracks a sweep reads. */
        val tracks: List<Track> = LibraryRows(held)
        return SweepList(tracks = tracks, complete = wholeLookConfirmed)
    }
    /** What the walk of the library answered. */
    val loaded: FolderWalkResult = walk()
    return SweepList(tracks = loaded.tracks, complete = loaded.complete)
}

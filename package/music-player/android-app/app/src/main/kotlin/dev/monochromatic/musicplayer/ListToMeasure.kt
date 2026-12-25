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

// What:     `FolderWalkResult` is what one walk of the chosen folder found, with whether it was whole.
// Why:      the service walks only when the app holds no list, and keeps the walk's completeness then.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { FolderWalkResult } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult

// What:     `SweepList` pairs the songs a sweep measures with whether the source listed every folder.
// Why:      a held list answers nothing about completeness, while a walk does.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepList = { readonly tracks: readonly Track[]; readonly complete: boolean };
// ```
/** The songs one sweep measures, with whether the source that gave them listed every folder. */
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
    // What:     `Boolean` is true or false; here true only when a walk listed every folder.
    // Why:      registers views and records the folder's mark only on a whole look.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly complete: boolean;
    // ```
    /** Whether every folder of the source was listed. */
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
 * The list to measure: the app's held rows when [fresh] names the same signed files, or when there is no [fresh]
 * listing at all, and [fresh] otherwise.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * function listToMeasure(held: PackedTracks | undefined, fresh: readonly Track[] | undefined) {
 *   if (held === undefined) return fresh;
 *   if (fresh === undefined) return new LibraryRows(held);
 *   const listing = fresh.packedRows();
 *   if (listing === undefined || listing === held) return fresh;
 *   return held.holdsTheSameSignedFiles(listing) ? new LibraryRows(held) : fresh;
 * }
 * ```
 *
 * @param held rows the app holds, or null when it holds none
 * @param fresh a listing just read, or null when the caller read none
 * @return the list to measure, or null when neither source gave one
 */
internal fun listToMeasure(held: PackedTracks?, fresh: List<Track>?): List<Track>? {
    if (held == null) {
        return fresh
    }
    if (fresh == null) {
        return LibraryRows(held)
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
 * The list a sweep measures: the app's held rows when it holds them, else the walk [walk] answers.
 *
 * In TS you'd write (pseudocode):
 * ```ts
 * async function theListToMeasure(held, walk) {
 *   if (held !== undefined) return { tracks: new LibraryRows(held), complete: true };
 *   const loaded = await walk();
 *   return { tracks: loaded.tracks, complete: loaded.complete };
 * }
 * ```
 *
 * @param held rows the app holds, or null when it holds none
 * @param walk reads the library when the app holds no list
 */
internal suspend fun theListToMeasure(
    held: PackedTracks?,
    walk: suspend () -> FolderWalkResult,
): SweepList {
    if (held != null) {
        // What:     `listToMeasure(held, null)` gives a view of the app's rows <Track>.
        // Why:      the service reads the list through Track without copying its rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { tracks: new LibraryRows(held), complete: true };
        // ```
        /** View of the app's held rows as the tracks a sweep reads. */
        val tracks: List<Track> = LibraryRows(held)
        return SweepList(tracks = tracks, complete = true)
    }
    /** What the walk of the library answered. */
    val loaded: FolderWalkResult = walk()
    return SweepList(tracks = loaded.tracks, complete = loaded.complete)
}

// The result of walking the chosen folder: the playable tracks, one entry per audio file with the path below the
// opened folder, size and provider time for the music-folder cache, and whether every folder below the opened one was
// listed. Only a whole walk may drop tracks or mark files gone; an incomplete walk keeps the tracks of unlisted
// folders and adds what it found.

// What:     `package dev.monochromatic.musicplayer.core` places this value beside the other pure walk rules.
// Why:      the result holds no Android types, so the host JVM tests its merging without a provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.Track` brings the one track value every library listing uses.
// Why:      the result carries the same tracks the library screen and controller hold.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "../Track";
// ```
import dev.monochromatic.musicplayer.PackedBacked
import dev.monochromatic.musicplayer.walkedAndKept
import dev.monochromatic.musicplayer.Track

// What:     `data class WalkedFile` is one audio file the walk found: its path below the opened folder, its byte size
//           and the modification time in milliseconds exactly as the provider gave them. The siblings a reader might
//           expect are a full `Track` (which also carries the playable URI) and a `FolderLockFile` (which names only
//           the bare file inside its folder and uses nanoseconds).
// Why:      the music-folder cache writes one facts record per file from its path below the root, size and time, so
//           the walk hands those values on without asking the provider again.
//
// In TS you'd write (pseudocode):
// ```ts
// type WalkedFile = { readonly pathBelowFolder: string; readonly sizeBytes: number; readonly modifiedMs: number };
// ```
/** One audio file a folder walk found, with its path below the opened folder and the provider's size and time. */
data class WalkedFile(
    // What:     `pathBelowFolder: String` is the file's tree-relative path, such as `Album/Song.flac`. Its sibling is
    //           the bare file name, which would lose the folder.
    // Why:      the music-folder cache keys each record by the path below the opened folder, and the display uses the
    //           same text.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly pathBelowFolder: string;
    // ```
    /** File path below the opened folder, joined with `/`. */
    val pathBelowFolder: String,
    // What:     `sizeBytes: Long` is the file's byte size as the provider reported it, or 0 when it reported none.
    //           Its siblings are `Int` and `Double`, which cannot hold every file size or match the cursor's `Long`.
    // Why:      the file is recognized later by its size and time together with its path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly sizeBytes: number;
    // ```
    /** Byte size the provider reported, or 0 when it reported none. */
    val sizeBytes: Long,
    // What:     `modifiedMs: Long` is the provider's modification time in milliseconds, not cut to whole seconds.
    //           Its siblings are seconds (`FolderIndexSource` reports whole seconds) and nanoseconds (`CacheMeta`).
    // Why:      the music-folder facts keep the provider's own time; both sources cut it to whole seconds only for the
    //           track signature and cache key.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly modifiedMs: number;
    // ```
    /** Modification time in milliseconds exactly as the provider gave it, or 0 when it gave none. */
    val modifiedMs: Long,
)

// What:     `data class FolderWalkResult` is what one walk of the chosen folder found: its tracks, one `WalkedFile`
//           per audio file, and whether every folder below the opened one was listed. Its siblings are a bare
//           `List<Track>` (which cannot tell a failed walk from an empty folder) and a nullable list (which loses the
//           files that were still found).
// Why:      callers must tell a complete walk from one that left folders out, so only a complete walk removes tracks,
//           records a complete look or tells the cache that files are gone.
//
// In TS you'd write (pseudocode):
// ```ts
// type FolderWalkResult = {
//   readonly tracks: readonly Track[];
//   readonly files: readonly WalkedFile[];
//   readonly complete: boolean;
// };
// ```
/** What one walk of the chosen folder found and whether every folder below it was listed. */
data class FolderWalkResult(
    // What:     `tracks: List<Track>` holds the playable rows the walk found, sorted by display path by the walk.
    //           Its siblings are `MutableList<Track>` and `Array<Track>`; the result is read-only.
    // Why:      the library screen and controller consume these rows directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly tracks: readonly Track[];
    // ```
    /** Playable tracks the walk found, ordered by display path. */
    val tracks: List<Track>,
    // What:     `files: List<WalkedFile>` holds one value per audio file the walk found, including its provider time.
    //           Its siblings are a map keyed by path and parallel arrays; a list keeps the walk's own order simple.
    // Why:      the music-folder cache writes these entries into the folder without another provider query.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly files: readonly WalkedFile[];
    // ```
    /** One value per audio file the walk found, with the path below the opened folder, size and provider time. */
    val files: List<WalkedFile>,
    // What:     `complete: Boolean` is true only when every folder below the opened one was listed without an error.
    //           Its siblings are nullable `Boolean?` and an error list; a plain flag answers the one question callers
    //           ask.
    // Why:      only a complete walk may treat an absent track as gone, record a finished look or drop a saved wait.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // readonly complete: boolean;
    // ```
    /** True only when every folder below the opened one was listed without an error. */
    val complete: Boolean,
    /**
     * Set when the walk compared the folder with the list it had already: [tracks] is then that list with the
     * differences in it, the songs of unlisted folders among them.
     */
    val difference: ListedDifference? = null,
) {
    // What:     `fun tracksKeepingMissing(previous): List<Track>` answers the tracks to show after this walk: a
    //           complete walk's own tracks, or an incomplete walk's tracks joined with every previous track it did
    //           not list, sorted by display path. Its sibling is `tracks` alone, which would drop unlisted folders.
    // Why:      an incomplete walk keeps the tracks of folders it could not list, adds its new ones and leaves the
    //           playing and selected track in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tracksKeepingMissing(previous: readonly Track[]): readonly Track[] {
    //   return tracksAfterWalk(tracks, previous, complete);
    // }
    // ```
    /**
     * Returns the tracks to show after this walk, keeping the previous tracks of folders an incomplete walk could not
     * list.
     *
     * @param previous tracks the library showed before this walk
     */
    fun tracksKeepingMissing(previous: List<Track>): List<Track> {
        /** What the walk compared with, when it did. */
        val compared: ListedDifference? = difference
        if (compared != null && sameRows(previous, compared.comparedWith)) {
            return tracks
        }
        // The list was replaced while the folder was walked: what the walk itself found is joined with the new one.
        // What:     `tracksAfterWalk(tracks, previous, complete)` applies the shared complete-or-merge rule.
        // Why:      callers that hold a plain list and flag share this one rule with holders of the result.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return tracksAfterWalk(tracks, previous, complete);
        // ```
        return tracksAfterWalk(walked = compared?.found ?: tracks, previous = previous, complete = complete)
    }
}

/**
 * The list [join] makes of a walk's answer and the list the player holds, made once more after [meanwhile], which
 * waits on another thread. A song deleted during that wait has left the player's list, and the list made before it
 * would bring it back.
 *
 * A join of a walk that was not whole makes a plain list on the main thread, so it is made again only when another
 * library was installed during the wait.
 *
 * @param installed the player's library as an object of its own, another one after each install
 * @param join builds the list from the player's list as it is when called
 * @param meanwhile what waits, given the list as it was before the wait
 */
suspend fun joinedAround(
    installed: () -> Any,
    join: () -> List<Track>,
    meanwhile: suspend (List<Track>) -> Unit,
): List<Track> {
    /** The library the first join reads. */
    val before: Any = installed()
    /** The list as it is before the wait. */
    val first: List<Track> = join()
    meanwhile(first)
    return if (installed() === before) first else join()
}

/** How a walk's answer differs from the list the folder had when the walk began. */
class ListedDifference(
    /** That list. */
    val comparedWith: List<Track>,
    /** The songs the walk itself found, in path order. */
    val found: List<Track>,
    /** The songs that were not in that list. */
    val added: List<Track>,
    /** The addresses that left it. */
    val gone: Set<String>,
)

/** Whether two lists read the very same packed list. */
private fun sameRows(left: List<Track>, right: List<Track>): Boolean {
    /** The packed list under [left], if it has one. */
    val rows = (left as? PackedBacked)?.packed
    return rows != null && rows === (right as? PackedBacked)?.packed
}

// What:     `fun tracksAfterWalk(walked, previous, complete)` returns the tracks a screen or controller shows after
//           a walk: the walked list when the walk was whole, otherwise the walked rows plus the previous rows whose URI
//           the walk did not list, sorted by display path. Its sibling is filtering `previous` to deleted-looking rows,
//           which cannot tell an unlisted folder from a removed file.
// Why:      the scanner carries tracks and the completeness flag as separate values, and the background walk uses the
//           same rule, so both keep unlisted folders.
//
// In TS you'd write (pseudocode):
// ```ts
// function tracksAfterWalk(walked: readonly Track[], previous: readonly Track[], complete: boolean): readonly Track[] {
//   if (complete) return walked;
//   const seen = new Set(walked.map((track) => track.uri));
//   const kept = previous.filter((track) => !seen.has(track.uri));
//   return [...walked, ...kept].sort((a, b) => compareByCodePoint(a.displayPath, b.displayPath));
// }
// ```
/**
 * Returns [walked] for a whole walk, or [walked] plus the rows of [previous] whose URI [walked] lacks, ordered by
 * display path, for an incomplete one.
 *
 * @param walked tracks the walk found
 * @param previous tracks the library showed before the walk
 * @param complete whether the walk listed every folder
 */
fun tracksAfterWalk(walked: List<Track>, previous: List<Track>, complete: Boolean): List<Track> {
    if (complete) {
        return walked
    }
    // Rows of a list carry sizes and times, which records would lose.
    if (walked is PackedBacked || previous is PackedBacked) {
        return walkedAndKept(walked = walked, previous = previous)
    }
    // What:     `val walkedUris: MutableSet<String> = walked.mapTo(HashSet()) { track -> track.uri }` builds the set
    //           of URIs the walk listed in one pass. Its siblings are scanning `walked` per track (quadratic) or
    //           sorting both lists by URI first.
    // Why:      finding which previous tracks the walk did not list costs one lookup per track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const walkedUris = new Set(walked.map((track) => track.uri));
    // ```
    /** URIs the walk listed. */
    val walkedUris: MutableSet<String> = walked.mapTo(HashSet()) { track -> track.uri }
    // What:     `val kept: List<Track> = previous.filter { track -> track.uri !in walkedUris }` keeps every previous
    //           track the walk did not list, including the playing and selected track.
    // Why:      a folder the walk could not list keeps its tracks on screen, and a track the walk did list uses the
    //           walk's newer row instead of an old duplicate.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const kept = previous.filter((track) => !walkedUris.has(track.uri));
    // ```
    /** Previous tracks the walk did not list. */
    val kept: List<Track> = previous.filter { track -> track.uri !in walkedUris }
    if (kept.isEmpty()) {
        return walked
    }
    // What:     `(walked + kept).sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }`
    //           joins the two lists and returns a new list in code-point display-path order. Its sibling is leaving
    //           the old tracks after the walked ones, which would break the library's path order.
    // Why:      both sources and the library order rows by display path, so no row moves out of place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return [...walked, ...kept].sort((left, right) => compareByCodePoint(left.displayPath, right.displayPath));
    // ```
    return (walked + kept).sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }
}

// The difference between one media index listing of a chosen folder and the last finished folder walk of that folder,
// remembered for the life of the process and laid over every later index listing: a track only the walk found stays
// in, and a track only the index listed stays out, until a newer walk says otherwise.

// What:     `package dev.monochromatic.musicplayer.core` places this pure rule beside the folder path rules.
// Why:      the rule holds no Android types, so host JVM tests reach it without a content provider.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.Track` brings the one track value both listings hold.
// Why:      the difference stores walk-only tracks and matches all tracks by their URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "../Track";
// ```
import dev.monochromatic.musicplayer.Track
// What:     `LibraryRows` is part of the app's packed track list.
// Why:      A merged listing stays packed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LibraryRows } from '../PackedTracks';
// ```
import dev.monochromatic.musicplayer.LibraryRows

// What:     `PackedTracks` is part of the app's packed track list.
// Why:      A merged listing stays packed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PackedTracks } from '../PackedTracks';
// ```
import dev.monochromatic.musicplayer.PackedTracks

// What:     `PackedTracksBuilder` is part of the app's packed track list.
// Why:      A merged listing stays packed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PackedTracksBuilder } from '../PackedTracks';
// ```
import dev.monochromatic.musicplayer.PackedTracksBuilder

// What:     `packedRows` is part of the app's packed track list.
// Why:      A merged listing stays packed.
//
// In TS you'd write (pseudocode):
// ```ts
// import { packedRows } from '../PackedTracks';
// ```
import dev.monochromatic.musicplayer.packedRows
// What:     `import kotlinx.coroutines.Dispatchers` names the thread pools a coroutine can run on; `Default` is the
//           one for computing.
// Why:      both listings' rows are read there and not on the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent: picture a worker pool named "Default"
// ```
import kotlinx.coroutines.Dispatchers
// What:     `import kotlinx.coroutines.withContext` brings in the call that runs a block on such a pool and waits
//           for its value without blocking the calling thread.
// Why:      [FolderIndexWalkOverlay] is called from the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// const value = await runOnWorker(() => work());
// ```
import kotlinx.coroutines.withContext

// What:     `class FolderIndexDifference` holds the tracks only the last finished walk listed and the URIs only the
//           media index listed at that same moment.
// Why:      the two sets are what every later index listing needs to reproduce the walked library exactly.
//
// In TS you'd write (pseudocode):
// ```ts
// class FolderIndexDifference {
//   constructor(readonly walkOnlyTracks: Track[], readonly indexOnlyUris: Set<string>) {}
// }
// ```
/** One finished walk's difference from the media index listing it was compared with. */
class FolderIndexDifference(
    /** Tracks the last finished walk listed and the index listing at that moment lacked. */
    val walkOnlyTracks: List<Track>,
    /** URIs the index listing at the last finished walk had and that walk lacked. */
    val indexOnlyUris: Set<String>,
) {
    // What:     `fun applyTo(indexed)` lays this difference over one later index listing and returns the sorted
    //           track list the library should hold.
    // Why:      a return to the front with an unchanged library then lists the same tracks the walk left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applyTo(indexed: Track[]): Track[] {
    //   if (this.walkOnlyTracks.length === 0 && this.indexOnlyUris.size === 0) return indexed;
    //   const kept = indexed.filter((track) => !this.indexOnlyUris.has(track.uri));
    //   const added = this.walkOnlyTracks.filter((track) => !listedByIndex(track));
    //   return [...kept, ...added].sort((a, b) => compareByCodePoint(a.displayPath, b.displayPath));
    // }
    // ```
    /**
     * Overlays this difference on [indexed] and returns the tracks sorted by display path.
     *
     * @param indexed tracks one media index listing returned
     */
    fun applyTo(indexed: List<Track>): List<Track> {
        if (walkOnlyTracks.isEmpty() && indexOnlyUris.isEmpty()) {
            return indexed
        }
        // A packed listing stays packed: made into track objects, a large one holds several for every song.
        indexed.packedRows()?.let { rows -> return mergedRows(rows) }

        // What:     `if (walkOnlyTracks.isEmpty() && indexOnlyUris.isEmpty()) return indexed` hands back the same
        //           list object when there is no remembered difference to lay over.
        // Why:      an untouched folder keeps the listing exactly as the index answered it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.walkOnlyTracks.length === 0 && this.indexOnlyUris.size === 0) return indexed;
        // ```
        // What:     `val kept: List<Track> = indexed.filter { track -> track.uri !in indexOnlyUris }` drops every row
        //           the last walk proved absent from the folder.
        // Why:      what only the index had stays out until a newer walk lists it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = indexed.filter((track) => !this.indexOnlyUris.has(track.uri));
        // ```
        /** Index rows that survived the removal of the index-only URIs. */
        val kept: List<Track> = indexed.filter { track -> track.uri !in indexOnlyUris }
        // What:     `associateByTo(LinkedHashMap())` makes a map of the walk-only tracks by URI, in their order; each
        //           URI the listing holds is then removed from it.
        // Why:      a track the index later lists uses its own current row. The map is as large as the difference,
        //           not as the listing, so no set of a whole library's URIs is made.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const missing = new Map(this.walkOnlyTracks.map((track) => [track.uri, track]));
        // for (const track of indexed) missing.delete(track.uri);
        // ```
        /** Walk-only tracks that the later index listing still lacks. */
        val missing: MutableMap<String, Track> = walkOnlyTracks.associateByTo(LinkedHashMap()) { track -> track.uri }
        for (track in indexed) {
            missing.remove(track.uri)
        }
        // What:     `kept + added` joins the two lists into one new list, the index rows first and the added rows
        //           after them.
        // Why:      the combined rows are then sorted by the same display-path rule both sources already use.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const merged = [...kept, ...added];
        // ```
        /** All rows of the overlaid listing before sorting. */
        val merged: List<Track> = kept + missing.values
        // What:     `merged.sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }`
        //           returns a new list in code-point display-path order.
        // Why:      the index listing and the folder walk both sort this way, so no row moves when they agree.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return merged.sort((left, right) => compareByCodePoint(left.displayPath, right.displayPath));
        // ```
        return merged.sortedWith { left, right -> compareByCodePoint(left.displayPath, right.displayPath) }
    }

    // What:     `companion object` holds the factory that computes one difference from two listings.
    // Why:      the difference is an immutable value, so it is built once from an index listing and a walk result.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const between = (indexed: Track[], walked: Track[]) => new FolderIndexDifference(...);
    // ```
    /** Builds one difference from an index listing and a finished walk. */
    /** [indexed] without the rows only it listed and with the rows only the walk listed, packed anew. */
    private fun mergedRows(indexed: PackedTracks): List<Track> {
        /** Gathers the merged rows, which it sorts by path as every listing is. */
        val builder = PackedTracksBuilder()
        for (position in 0 until indexed.size) {
            /** Address of this row, made once. */
            val uri: String = indexed.uriAt(position)
            if (uri !in indexOnlyUris) {
                builder.addRow(indexed, position, uri)
            }
        }
        /** The walk's own rows with their facts, or null when the difference was told as track objects. */
        val added: PackedTracks? = walkOnlyTracks.packedRows()
        for (position in walkOnlyTracks.indices) {
            /** Address of this added track. */
            val uri: String = added?.uriAt(position) ?: walkOnlyTracks[position].uri
            if (indexed.positionOfUri(uri) >= 0) {
                continue
            }
            if (added != null) {
                builder.addRow(added, position, uri)
            } else {
                builder.add(uri, walkOnlyTracks[position].displayPath, 0L, 0L)
            }
        }
        return LibraryRows(builder.snapshot())
    }

    companion object {
        // What:     `fun between(indexed, walked): FolderIndexDifference` computes what only the index listed and what
        //           only the walk listed, compared by track URI.
        // Why:      the URI is the stable track identity both sources give the same file.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // static between(indexed: Track[], walked: Track[]): FolderIndexDifference { ... }
        // ```
        /**
         * Computes the difference between [indexed] and [walked] by track URI.
         *
         * @param indexed tracks the media index listed when the walk started
         * @param walked tracks the finished folder walk listed
         */
        fun between(indexed: List<Track>, walked: List<Track>): FolderIndexDifference {
            // Each list is asked by address through its own index, so no set of all addresses is made.
            /** Whether the index listed an address. */
            val inIndex: (String) -> Boolean = addressesOf(indexed)
            /** Whether the walk listed an address. */
            val inWalk: (String) -> Boolean = addressesOf(walked)
            /** The walk's packed rows, when it has them. */
            val walkedRows: PackedTracks? = walked.packedRows()
            /** Tracks only the finished walk listed. */
            val walkOnly: List<Track> = if (walkedRows == null) {
                walked.filter { track -> !inIndex(track.uri) }
            } else {
                /** Gathers the walk's own rows, with their sizes and times. */
                val builder = PackedTracksBuilder()
                for (position in 0 until walkedRows.size) {
                    /** Address of this row. */
                    val uri: String = walkedRows.uriAt(position)
                    if (!inIndex(uri)) {
                        builder.addRow(walkedRows, position, uri)
                    }
                }
                LibraryRows(builder.snapshot())
            }
            /** URIs only the index listing held. */
            val indexOnly = LinkedHashSet<String>()
            /** The index listing's packed rows, when it has them. */
            val indexedRows: PackedTracks? = indexed.packedRows()
            for (position in indexed.indices) {
                /** Address of this index row. */
                val uri: String = indexedRows?.uriAt(position) ?: indexed[position].uri
                if (!inWalk(uri)) {
                    indexOnly.add(uri)
                }
            }
            return FolderIndexDifference(walkOnlyTracks = walkOnly, indexOnlyUris = indexOnly)
        }
    }
}

// What:     `object FolderIndexWalkOverlay` remembers one `FolderIndexDifference` per chosen folder for the life of
//           the process and applies it to every later media index listing of that folder.
// Why:      the service outlives one load and a new launch in the same process still needs the difference the last
//           finished walk established.
//
// In TS you'd write (pseudocode):
// ```ts
// const differencesByFolder = new Map<string, FolderIndexDifference>();
// export const FolderIndexWalkOverlay = { apply, record, clear };
// ```
/** Remembers each folder's index-versus-walk difference for the process and overlays later index listings. */
object FolderIndexWalkOverlay {
    /** Remembered difference of each folder keyed by granted tree URI text; touched on the main thread alone. */
    private val differences: MutableMap<String, FolderIndexDifference> = mutableMapOf()

    // What:     `fun apply(folderKey, indexed): List<Track>` lays the remembered difference of [folderKey] over one
    //           later index listing.
    // Why:      every listing from the index passes through here, so the library the index gives matches the walked
    //           library until a newer walk says otherwise.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // apply(folderKey: string, indexed: Track[]): Track[] {
    //   const difference = differences.get(folderKey);
    //   return difference === undefined ? indexed : difference.applyTo(indexed);
    // }
    // ```
    /**
     * Returns [indexed] with [folderKey]'s remembered difference laid over it, or [indexed] unchanged when none is
     * remembered.
     *
     * @param folderKey text of the granted folder tree URI
     * @param indexed tracks one media index listing returned
     */
    suspend fun apply(folderKey: String, indexed: List<Track>): List<Track> {
        // What:     `val difference: FolderIndexDifference? = differences[folderKey]` looks up the remembered
        //           difference of this folder, or null when no walk finished for it yet.
        // Why:      a folder with no finished walk keeps the index listing exactly as the index answered it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const difference = differences.get(folderKey);
        // ```
        /** Remembered difference of the folder, or null when none was recorded. */
        val difference: FolderIndexDifference? = differences[folderKey]
        if (difference == null) {
            return indexed
        }
        // What:     `withContext(Dispatchers.Default) { ... }` runs the block on a computing thread and answers its
        //           value; the caller waits without blocking its own thread.
        // Why:      a listing from the media index makes a row's strings each time the row is read, which for a large
        //           folder is too much work for the main thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return await runOnWorker(() => difference.applyTo(indexed));
        // ```
        return withContext(Dispatchers.Default) { difference.applyTo(indexed) }
    }

    // What:     `suspend fun record(folderKey, indexed, walked)` replaces the remembered difference of [folderKey]
    //           with the difference between [indexed] and [walked].
    // Why:      a newer finished walk is the only thing that may change what stays in or out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async record(folderKey: string, indexed: Track[], walked: Track[]): Promise<void> {
    //   const difference = await runOnWorker(() => FolderIndexDifference.between(indexed, walked));
    //   const empty = difference.walkOnlyTracks.length === 0 && difference.indexOnlyUris.size === 0;
    //   if (empty) differences.delete(folderKey); else differences.set(folderKey, difference);
    // }
    // ```
    /**
     * Remembers the difference between [indexed] and the finished walk [walked] for [folderKey].
     *
     * @param folderKey text of the granted folder tree URI
     * @param indexed tracks the media index listed when the walk started
     * @param walked tracks the folder walk listed
     * @param complete whether the walk listed every folder; an incomplete walk only adds its own tracks
     */
    suspend fun record(
        folderKey: String,
        indexed: List<Track>,
        walked: List<Track>,
        complete: Boolean = true,
    ) {
        // What:     `val difference = FolderIndexDifference.between(indexed, walked)` computes the two sets of the
        //           finished walk.
        // Why:      every later listing of this folder lays exactly this computed difference over itself.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const difference = FolderIndexDifference.between(indexed, walked);
        // ```
        /** Difference between the index listing and the walk just finished. */
        val difference: FolderIndexDifference = withContext(Dispatchers.Default) {
            FolderIndexDifference.between(indexed = indexed, walked = walked)
        }
        // What:     `if (!complete) { ... return }` keeps the additions of an incomplete walk while preserving any
        //           earlier complete walk's removals, so no folder it could not list loses tracks.
        // Why:      only a whole walk may mark a file as gone; an incomplete walk still adds what it found.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!complete) {
        //   const previous = differences.get(folderKey);
        //   const walkOnly = dedupeByUri([...(previous?.walkOnlyTracks ?? []), ...difference.walkOnlyTracks]);
        //   const indexOnly = previous?.indexOnlyUris ?? new Set<string>();
        //   if (walkOnly.length === 0 && indexOnly.size === 0) differences.delete(folderKey);
        //   else differences.set(folderKey, new FolderIndexDifference(walkOnly, indexOnly));
        //   return;
        // }
        // ```
        if (!complete) {
            /** Earlier difference of this folder, or null when none was recorded. */
            val previous: FolderIndexDifference? = differences[folderKey]
            /** Walk-only tracks of the earlier difference and this walk, newest row per URI. */
            val walkOnly: List<Track> = (previous?.walkOnlyTracks.orEmpty() + difference.walkOnlyTracks)
                .associateBy { track -> track.uri }
                .values
                .toList()
            /** Removals only whole walks established, kept unchanged. */
            val indexOnly: Set<String> = previous?.indexOnlyUris.orEmpty()
            if (walkOnly.isEmpty() && indexOnly.isEmpty()) {
                differences.remove(folderKey)
                return
            }
            differences[folderKey] = FolderIndexDifference(walkOnlyTracks = walkOnly, indexOnlyUris = indexOnly)
            return
        }
        // What:     `if (walkOnlyTracks.isEmpty() && indexOnlyUris.isEmpty())` tests for an agreement so complete that
        //           no rule needs remembering.
        // Why:      dropping an empty difference keeps a matching walk from leaving a map entry behind.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (difference.walkOnlyTracks.length === 0 && difference.indexOnlyUris.size === 0) {
        //   differences.delete(folderKey); return; }
        // ```
        if (difference.walkOnlyTracks.isEmpty() && difference.indexOnlyUris.isEmpty()) {
            differences.remove(folderKey)
            return
        }
        differences[folderKey] = difference
    }

    /**
     * Records what a walk says differs. A walk that compared the folder with its list says it itself; one that did
     * not is compared with [indexed], the listing it began beside.
     */
    suspend fun record(folderKey: String, indexed: List<Track>?, walk: FolderWalkResult) {
        /** What the walk says differs from the list it compared with. */
        val difference: ListedDifference? = walk.difference
        if (difference != null) {
            recordChanges(folderKey, added = difference.added, gone = difference.gone)
        } else if (indexed != null) {
            record(folderKey = folderKey, indexed = indexed, walked = walk.tracks, complete = walk.complete)
        }
    }

    /**
     * Folds what a walk found different from the applied listing into what is remembered: [added] were not in it,
     * [gone] left it. A walk that took nothing away passes no [gone].
     */
    private fun recordChanges(folderKey: String, added: List<Track>, gone: Set<String>) {
        if (added.isEmpty() && gone.isEmpty()) {
            return
        }
        /** What was remembered before. */
        val previous: FolderIndexDifference? = differences[folderKey]
        /** Remembered songs the index lacks. */
        val walkOnlyBefore: List<Track> = previous?.walkOnlyTracks.orEmpty()
        /** Remembered addresses the walk did not find. */
        val indexOnlyBefore: Set<String> = previous?.indexOnlyUris.orEmpty()
        /** Addresses of [added]. */
        val addedUris: Set<String> = added.mapTo(HashSet()) { track -> track.uri }
        /** Addresses the index lacks, so their going is no news about the index. */
        val walkOnlyUris: Set<String> = walkOnlyBefore.mapTo(HashSet()) { track -> track.uri }
        /** The songs the index lacks now. A song the index lists and a walk had missed is not one of them. */
        val walkOnly: List<Track> =
            walkOnlyBefore.filter { track -> track.uri !in gone && track.uri !in addedUris } +
                added.filter { track -> track.uri !in indexOnlyBefore }
        /** The addresses the index lists and the folder does not hold. */
        val indexOnly = LinkedHashSet<String>()
        indexOnlyBefore.filterTo(indexOnly) { uri -> uri !in addedUris }
        gone.filterTo(indexOnly) { uri -> uri !in walkOnlyUris }
        if (walkOnly.isEmpty() && indexOnly.isEmpty()) {
            differences.remove(folderKey)
            return
        }
        differences[folderKey] = FolderIndexDifference(walkOnlyTracks = walkOnly, indexOnlyUris = indexOnly)
    }

    /** Forgets every remembered difference; the tests call this between cases. */
    fun clear() {
        differences.clear()
    }
}

/** Whether an address is one of [tracks], answered by the packed rows' own index when there is one. */
private fun addressesOf(tracks: List<Track>): (String) -> Boolean {
    /** The packed rows, or null for a list of track objects. */
    val rows: PackedTracks? = tracks.packedRows()
    if (rows != null) {
        return { uri -> rows.positionOfUri(uri) >= 0 }
    }
    /** Every address of a list that has no index. */
    val addresses: Set<String> = tracks.mapTo(HashSet()) { track -> track.uri }
    return { uri -> uri in addresses }
}

/** Adds the row of [rows] at [position], whose address is [uri], with all the listing said of it. */
private fun PackedTracksBuilder.addRow(rows: PackedTracks, position: Int, uri: String) {
    add(
        uri = uri,
        displayPath = rows.pathAt(position),
        sizeBytes = rows.sizeBytesAt(position),
        modifiedMs = rows.modifiedMsAt(position),
        name = rows.nameAt(position),
        unit = rows.unitAt(position),
    )
}

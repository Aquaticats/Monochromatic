// Handing the peak cache the views of a library, a run of songs at a time.
//
// A view is every file of one storage unit, which can be the whole library. Put into arrays in one go it was several
// objects for every song, so the files go across in runs and are gathered on the native side.

// What:     `package ...` is this folder's namespace.
// Why:      `TruePeakGain` is the caller.
//
// In TS you'd write (pseudocode):
// ```ts
// // the file's folder is its namespace
// ```
package dev.monochromatic.musicplayer

// What:     `pageIdentityForDisplayPath` names the page a path stands on.
// Why:      The native side is told each file's page.
//
// In TS you'd write (pseudocode):
// ```ts
// import { pageIdentityForDisplayPath } from './core/StartableTracks';
// ```
import dev.monochromatic.musicplayer.core.pageIdentityForDisplayPath

// What:     `displayRootOf` answers which leading folders an address's paths are shown without.
// Why:      The page of a file follows from its shown path.
//
// In TS you'd write (pseudocode):
// ```ts
// import { displayRootOf } from './core/DisplayRoot';
// ```
import dev.monochromatic.musicplayer.core.displayRootOf

// What:     `relativeDisplayPathsWhenAsked` is the shown path of each path, made when read.
// Why:      A list of all shown paths is an object for every song.
//
// In TS you'd write (pseudocode):
// ```ts
// import { relativeDisplayPathsWhenAsked } from './core/RelPath';
// ```
import dev.monochromatic.musicplayer.core.relativeDisplayPathsWhenAsked

/** Songs one call carries across: at 512 the arrays of a run are some tens of kilobytes. */
internal const val VIEW_ROWS_BATCH: Int = 512

/** What one run says of its songs, one entry of each array per song. */
internal class ViewRun(
    val folders: Array<String>,
    val names: Array<String>,
    val sizes: LongArray,
    val mtimes: LongArray,
    val uris: Array<String>,
    val pages: Array<String>,
)

// What:     `interface` names the calls a gathered view answers, so tests can stand in for the native library.
// Why:      The native library is not loaded in the host tests.
//
// In TS you'd write (pseudocode):
// ```ts
// interface ViewRows { add(run: ViewRun): boolean; register(unit: string): boolean; close(): void }
// ```
/** One view being gathered. */
internal interface ViewRows {
    /** Adds a run of files; false when it was not taken. */
    fun add(run: ViewRun): Boolean

    /** Registers what was gathered as the view of [unit]; true when that opened the library secret. */
    fun register(unit: String): Boolean

    /** Lets go what was gathered and not registered; nothing after [register]. */
    fun close()
}

/** The storage units of [tracks], each once, in the order they are first met; songs of no unit are left out. */
internal fun unitsOf(tracks: List<Track>): Set<String> {
    /** The packed rows, which name the unit without making anything. */
    val rows: PackedTracks? = tracks.packedRows()
    /** What the cache is told of a song, for a list without rows. */
    val metaAt: (Int) -> TrackFingerprint.CacheMeta? = cacheMetasOf(tracks)
    /** The units met. */
    val units = LinkedHashSet<String>()
    for (index in tracks.indices) {
        /** This song's unit, or null. */
        val unit: String? = if (rows != null) rows.unitAt(index) else metaAt(index)?.unit
        if (!unit.isNullOrEmpty()) {
            units.add(unit)
        }
    }
    return units
}

// What:     `open: () -> ViewRows` is a function that makes a new, empty view.
// Why:      One view per unit.
//
// In TS you'd write (pseudocode):
// ```ts
// function sendViews(tracks: Track[], open: () => ViewRows): boolean
// ```
/**
 * Gathers one view for each unit of [tracks], a run of at most [VIEW_ROWS_BATCH] songs at a time, and registers it.
 *
 * @return whether any registration opened the library secret
 */
internal fun sendViews(tracks: List<Track>, open: () -> ViewRows): Boolean {
    /** The packed rows, when the list has them. */
    val rows: PackedTracks? = tracks.packedRows()
    /** Every path as scanned, made when read from the rows. */
    val paths: List<String> = if (rows != null) PackedPaths(rows) else tracks.map { track -> track.displayPath }
    /** Segments of the library root that the scan paths are relative to, from the first track source. */
    val root: List<String>? = tracks.firstOrNull()?.let { track -> displayRootOf(track.uri) }
    /** Relative display path of each scanned track, the same paths `buildLibrary` paginates. */
    val shown: List<String> = relativeDisplayPathsWhenAsked(paths, root)
    /** What the peak cache is told about the song at each index, read from the rows. */
    val metaAt: (Int) -> TrackFingerprint.CacheMeta? = cacheMetasOf(tracks)
    /** Whether any registered view opened the library secret. */
    var anyUnlocked = false
    for (unit in unitsOf(tracks)) {
        /** The view of this unit. */
        val view: ViewRows = open()
        try {
            /** Places of the songs of the run being filled. */
            val places = IntArray(VIEW_ROWS_BATCH)
            /** What is told of those songs. */
            val metas = arrayOfNulls<TrackFingerprint.CacheMeta>(VIEW_ROWS_BATCH)
            /** Songs in the run. */
            var filled = 0
            /** Whether every run was taken. */
            var taken = true
            for (index in tracks.indices) {
                // The rows name the unit cheaply, so songs of other units are passed over before anything is made.
                /** What the cache is told of this song, or null for a song of another unit. */
                val meta: TrackFingerprint.CacheMeta? =
                    if (rows != null && rows.unitAt(index) != unit) null else metaAt(index)?.takeIf { it.unit == unit }
                if (meta != null) {
                    places[filled] = index
                    metas[filled] = meta
                    filled += 1
                }
                if (filled == VIEW_ROWS_BATCH) {
                    taken = view.add(runOf(tracks, rows, shown, places, metas, filled)) && taken
                    filled = 0
                }
            }
            if (filled > 0) {
                taken = view.add(runOf(tracks, rows, shown, places, metas, filled)) && taken
            }
            // A view with a run missing would take those files for gone.
            if (taken && view.register(unit)) {
                anyUnlocked = true
            }
        } finally {
            view.close()
        }
    }
    return anyUnlocked
}

/** The arrays of the first [filled] songs of a run. */
private fun runOf(
    tracks: List<Track>,
    rows: PackedTracks?,
    shown: List<String>,
    places: IntArray,
    metas: Array<TrackFingerprint.CacheMeta?>,
    filled: Int,
): ViewRun = ViewRun(
    folders = Array(filled) { at -> metas[at]!!.folder },
    names = Array(filled) { at -> metas[at]!!.name },
    sizes = LongArray(filled) { at -> metas[at]!!.size },
    mtimes = LongArray(filled) { at -> metas[at]!!.mtimeNs },
    uris = Array(filled) { at -> rows?.uriAt(places[at]) ?: tracks[places[at]].uri },
    pages = Array(filled) { at -> pageIdentityForDisplayPath(shown[places[at]]) },
)

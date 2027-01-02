// The page measure refresh as plain coroutine code: which sweep steps start a pass, where a pass starts reading, and
// how a pass reads the page once. The host only supplies the sweep steps, the visible track, the visible row count,
// and the read, so JVM tests cover the whole decision chain without a device or a Compose runtime.

// What:     `package ...core` places the refresh beside the batch choice and the pass scheduler it composes.
// Why:      The refresh uses `startPositionFor` and `runPassPerStep` without an import, and has no Android types.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     Imports for the track type, the coroutine dispatcher, the context switch, and the step flow.
// Why:      The page scans run on the default dispatcher, off the main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "../Track";
// ```
// What:     `PackedTracks` and `PackedUris` are the app's packed list and the view of its addresses.
// Why:      A page over them finds a row by address without making a track for each.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PackedTracks, PackedUris } from '../PackedTracks';
// ```
import dev.monochromatic.musicplayer.PackedTracks
import dev.monochromatic.musicplayer.PackedUris
import dev.monochromatic.musicplayer.Track
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.withContext

// What:     `internal fun songsOnPage(tracks, songs)` tells whether one of [songs] stands on the page.
// Why:      A page over the packed list finds an address through `byAddress.positionOf` and its page position
//           without making a track for each row or copying the page.
//
// In TS you'd write (pseudocode):
// ```ts
// const songsOnPage = (tracks, songs) => songs.some((uri) => tracks.positionOfUri(uri) >= 0);
// ```
/** Whether any song of [songs] stands on the page of [tracks]. */
internal fun songsOnPage(tracks: List<Track>, songs: Collection<String>): Boolean {
    if (tracks is PageTracks) {
        /** The packed rows behind the page, which find an address without a walk, or null when it has none. */
        val list: PackedTracks? = (tracks.uris as? PackedUris)?.packed
        return songs.any { uri ->
            /** Place of the address in the library, or -1. */
            val inLibrary: Int = list?.byAddress?.positionOf(uri) ?: tracks.uris.indexOf(uri)
            inLibrary >= 0 && tracks.positionOfTrack(inLibrary) >= 0
        }
    }
    return songs.any { uri -> tracks.any { track -> track.uri == uri } }
}

// What:     `internal fun startPositionFor(tracks: List<Track>, firstVisibleUri: String?): Int` finds where a pass
//           begins reading the page.
// Why:      The rows on screen are read first. An unknown or absent URI gives a negative position, which the read
//           treats as the start of the page.
//
// In TS you'd write (pseudocode):
// ```ts
// const startPositionFor = (tracks: Track[], firstVisibleUri: string | null): number =>
//   tracks.findIndex((track) => track.uri === firstVisibleUri);
// ```
/** Position in [tracks] of the track whose URI is [firstVisibleUri], or -1 when none is, or when the URI is null. */
internal fun startPositionFor(tracks: List<Track>, firstVisibleUri: String?): Int {
    /** The packed rows behind a page, which find an address without making a track for each row. */
    val list: PackedTracks? = ((tracks as? PageTracks)?.uris as? PackedUris)?.packed
    if (tracks is PageTracks && list != null && firstVisibleUri != null) {
        /** Place of the address in the library, or -1. */
        val inLibrary: Int = list.byAddress.positionOf(firstVisibleUri)
        return if (inLibrary < 0) -1 else tracks.positionOfTrack(inLibrary)
    }
    return tracks.indexOfFirst { track -> track.uri == firstVisibleUri }
}

// What:     `private suspend fun readPageOnce(...)` reads the page in one call when any row still needs a measure.
// Why:      One page read carries all of the page's tracks across the boundary, so the rows on screen and the rest of
//           the page arrive together; a pass skips the read when every row already has a peak.
//
// In TS you'd write (pseudocode):
// ```ts
// async function readPageOnce(tracks, known, firstVisibleUri, visibleCount, read, publish, log): Promise<void> {
//   const pending = tracks.some((track) => measureNeedsRead(known()[track.uri]));
//   if (!pending) return log("page measures are complete attempted=0");
//   const start = startPositionFor(tracks, firstVisibleUri());
//   publish(await read(tracks, start, visibleCount()));
//   log(`page measures are complete attempted=${tracks.length}`);
// }
// ```
/**
 * Reads [tracks] in one call when any row still lacks a measure, handing the result to [publish].
 *
 * @param tracks all tracks of the selected page in page order
 * @param known returns the measures already published
 * @param firstVisibleUri returns the URI of the first track on screen, or null
 * @param firstVisiblePosition returns the page position of the first track on screen, or null to ask by URI
 * @param visibleCount returns how many track rows are visible on screen
 * @param read reads the page rows at the given positions
 * @param publish receives the measures read for the page
 * @param log receives one line when the pass ends
 */
private suspend fun readPageOnce(
    tracks: List<Track>,
    known: () -> Map<String, TrackMeasure>,
    firstVisibleUri: () -> String?,
    firstVisiblePosition: (() -> Int)?,
    visibleCount: () -> Int,
    read: suspend (List<Track>, List<Int>) -> Map<String, TrackMeasure>,
    publish: (Map<String, TrackMeasure>) -> Unit,
    log: (String) -> Unit,
) {
    /** Position in [tracks] of the first track on screen, or a negative value before the list reports one. */
    val start: Int = withContext(Dispatchers.Default) {
        /** Page position the host reported, or null to look the visible URI up. */
        val position: Int? = firstVisiblePosition?.invoke()
        if (position != null) {
            position.coerceAtLeast(0)
        } else {
            startPositionFor(tracks, firstVisibleUri()).coerceAtLeast(0)
        }
    }
    /** Page rows the read will ask about, visible rows first, skipping those already read with a peak. */
    val needed: List<Int> = withContext(Dispatchers.Default) {
        /** The published measures, asked for once, as answering can cost a copy of them all. */
        val published: Map<String, TrackMeasure> = known()
        // One read asks about a run of the page around the screen, so only that run can be pending.
        /** Places of the page around the screen that one read could ask about. */
        val window: IntRange = measureWindow(tracks.size, start)
        if (window.isEmpty()) {
            return@withContext emptyList()
        }
        /** Past the end of the rows on screen, at least inside the page. */
        val screenEnd: Int = (start + visibleCount()).coerceIn(start, tracks.size)
        /** First place that may need reading. */
        val from: Int = window.first
        /** Place past the last that may need reading. */
        val until: Int = maxOf(window.last + 1, screenEnd)
        /** First place of the visible rows inside the run. */
        val visibleFirst: Int = start.coerceIn(from, until)
        /** Page rows that still lack a measure or its peak, visible rows first. */
        val rows: MutableList<Int> = ArrayList<Int>()
        for (place in visibleFirst until until) {
            /** Address of the row at this place, built once to ask about its measure. */
            val uri: String = uriAtPosition(tracks, place)
            if (measureNeedsRead(published[uri])) {
                rows.add(place)
            }
        }
        for (place in from until visibleFirst) {
            /** Address of the row at this place, built once to ask about its measure. */
            val uri: String = uriAtPosition(tracks, place)
            if (measureNeedsRead(published[uri])) {
                rows.add(place)
            }
        }
        rows
    }
    if (needed.isEmpty()) {
        log("page measures are complete attempted=0")
        return
    }
    publish(read(tracks, needed))
    log("page measures are complete attempted=${needed.size}")
}

// What:     `internal suspend fun pageMeasurePasses(...)` reads the page's measures at once, and again after a step of
//           `steps` when what was measured meanwhile concerns the page.
// Why:      A song of another page costs no read, no list copy and nothing on the main thread but the wake-up. A
//           cancel-and-restart per sweep step (what `collectLatest` does) discards the read in flight and begins again
//           at the top, so a page of thousands of tracks got its measures only after the sweep ended. Here a running
//           pass finishes, and what is measured meanwhile waits in `changed` for the next one.
//
// In TS you'd write (pseudocode):
// ```ts
// async function pageMeasurePasses({ steps, changed, tracks, read, publish, ... }) {
//   let first = true;
//   await runPassPerStep(steps, async () => {
//     const step = changed();
//     const concerned = first ||
//       (step && (step.songs.length === 0 || await offMain(() => songsOnPage(tracks, step.songs))));
//     first = false;
//     if (concerned) await readPageOnce(...);
//   });
// }
// ```
/**
 * Reads the page's unmeasured tracks in one call when the collection begins, and again after each of [steps] for
 * which [changed] names a song of the page or no song at all.
 *
 * A pass that started is never cancelled by a newer step; see [runPassPerStep]. Each read starts at the first track
 * on screen, which [firstVisibleUri] names at that moment, and reads only the rows of the run around the screen that
 * still lack a measure. The call returns when [steps] completes and the last pass has finished, and it throws what
 * [read] or [publish] throws.
 *
 * @param steps values whose every emission says that something was measured, such as [SweepProgress.steps]
 * @param tracks library tracks of the selected page, each keyed by the URI that its measure is stored under
 * @param known returns the measures already published, read again before each pass
 * @param firstVisibleUri returns the URI of the first track on screen, or null when the list has not reported one
 * @param firstVisiblePosition returns the page position of the first track on screen, or null to ask by URI
 * @param visibleCount returns how many track rows are visible on screen
 * @param changed takes what was measured since it was asked last, or null when nothing was
 * @param read reads the page rows at the given positions
 * @param publish receives the measures of one page read
 * @param log receives one line at the end of each pass that concerned the page
 */
internal suspend fun pageMeasurePasses(
    steps: Flow<Int>,
    tracks: List<Track>,
    known: () -> Map<String, TrackMeasure>,
    firstVisibleUri: () -> String?,
    firstVisiblePosition: (() -> Int)? = null,
    visibleCount: () -> Int = { tracks.size },
    changed: () -> MeasureStep? = { MeasureStep() },
    read: suspend (List<Track>, List<Int>) -> Map<String, TrackMeasure>,
    publish: (Map<String, TrackMeasure>) -> Unit,
    log: (String) -> Unit,
) {
    /** Whether no pass has begun yet: a page just shown is read whatever was measured before. */
    var first = true
    runPassPerStep(steps) {
        /** What was measured since the pass before; the first pass takes it too, since it reads in any case. */
        val step: MeasureStep? = changed()
        /** Whether this pass has something to read for the page. */
        val concerned: Boolean = when {
            first -> true
            step == null -> false
            step.namesNoSongs -> true
            else -> withContext(Dispatchers.Default) { songsOnPage(tracks, step.songs) }
        }
        first = false
        if (concerned) {
            readPageOnce(
                tracks = tracks,
                known = known,
                firstVisibleUri = firstVisibleUri,
                firstVisiblePosition = firstVisiblePosition,
                visibleCount = visibleCount,
                read = read,
                publish = publish,
                log = log,
            )
        }
    }
}

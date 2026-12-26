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
import kotlinx.coroutines.flow.map
import kotlinx.coroutines.withContext

// What:     `internal data class MeasureStep(...)` names the songs one sweep report is about.
// Why:      A pass checks whether one of them stands on the shown page before reading it, so a measured song of
//           another page costs no read.
//
// In TS you'd write (pseudocode):
// ```ts
// type MeasureStep = { readonly songs: readonly string[] };
// ```
/**
 * One step of the page measure refresh.
 *
 * @param songs track URIs whose measures changed; empty when the step names no song, which counts as any
 */
internal data class MeasureStep(
    /** URIs of the songs whose measures changed, or empty when the step names no song. */
    val songs: Collection<String> = emptySet(),
) {
    /** Whether this step names no song, so it counts as any page. */
    val namesNoSongs: Boolean get() = songs.isEmpty()
}

/**
 * Merges [older] and [newer] into one step while a pass runs.
 *
 * @param older step waiting before
 * @param newer step that arrived later
 * @return step naming the union of their songs, or a step naming no song when either names none
 */
internal fun mergeMeasureSteps(older: MeasureStep, newer: MeasureStep): MeasureStep {
    if (older.songs.isEmpty() || newer.songs.isEmpty()) {
        return MeasureStep()
    }
    /** Songs named by both steps, in the order first seen. */
    val merged: LinkedHashSet<String> = LinkedHashSet(older.songs.size + newer.songs.size)
    merged.addAll(older.songs)
    merged.addAll(newer.songs)
    return MeasureStep(merged)
}

// What:     `private fun measureStepOf(step: Any?): MeasureStep` reads the songs of one emitted step.
// Why:      The old count-only steps name no song and count as any; a named step's URIs are checked against the page.
//
// In TS you'd write (pseudocode):
// ```ts
// const measureStepOf = (step) => Array.isArray(step) ? { songs: step } : step?.songs ? step : {};
// ```
/** The step a flow emission names, or a step naming no song when it carries no song list. */
private fun measureStepOf(step: Any?): MeasureStep = when (step) {
    is MeasureStep -> step
    is String -> MeasureStep(listOf(step))
    is Collection<*> -> {
        /** Strings the emission holds, in order. */
        val songs: List<String> = step.filterIsInstance<String>()
        if (songs.size == step.size) MeasureStep(songs) else MeasureStep()
    }
    else -> MeasureStep()
}

// What:     `private fun songsOnPage(tracks, songs)` tells whether one of [songs] stands on the page.
// Why:      A page over the packed list finds an address through `byAddress.positionOf` and its page position
//           without making a track for each row or copying the page.
//
// In TS you'd write (pseudocode):
// ```ts
// const songsOnPage = (tracks, songs) => songs.some((uri) => tracks.positionOfUri(uri) >= 0);
// ```
/** Whether any song of [songs] stands on the page of [tracks]. */
internal fun songsOnPage(tracks: List<Track>, songs: Collection<String>): Boolean {
    /** The packed rows behind a page, when it has them. */
    val list: PackedTracks? = ((tracks as? PageTracks)?.uris as? PackedUris)?.packed
    if (tracks is PageTracks && list != null) {
        return songs.any { uri ->
            /** Place of the address in the library, or -1. */
            val inLibrary: Int = list.byAddress.positionOf(uri)
            inLibrary >= 0 && tracks.positionOfTrack(inLibrary) >= 0
        }
    }
    if (tracks is PageTracks) {
        return songs.any { uri ->
            /** Place of the address in the library, or -1. */
            val inLibrary: Int = tracks.uris.indexOf(uri)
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
 * @param visibleCount returns how many track rows are visible on screen
 * @param read reads the page's measures, given the page, the first visible position and the visible row count
 * @param publish receives the measures read for the page
 * @param log receives one line when the pass ends
 */
private suspend fun readPageOnce(
    tracks: List<Track>,
    known: () -> Map<String, TrackMeasure>,
    firstVisibleUri: () -> String?,
    visibleCount: () -> Int,
    read: suspend (List<Track>, Int, Int) -> Map<String, TrackMeasure>,
    publish: (Map<String, TrackMeasure>) -> Unit,
    log: (String) -> Unit,
) {
    /** Position in [tracks] of the first track on screen, or a negative value before the list reports one. */
    val start: Int = withContext(Dispatchers.Default) {
        startPositionFor(tracks, firstVisibleUri()).coerceAtLeast(0)
    }
    /** Whether any row the read would ask about still lacks a measure or its peak. */
    val pending: Boolean = withContext(Dispatchers.Default) {
        /** The published measures, asked for once, as answering can cost a copy of them all. */
        val published: Map<String, TrackMeasure> = known()
        // One read asks about a run of the page around the screen, so only that run can be pending.
        measureWindow(tracks.size, start).any { place -> measureNeedsRead(published[tracks[place].uri]) }
    }
    if (!pending) {
        log("page measures are complete attempted=0")
        return
    }
    publish(read(tracks, start, visibleCount()))
    log("page measures are complete attempted=${tracks.size}")
}

// What:     `internal suspend fun pageMeasurePasses(...)` reads the page's measures once for each step that
//           concerns the page, and once more after every pass that finished while newer steps had arrived.
// Why:      A step for a song of another page costs no read, no list copy and no main-thread work. A cancel-and-restart
//           per sweep step (what `collectLatest` does) discards the read in flight and begins again at the top, so a
//           page of thousands of tracks got its measures only after the sweep ended. Here the pass scheduler lets a
//           running pass finish, and the steps that arrive meanwhile merge into one pass.
//
// In TS you'd write (pseudocode):
// ```ts
// async function pageMeasurePasses(steps, tracks, known, firstVisibleUri, visibleCount, read, publish, log) {
//   await runPassPerStep(steps, (a, b) => mergeSteps(a, b), async (step) => {
//     if (step.songs.length > 0 && !(await offMain(() => songsOnPage(tracks, step.songs)))) return;
//     await readPageOnce(tracks, known, firstVisibleUri, visibleCount, read, publish, log);
//   });
// }
// ```
/**
 * Collects [steps] and, for each step about the page, reads the page's unmeasured tracks in one call.
 *
 * A step naming songs of another page is skipped before any read, list copy or main-thread work. A step naming no
 * songs counts as any page; see [MeasureStep]. A pass that started is never cancelled by a newer step; see
 * [runPassPerStep]. Each read starts at the first track on screen, which [firstVisibleUri] names at that moment, and
 * tells the read how many rows are visible through [visibleCount]. The call returns when [steps] completes and the
 * last pass has finished, and it throws what [read] or [publish] throws.
 *
 * @param steps emissions whose named songs decide whether a pass runs, or naming no songs for any page
 * @param tracks library tracks of the selected page, each keyed by the URI that its measure is stored under
 * @param known returns the measures already published, read again before each pass
 * @param firstVisibleUri returns the URI of the first track on screen, or null when the list has not reported one
 * @param visibleCount returns how many track rows are visible on screen
 * @param read reads the page's measures, given the page, the first visible position and the visible row count
 * @param publish receives the measures of one page read
 * @param log receives one line at the end of each pass
 * @param <T> type of the emitted steps, such as [MeasureStep] or the older count of finished tracks
 */
internal suspend fun <T> pageMeasurePasses(
    steps: Flow<T>,
    tracks: List<Track>,
    known: () -> Map<String, TrackMeasure>,
    firstVisibleUri: () -> String?,
    visibleCount: () -> Int = { tracks.size },
    read: suspend (List<Track>, Int, Int) -> Map<String, TrackMeasure>,
    publish: (Map<String, TrackMeasure>) -> Unit,
    log: (String) -> Unit,
) {
    runPassPerStep(
        steps = steps.map { step -> measureStepOf(step) },
        combine = ::mergeMeasureSteps,
    ) { step ->
        if (!step.namesNoSongs) {
            /** Whether any song this step names stands on the shown page. */
            val onPage: Boolean = withContext(Dispatchers.Default) { songsOnPage(tracks, step.songs) }
            if (!onPage) {
                return@runPassPerStep
            }
        }
        readPageOnce(
            tracks = tracks,
            known = known,
            firstVisibleUri = firstVisibleUri,
            visibleCount = visibleCount,
            read = read,
            publish = publish,
            log = log,
        )
    }
}

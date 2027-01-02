// Scroll-driven page reads: the screen rows of a page are read first after each visible window change, and the
// rows around them are read afterwards in the background. A newer window replaces a read ahead that has not started.
// The window arithmetic and the page-fit rule live in the native page lookup, so this file only schedules the reads.

// What:     `package ...core` places the scroll reads beside the measure model and the sweep pass scheduler.
// Why:      The scheduler has no Android types, so JVM tests cover the ordering and replacement with fake reads.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer.core

// What:     `import dev.monochromatic.musicplayer.Track` names the page track type handed to each read.
// Why:      The read functions take the page's tracks so the native call names the page in page order.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Track } from "../Track";
// ```
import dev.monochromatic.musicplayer.Track
// What:     `import kotlinx.coroutines.*` names the coroutine scope, jobs and flow used to schedule the reads.
// Why:      The read ahead runs after the screen rows and is cancelled when a newer screen window arrives.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Job, coroutineScope, launch } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.Job
import kotlinx.coroutines.channels.Channel
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.launch
import kotlinx.coroutines.yield

// What:     `internal fun mergeMeasureUpdates(previous, updates)` overlays freshly read measures on the known ones.
// Why:      A screen read returns every page track with a peak only for rows on screen, and a read ahead returns
//           only peaks; merging keeps known durations and peaks instead of overwriting them with null.
//
// In TS you'd write (pseudocode):
// ```ts
// function mergeMeasureUpdates(previous: Map<string, TrackMeasure>, updates: Map<string, TrackMeasure>) {
//   return new Map([...updates].map(([uri, next]) => {
//     const old = previous.get(uri);
//     return [uri, {
//       durationSec: next.durationSec ?? old?.durationSec ?? null,
//       peakDbtp: next.peakDbtp ?? old?.peakDbtp ?? null,
//       peakExact: next.peakDbtp !== null ? next.peakExact : (old?.peakDbtp !== null ? old.peakExact : false),
//     }];
//   }));
// }
// ```
/** Overlays updates on the known measures, keeping known values wherever an update has none. */
internal fun mergeMeasureUpdates(
    previous: Map<String, TrackMeasure>,
    updates: Map<String, TrackMeasure>,
): Map<String, TrackMeasure> {
    if (updates.isEmpty()) {
        return emptyMap()
    }
    /** Merged measures, one per updated URI. */
    val merged: MutableMap<String, TrackMeasure> = LinkedHashMap(updates.size)
    for ((uri, next) in updates) {
        /** Measure already known for this track, or null when none is known yet. */
        val old: TrackMeasure? = previous[uri]
        if (old == null) {
            merged[uri] = next
            continue
        }
        /** Peak to keep: the new one when the update carries it, else the known one. */
        val peakDbtp: Double? = next.peakDbtp ?: old.peakDbtp
        /** Whether that peak is exact: follows whichever side supplied the peak. */
        val peakExact: Boolean = when {
            next.peakDbtp != null -> next.peakExact
            old.peakDbtp != null -> old.peakExact
            else -> false
        }
        merged[uri] = TrackMeasure(
            durationSec = next.durationSec ?: old.durationSec,
            peakDbtp = peakDbtp,
            peakExact = peakExact,
        )
    }
    return merged
}

// What:     `internal fun readAheadUnitFor(units)` returns the single unit of a page's rows, or null when they differ.
// Why:      A page request carries one unit; a read ahead refuses rather than reading rows of another unit's page
//           under the first row's unit.
//
// In TS you'd write (pseudocode):
// ```ts
// function readAheadUnitFor(units: string[]): string | null {
//   const first = units[0];
//   return first !== undefined && units.every((unit) => unit === first) ? first : null;
// }
// ```
/** Returns the one unit shared by every row, or null when the rows span more than one unit. */
internal fun readAheadUnitFor(units: List<String>): String? {
    /** Unit of the page's first row, or null when there are no rows. */
    val first: String = units.firstOrNull() ?: return null
    if (units.any { unit -> unit != first }) {
        return null
    }
    return first
}

// What:     `internal suspend fun pageScrollPasses(...)` reads the screen rows for each visible window and then
//           reads the rows around them in the background.
// Why:      A scroll on a page too wide for one read must ask for the screen rows before any read ahead, and a newer
//           visible window replaces a read ahead that has not started.
//
// In TS you'd write (pseudocode):
// ```ts
// async function pageScrollPasses(windows, tracks, known, read, readAhead, publish, log) {
//   for await (const window of conflate(windows)) {
//     cancelPendingReadAhead();
//     publish(merge(known(), await read(tracks, window.start, window.count)));
//     if (newerWindowWaiting()) continue; // old read ahead never starts
//     pendingReadAhead = launch(() => publish(merge(known(), await readAhead(tracks, window.start, window.count))));
//   }
// }
// ```
/**
 * Reads the screen rows of each visible window first and the rows around them afterwards.
 *
 * A newer window cancels a read ahead that is still running and replaces one that has not started, so the screen rows
 * of the newer window are asked for first. The call returns when [windows] completes and the last read ahead has
 * finished, and it throws what [read], [readAhead] or [publish] throws.
 *
 * @param windows first visible page position and visible track row count, emitted when the screen changes
 * @param tracks library tracks of the selected page in page order
 * @param known returns the measures already published, read again before each publish
 * @param stale says whether a row's shown measure was invalidated since it was read
 * @param read reads the page rows at the given positions
 * @param readAhead reads the rows around the screen, given the page, the first visible position and the row count
 * @param publish receives the merged measures of one read
 * @param log receives one line when a read ahead is replaced and when the scroll reads end
 */
internal suspend fun pageScrollPasses(
    windows: Flow<Pair<Int, Int>>,
    tracks: List<Track>,
    known: () -> Map<String, TrackMeasure>,
    stale: (String) -> Boolean = { false },
    read: suspend (List<Track>, List<Int>) -> Map<String, TrackMeasure>,
    readAhead: suspend (List<Track>, Int, Int) -> Map<String, TrackMeasure>,
    publish: (Map<String, TrackMeasure>) -> Unit,
    log: (String) -> Unit,
) {
    coroutineScope {
        /** Latest visible window not yet processed, with older pending windows conflated away. */
        val pending: Channel<Pair<Int, Int>> = Channel(Channel.CONFLATED)
        /** Collector feeding the pending window channel until the windows flow completes. */
        val collector: Job = launch {
            try {
                windows.collect { window -> pending.send(window) }
            } finally {
                pending.close()
            }
        }
        /** Read ahead running for the last screen window, or null when none is running. */
        var aheadJob: Job? = null
        /** Newer window taken from the channel during this turn, to process before anything else. */
        var queued: Pair<Int, Int>? = null
        /** Whether the windows flow completed and no queued window remains. */
        var finished: Boolean = false
        /** First page position checked in the window before, or zero before any window. */
        var checkedStart: Int = 0
        /** End of the page positions checked in the window before, or zero before any window. */
        var checkedEnd: Int = 0
        try {
            while (!finished) {
                /** Visible window whose screen rows are read next, or null when the stream ended. */
                val window: Pair<Int, Int>? = queued ?: pending.receiveCatching().getOrNull()
                if (window == null) {
                    finished = true
                } else {
                    queued = null
                    aheadJob?.cancel()
                    aheadJob = null
                    /** Start of the visible window clamped into the page. */
                    val windowStart: Int = window.first.coerceIn(0, tracks.size)
                    /** Past the end of the visible window clamped into the page. */
                    val windowEnd: Int = (window.first + window.second).coerceIn(windowStart, tracks.size)
                    /** Measures already published before this window is read. */
                    val published: Map<String, TrackMeasure> = known()
                    /** Page rows that came into view now and still lack a measure or whose measure is stale. */
                    val needing: MutableList<Int> = ArrayList<Int>()
                    for (position in windowStart until windowEnd) {
                        if (position >= checkedStart && position < checkedEnd) {
                            continue
                        }
                        /** Address of this row, built once to ask whether its measure is already known. */
                        val uri: String = uriAtPosition(tracks, position)
                        if (stale(uri) || measureNeedsRead(published[uri])) {
                            needing.add(position)
                        }
                    }
                    checkedStart = windowStart
                    checkedEnd = windowEnd
                    if (needing.isNotEmpty()) {
                        /** Measures read for the rows that came into view, including the page's known durations. */
                        val screenUpdates: Map<String, TrackMeasure> = read(tracks, needing)
                        publish(mergeMeasureUpdates(known(), screenUpdates))
                    }
                    // Let a window that arrived during the screen read reach the channel before read ahead starts.
                    yield()
                    /** Newer window already waiting, which replaces this window's read ahead before it starts. */
                    val newer: Pair<Int, Int>? = pending.tryReceive().getOrNull()
                    if (newer != null) {
                        queued = newer
                        log("scroll read ahead replaced before it started")
                    } else {
                        aheadJob = launch {
                            /** Measures read around the screen, carrying peaks without durations. */
                            val aheadUpdates: Map<String, TrackMeasure> = readAhead(tracks, window.first, window.second)
                            publish(mergeMeasureUpdates(known(), aheadUpdates))
                            log("scroll read ahead done")
                        }
                    }
                }
            }
        } finally {
            collector.cancel()
        }
        log("scroll measures complete")
    }
}

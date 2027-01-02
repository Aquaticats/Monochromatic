// ============================================================================
// File summary:
//
// This file reads the per-track duration and true peak that the library rows and the track menu show.
// No row ever opens a music file. The duration comes from the system library's MediaStore row when the
// track is in the library, and otherwise from the cached peak when one is held. The peak comes from
// the chosen folder's own file or the private cache, read without measuring, so reading a page never
// decodes audio.
//
// A re-analysis clears one track's cached decision and measures that track again through the same
// sweep coordinator the library-wide sweep uses, with one item.
// ============================================================================

// What:     `package dev.monochromatic.musicplayer` puts the provider beside the sweep and the native bridge it reads.
// Why:      It calls `TrackFingerprint`, `NativeBridge`, `TruePeakGain`, and the sweep helpers without imports.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword; the directory is the module.
// ```
package dev.monochromatic.musicplayer

// What:     Android imports for the context, the URI, the MediaStore columns, and the log.
// Why:      Each one names a platform type this file reads a duration or a peak through.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Context } from "android/content";
// ```
import android.content.Context
import android.net.Uri
import android.provider.MediaStore
import android.util.Log
import kotlin.math.log10
import androidx.core.net.toUri

// What:     Pure helpers from the core package for the batch choice and the peak reply.
// Why:      The decisions are unit-tested without Android, and this file only performs the reads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { nextBatch, peakFromReply } from "./core/TrackMeasure";
// ```
import dev.monochromatic.musicplayer.core.MEASURE_PAGE_FIT_CODE
import dev.monochromatic.musicplayer.core.MEASURE_REPLY_LENGTH
import dev.monochromatic.musicplayer.core.MeasurePeakReading
import dev.monochromatic.musicplayer.core.PageTracks
import dev.monochromatic.musicplayer.core.TrackMeasure
import dev.monochromatic.musicplayer.core.measurePeakFromPageReply
import dev.monochromatic.musicplayer.core.readAheadUnitFor

// What:     Coroutine imports for the dispatcher and the context switch.
// Why:      The reads block on the native cache and the file system, so they run on the IO pool.
//
// In TS you'd write (pseudocode):
// ```ts
// import { withContext, Dispatchers } from "kotlinx/coroutines";
// ```
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

// What:     `private const val MEASURE_TAG: String = "TrackMeasures"` is the logcat tag of this file's lines.
// Why:      One tag lets a run be followed in logcat without the sweep's own lines.
//
// In TS you'd write (pseudocode):
// ```ts
// const MEASURE_TAG = "TrackMeasures";
// ```
/** Logcat tag of the track measure log lines, which the page refresh in the host shares. */
internal const val MEASURE_TAG: String = "TrackMeasures"

// What:     `private const val MEASURE_MS_PER_SEC: Double = 1000.0` converts a stored duration to seconds.
// Why:      MediaStore reports milliseconds, and the template formats seconds.
//
// In TS you'd write (pseudocode):
// ```ts
// const MEASURE_MS_PER_SEC = 1000;
// ```
/** Milliseconds in one second, to turn a stored duration into seconds. */
private const val MEASURE_MS_PER_SEC: Double = 1000.0

/** Decibels for each factor of ten of a linear amplitude. */
private const val DECIBELS_PER_AMPLITUDE_DECADE: Double = 20.0

// What:     `object TrackMeasures { ... }` is the process-wide provider of the track measures.
// Why:      One owner reads page measures so every caller shares the same visible-first order.
//
// In TS you'd write (pseudocode):
// ```ts
// const TrackMeasures = { readMeasures };
// ```
/**
 * Reads the duration and true peak of library tracks and never decodes for a peak.
 */
object TrackMeasures {
    // What:     `private data class PagePeakReply(...)` holds the decoded peaks of one page lookup and whether the
    //           page fit one read.
    // Why:      The native reply's trailing flag tells the read-ahead caller that the whole page's peaks already
    //           arrived with the screen rows, so no read ahead is needed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type PagePeakReply = { peaks: Map<string, MeasurePeakReading>; wholePage: boolean };
    // ```
    /** Decoded peaks of one page lookup and whether the page fit one read. */
    private data class PagePeakReply(
        /** Cached peaks decoded from the reply, keyed by URI. */
        val peaks: Map<String, MeasurePeakReading>,
        /** True when the page's records fit one read. */
        val wholePage: Boolean,
    )

    // What:     `private data class PageRowMeta(...)` holds one page track's original position, track, and cache
    //           metadata.
    // Why:      The page lookup builds its native arrays in page order while reading metadata and durations from the
    //           visible track first, so each row keeps its original position to sort back before the native call.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // type PageRowMeta = { position: number; track: Track; meta: TrackFingerprint.CacheMeta };
    // ```
    /** One page track's original page position, track value, and cache metadata. */
    private data class PageRowMeta(
        /** Position of the track in the page list. */
        val position: Int,
        /** The page track itself. */
        val track: Track,
        /** Cache metadata read for the track. */
        val meta: TrackFingerprint.CacheMeta,
    )

    // What:     `suspend fun readMeasures(context, tracks, screenStart, screenCount)` reads the page's true peaks in
    //           one native call and each track's duration, keyed by URI.
    // Why:      The rows need duration and true peak; the page's peaks arrive from one lookup of the page as one view,
    //           while durations still come from MediaStore or the file. Metadata and duration queries start at the
    //           visible track so the rows on screen answer first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function readMeasures(context: Context, tracks: Track[], screenStart = -1, screenCount = -1)
    //   : Promise<Map<string, TrackMeasure>> { /* native page call first, then durations in visible-first order */ }
    // ```
    /**
     * Reads the measure of each track of one page, keyed by its URI; the page's peaks come from one native page
     * lookup, and [screenStart] and [screenCount] name the visible rows, or both are negative for a whole-page sweep.
     */
    suspend fun readMeasures(
        context: Context,
        tracks: List<Track>,
        screenStart: Int = -1,
        screenCount: Int = -1,
    ): Map<String, TrackMeasure> {
        // A page can be the whole library, so one read asks about a run of it around the screen.
        /** The songs this read asks about. */
        val run = PageRun.of(tracks, screenStart)
        return readRunMeasures(context, run.songs, run.screenStart, screenCount)
    }

    // What:     `readPositions(context, tracks, positions)` reads only the page rows at [positions].
    // Why:      a scroll reads the rows that came into view and never the rows already read.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function readPositions(context: Context, tracks: Track[], positions: number[]) {
    //   if (positions.length === 0) return new Map();
    //   const run = PageRun.ofPositions(tracks, positions);
    //   return await readRunMeasures(context, run.songs, run.screenStart, -1);
    // }
    // ```
    /**
     * Reads the measures of page rows at [positions], keyed by URI. An empty [positions] reads nothing and answers an
     * empty map.
     */
    suspend fun readPositions(
        context: Context,
        tracks: List<Track>,
        positions: List<Int>,
    ): Map<String, TrackMeasure> {
        if (positions.isEmpty()) {
            return emptyMap()
        }
        /** The songs of the requested rows, in the order given. */
        val run: PageRun = PageRun.ofPositions(tracks, positions)
        return readRunMeasures(context, run.songs, run.screenStart, -1)
    }

    // What:     `tracks.packedRows()?.runRead()` notes one run of measures when the tracks stand on a packed list.
    // Why:      the scroll count test reads how many runs one step of one row starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // tracks.packedRows()?.runRead();
    // ```
    /** [readMeasures] for songs already cut to what one read asks about. */
    private suspend fun readRunMeasures(
        context: Context,
        tracks: List<Track>,
        screenStart: Int,
        screenCount: Int,
    ): Map<String, TrackMeasure> = withContext(Dispatchers.IO) {
        // What:     `tracks.packedRows()` is the packed list behind a run; a page over it answers through its addresses.
        // Why:      the whole-page run is a `PageTracks`, which is not a `PackedBacked` view of the rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const counted = tracks.packedRows() ?? ((tracks as PageTracks)?.uris as PackedUris)?.packed;
        // counted?.runRead();
        // ```
        /** The packed list behind this run, when the run stands on one. */
        val counted: PackedTracks? =
            tracks.packedRows() ?: ((tracks as? PageTracks)?.uris as? PackedUris)?.packed
        counted?.runRead()
        Log.i(MEASURE_TAG, "track measures read count=${tracks.size} screenStart=$screenStart screenCount=$screenCount")
        // A folder that holds its own levels answers for its rows without the private cache.
        readFolderMeasures(context, tracks, screenStart, screenCount)
            ?.let { fromFolder -> return@withContext fromFolder }
        /** Cached peaks of the page rows that have a decision, keyed by URI. */
        val peaks: Map<String, MeasurePeakReading> = peekPage(context, tracks, screenStart, screenCount).peaks
        /** Measure of each track keyed by its URI, filled in visible-first order. */
        val measured: MutableMap<String, TrackMeasure> = LinkedHashMap(tracks.size)
        for (index in orderedPageIndices(tracks.size, screenStart)) {
            /** Track at this page position. */
            val track: Track = tracks[index]
            /** Parsed content URI of the track. */
            val uri: Uri = track.uri.toUri()
            /** Track duration in milliseconds as MediaStore holds it, or null for a track outside it. */
            val durationMs: Long? = durationMsOf(context, uri)
            /** Cached peak reading for this track, or null when none is cached. */
            val peak: MeasurePeakReading? = peaks[track.uri]
            measured[track.uri] = TrackMeasure(
                durationSec = durationMs?.let { ms -> ms / MEASURE_MS_PER_SEC } ?: peak?.seconds,
                peakDbtp = peak?.dbtp,
                peakExact = peak?.exact ?: false,
            )
        }
        TruePeakGain.viewLookupsDone(tracks)
        return@withContext measured
    }

    // What:     `suspend fun readPagePeaks(context, tracks)` asks the cache for the peaks of all rows of one page in
    //           one native call, without reading durations.
    // Why:      The sweep needs to know which rows are already exact before measuring; one call per page carries the
    //           page's tracks and the caller tells the native side lookups are done once at the end of the sweep.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function readPagePeaks(context: Context, tracks: Track[]): Promise<Map<string, MeasurePeakReading>> {
    //   return await runOnIo(() => peekPage(context, tracks, -1, -1));
    // }
    // ```
    /** Returns the cached peaks of one page's rows that have a decision, keyed by URI, in one native call. */
    /** The chosen folder these rows are tracks of, or null; a page comes from one source. */
    private fun chosenFolderOf(context: Context, tracks: List<Track>): String? =
        tracks.firstOrNull()?.let { track -> MusicFolderMeasuring.folderOf(context, track.uri) }

    /**
     * Measures of rows of the chosen folder, or null for rows of any other source.
     *
     * What the folder's own file holds is taken from there; the rest is asked of the private cache, where the levels
     * of a folder that takes no files are kept. No music file is opened. Before the folder's file was read only what
     * is already known is answered, and the rows are read again once it answers.
     */
    private suspend fun readFolderMeasures(
        context: Context,
        tracks: List<Track>,
        screenStart: Int,
        screenCount: Int,
    ): Map<String, TrackMeasure>? {
        if (tracks.isEmpty()) {
            return null
        }
        // What:     `tracks.packedRows()` is the packed rows behind a run; null for a list of plain records.
        // Why:      with the rows in hand, a row's level is read by its place, without building or decoding its address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const packed = tracks.packedRows();
        // ```
        /** Packed rows behind the run, when it has them. */
        val packed: PackedTracks? = tracks.packedRows()
        /** Address of the first row, which names the folder without asking the list twice. */
        val firstUri: String = if (packed != null) packed.uriAt(0) else tracks[0].uri
        /** Folder the rows belong to. */
        val folder: String = MusicFolderMeasuring.folderOf(context, firstUri) ?: return null
        // The address of each row is built once, for the measure key, and never decoded for its level.
        /** Address of each row in the order asked. */
        val uris: Array<String> = Array(tracks.size) { at ->
            if (at == 0) firstUri else if (packed != null) packed.uriAt(at) else tracks[at].uri
        }
        MusicFolderProcessOwner.followRememberedFolder(context)
        /** What the process knows about folders. */
        val known: MusicFolderKnownLevels = MusicFolderProcessOwner.of(context).known
        /** Whether the folder's file was read, or given up on. */
        val read: Boolean = known.wasRead(folder)
        if (!read) {
            known.readAgain(folder, uris.toList())
        }
        /** What the folder's file, or this process, holds about each row, read by its place when the rows are packed. */
        val helds: Array<KnownTrack?> = Array(tracks.size) { at ->
            if (packed != null) known.trackAt(packed, at) else known.trackOf(uris[at])
        }
        /** Whether some row has a value the folder's file does not give. */
        val lacking: Boolean = helds.any { held -> held?.seconds == null || held.peak == null }
        /** What the private cache holds about the rows. */
        val kept: Map<String, MeasurePeakReading> = if (read && lacking) {
            peekPage(context, tracks, screenStart, screenCount).peaks
        } else {
            emptyMap()
        }
        /** The rows' measures, keyed by the address of each row. */
        val measures: MutableMap<String, TrackMeasure> = LinkedHashMap(tracks.size)
        for (at in tracks.indices) {
            /** Address of the row, used only as the key of its measure and for the private cache. */
            val uri: String = uris[at]
            /** What the folder's file, or this process, holds about the row. */
            val held: KnownTrack? = helds[at]
            /** What the private cache holds about the row. */
            val privately: MeasurePeakReading? = kept[uri]
            /** The peak the folder's file holds, read once: it is computed at every read. */
            val heldPeak: Float? = held?.peak
            measures[uri] = TrackMeasure(
                durationSec = held?.seconds ?: privately?.seconds,
                peakDbtp = if (heldPeak == null) {
                    privately?.dbtp
                } else {
                    heldPeak.takeIf { peak -> peak > 0f }
                        ?.let { peak -> DECIBELS_PER_AMPLITUDE_DECADE * log10(peak.toDouble()) }
                },
                peakExact = if (held?.gain == null) {
                    privately?.exact ?: false
                } else {
                    held.kind != ESTIMATE_KIND
                },
            )
        }
        if (known.placeOf(folder) == MusicFolderPlace.PRIVATE) {
            TruePeakGain.viewLookupsDone(tracks)
        }
        return measures
    }

    /** The cached peaks of one page's rows, keyed by URI. */
    suspend fun readPagePeaks(context: Context, tracks: List<Track>): Map<String, MeasurePeakReading> =
        withContext(Dispatchers.IO) { peekPage(context, tracks, -1, -1).peaks }

    // What:     `suspend fun readAheadPeaks(context, tracks, screenStart, screenCount)` asks the cache for the
    //           peaks of the rows around one screen window after the screen rows were published.
    // Why:      A wide page's rows around the screen are warmed and returned in the background, so scrolling into
    //           them needs no further store read. Rows on a page whose tracks span more than one unit are refused,
    //           since the page request carries one unit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function readAheadPeaks(context, tracks, screenStart, screenCount): Promise<Map<string, TrackMeasure>> {
    //   const page = await peekPage(context, tracks, screenStart, screenCount, true);
    //   return page.wholePage ? new Map() : mapPeaks(page.peaks);
    // }
    // ```
    /**
     * Returns the cached peaks of the rows around the visible screen, keyed by URI, without reading durations.
     */
    suspend fun readAheadPeaks(
        context: Context,
        tracks: List<Track>,
        screenStart: Int,
        screenCount: Int,
    ): Map<String, TrackMeasure> {
        /** The songs this read asks about. */
        val run = PageRun.of(tracks, screenStart)
        return readAheadRunPeaks(context, run.songs, run.screenStart, screenCount)
    }

    /** [readAheadPeaks] for songs already cut to what one read asks about. */
    private suspend fun readAheadRunPeaks(
        context: Context,
        tracks: List<Track>,
        screenStart: Int,
        screenCount: Int,
    ): Map<String, TrackMeasure> = withContext(Dispatchers.IO) {
        // A folder that holds its own levels has nothing to warm in the private cache.
        /** The chosen folder these rows belong to, or null. */
        val folder: String? = chosenFolderOf(context, tracks)
        if (folder != null &&
            MusicFolderProcessOwner.of(context).known.placeOf(folder) != MusicFolderPlace.PRIVATE
        ) {
            return@withContext emptyMap()
        }
        /** Native page reply holding the peaks around the screen and whether the page fit one read. */
        val page: PagePeakReply = peekPage(context, tracks, screenStart, screenCount, ahead = true)
        if (page.wholePage || page.peaks.isEmpty()) {
            return@withContext emptyMap()
        }
        /** Peaks turned into measure updates that carry no duration. */
        val updates: MutableMap<String, TrackMeasure> = LinkedHashMap(page.peaks.size)
        for ((uri, peak) in page.peaks) {
            updates[uri] = TrackMeasure(durationSec = peak.seconds, peakDbtp = peak.dbtp, peakExact = peak.exact)
        }
        return@withContext updates
    }

    // What:     `private fun orderedPageIndices(count, screenStart)` lists page positions from the visible track around
    //           to its start.
    // Why:      Provider queries and duration reads start on screen, so the visible rows fill in first, while the
    //           native page arrays are still sent in page order.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function orderedPageIndices(count: number, screenStart: number): number[] {
    //   const start = screenStart in [0, count) ? screenStart : 0;
    //   return [...range(start, count), ...range(0, start)];
    // }
    // ```
    /** Page positions starting at the visible position, wrapping to the page start. */
    private fun orderedPageIndices(count: Int, screenStart: Int): List<Int> {
        if (count <= 0) {
            return emptyList()
        }
        /** Position where the visible-first walk starts, or zero when none is on screen. */
        val start: Int = if (screenStart in 0 until count) screenStart else 0
        return (start until count) + (0 until start)
    }

    // What:     `private suspend fun peekPage(...)` reads the page metadata in visible-first order, sends one native
    //           page lookup in page order, and decodes the reply into peaks keyed by URI.
    // Why:      The native lookup needs the page's rows in page order so its clusters match the stored page records,
    //           while the first metadata query should name the track on screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async function peekPage(context, tracks, screenStart, screenCount): Promise<Map<string, MeasurePeakReading>> {
    //   const rows = [];
    //   for (const i of orderedPageIndices(tracks.length, screenStart)) {
    //     const meta = await TrackFingerprint.metaOf(context, uriOf(tracks[i]));
    //     if (meta) rows.push({ position: i, track: tracks[i], meta });
    //   }
    //   rows.sort((a, b) => a.position - b.position);
    //   /* build arrays, nativePeekPeaks, decode pairs */
    // }
    // ```
    /** Reads one page's metadata, asks the cache once for its peaks, and decodes the reply keyed by URI. */
    private suspend fun peekPage(
        context: Context,
        tracks: List<Track>,
        screenStart: Int,
        screenCount: Int,
        ahead: Boolean = false,
    ): PagePeakReply {
        /** Metadata rows gathered in visible-first order, then sorted back into page order. */
        val rows: MutableList<PageRowMeta> = mutableListOf()
        /** What a listing read about the track at each position, taken from its row. */
        val listed: (Int) -> TrackFingerprint.CacheMeta? = cacheMetasOf(tracks)
        for (index in orderedPageIndices(tracks.size, screenStart)) {
            /** Track at this page position. */
            val track: Track = tracks[index]
            /** Cache metadata of the track, or null when the provider reports no size. */
            val meta: TrackFingerprint.CacheMeta? =
                listed(index) ?: TrackFingerprint.metaOf(context, track.uri.toUri())
            if (meta != null) {
                rows += PageRowMeta(position = index, track = track, meta = meta)
            }
        }
        if (rows.isEmpty()) {
            return PagePeakReply(peaks = emptyMap(), wholePage = false)
        }
        rows.sortBy { row -> row.position }
        /** Unit identity of each row, in page order. */
        val units: List<String> = rows.map { row -> row.meta.unit }
        /** Unit identity shared by the page's rows on a read ahead, or null when they span several units. */
        val sharedUnit: String? = if (ahead) readAheadUnitFor(units) else units.first()
        if (sharedUnit == null) {
            Log.i(MEASURE_TAG, "read ahead refused: page rows span more than one unit")
            return PagePeakReply(peaks = emptyMap(), wholePage = false)
        }
        /** Unit identity shared by the page's rows. */
        val unit: String = sharedUnit
        /** Parent folder name of each row, in page order. */
        val folders: Array<String> = Array(rows.size) { index -> rows[index].meta.folder }
        /** File name of each row, in page order. */
        val names: Array<String> = Array(rows.size) { index -> rows[index].meta.name }
        /** Byte size of each row, in page order. */
        val sizes: LongArray = LongArray(rows.size) { index -> rows[index].meta.size }
        /** Modification time in nanoseconds of each row, in page order. */
        val mtimes: LongArray = LongArray(rows.size) { index -> rows[index].meta.mtimeNs }
        /** Visible window mapped onto the metadata array positions. */
        val window: Pair<Int, Int> = metadataWindow(rows, tracks.size, screenStart, screenCount)
        /** Native reply holding three floats per row and a trailing page-fit flag, or empty without a handle. */
        val reply: FloatArray = PrivateCacheCalls.peekPage(
            context,
            PagePeekRequest(unit, folders, names, sizes, mtimes, window.first, window.second, ahead),
        )
        TruePeakGain.noteCacheAccess(context)
        /** Cached peaks decoded from the reply, keyed by URI. */
        val peaks: MutableMap<String, MeasurePeakReading> = LinkedHashMap()
        for (index in rows.indices) {
            /** Decoded peak of this row, or null when no decision is cached for it. */
            val reading: MeasurePeakReading? = measurePeakFromPageReply(reply, index)
            if (reading != null) {
                peaks[rows[index].track.uri] = reading
            }
        }
        /** Trailing reply slot holding the page-fit flag. */
        val flagIndex: Int = rows.size * MEASURE_REPLY_LENGTH
        /** Whether the page fit one read, read from the trailing reply slot. */
        val wholePage: Boolean = reply.size > flagIndex && reply[flagIndex] == MEASURE_PAGE_FIT_CODE
        return PagePeakReply(peaks = peaks, wholePage = wholePage)
    }

    // What:     `private fun metadataWindow(rows, trackCount, screenStart, screenCount)` maps the visible track
    //           window onto the metadata row array, or gives negative values for a whole-page request.
    // Why:      Rows without metadata are left out of the native arrays, so the visible window's start and length must
    //           name positions in the filtered metadata array, not in the full page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function metadataWindow(rows, trackCount, screenStart, screenCount): [number, number] {
    //   if (screenStart < 0 || screenCount < 0) return [-1, -1];
    //   const start = clamp(screenStart, 0, trackCount);
    //   const end = clamp(start + Math.max(0, screenCount), 0, trackCount);
    //   const visible = rows.filter((row) => row.position >= start && row.position < end);
    //   if (visible.length === 0) return [rows.length, 0];
    //   return [rows.indexOf(visible[0]), visible.length];
    // }
    // ```
    /** Maps the visible window of page positions onto the filtered metadata array's positions. */
    private fun metadataWindow(
        rows: List<PageRowMeta>,
        trackCount: Int,
        screenStart: Int,
        screenCount: Int,
    ): Pair<Int, Int> {
        if (screenStart < 0 || screenCount < 0) {
            return -1 to -1
        }
        /** First page position in the visible window, clamped into the page. */
        val start: Int = screenStart.coerceIn(0, trackCount)
        /** One past the last page position in the visible window, clamped into the page. */
        val end: Int = (start + screenCount.coerceAtLeast(0)).coerceAtMost(trackCount)
        /** First metadata row inside the visible window, or -1 when none is. */
        var first: Int = -1
        /** Last metadata row inside the visible window, or -1 when none is. */
        var last: Int = -1
        for (index in rows.indices) {
            if (rows[index].position in start until end) {
                if (first < 0) {
                    first = index
                }
                last = index
            }
        }
        if (first < 0) {
            return rows.size to 0
        }
        return first to (last - first + 1)
    }

    /** Duration of a library item in milliseconds as MediaStore holds it; no other track has one to query. */
    private fun durationMsOf(context: Context, uri: Uri): Long? =
        if (uri.authority == MediaStore.AUTHORITY) mediaStoreDurationMs(context, uri) else null

    /** Duration of a library item in milliseconds, or null when its row has no length. */
    private fun mediaStoreDurationMs(context: Context, uri: Uri): Long? {
        try {
            return context.contentResolver
                .query(uri, arrayOf(MediaStore.Audio.Media.DURATION), null, null, null)
                ?.use { cursor ->
                    if (cursor.moveToFirst() && !cursor.isNull(0)) {
                        return@use cursor.getLong(0)
                    }
                    return@use null
                }
        } catch (expectedFailure: SecurityException) {
            Log.w(MEASURE_TAG, "library duration query was refused", expectedFailure)
            return null
        }
    }
}

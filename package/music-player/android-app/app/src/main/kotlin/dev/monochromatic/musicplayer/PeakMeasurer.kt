// What:     `package dev.monochromatic.musicplayer` declares the namespace this file's
//           declarations belong to. This file is compiled with the app's main source set and
//           provides the native true-peak measurement entry point.
// Why:      Keeps `warmTrack` in the same package as the shared sweep code that calls it
//           and the `NativeBridge` it decodes through.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword — file path is the module.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` brings in Android's `Context` (app-environment
//           handle) by short name.
// Why:      Both functions take a `Context` to resolve the URI's provider.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Context } from "android-framework";
// ```
import android.content.Context

// What:     `import android.net.Uri` brings in Android's parsed `Uri` type.
// Why:      Both functions take a track `Uri`.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Uri } from "android-framework";
// ```
import android.net.Uri

// What:     `import android.os.ParcelFileDescriptor` brings in `ParcelFileDescriptor`, Android's
//           wrapper around an open OS file descriptor. It is `Closeable` (so it works with
//           `use {}`) and exposes the raw integer fd via `.fd`.
// Why:      The decoder needs an open descriptor to hand the native side; this is how a
//           `content://` URI becomes a readable fd.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally a file handle with a numeric `.fd` and a `.close()`.
// ```
import android.os.ParcelFileDescriptor

// What:     `import kotlinx.coroutines.CoroutineDispatcher` brings in the type naming which
//           thread(s) a coroutine runs on.
// Why:      `sweepDecodeDispatcher`'s declared type is `CoroutineDispatcher`.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent — JS is single-threaded.
// ```
import kotlinx.coroutines.CoroutineDispatcher

// What:     `import kotlinx.coroutines.withContext` brings in `withContext(dispatcher) { ... }`,
//           which runs the block ON that dispatcher's thread and SUSPENDS until it finishes,
//           returning the block's value (await-style, unlike fire-and-forget `launch`).
// Why:      `warmTrack` wraps the blocking native warming call in
//           `withContext(dispatcher) { ... }` so it runs on the chosen dispatcher.
//
// In TS you'd write (pseudocode):
// ```ts
// // const x = await runOn(dispatcher, () => { ... }); (no real TS threads)
// ```
import kotlinx.coroutines.withContext

// =============================================================================
// File summary (folds in the old KDoc's domain content)
// =============================================================================
//
// This file is the app's offline true-peak MEASURER for the background sweep. It warms the
// track NATIVELY with symphonia/libopus via `NativeBridge.nativeWarmTrack`, matching the
// production playback engine's decoder stack.
//
// Its dispatchers are made by `measuringSweepDispatcher` (`MeasuringSweepThreads.kt`), the one
// place a measuring thread is made: `sweepDecodeDispatcher` is one daemon thread at
// `THREAD_PRIORITY_LOWEST`, and `foregroundSweepDispatcher` is `FOREGROUND_SWEEP_WORKERS` of them.
// The priority of a measuring thread changes before each song (`takeMeasuringSeat`): nice 9 while
// several may measure, `THREAD_PRIORITY_LOWEST` while one does.
//
// `warmTrack` (the sweep entry point) routes onto `sweepDecodeDispatcher` by default;
// `warmTrackBlocking` does the actual open-and-warm on whatever thread calls it, so
// the dispatcher choice lives with each caller (the foreground sweep passes
// `foregroundSweepDispatcher`).

/**
 * One low-priority daemon thread, named `peak-sweep-decode`, for a measuring caller that passes no dispatcher of
 * its own; made by [measuringSweepDispatcher] as every measuring thread is.
 */
internal val sweepDecodeDispatcher: CoroutineDispatcher =
    measuringSweepDispatcher(workers = 1, name = "peak-sweep-decode")

/**
 * Worker count for the user-initiated foreground sweep: half the logical cores, at least two. On a
 * big.LITTLE phone that is the performance-core count; the Pixel 6 benchmark
 * (DECISION.peak-sweep-parallelism.md) showed sustained decode throughput saturates there
 * (~130 tracks/min) and extra threads only add heat and UI contention.
 */
internal val FOREGROUND_SWEEP_WORKERS: Int = maxOf(2, Runtime.getRuntime().availableProcessors() / 2)

/**
 * Multi-threaded decode dispatcher for the visible sweep: [FOREGROUND_SWEEP_WORKERS] daemon threads named
 * `peak-sweep-fg`, made by [measuringSweepDispatcher] like the charging job's threads. Their priority is set before
 * each song by [takeMeasuringSeat], and their reads take turns behind the playing song.
 */
internal val foregroundSweepDispatcher: CoroutineDispatcher =
    measuringSweepDispatcher(workers = FOREGROUND_SWEEP_WORKERS, name = "peak-sweep-fg")

// What:     `suspend fun warmTrack(context: Context, uri: Uri, fingerprint: Long, dispatcher:
//           CoroutineDispatcher = sweepDecodeDispatcher): Float = withContext(dispatcher) {
//           warmTrackBlocking(context, uri, fingerprint) }`
//           declares a top-level SUSPEND function with an EXPRESSION BODY whose value is the
//           `withContext(...)` call: it runs `warmTrackBlocking(context, uri, fingerprint)` on the
//           chosen dispatcher (default `sweepDecodeDispatcher`) and awaits the result.
// Why:      The sweep's entry point; it routes the (blocking) native warming call onto the
//           dispatcher the caller chose and returns the resolved gain (the native side full-scans
//           to an exact decision and caches it, skipping already-exact tracks).
//
// In TS you'd write (pseudocode):
// ```ts
// async function warmTrack(context: Context, uri: Uri, fingerprint: bigint,
//                          dispatcher = sweepDecodeDispatcher): Promise<number> {
//   return await runOn(dispatcher, () => warmTrackBlocking(context, uri, fingerprint));
// }
// ```
/**
 * Routes the blocking native warming call onto [dispatcher] (default [sweepDecodeDispatcher], the
 * single low-priority thread the background upkeep worker uses). The visible sweep passes
 * [foregroundSweepDispatcher] for parallel lowest-priority decode. Returns the resolved gain (the
 * native side full-scans to an exact decision and caches it, skipping already-exact tracks).
 */
suspend fun warmTrack(
    context: Context,
    uri: Uri,
    meta: TrackFingerprint.CacheMeta,
    dispatcher: CoroutineDispatcher = sweepDecodeDispatcher,
): Float =
    withContext(dispatcher) { warmTrackBlocking(context, uri, meta) }

/**
 * Warms one track natively (full-scan exact + encrypted cache) and returns its gain.
 */
internal fun warmTrackBlocking(context: Context, uri: Uri, meta: TrackFingerprint.CacheMeta): Float {
    // The thread that reads sets its priority from whether several may measure now, asked before this song.
    severalMayMeasure(context)
    /** Read-only descriptor of the track, given to the native warm call and closed after it returns. */
    val descriptor: ParcelFileDescriptor = LimitedProviderCalls.call(
        uri = uri.toString(),
        discard = { late: ParcelFileDescriptor? -> late?.close() },
    ) { context.contentResolver.openFileDescriptor(uri, "r") }
        ?: throw FileNotReached("could not open $uri for true-peak warm")
    /** Gain resolved by the native warm call for this track. */
    val gain = descriptor.use {
        // On a thread of either measuring job the native reads take turns behind the playing song.
        letMeasuringReadsGiveWay()
        PrivateCacheCalls.warm(context, it.fd, meta)
    }
    TruePeakGain.noteCacheAccess(context)
    return gain
}

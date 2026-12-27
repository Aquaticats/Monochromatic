// ============================================================================
// File summary (folds in the old KDoc's domain content):
//
// This file is the *engine-agnostic body of the loudness sweep* for the Android
// music player. "True peak" is the highest instantaneous sample value a track
// reaches once you account for what happens between samples on playback; the
// player measures it once per track so it can later normalize playback volume
// (quiet and loud tracks end up at a comparable level) instead of guessing.
//
// `measureAndCache` does the work for ONE track: it fingerprints the track,
// short-circuits if the peak is already in the on-disk cache, otherwise hands
// the actual audio decode to the native `warmTrack` seam, and memoizes
// the result.
//
// It deliberately does NOT persist (flush) the cache: the native decision cache
// commits each write itself, so there is nothing here to flush. This file is the
// logic-twin of only the INNER per-track body of the desktop sweep loop
// (fingerprint -> cache-check -> measure -> store); the loop, batching, sleeping,
// and thread-priority logic live elsewhere (in `PeakSweepWorker`), so none of that
// is commented here.
//
// Failure handling mirrors the foreground resolve: a coroutine cancellation
// propagates (the worker is being stopped mid-track), while any decode failure
// is logged and swallowed so a single corrupt or unsupported file cannot abort
// a sweep of thousands of tracks.
// ============================================================================

// What:     `package dev.monochromatic.musicplayer` declares which namespace
//           every name in this file belongs to. A "package" in Kotlin/Java is
//           a dotted folder-like grouping; other files using the same line can
//           call `measureAndCache` without an import, and files elsewhere
//           import it as `dev.monochromatic.musicplayer.measureAndCache`.
// Why:      Without this, the compiler would put these declarations in the
//           anonymous default package and the worker class could not find them.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword for this in TS — the directory + module system play this role.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` pulls in the `Context` type, the
//           Android object that represents "the app's handle to the system"
//           (resources, content providers, the file system). The import names
//           one type from the `android.content` package.
// Why:      `measureAndCache` needs a `Context` to resolve the track's content
//           URI through its provider for both fingerprinting and decoding.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Context } from "android/content";
// ```
import android.content.Context
import dev.monochromatic.musicplayer.core.MeasurePeakReading
import dev.monochromatic.musicplayer.core.measurePeakFromReply

// What:     `import android.net.Uri` pulls in `Uri`, Android's parsed
//           "uniform resource identifier" type (for example a
//           `content://media/...` or a SAF `content://.../document/...`
//           string, already split into scheme/authority/path).
// Why:      The function is asked to measure the track AT a given `Uri`; it is
//           the address of the audio bytes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net"; // think: a parsed URL
// ```
import android.net.Uri

// What:     `import android.util.Log` pulls in `Log`, Android's static logging
//           facility that writes to logcat (the device's system log buffer you
//           read with `adb logcat`). The import names the `Log` object itself,
//           and we call `Log.w(...)` (warning level) on it below.
// Why:      When a decode fails we want a breadcrumb in logcat naming the
//           offending track, without crashing the sweep.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util"; // Log.w ~ console.warn
// ```
import android.util.Log

// What:     `import kotlinx.coroutines.CancellationException` pulls in the
//           special exception type Kotlin coroutines THROW to unwind a
//           coroutine that has been cancelled. A "coroutine" is a suspendable
//           function (see `suspend` below); cancelling one works by throwing
//           this exception at the next suspension point.
// Why:      We catch all exceptions around the decode, but a
//           `CancellationException` means "the worker is being stopped on
//           purpose", which must be re-thrown rather than swallowed (see the
//           catch block below). Importing the type lets us name it in a
//           `catch (cancellation: CancellationException)`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CancellationException } from "kotlinx/coroutines"; // ~ AbortError
// ```
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher

// What: the IO threads, the blocking helper and the thread hop of coroutines.
// Why:  the calls into a provider block, and each is waited for with a limit off the decoding thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: await does all three jobs.
// ```
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import kotlinx.coroutines.withContext

// What: the JDK's thread safe map, here used for its set of keys.
// Why:  several sweep workers note unreached tracks at once.
//
// In TS you'd write (pseudocode):
// ```ts
// // Built in: Set
// ```
import java.util.concurrent.ConcurrentHashMap

// What:     `BitSet` is the JDK's row of true/false values, one bit each.
// Why:      Which places of the list have an exact peak.
//
// In TS you'd write (pseudocode):
// ```ts
// const bits = new Uint8Array(count);
// ```
import java.util.BitSet

// What:     `private const val SWEEP_TAG: String = "PeakSweep"` declares a
//           file-private compile-time constant string.
//           - `private` limits visibility to THIS file.
//           - `const` means the value is known at compile time and inlined at
//             every use site (only allowed for primitives and `String`).
//           - `val` is an immutable binding (cannot be reassigned), the
//             opposite of `var`.
//           - `: String` is the explicit type. Sibling the reader might
//             expect: `CharSequence` (a read-only character-sequence
//             interface that `String` implements); `String` is the concrete,
//             immutable, owned text type and the right choice for a literal tag.
// Why:      `Log.w` takes a "tag" first argument to group log lines; sharing
//           one named constant keeps every line from this sweep grep-able under
//           the same tag, and `const` means no per-call allocation.
//
// In TS you'd write (pseudocode):
// ```ts
// const SWEEP_TAG: string = "PeakSweep";
// ```
/**
 * Defines sweep tag value for this music-player component; the TypeScript-oriented notes above explain its
 * source and use.
 */
private const val SWEEP_TAG: String = "PeakSweep"

// What:     `enum class SweepOutcome { CACHED, MEASURED, UNFINGERPRINTABLE, FAILED }`
//           declares an enumeration: a closed type with exactly four named
//           constant values, used to report which branch of `measureAndCache`
//           ran. The four members (folding in the old per-value docs):
//           - `CACHED`: the cache already held a peak, so nothing was decoded.
//           - `MEASURED`: the track was decoded and a fresh peak was memoized
//             (the caller still owns flushing it to disk).
//           - `UNFINGERPRINTABLE`: no cache key could be derived (the provider
//             did not report a size), so the track is skipped; at playback it
//             falls back to unity (unchanged) gain.
//           - `FAILED`: the decode threw (unsupported or corrupt file); the
//             track is left uncached so a later pass or a foreground play can
//             retry it.
// Why:      The worker counts these outcomes to decide when to flush and to log
//           a useful summary; returning a typed value (not a bare boolean or
//           int) makes every caller handle each case explicitly.
// Gotcha:   A Kotlin `enum class` value is a real object (it has a `.name`,
//           `.ordinal`, can carry methods), not just a string the way the TS
//           union below is. Here we only ever compare identities, so the union
//           is a faithful stand-in.
//
// In TS you'd write (pseudocode):
// ```ts
// type SweepOutcome = "CACHED" | "MEASURED" | "UNFINGERPRINTABLE" | "FAILED";
// ```
/**
 * Defines sweep outcome type for this music-player component; the TypeScript-oriented notes above explain
 * its role.
 */
enum class SweepOutcome {
    /**
     * Defines cached case for this music-player state; the TypeScript-oriented notes above explain when it is
     * selected.
     */
    CACHED,

    /**
     * Defines measured case for this music-player state; the TypeScript-oriented notes above explain when it is
     * selected.
     */
    MEASURED,

    /**
     * Defines unfingerprintable case for this music-player state; the TypeScript-oriented notes above explain
     * when it is selected.
     */
    UNFINGERPRINTABLE,

    /**
     * Defines failed case for this music-player state; the TypeScript-oriented notes above explain when it is
     * selected.
     */
    FAILED,

    /** The file opened and has no sound; it is neither a failure nor measurable, and is not tried again. */
    NO_SOUND,

    /** Another folder was chosen while the track waited, so it is neither done nor failed. */
    SKIPPED,
}

// What:     `const val` is a number fixed when the program is built.
// Why:      How many songs one cache lookup carries across to Rust. A lookup for a page was the whole library when it
//           has no folders, so it is taken in runs: at 512 songs a run's arrays are some tens of kilobytes.
//
// In TS you'd write (pseudocode):
// ```ts
// const PEEK_BATCH = 512;
// ```
/** Songs one cache lookup of a sweep's planning carries. */
internal const val EXACT_PEEK_BATCH: Int = 512

// What:     `suspend fun exactPeaksByPage(context, library, wanted)` asks the cache, a run of songs at a time, which
//           wanted songs already have an exact peak. `peek` is the lookup, replaced by tests.
// Why:      The sweep skips rows the cache already holds exact. The list is in path order, so a run holds a folder's
//           songs together, as a page of it did.
//
// In TS you'd write (pseudocode):
// ```ts
// async function exactPeaksByPage(context, library: Track[], wanted: Set<string>, peek = readPagePeaks) {
//   const exact = new Uint8Array(library.length);
//   for (let from = 0; from < library.length; from = until) {
//     // until: at most PEEK_BATCH further, and no further than the run's storage unit
//     const run = library.slice(from, until);
//     if (!run.some((t) => wanted.has(t.uri))) continue;
//     for (const [uri, peak] of await peek(context, run)) if (peak.exact && wanted.has(uri)) exact[placeOf(uri)] = 1;
//   }
//   return addressesAt(exact);
// }
// ```
/**
 * Returns the URIs in [wanted] whose lookup already finds an exact peak, asking the cache for at most
 * [EXACT_PEEK_BATCH] songs of one storage unit at a time. The set holds a bit a song, not the addresses.
 */
suspend fun exactPeaksByPage(
    context: Context,
    library: List<Track>,
    wanted: Set<String>,
    peek: suspend (Context, List<Track>) -> Map<String, MeasurePeakReading> = TrackMeasures::readPagePeaks,
): Set<String> {
    if (library.isEmpty() || wanted.isEmpty()) {
        return emptySet()
    }
    /** The packed rows, when the library has them. */
    val rows: PackedTracks? = library.packedRows()
    /** Addresses by place, made when read. */
    val uris: List<String> = if (rows != null) PackedUris(rows) else library.map { track -> track.uri }
    /** Finds the place of an answered address. */
    val places = PlaceOfAddress(uris, rows)
    /** Places whose lookup found an exact peak. */
    val exact = BitSet(library.size)
    /** First place of the run to come. */
    var from = 0
    while (from < library.size) {
        /** One past the run's last place. */
        var until: Int = minOf(from + EXACT_PEEK_BATCH, library.size)
        if (rows != null) {
            /** The storage unit of the run's first song; one lookup answers for one unit. */
            val unit: String = rows.unitAt(from)
            /** One past the last song of that unit. */
            var same: Int = from + 1
            while (same < until && rows.unitAt(same) == unit) {
                same += 1
            }
            until = same
        }
        if ((from until until).any { place -> uris[place] in wanted }) {
            for ((uri, peak) in peek(context, runOfSongs(library, rows, from, until))) {
                if (peak.exact && uri in wanted) {
                    exact.set(places.of(uri))
                }
            }
        }
        from = until
    }
    return AddressesAt(uris, exact, places)
}

/** The songs from [from] up to [until], over the packed rows when there are some, so their facts are read from them. */
private fun runOfSongs(library: List<Track>, rows: PackedTracks?, from: Int, until: Int): List<Track> =
    if (rows == null) {
        library.subList(from, until)
    } else {
        LibraryRows(PackedTracks(rows.rows, rows.order.copyOfRange(from, until)))
    }

// What:     `suspend fun measureAndCache(context: Context, uri: Uri): SweepOutcome`
//           declares a function. Piece by piece:
//           - `suspend` marks it a COROUTINE: a function that may pause itself
//             (at an `await`-like point) and resume later without blocking the
//             thread. Only other `suspend` functions (or a coroutine builder)
//             may call it. Both helpers it calls (`TrackFingerprint.of`,
//             `warmTrack`) are themselves `suspend`, which is why this one must be too.
//           - `fun measureAndCache` is the name.
//           - `context: Context` is the first parameter: the app's system
//             handle, used to resolve the URI's provider.
//           - `uri: Uri` is the second parameter: the address of the track to
//             measure.
//           - `: SweepOutcome` is the return type: one of the four enum values
//             above, telling the caller which branch ran.
// Why:      This is the one entry point a worker (or the foreground path) calls
//           per track; returning the outcome lets the caller drive its
//           accounting and flush cadence.
// Gotcha:   Unlike TS `async`, calling a `suspend` function does NOT eagerly
//           return a promise you can ignore; it can only run inside a coroutine
//           scope, and cancelling that scope unwinds it via the
//           `CancellationException` imported above.
//
// In TS you'd write (pseudocode):
// ```ts
// async function measureAndCache(
//   context: Context,
//   uri: Uri,
// ): Promise<SweepOutcome> { ... }
// ```
/**
 * Measures one track's true peak (decoding on [dispatcher]) and memoizes it, short-circuiting when
 * the fingerprint is already cached. Default [dispatcher] is the single low-priority thread the
 * background upkeep worker uses; the foreground initial sweep passes [foregroundSweepDispatcher] for
 * parallel default-priority decode. Returns which branch ran so the caller drives its flush cadence.
 */
suspend fun measureAndCache(
    context: Context,
    uri: Uri,
    dispatcher: CoroutineDispatcher = sweepDecodeDispatcher,
): SweepOutcome = unlessVolumeLeft(uri.toString()) {
    onlyAReadFileFails(
        uri = uri.toString(),
        wasReadWhole = { withContext(Dispatchers.IO) { fileWasReadWhole(context, uri) } },
    ) { measureOnAMountedVolume(context, uri, dispatcher) }
}

/**
 * Tracks the app did not get at in this process. They are tried again at the next pass, and their being new to
 * the ledger does not have the files that could not be decoded tried again with them.
 */
internal object UnreachedTracks {
    /** Their addresses. */
    private val uris: MutableSet<String> = ConcurrentHashMap.newKeySet()

    /** Notes [uri] as not reached. */
    fun add(uri: String) {
        uris.add(uri)
    }

    /** Forgets [uri], which was reached. */
    fun remove(uri: String) {
        uris.remove(uri)
    }

    /** Whether [uri] was not reached at its last try. */
    fun has(uri: String): Boolean = uri in uris
}

/**
 * Measures with [measure] and lets [SweepOutcome.FAILED] stand only for a file that [wasReadWhole] finds
 * readable now. A file that was not reached is skipped: nothing is noted against it and nobody is told of it.
 */
internal suspend fun onlyAReadFileFails(
    uri: String,
    wasReadWhole: suspend () -> Boolean,
    measure: suspend () -> SweepOutcome,
): SweepOutcome {
    /** What the measuring came to. */
    val outcome: SweepOutcome = try {
        measure()
    } catch (unreached: FileNotReached) {
        Log.w(SWEEP_TAG, "$uri was not reached; a later pass tries it again", unreached)
        UnreachedTracks.add(uri)
        return SweepOutcome.SKIPPED
    }
    if (outcome == SweepOutcome.FAILED && !wasReadWhole()) {
        UnreachedTracks.add(uri)
        return SweepOutcome.SKIPPED
    }
    UnreachedTracks.remove(uri)
    return outcome
}

/**
 * Measures with [measure] unless the card or drive of [uri] is leaving, and calls a failure that such a leaving fell
 * into skipped: the file is not broken, so nobody is told it is.
 */
internal suspend fun unlessVolumeLeft(uri: String, measure: suspend () -> SweepOutcome): SweepOutcome {
    if (LeavingVolumes.isAway(uri)) {
        return SweepOutcome.SKIPPED
    }
    /** Announcements for this volume before the measuring. */
    val before: Long = LeavingVolumes.departuresOf(uri)
    /** What the measuring came to. */
    val outcome: SweepOutcome = measure()
    /** Whether it says something against the file. */
    val failed: Boolean = outcome == SweepOutcome.FAILED || outcome == SweepOutcome.UNFINGERPRINTABLE
    return if (failed && LeavingVolumes.departuresOf(uri) != before) SweepOutcome.SKIPPED else outcome
}

/** The measuring itself, for a track whose volume was mounted when it began. */
private suspend fun measureOnAMountedVolume(
    context: Context,
    uri: Uri,
    dispatcher: CoroutineDispatcher,
): SweepOutcome {
    // A folder that holds its own levels is measured into its file instead.
    MusicFolderMeasuring.sweepOne(context, uri, dispatcher)?.let { outcome -> return outcome }
    // What:     `val key: String = TrackFingerprint.of(context, uri) ?: return SweepOutcome.UNFINGERPRINTABLE`
    //           does four things on one line:
    //           - `TrackFingerprint.of(context, uri)` calls the fingerprint
    //             helper, which returns a NULLABLE `String?` (the cache key, or
    //             `null` when the provider reports no size so no stable key can
    //             be built).
    //           - `?:` is Kotlin's ELVIS operator: "if the left side is
    //             non-null, use it; otherwise evaluate the right side". It is
    //             the null-fallback idiom that exists because Kotlin
    //             distinguishes `String` (never null) from `String?` (maybe
    //             null).
    //           - the right side is itself `return SweepOutcome.UNFINGERPRINTABLE`,
    //             so a null key early-returns the whole function with that
    //             outcome.
    //           - `val key: String` (note: non-nullable `String`, NOT
    //             `String?`) therefore always holds a real key past this line;
    //             the compiler knows it cannot be null because the null branch
    //             already returned. Sibling type the reader might expect:
    //             `String?`; we annotate the non-nullable `String` precisely to
    //             prove "from here on, key is present".
    // Why:      No fingerprint means we cannot key the cache for this track, so
    //           we stop immediately and report `UNFINGERPRINTABLE` instead of
    //           pointlessly decoding something we could never cache.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const maybeKey = await TrackFingerprint.of(context, uri); // string | null
    // if (maybeKey == null) return "UNFINGERPRINTABLE";
    // const key: string = maybeKey;
    // ```
    /**
     * Defines key value for this music-player component; the TypeScript-oriented notes above explain its source
     * and use.
     */
    // The size and time come from the track's provider, so the question has the limit of any other.
    val meta: TrackFingerprint.CacheMeta = withContext(Dispatchers.IO) {
        LimitedProviderCalls.call(uri.toString()) { runBlocking { TrackFingerprint.metaOf(context, uri) } }
    } ?: return SweepOutcome.UNFINGERPRINTABLE
    // What:     A track whose exact peak is already cached is answered before its file is opened.
    // Why:      `nativeWarmTrack` would skip it too, but only after Kotlin had opened the file for it, and behind
    //           a cloud provider or over MTP an opening can fetch the whole file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if ((await peekPeak(meta))?.exact) return "CACHED";
    // ```
    if (cachedPeakOf(context, meta)?.exact == true) {
        return SweepOutcome.CACHED
    }
    // What:     `val peak: Float = try {` begins assigning the measured peak.
    //           Two concepts:
    //           - `: Float` is the explicit type. `Float` is a 32-bit IEEE-754
    //             single-precision floating-point number. Sibling the reader
    //             might expect: `Double`, the 64-bit double-precision type
    //             (which is what a bare TS `number` actually is). We use
    //             `Float`, not `Double`, because the audio sample pipeline and
    //             the on-disk cache store peaks as 32-bit floats; widening to
    //             `Double` here would just force a narrowing conversion back
    //             when caching and waste precision the source never had.
    //           - in Kotlin `try { ... } catch ... ` is an EXPRESSION: the
    //             whole try/catch evaluates to a value (the last expression of
    //             whichever branch runs) and we assign it to `peak`.
    // Why:      We want the decoded peak if the decode succeeds, but we also
    //           need to turn certain failures into a control-flow outcome; an
    //           expression-shaped try lets us produce `peak` OR return early,
    //           all in one binding.
    // Gotcha:   This is the big difference from TS. In TS `try/catch` is a
    //           STATEMENT, not an expression, so you cannot write
    //           `const peak = try {...}`. You must declare `let peak` first and
    //           assign inside the branches.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // try {
    // ```
    val gain: Float = try {
        // What:     `warmTrack(context, uri, fingerprint, dispatcher)` runs the native warming
        //           resolve: it full-scans the track to an EXACT decision and caches it (skipping
        //           already-exact tracks), returning the gain. The returned gain is DISCARDED here
        //           (the sweep only warms the cache), so this is a statement, not a bound value.
        // Why:      This is the expensive work we only reach when the track is not already exact:
        //           decode the track and cache its exact decision natively.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   await warmTrack(context, uri, fingerprint, dispatcher);
        // ```
        warmTrack(context, uri, meta, dispatcher)
    } catch (cancellation: CancellationException) {
        // What:     `throw cancellation` re-throws the caught cancellation
        //           exception unchanged. `cancellation` is the value bound by
        //           the `catch (cancellation: CancellationException)` clause
        //           just above.
        // Why:      A cancellation is NOT a decode failure; it means the worker
        //           is being stopped on purpose. Swallowing it would break
        //           structured concurrency (the coroutine machinery relies on
        //           the exception propagating to actually stop), so we must let
        //           it keep unwinding.
        // Gotcha:   Catch-all `catch (e: Exception)` in Kotlin would also catch
        //           cancellations; this dedicated earlier clause exists solely
        //           to rescue and rethrow them before the broad catch below
        //           swallows everything.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // } catch (cancellation) {
        //   if (cancellation instanceof CancellationException) throw cancellation;
        // ```
        throw cancellation
    } catch (unreached: FileNotReached) {
        // Not a failure of the file; `onlyAReadFileFails` answers for it.
        throw unreached
    } catch (expectedFailure: Exception) {
        // What:     `Log.w(SWEEP_TAG, "true-peak measure failed for $uri; leaving it uncached", expectedFailure)`
        //           writes a WARNING-level logcat line. Arguments:
        //           - `SWEEP_TAG` is the shared tag constant.
        //           - the second argument is the message, where `$uri` is
        //             Kotlin STRING INTERPOLATION: `$uri` is replaced by the
        //             URI's text inline (the `$name` form splices a simple
        //             variable; `${expr}` would splice an expression).
        //           - `failure` is the caught exception, passed as the optional
        //             throwable argument so logcat prints its stack trace.
        // Why:      Leave a breadcrumb naming the bad track without crashing the
        //           sweep, so one unsupported or corrupt file is visible but
        //           non-fatal.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   console.warn(`true-peak measure failed for ${uri}; leaving it uncached`, expectedFailure);
        // ```
        Log.w(SWEEP_TAG, "true-peak measure failed for $uri; leaving it uncached", expectedFailure)
        // What:     `return SweepOutcome.FAILED` exits the function (out of the
        //           catch block, out of the whole `try` expression) with the
        //           "decode threw" outcome. `SweepOutcome.FAILED` selects that
        //           enum member.
        // Why:      Report the failure to the caller and, by returning instead
        //           of producing a `peak`, deliberately leave this track
        //           uncached so a later pass or a foreground play can retry it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        //   return "FAILED";
        // ```
        return SweepOutcome.FAILED
    }
    if (gain.isNaN()) {
        return SweepOutcome.NO_SOUND
    }
    // What:     The native warm call never reports a decode failure; it falls back to a safe gain and caches nothing
    //           exact.
    // Why:      D113: a file that cannot be decoded is retried and reported once, so the sweep asks the cache
    //           whether an exact peak exists now and counts the track as failed when it does not.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (!(await peekPeak(fingerprint))?.exact) return SweepOutcome.FAILED;
    // ```
    /** The peak now cached for the track, or null when the decode left none. */
    val cached: MeasurePeakReading? = cachedPeakOf(context, meta)
    if (cached?.exact != true) {
        Log.w(SWEEP_TAG, "true-peak measure left no exact peak for $uri; the file could not be decoded")
        return SweepOutcome.FAILED
    }
    // What:     `return SweepOutcome.MEASURED` exits with the "warmed" outcome. The native side
    //           already cached the decision (no Kotlin `PeakCacheStore.put` and no flush), so there
    //           is nothing to persist here.
    // Why:      Tell the caller this track was warmed. Note the outcome no longer distinguishes a
    //           freshly-decoded track from one the native side skipped as already-exact; that
    //           distinction now lives in Rust and is not surfaced to Kotlin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return "MEASURED";
    // ```
    return SweepOutcome.MEASURED
}

/** The peak the private cache holds for one track, or null when it holds none; no file is opened. */
private fun cachedPeakOf(context: Context, meta: TrackFingerprint.CacheMeta): MeasurePeakReading? =
    measurePeakFromReply(PrivateCacheCalls.peekOne(context, meta))

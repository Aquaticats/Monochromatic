// What:     `package dev.monochromatic.musicplayer` declares the namespace this file's
//           declarations belong to. This file is compiled with the app's main source set and
//           declares the JNI functions implemented by the packaged native library.
// Why:      Keeps `NativeBridge` in the same package as `RustEngine` and the shared code that
//           call into it.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword — file path is the module.
// ```
package dev.monochromatic.musicplayer

import dev.monochromatic.musicplayer.core.TemplateSnapshot

// =============================================================================
// File summary (folds in the old comment's domain content)
// =============================================================================
//
// `NativeBridge` is the app's thin Kotlin FACADE over the native engine shared library
// (`.so`, built from Rust via cargo-ndk). Every function here is `external`: it has NO
// Kotlin body; its implementation lives in the native library and is linked at load through
// JNI (Java Native Interface, the bridge between JVM code and native code).
//
// Two groups of functions are declared:
//   - SMOKE-TEST probes that proved the cargo-ndk -> JNI toolchain on device: `nativePing`,
//     `nativeOpusSelfTest`, `nativeDecoderSelfTest`, the decode benchmarks, and
//     `nativeOutputLatencyProbe`.
//   - the REAL surface: the `nativeEngine*` create/load/transport/query/release calls `RustEngine`
//     drives, and the decision-service calls `TruePeakGain`, `RustEngine` and the sweep make.
//
// `handle: Long` everywhere is an OPAQUE number the Rust side maps to a living engine (or to
// none once released); `fd: Int` is a borrowed file descriptor. The JVM never dereferences
// either; it just passes them back to the native side. Integer return codes follow the
// convention `0` = success, negative = error.

// What:     `object NativeBridge { ... }` declares a SINGLETON OBJECT named `NativeBridge`:
//           Kotlin creates exactly one instance, with no constructor to call. Members are
//           reached as `NativeBridge.nativePing()`, like static methods on a namespace.
// Why:      The native bridge is global, stateless glue (the engine state lives behind the
//           native `handle`, not in this object); a singleton `object` is Kotlin's "static
//           namespace" with one shared instance.
// Gotcha:   `object X { }` here is a TYPE DECLARATION creating one global instance, not the
//           `object : Interface { }` expression used elsewhere for anonymous instances.
//
// In TS you'd write (pseudocode):
// ```ts
// export const NativeBridge = {
//   // ...native function declarations as members...
// };
// ```
/**
 * Defines native bridge object for this music-player component; the TypeScript-oriented notes above explain its
 * shared role.
 */
object NativeBridge {
    /** Returns one template kind's label, default text and field triples from the shared row-templates crate. */
    external fun nativeTemplateKindInfo(kind: Int): Array<String>

    /** Returns one template editor state's whole derived snapshot from the shared row-templates crate. */
    external fun nativeTemplateEditorSnapshot(
        text: String,
        kind: Int,
        lastTrackRows: String,
        lastPlaying: String,
        titles: Array<String>,
        files: Array<String>,
        exts: Array<String>,
        folders: Array<String>,
        paths: Array<String>,
        lengths: DoubleArray,
        lengthPresent: ByteArray,
        peaks: Array<String>,
        places: IntArray,
        placePresent: ByteArray,
        totals: IntArray,
        totalPresent: ByteArray,
        selectionEnd: Int,
        focused: Boolean,
    ): TemplateSnapshot?

    /** Evaluates a track rows template over a batch of tracks and returns one trimmed line per row. */
    external fun nativeTemplateRowLines(
        template: String,
        paths: Array<String>,
        folders: Array<String>,
        lengths: DoubleArray,
        lengthPresent: ByteArray,
        peakDbtps: DoubleArray,
        peakPresent: ByteArray,
        peakExact: ByteArray,
        unplayable: ByteArray,
    ): Array<String>?

    /** Evaluates one template for one track and returns `S` plus its shown text or `R` when refused. */
    external fun nativeTemplateEvaluate(
        template: String,
        playing: Boolean,
        title: String,
        file: String,
        ext: String,
        folder: String,
        path: String,
        lengthPresent: Boolean,
        length: Double,
        peakPresent: Boolean,
        peak: String,
        placePresent: Boolean,
        place: Int,
        totalPresent: Boolean,
        total: Int,
    ): String?

    /** Tells whether a caret offset lies inside one of a template's formulas. */
    external fun nativeTemplateInsideFormula(text: String, caret: Int): Boolean

    /** Fit a pair of labels synchronously on the thread that owns the Compose text measurer. */
    external fun nativeHeading(
        host: Any,
        folder: String,
        title: String,
        width: Int,
        gap: Int,
        em: Float,
    ): Boolean

    /** Makes the native owner of a music folder over a MusicFolderCache; returns its number, or 0. */
    external fun nativeMusicFolderCacheCreate(store: Any): Long

    /** Closes the owner with this number; safe during any other call and safe twice. */
    external fun nativeMusicFolderCacheRelease(handle: Long)

    /** Waits for the owner's next answer, or returns null when none can come. */
    external fun nativeMusicFolderEvent(handle: Long): MusicFolderEventResult?

    /** Starts gathering the files of one walk; returns the address they are gathered at. */
    external fun nativeMusicFolderNewLookFiles(): Long

    /** Adds a run of files to those gathered at [files]; times are in nanoseconds since 1970. */
    external fun nativeMusicFolderAddLookFiles(
        files: Long,
        paths: Array<String>,
        sizes: LongArray,
        times: LongArray,
    ): Boolean

    /** Frees gathered files that are not sent. */
    external fun nativeMusicFolderDropLookFiles(files: Long)

    /** Sends the files gathered at [files] as one walk, and takes them. */
    external fun nativeMusicFolderLook(handle: Long, files: Long, ended: Boolean)

    /** Asks the owner to write what waits. */
    external fun nativeMusicFolderFlush(handle: Long)

    // What:     `external fun` names a function written in Rust.
    // Why:      every file the calling thread opens to measure is then read in turns, behind the playing song.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeGiveWayOnThisThread(): void;
    // ```
    /** Has every file the calling thread opens to measure read in turns, behind the playing song. */
    external fun nativeGiveWayOnThisThread()

    /** Measures an open file without touching any cache. */
    // What:     `external fun` names a function written in Rust; `DoubleArray?` may be null.
    // Why:      measures an open file without touching any cache: gain, kind, peak, seconds, then the content
    //           identity in four 32-bit parts from the highest, each NaN when the file could not be read for it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeMeasureTrack(fd: number, name: string, size: number, full: boolean): number[] | null;
    // ```
    external fun nativeMeasureTrack(fd: Int, name: String, size: Long, full: Boolean): DoubleArray?

    /**
     * Keeps a level the music folder refused in the private cache, which names the file by the content identity the
     * measuring handed over in two halves; no file is opened.
     */
    external fun nativeStoreMeasured(
        handle: Long,
        contentHigh: Long,
        contentLow: Long,
        unit: String,
        folder: String,
        name: String,
        size: Long,
        mtimeNs: Long,
        gain: Float,
        kind: Byte,
        measuredPeak: Float,
        durationSeconds: Double,
    )

    /** Sends one measured level to be written at the next flush. */
    external fun nativeMusicFolderRecordMeasured(
        handle: Long,
        trackUri: String,
        sizeBytes: Long,
        timeNanos: Long,
        durationSeconds: Double,
        gain: Float,
        measuredPeak: Float,
        kind: Byte,
    )

    /** Sends the last track and position, with the caller's time in nanoseconds since 1970. */
    external fun nativeMusicFolderWriteListeningState(
        handle: Long,
        trackUri: String,
        positionSeconds: Double,
        writtenAtNanos: Long,
    )

    /** Queues music-folder levels into the cache service's gain table. */
    external fun nativeSetMusicFolderLevels(
        handle: Long,
        uris: Array<String>,
        gains: FloatArray,
        kinds: ByteArray,
    )

    /** Queues removal of music-folder levels the look found changed. */
    external fun nativeForgetMusicFolderLevels(
        handle: Long,
        uris: Array<String>,
    )

    /** Creates one shared broken-keystore notice decider and returns its opaque handle. */
    external fun nativeKeystoreNoticeCreate(): Long

    /** Releases a decider handle returned by [nativeKeystoreNoticeCreate]. */
    external fun nativeKeystoreNoticeRelease(handle: Long)

    /** Applies one encoded event at [nowMs] and returns the packed five-flag decision. */
    external fun nativeKeystoreNoticeObserve(handle: Long, eventKind: Int, detail: Int, nowMs: Long): Int

    /** Re-evaluates the decider at [nowMs] and returns the packed five-flag decision. */
    external fun nativeKeystoreNoticeDecide(handle: Long, nowMs: Long): Int

    /** Returns the shared notice delay in milliseconds for the Kotlin timer. */
    external fun nativeKeystoreNoticeDelayMs(): Long

    // What:     `init { loadPlayerLibrary() }` is an INITIALIZER BLOCK that
    //           runs once when the object is first used. `System.loadLibrary("musicplayer_native")`
    //           asks the JVM to load the native shared library named `libmusicplayer_native.so`
    //           (the `lib` prefix and `.so` suffix are added by the platform), wiring up the
    //           `external` functions below to their native implementations.
    // Why:      The `external` functions cannot be called until their native library is loaded;
    //           doing it in `init` guarantees the load happens before any bridge call.
    // Gotcha:   `System.loadLibrary` takes the library's SHORT name (`musicplayer_native`), not
    //           the on-disk filename; the platform expands it to `libmusicplayer_native.so`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // const native = loadNativeAddon("musicplayer_native"); // must run before any call below
    // ```
    init {
        loadPlayerLibrary()
    }

    // What:     `external fun nativePing(): Int` declares a function with NO Kotlin body (the
    //           `external` keyword): its implementation is in the native library, linked via JNI.
    //           It takes no arguments and returns an `Int` (32-bit signed integer).
    // Why:      Smoke test: the simplest possible round-trip proving the JVM can call into the
    //           native library at all.
    // Gotcha:   `external` means "implemented elsewhere (native code)"; calling it before the
    //           library is loaded would crash. A TS reader should picture an FFI/native import.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativePing(): number; // implemented in the native addon
    // ```
    /**
     * Defines native ping behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    external fun nativePing(): Int

    // What:     `external fun nativeOpusSelfTest(): Int` is a JNI native function (no Kotlin body)
    //           taking no args and returning an `Int` result/status code.
    // Why:      Smoke test: decode a complete Opus silence packet through Rust and report
    //           a pass/fail code.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeOpusSelfTest(): number;
    // ```
    /**
     * Defines native opus self test behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeOpusSelfTest(): Int

    // What: Run the shared decoder on a synthetic WAVE file in the loaded JNI library.
    // Why: A working native link must produce actual sample values on the device.
    // In TypeScript, `declare function nativeDecoderSelfTest(): number`.
    /** Returns one when the embedded decoder returns the expected samples. */
    external fun nativeDecoderSelfTest(): Int

    // What:     `external fun nativeDecodeBenchmark(path: String): Double` is a JNI native function
    //           taking a `String` file `path` and returning a `Double` (64-bit float). Sibling
    //           `Float` (32-bit) is declined because a benchmark duration/throughput wants the
    //           wider precision.
    // Why:      Smoke test: decode the file at `path` natively and return a timing/throughput
    //           figure for diagnosing the native decoder path.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeDecodeBenchmark(path: string): number;
    // ```
    /**
     * Defines native decode benchmark behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeDecodeBenchmark(path: String): Double

    // What:     `external fun nativeDecodeFdBenchmark(fd: Int): Double` is a JNI native function
    //           taking a file descriptor `fd` (an `Int`, 32-bit) and returning a `Double` timing.
    // Why:      Smoke test: like `nativeDecodeBenchmark` but decoding from an already-open file
    //           descriptor (the `content://` path), which is how the app actually opens media.
    // Gotcha:   `fd` is a raw OS file descriptor (an `Int`), not a path or handle; the native side
    //           reads from it directly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeDecodeFdBenchmark(fd: number): number;
    // ```
    /**
     * Defines native decode fd benchmark behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeDecodeFdBenchmark(fd: Int): Double

    // What:     `external fun nativeOutputLatencyProbe(): Double` is a JNI native function returning
    //           a `Double` (64-bit) latency figure.
    // Why:      Smoke test: measure the native AAudio output path's latency for diagnostics.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeOutputLatencyProbe(): number;
    // ```
    /**
     * Defines native output latency probe behavior for this music-player component; the TypeScript-oriented
     * notes above explain its call shape and effects.
     */
    external fun nativeOutputLatencyProbe(): Double

    // What:     `external fun nativeTruePeakServiceCreate(dbPath: String): Long` opens the native
    //           true-peak decision service backed by the shared `DecisionCache` at `dbPath`, returning
    //           an opaque handle (`Long`), or `0` on failure.
    // Why:      The service owns the SQLite-backed cache and the shared policy; Kotlin creates one at
    //           startup with its app-private `decisions.db` path and passes the handle to the
    //           resolve/warm calls below.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeTruePeakServiceCreate(dbPath: string): bigint; // 0 = failure
    // ```
    /**
     * Opens the native encrypted true-peak cache service with the keystore answer from [PeakCacheKeystore].
     */
    external fun nativeTruePeakServiceCreate(
        cacheRoot: String,
        keystoreKind: Int,
        keystoreSecret: ByteArray?,
    ): Long

    /**
     * Opens the native encrypted true-peak cache service with a quiet keystore loader it calls on worker threads.
     *
     * @param cacheRoot absolute path of the encrypted peak-cache directory
     * @param loader quiet keystore loader the native service calls on worker threads
     * @param memoryLimitMegabytes initial whole-MB limit, or 0 for Automatic
     */
    external fun nativeTruePeakServiceCreateWithKeystore(
        cacheRoot: String,
        loader: PeakKeystoreLoader,
        memoryLimitMegabytes: Int,
    ): Long

    /**
     * Flushes all queued mutations and unsaved records to disk.
     */
    external fun nativeTruePeakFlush(handle: Long)

    /**
     * Seals selected-track bytes under the working generation's secret, or null if unavailable.
     */
    external fun nativeSealSelected(handle: Long, plaintext: ByteArray): ByteArray?

    // What:     `nativeAwaitUnlocked` blocks the calling worker until the cache unlocks or its key store settles.
    // Why:      a held list of a folder that does not hold its own facts file is sealed on a worker thread after the
    //           folder's write failed, which may race the cache's own keystore answer.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeAwaitUnlocked(handle: bigint): boolean;
    // ```
    /**
     * Waits on this worker thread until the cache unlocks or its keystore settles, and returns whether it unlocked.
     */
    external fun nativeAwaitUnlocked(handle: Long): Boolean

    // What:     `external fun nativeOpenSelectedState(handle: Long, sealed: ByteArray, waitForUnlock: Boolean):
    //           ByteArray?` opens sealed selected-track bytes and answers one tagged byte array instead of a nullable
    //           plaintext, so a cache that is still locked is told apart from a selection no secret opens.
    // Why:      a Play request that finds the saved selection locked waits for the unlock and resumes the track,
    //           while "nothing saved" must stay a different answer all the way from this call.
    // Gotcha:   The first byte is the wire tag: `0` unusable, `1` locked for now, `2` opened with the plaintext after
    //           it; Rust writes it at `selected_open_bytes` in `rust/src/service_jni.rs`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeOpenSelectedState(handle: bigint, sealed: Uint8Array, waitForUnlock: boolean): Uint8Array;
    // ```
    /**
     * Opens sealed selected-track bytes, answering tagged bytes: `0` unusable, `1` locked for now, or `2` followed by
     * the plaintext; with [waitForUnlock] true the call blocks until the cache unlocks or the keystore settles.
     *
     * @param handle native cache service handle
     * @param sealed sealed selected-track bytes read from the session store
     * @param waitForUnlock whether to hold the reply until the cache unlocks or the keystore settles
     */
    external fun nativeOpenSelectedState(
        handle: Long,
        sealed: ByteArray,
        waitForUnlock: Boolean,
    ): ByteArray?

    // What:     `external fun nativeTruePeakServiceRelease(handle: Long)` closes the service, stopping
    //           its cache thread. No-op for the `0` handle.
    // Why:      Release the one service on shutdown so the actor thread and connection are reclaimed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeTruePeakServiceRelease(handle: bigint): void;
    // ```
    /**
     * Releases the native true-peak decision service handle, stopping its cache thread.
     */
    external fun nativeTruePeakServiceRelease(handle: Long)

    // What:     `external fun` declares a function written in the native library.
    // Why:      A view's files go across in runs, gathered on the native side: one call with an array for all of
    //           them made an object for every song on the Java heap. The number is the address of what is gathered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeNewViewRows(): bigint;
    // ```
    /** Starts gathering one view's files; end it with [nativeRegisterViewRows] or [nativeDropViewRows]. */
    external fun nativeNewViewRows(): Long

    /** Adds one run of files; false, with nothing added, when the arrays differ in length. */
    external fun nativeAddViewRows(
        rows: Long,
        folders: Array<String>,
        names: Array<String>,
        sizes: LongArray,
        mtimes: LongArray,
        uris: Array<String>,
        pages: Array<String>,
    ): Boolean

    /** Forgets gathered files that are not registered. */
    external fun nativeDropViewRows(rows: Long)

    /**
     * Registers one Android unit view from its gathered files, which this call takes whatever it answers, and
     * attempts unlock through its time and Opus locks.
     */
    external fun nativeRegisterViewRows(
        handle: Long,
        rows: Long,
        unit: String,
        opener: PeakCacheFileOpener,
        walkFollows: Boolean,
    ): Boolean

    /** Tells the native actor an unseen folder walk ended, opened, failed or was cancelled. */
    external fun nativeWalkEnded(handle: Long, unit: String)

    // What:     `external fun nativeReportFolderFiles(...)` hands one finished folder's files
    //           (names, sizes, modification times) to the native cache actor without waiting.
    // Why:      The actor can try that folder's time locks while the library is still being listed,
    //           so the cache opens early; it returns true when the cache is already open.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeReportFolderFiles(handle: bigint, scanId: bigint, folder: string,
    //   names: string[], sizes: bigint[], mtimes: bigint[]): boolean;
    // ```
    /**
     * Reports one finished folder's files for an early time-lock attempt; returns true when the cache is open.
     */
    external fun nativeReportFolderFiles(
        handle: Long,
        scanId: Long,
        folder: String,
        names: Array<String>,
        sizes: LongArray,
        mtimes: LongArray,
    ): Boolean

    /**
     * Appends locks for one registered Android unit view after the view's lookups finish.
     */
    external fun nativeFinishViewLookups(handle: Long, unit: String)

    // What:     `external fun nativeResolveGain(handle: Long, fd: Int, fingerprint: Long): Float`
    //           resolves the FOREGROUND normalization gain for the current track: a cache hit returns
    //           its stored gain, a miss decodes the `fd` (probe-or-full per the shared policy), caches
    //           the decision, and returns its gain. NEVER negative: any error falls back to the
    //           safe -3 dB unknown-level start gain.
    // Why:      The gain math and the cache now live natively, so Kotlin no longer computes gain or
    //           stores peaks; it just applies whatever gain this returns.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeResolveGain(handle: bigint, fd: number, fingerprint: bigint): number;
    // ```
    /**
     * Resolves the foreground normalization gain for a track, caching the decision encrypted natively.
     */
    external fun nativeResolveGain(
        handle: Long,
        fd: Int,
        unit: String,
        folder: String,
        name: String,
        size: Long,
        mtimeNs: Long,
    ): Float

    // What:     `external fun nativeWarmTrack(handle: Long, fd: Int, fingerprint: Long): Float` is the
    //           BACKGROUND warming call: it full-scans a track to an EXACT decision and caches it,
    //           skipping tracks already cached exactly. Returns the gain (unused for playback).
    // Why:      Warming upgrades probe estimates to exact cached gains over idle time; the native
    //           cache's exact-over-probe precedence keeps the exact decision.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeWarmTrack(handle: bigint, fd: number, fingerprint: bigint): number;
    // ```
    /**
     * Warms a track: full-scans to an exact decision and caches it encrypted, skipping already-exact tracks.
     */
    external fun nativeWarmTrack(
        handle: Long,
        fd: Int,
        unit: String,
        folder: String,
        name: String,
        size: Long,
        mtimeNs: Long,
    ): Float

    // What:     `external fun nativeTruePeakSynthetic(samples: FloatArray, channels: Int): Float` is a
    //           TEST-ONLY JNI native function (no Kotlin body). It takes an in-memory `FloatArray` of
    //           interleaved `f32` PCM (`samples`) and the `channels` interleave width (`Int`), and
    //           returns the measured true peak (`Float`, 32-bit, matching the sample domain). Sibling
    //           `nativeWarmTrack` takes a file DESCRIPTOR and decodes; this one bypasses the
    //           decoder so a caller can hand it a KNOWN signal.
    // Why:      The instrumented test (`NativeBridgeTest`) cannot assert a known golden peak through
    //           the decode path (that needs a real encoded file). This entry feeds a synthetic signal
    //           with a known inter-sample peak straight into the production `TruePeakMeter` so the test
    //           verifies the SAME native true-peak path on the real device. It is NOT called by
    //           production code.
    // Gotcha:   A negative return is a JNI read-error sentinel (`-1.0`); a real peak is `>= 0.0`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeTruePeakSynthetic(samples: Float32Array, channels: number): number; // <0 = error
    // ```
    /**
     * Defines native true peak synthetic behavior for this music-player component; the TypeScript-oriented
     * notes above explain its call shape and effects.
     */
    external fun nativeTruePeakSynthetic(samples: FloatArray, channels: Int): Float

    // What:     `external fun nativeFingerprint(path: String, size: Long, mtimeNanos: Long): Long`
    //           is a JNI native function (no Kotlin body). It takes the track `path` text, its `size`
    //           in bytes, and its modified-time `mtimeNanos` in nanoseconds (both `Long`, 64-bit
    //           signed; sibling `Int` is 32-bit, too narrow for nanosecond timestamps), and returns
    //           the raw `u64` cache key as a `Long` (bit-cast), which `nativeResolveGain`/
    //           `nativeWarmTrack` take.
    // Why:      The cache fingerprint (XXH3-64, shared with the desktop through `truepeak-core`) is
    //           computed natively (src/fingerprint.rs) and reached here. Both flavors call the SAME
    //           `track_fingerprint` function, and the shared `DecisionCache` keys on the `u64`
    //           directly, so no hex-string round-trip is needed.
    // Gotcha:   `size`/`mtimeNanos` are passed as signed `Long` but treated as unsigned native-side
    //           (sizes/timestamps are never negative); the returned `Long` is an opaque key, not a
    //           number to interpret.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeFingerprint(path: string, size: bigint, mtimeNanos: bigint): bigint;
    // ```
    /**
     * Computes the opaque native cache-key fingerprint for a track, returned as a Long.
     */
    external fun nativeFingerprint(path: String, size: Long, mtimeNanos: Long): Long

    // What:     `external fun nativePeekPeak(handle: Long, fingerprint: Long): FloatArray?` reads the cached true
    //           peak of one track without starting a measurement. The reply holds three floats: the peak in dBTP
    //           (negative infinity for silence), the kind code (1 for an exact full scan, 0 for a sampled
    //           estimate), then the length in seconds.
    //           It is null when no decision is cached for the fingerprint, or the handle is null.
    // Why:      The track rows and the details menu show a peak only when it is already known, so the read must
    //           never decode a file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativePeekPeak(handle: bigint, fingerprint: bigint): Float32Array | null;
    // ```
    /**
     * Reads the cached true peak and its kind for a track, or null when none is cached.
     */
    external fun nativePeekPeak(
        handle: Long,
        unit: String,
        folder: String,
        name: String,
        size: Long,
        mtimeNs: Long,
    ): FloatArray?

    // What:     `external fun nativePeekPeaks(...)` reads the cached true peak of every track of one page in one call.
    //           The arrays hold the page rows in page order; the reply holds three floats per row, the peak in dBTP
    //           (NaN when none is cached), the kind code (1 exact, 0 sampled) and the length in seconds, then one
    //           trailing float
    //           (1 when the page fit one read, 0 when it did not). `screenStart` and `screenCount` name the rows on
    //           screen, or both are negative when the caller wants the whole page.
    // Why:      One call carries the page's tracks across JNI, so the service looks the page up as one view and one
    //           store read fills the screen and the rest of the page instead of one read or call per row.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativePeekPeaks(handle: bigint, unit: string, folders: string[], names: string[],
    //   sizes: bigint[], mtimes: bigint[], screenStart: number, screenCount: number): Float32Array;
    // ```
    /**
     * Reads the cached true peaks and kinds of one page's rows in one native call.
     */
    external fun nativePeekPeaks(
        handle: Long,
        unit: String,
        folders: Array<String>,
        names: Array<String>,
        sizes: LongArray,
        mtimes: LongArray,
        screenStart: Int,
        screenCount: Int,
    ): FloatArray

    // What:     `external fun nativePeekPeaksAhead(...)` reads the cached true peaks of the rows around one screen.
    //           It takes the same page arrays and screen window as `nativePeekPeaks` and returns the same reply shape;
    //           the service looks up two screens ahead in the scroll direction and one screen behind.
    // Why:      The screens around the first screen are read in the background after the screen rows are published,
    //           so scrolling into them needs no further store read, and a page that came in whole reads nothing more.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativePeekPeaksAhead(handle: bigint, unit: string, folders: string[], names: string[],
    //   sizes: bigint[], mtimes: bigint[], screenStart: number, screenCount: number): Float32Array;
    // ```
    /**
     * Reads the cached true peaks and kinds of the rows around one screen for read ahead.
     */
    external fun nativePeekPeaksAhead(
        handle: Long,
        unit: String,
        folders: Array<String>,
        names: Array<String>,
        sizes: LongArray,
        mtimes: LongArray,
        screenStart: Int,
        screenCount: Int,
    ): FloatArray

    // What:     `external fun nativeInvalidateTrack(handle: Long, fingerprint: Long): Boolean` removes the cached
    //           decision of one track, so its next resolve or warm measures it again. It returns true when a row
    //           was removed, and false when none was stored or the handle is null.
    // Why:      A re-analysis clears one track and no other, and the removal completes before the caller measures.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeInvalidateTrack(handle: bigint, fingerprint: bigint): boolean;
    // ```
    /**
     * Writes a Forgotten tombstone for one track so its next resolve re-measures it.
     */
    external fun nativeInvalidateTrack(
        handle: Long,
        fd: Int,
        unit: String,
        folder: String,
        name: String,
        size: Long,
        mtimeNs: Long,
    ): Boolean

    // What:     `external fun nativeTableGain(handle: Long, uri: String): Float` answers the gain saved in the
    //           shared in-memory table for one track address, or `NaN` when the table has no entry for it.
    // Why:      A track start reads its saved gain from memory without creating the cache service and without
    //           waiting for its actor; the caller turns `NaN` into "not known".
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeTableGain(handle: bigint, uri: string): number; // NaN = not known
    // ```
    /**
     * Answers the gain saved in the shared memory table for the track at [uri], or NaN when it is not known.
     *
     * @param handle native cache-service handle, or 0 when no service has opened
     * @param uri track address whose table gain is read
     */
    external fun nativeTableGain(handle: Long, uri: String): Float

    // What:     `external fun nativeSetStartableTracks` sends the saved track, named pages, and only the visible
    //           rows to the native cache actor without waiting for a reply.
    // Why:      The message stays constant-size whatever the page or library size, and the player never blocks a
    //           frame on the cache actor.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeSetStartableTracks(handle: bigint, saved: string, playingPage: string, openPage: string,
    //   visiblePage: string[], visibleSearch: string[]): void;
    // ```
    /**
     * Sends the saved track, named pages, and visible rows to the native cache actor without waiting for a reply.
     *
     * @param handle native cache-service handle
     * @param saved saved or selected track address, or an empty string when none is selected
     * @param playingPage page identity of the folder being played, or an empty string when none
     * @param openPage page identity of the open page, or an empty string when none
     * @param visiblePage track addresses of the visible open-page rows
     * @param visibleSearch track addresses of the visible Search result rows
     */
    external fun nativeSetStartableTracks(
        handle: Long,
        saved: String,
        playingPage: String,
        openPage: String,
        visiblePage: Array<String>,
        visibleSearch: Array<String>,
    )

    // What:     `external fun nativeSetMemoryLimit(handle: Long, megabytes: Int)` sends a new memory limit
    //           for the peak cache records and gain table to the native actor; `0` means Automatic and a positive
    //           value is a whole number of megabytes. It returns without waiting for a reply.
    // Why:      The settings control applies a new limit while the app runs, and the actor evicts, preloads and
    //           walks the library on its own thread without blocking the UI.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeSetMemoryLimit(handle: bigint, megabytes: number): void;
    // ```
    /**
     * Sends the memory limit in whole megabytes, or `0` for Automatic, to the native cache actor without waiting.
     *
     * @param handle native cache-service handle
     * @param megabytes whole-MB limit, or 0 for Automatic
     */
    external fun nativeSetMemoryLimit(handle: Long, megabytes: Int)

    // What:     `external fun nativeMemoryLimitSizes(): LongArray` answers two whole-MB sizes from the shared
    //           cache budget without creating or waiting for the cache service: the automatic size first and the
    //           largest size a person may choose second.
    // Why:      Settings shows the Automatic default and clamps a typed number against the device's memory before
    //           any playback or cache service exists.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeMemoryLimitSizes(): bigint[]; // [automaticMb, largestMb]
    // ```
    /**
     * Answers the automatic and largest allowed memory limits in whole megabytes, without the cache service.
     *
     * @return a two-element array holding the automatic MB size first and the largest allowed MB size second
     */
    external fun nativeMemoryLimitSizes(): LongArray

    // What:     `external fun nativeGainOfAppVolume(percent: Int): Float` is a JNI native function taking a whole
    //           percentage (`Int`, 32-bit; sibling `Long` is wider than needed) and returning the linear gain factor
    //           (`Float`, matching the native sample path).
    // Why:      the volume slider in Settings and the headless engine start both need the shared `truepeak-core` cube
    //           function, and one JNI call avoids a second Kotlin formula.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeGainOfAppVolume(percent: number): number;
    // ```
    /** Returns the shared linear gain factor for a whole app-volume [percent] from the native rule. */
    external fun nativeGainOfAppVolume(percent: Int): Float

    // What:     `external fun nativeEngineCreate(): Long` is a JNI native function returning a `Long`
    //           (64-bit signed integer). The `Long` is an OPAQUE HANDLE: a number the Rust side maps
    //           to the living engine, passed back on every later call. Sibling `Int` (32-bit) is
    //           declined because the table's handle number needs 64 bits on a 64-bit device.
    // Why:      Create the native engine (spawning its worker thread) and return its handle; `0`
    //           means the worker could not be spawned.
    // Gotcha:   The returned `Long` is NOT a number to do math on; it is an opaque pointer. `0` is
    //           the only meaningful value to test (failure).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineCreate(): bigint; // opaque engine handle; 0n = failed
    // ```
    /**
     * Defines native engine create behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    external fun nativeEngineCreate(): Long

    // What:     `external fun nativeEngineLoad(handle: Long, fd: Int, token: Long, play: Boolean,
    //           startingGain: Float): Int` is a JNI native function. `handle: Long` is the opaque engine
    //           handle; `fd: Int` is the track's file descriptor; `token: Long` is the number the caller
    //           knows the track by, so bytes held ahead for that token become the playing ones; `play: Boolean`
    //           says whether to start playing; `startingGain: Float` (32-bit float, sibling `Double`) is the
    //           gain the new track begins at. Returns an `Int` status code (`0` = success).
    // Why:      Load the track at `fd` into the engine `handle` at its starting gain, optionally starting
    //           playback; the native side dups `fd` synchronously so the JVM can close its copy after. The gain
    //           travels with the load so the worker stores it between closing the old output and starting the new.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineLoad(
    //   handle: bigint, fd: number, token: bigint, play: boolean, startingGain: number): number;
    // ```
    /**
     * Defines native engine load behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    external fun nativeEngineLoad(handle: Long, fd: Int, token: Long, play: Boolean, startingGain: Float): Int

    /**
     * Takes the file of the next track once the playing file is whole; a negative descriptor lets any next track go.
     *
     * @return 0 when the next track is held, 1 when it was refused for want of room, -1 for a bad descriptor,
     * -2 when it could not be duplicated, -3 for no engine
     */
    external fun nativeEngineHoldNext(handle: Long, token: Long, fd: Int): Int

    /** Whether every byte of the playing track is in memory. */
    external fun nativeEnginePlayingIsWhole(handle: Long): Boolean

    /**
     * Lets an unfinished next track go; a whole next track holds no file and stays.
     *
     * @return whether a whole next track remains held
     */
    external fun nativeEngineLetGoOfNextIfUnfinished(handle: Long): Boolean

    /** Whether all of the next track held under [token] is in memory. */
    external fun nativeEngineNextIsWhole(handle: Long, token: Long): Boolean

    /**
     * Plays the next track from the whole bytes held for [token].
     *
     * @return 0 for success, -1 when no whole held track waits for that token, -2 when it cannot start,
     * -3 for no engine, -4 when the worker is gone
     */
    external fun nativeEngineLoadNext(handle: Long, token: Long, play: Boolean, startingGain: Float): Int

    /**
     * Plays the track that plays now again from the bytes already held for it.
     *
     * @return 0 for success, -1 when its bytes are not there to play again, -3 for no engine,
     * -4 when the worker is gone
     */
    external fun nativeEngineLoadAgain(handle: Long, play: Boolean, startingGain: Float): Int

    // What:     `external fun nativeEnginePlay(handle: Long)` is a JNI native function taking the
    //           opaque `handle` and returning nothing (no return type = `Unit`/void).
    // Why:      Resume playback on the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEnginePlay(handle: bigint): void;
    // ```
    /**
     * Defines native engine play behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    external fun nativeEnginePlay(handle: Long)

    // What:     `external fun nativeEnginePause(handle: Long)` is a JNI native function taking the
    //           opaque `handle`, returning `Unit` (void).
    // Why:      Pause playback on the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEnginePause(handle: bigint): void;
    // ```
    /**
     * Defines native engine pause behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    external fun nativeEnginePause(handle: Long)

    // What:     `external fun nativeEngineSeek(handle: Long, positionSec: Double)` is a JNI native
    //           function taking the `handle` and a `positionSec` (`Double`, 64-bit, seconds),
    //           returning `Unit` (void). Sibling `Float` is declined: seconds want the wider type.
    // Why:      Seek the native engine to `positionSec`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineSeek(handle: bigint, positionSec: number): void;
    // ```
    /**
     * Defines native engine seek behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    external fun nativeEngineSeek(handle: Long, positionSec: Double)

    // What:     `external fun nativeEngineSetVolume(handle: Long, volume: Float)` is a JNI native
    //           function taking the `handle` and a `volume` (`Float`, 32-bit, `0.0..1.0`), returning
    //           `Unit` (void).
    // Why:      Set the user volume on the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineSetVolume(handle: bigint, volume: number): void;
    // ```
    /**
     * Defines native engine set volume behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeEngineSetVolume(handle: Long, volume: Float)

    // What:     `external fun nativeEngineSetNormalizationGain(handle: Long, gain: Float)` is a JNI
    //           native function taking the `handle` and a `gain` (`Float`, `0.0..1.0`), returning
    //           `Unit` (void).
    // Why:      Queue a late normalization gain through the engine's command queue, where the output callback
    //           applies it and the clamp guards clipping; queue order keeps it behind its own load and before
    //           any later load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineSetNormalizationGain(handle: bigint, gain: number): void;
    // ```
    /**
     * Defines native engine set normalization gain behavior for this music-player component; the TypeScript-
     * oriented notes above explain its call shape and effects.
     */
    external fun nativeEngineSetNormalizationGain(handle: Long, gain: Float)

    // What:     `external fun nativeEnginePositionSec(handle: Long): Double` is a JNI native function
    //           taking the `handle` and returning a `Double` (seconds).
    // Why:      Query the current playback position in seconds from the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEnginePositionSec(handle: bigint): number;
    // ```
    /**
     * Defines native engine position sec behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeEnginePositionSec(handle: Long): Double

    // What:     `external fun nativeEngineDurationSec(handle: Long): Double` is a JNI native function
    //           taking the `handle` and returning a `Double` (seconds).
    // Why:      Query the current track's duration in seconds from the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineDurationSec(handle: bigint): number;
    // ```
    /**
     * Defines native engine duration sec behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeEngineDurationSec(handle: Long): Double

    // What:     `external fun nativeEngineIsPlaying(handle: Long): Boolean` is a JNI native function
    //           taking the `handle` and returning a `Boolean`.
    // Why:      Query whether the native engine is currently playing (the poller edge-triggers the
    //           play/pause callback off this).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineIsPlaying(handle: bigint): boolean;
    // ```
    /**
     * Defines native engine is playing behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeEngineIsPlaying(handle: Long): Boolean

    // What:     `external fun nativeEngineIsEnded(handle: Long): Boolean` is a JNI native function
    //           taking the `handle` and returning a `Boolean`.
    // Why:      Query whether the current track has ended (the poller fires the track-ended callback
    //           on the rising edge of this).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineIsEnded(handle: bigint): boolean;
    // ```
    /**
     * Defines native engine is ended behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeEngineIsEnded(handle: Long): Boolean

    /**
     * Whether the sound stopped because the file could not be read, and the engine has paused for it.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * declare function nativeEngineReadStopped(handle: bigint): boolean;
     * ```
     *
     * @param handle engine handle from `nativeEngineCreate`
     */
    external fun nativeEngineReadStopped(handle: Long): Boolean

    // What:     `external fun nativeEngineFailedLoad(handle: Long): Long` is a JNI native function taking the
    //           `handle` and returning a `Long`.
    // Why:      `nativeEngineLoad` returns once the load is queued, so a file that opens but does not decode fails
    //           later on the engine worker; this is the sequence number of the last queued load that failed, or zero
    //           when none did, and the poller turns a new number into a load failure.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineFailedLoad(handle: bigint): bigint;
    // ```
    /**
     * Sequence number of the last queued load that the engine worker could not open for playback, or zero when
     * none failed.
     *
     * @param handle engine handle from `nativeEngineCreate`
     */
    external fun nativeEngineFailedLoad(handle: Long): Long

    /**
     * Whether the loaded track still reads from a file under [folder], a volume's mount folder.
     *
     * @param handle engine handle from `nativeEngineCreate`
     */
    external fun nativeEngineNeedsFilesUnder(handle: Long, folder: String): Boolean

    /**
     * Closes every file this process holds under [folder], a volume's mount folder, without waiting for any.
     *
     * @return how many there were, or -1 when the name could not be read
     */
    external fun nativeCloseFilesUnder(folder: String): Int

    /**
     * Takes `SIGINT`, which Android's volume service sends to a process that holds a file of a volume being taken
     * out, instead of being ended by it.
     *
     * @return whether it is taken; never on a computer's JVM, which uses the signal itself
     */
    external fun nativeTakeInterrupts(): Boolean

    /**
     * Blocks until the signal `nativeTakeInterrupts` took arrives.
     *
     * @return false when none will ever be told
     */
    external fun nativeWaitForInterrupt(): Boolean

    /**
     * Number of the last load the engine worker finished with, started or failed, or zero before the first.
     *
     * @param handle engine handle from `nativeEngineCreate`
     */
    external fun nativeEngineHandledLoad(handle: Long): Long

    /**
     * Whether the engine could start the file behind [fd], read from its header without moving its position. Call it
     * only off the main thread: it reads the file.
     *
     * @param fd open descriptor, which stays the caller's
     */
    external fun nativeCanStart(fd: Int): Boolean

    // What:     `external fun nativeEngineOutputFailures(handle: Long): Long` is a function written in Rust, taking
    //           the engine `handle` and returning a `Long`.
    // Why:      A sound output the device takes away is opened again by the engine; when it stays away the engine
    //           counts one more, and the poller reports it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineOutputFailures(handle: bigint): bigint;
    // ```
    /** How many times the sound output stayed away long enough to be told. */
    external fun nativeEngineOutputFailures(handle: Long): Long

    // What:     `external fun ...(handle: Long): Boolean` is another function written in Rust.
    // Why:      A missing output lasts until an attempt opens one, which the app shows for as long.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineOutputMissing(handle: bigint): boolean;
    // ```
    /** Whether the last attempt to open the sound output was refused. */
    external fun nativeEngineOutputMissing(handle: Long): Boolean

    // What:     A third Rust function about the output, answering yes or no.
    // Why:      A failure the person asked for is answered in the app, any other by the system.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineOutputFailureWasAsked(handle: bigint): boolean;
    // ```
    /** Whether the failure last counted followed a play, a seek or a load. */
    external fun nativeEngineOutputFailureWasAsked(handle: Long): Boolean

    // What:     `external fun nativeEnginePlayWhenReady(handle: Long): Boolean` is a JNI native
    //           function taking the `handle` and returning a `Boolean`.
    // Why:      Query the engine's intended play state ("should play once ready"), the value the
    //           shared `AudioEngine` contract reports to the media-session projection.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEnginePlayWhenReady(handle: bigint): boolean;
    // ```
    /**
     * Defines native engine play when ready behavior for this music-player component; the TypeScript-oriented
     * notes above explain its call shape and effects.
     */
    external fun nativeEnginePlayWhenReady(handle: Long): Boolean

    // What:     `external fun nativeEngineRelease(handle: Long)` is a JNI native function taking the
    //           `handle` and returning `Unit` (void).
    // Why:      Release the native engine (stop its worker thread, free its resources); after this
    //           the handle is invalid and must not be reused.
    // Gotcha:   After `nativeEngineRelease`, the `handle` names no living engine; the Kotlin side
    //           also sets its stored handle to `0` so later calls are guarded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // declare function nativeEngineRelease(handle: bigint): void; // handle invalid afterward
    // ```
    /**
     * Defines native engine release behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    external fun nativeEngineRelease(handle: Long)

}

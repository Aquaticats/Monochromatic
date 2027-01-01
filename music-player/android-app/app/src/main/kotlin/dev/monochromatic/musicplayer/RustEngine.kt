// What:     `package dev.monochromatic.musicplayer` declares the namespace this file's
//           declarations belong to. This file is compiled with the app's main source set and
//           implements the production native audio engine.
// Why:      Keeps `RustEngine` in the same package as the shared `AudioEngine` interface it
//           implements and the `NativeBridge` it calls into.
//
// In TS you'd write (pseudocode):
// ```ts
// // No keyword — file path is the module.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.BroadcastReceiver` brings in `BroadcastReceiver`, the base
//           class for objects that receive system broadcasts (here, the headphone-unplug event).
// Why:      The engine subclasses it (anonymously) to react to "audio becoming noisy".
//
// In TS you'd write (pseudocode):
// ```ts
// import { BroadcastReceiver } from "android-framework";
// ```
import android.content.BroadcastReceiver

// What:     `import android.content.Context` brings in Android's `Context` (app-environment
//           handle), with constants like `Context.AUDIO_SERVICE` and `Context.RECEIVER_NOT_EXPORTED`.
// Why:      The constructor takes a `Context`; the engine also looks up system services and
//           registers a receiver through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Context } from "android-framework";
// ```
import android.content.Context

// What:     `import android.content.Intent` brings in `Intent`, Android's "something happened /
//           please do something" message object; a received broadcast arrives as an `Intent`.
// Why:      `onReceive(context, intent)` inspects the `Intent`'s action.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Intent } from "android-framework";
// ```
import android.content.Intent

// What:     `import android.content.IntentFilter` brings in `IntentFilter`, which declares WHICH
//           broadcast actions a receiver wants.
// Why:      The engine registers `noisyReceiver` with a filter for the becoming-noisy action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IntentFilter } from "android-framework";
// ```
import android.content.IntentFilter

// What:     `import android.media.AudioAttributes` brings in `AudioAttributes` (usage/content-type
//           metadata) and its nested `AudioAttributes.Builder`.
// Why:      The focus request is built with media-usage attributes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AudioAttributes } from "android-framework";
// ```
import android.media.AudioAttributes

// What:     `import android.media.AudioFocusRequest` brings in `AudioFocusRequest` and its nested
//           `AudioFocusRequest.Builder`: the object describing a request to OWN audio focus.
// Why:      The engine builds one persistent `focusRequest` and reuses it for every play.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AudioFocusRequest } from "android-framework";
// ```
import android.media.AudioFocusRequest

// What:     `import android.media.AudioManager` brings in `AudioManager`, the system audio service,
//           with focus methods and constants (`AUDIOFOCUS_GAIN`, `AUDIOFOCUS_LOSS`,
//           `ACTION_AUDIO_BECOMING_NOISY`, ...).
// Why:      The engine requests/abandons focus and reacts to focus changes through it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AudioManager } from "android-framework";
// ```
import android.media.AudioManager

// What:     `import android.net.Uri` brings in Android's parsed `Uri`, with `Uri.parse(string)`.
// Why:      `openDescriptor`/`resolveNormalizationGain` parse the string URI.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android-framework";
// ```
import android.net.Uri

// What:     `import android.os.Handler` brings in `Handler`, which posts/schedules `Runnable`s onto
//           a specific thread's message loop (looper).
// Why:      The engine uses a main-looper `Handler` as its poller and to marshal callbacks onto the
//           main thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally a setTimeout bound to a specific thread's event loop.
// ```
import android.os.Handler

// What:     `import android.os.Looper` brings in `Looper`; `Looper.getMainLooper()` is the main
//           (UI) thread's message loop.
// Why:      The poller `Handler` is bound to the main looper so callbacks land on the UI thread.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent — JS has a single implicit event loop.
// ```
import android.os.Looper
import android.os.SystemClock

// What:     `import android.os.ParcelFileDescriptor` brings in `ParcelFileDescriptor` (a `Closeable`
//           open-file-descriptor wrapper exposing `.fd`).
// Why:      The engine opens a descriptor for the track and hands its fd to the native loader.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally a file handle with a numeric `.fd` and a `.close()`.
// ```
import android.os.ParcelFileDescriptor

// What:     `import android.util.Log` brings in Android's tagged logging (`Log.i`, `Log.w`).
// Why:      The engine logs load events and warnings.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally a tagged console.
// ```
import android.util.Log

// What:     `import androidx.core.content.ContextCompat` brings in the AndroidX compat helper for
//           `Context` operations; below we use its static `registerReceiver(...)` and its
//           `RECEIVER_NOT_EXPORTED` flag constant.
// Why:      `ContextCompat.registerReceiver` applies the API-33+ `RECEIVER_NOT_EXPORTED` export flag
//           on new devices and falls back to plain registration on API 26-32, so the becoming-noisy
//           receiver needs no hand-written `Build.VERSION.SDK_INT` branch and the app's true floor
//           stays at the native AAudio API-26 minimum instead of being pushed up to 33.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextCompat } from "androidx-core-content";
// ```
import androidx.core.content.ContextCompat

// What:     `import dev.monochromatic.musicplayer.core.UNMEASURED_START_GAIN` brings in the shared -3 dB
//           unknown-level start gain.
// Why:      A load with no saved or resolved gain starts at this one named value instead of a typed number,
//           and the missing-metadata answer in the resolver uses it too.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UNMEASURED_START_GAIN } from "./core/Normalization";
// ```
import dev.monochromatic.musicplayer.core.UNMEASURED_START_GAIN

// What:     `import dev.monochromatic.musicplayer.core.GainDelivery` brings in the closed set of actions an
//           answered gain can take.
// Why:      The late-gain callback decides between storing a starting gain, queueing a gain for the loaded
//           track, or dropping it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { GainDelivery } from "./core/StartingGain";
// ```
import dev.monochromatic.musicplayer.core.GainDelivery

// What:     `import dev.monochromatic.musicplayer.core.gainDelivery` brings in the pure rule matching an answered
//           gain to its load generation.
// Why:      It keeps a gain from reaching another track and lets the old track keep its own gain while a newer
//           file opens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { gainDelivery } from "./core/StartingGain";
// ```
import dev.monochromatic.musicplayer.core.gainDelivery

// What:     `import dev.monochromatic.musicplayer.core.gainLookupNeeded` brings in the pure rule saying whether a
//           table miss still needs a cache lookup or measurement.
// Why:      A load that found its gain in the table asks nothing more, while a miss starts the lookup while
//           its file opens.
//
// In TS you'd write (pseudocode):
// ```ts
// import { gainLookupNeeded } from "./core/StartingGain";
// ```
import dev.monochromatic.musicplayer.core.gainLookupNeeded

// What:     `import dev.monochromatic.musicplayer.core.knownStartingGain` brings in the pure rule that returns the gain
//           a track is known to have, or null when no source knew one.
// Why:      `knownGain` reports the loaded or still-opening track's known gain to the saved session without storing an
//           unmeasured unknown-level start as a measurement.
//
// In TS you'd write (pseudocode):
// ```ts
// import { knownStartingGain } from "./core/StartingGain";
// ```
import dev.monochromatic.musicplayer.core.knownStartingGain

// What:     `import dev.monochromatic.musicplayer.core.QueuedLoadLedger` brings in the counter of queued native loads.
// Why:      `poll` asks it whether the worker's failure number names the latest load, so a decode failure is
//           reported once and an older load's failure is not.
//
// In TS you'd write (pseudocode):
// ```ts
// import { QueuedLoadLedger } from "./core/QueuedLoadLedger";
// ```
import dev.monochromatic.musicplayer.core.QueuedLoadLedger

// What:     `import dev.monochromatic.musicplayer.core.resolveStartGain` brings in the pure rule that resolves a
//           finished load's starting gain, reading the table once more when its first read found nothing.
// Why:      The table can fill while the file opens, and one lock-free read before the native load gives that gain
//           without the load ever waiting.
//
// In TS you'd write (pseudocode):
// ```ts
// import { resolveStartGain } from "./core/StartingGain";
// ```
import dev.monochromatic.musicplayer.core.resolveStartGain

// What:     `import dev.monochromatic.musicplayer.core.StartGainResolution` brings in the pure record holding a
//           load's starting gain, its source label, its known gain, and any differing late answer.
// Why:      `finishLoad` logs the source, loads at the gain, remembers the known gain, and applies the late answer from
//           one decided value.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { StartGainResolution } from "./core/StartingGain";
// ```
import dev.monochromatic.musicplayer.core.StartGainResolution

// What:     `import dev.monochromatic.musicplayer.core.gainWhileDucked` brings in the pure duck gain rule.
// Why:      A can-duck focus loss lowers the playing gain instead of pausing (D134), and this rule gives the gain
//           of the current duck state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { gainWhileDucked } from "./core/FocusDuck";
// ```
import dev.monochromatic.musicplayer.core.gainWhileDucked

// What:     `import java.io.File` brings in the JDK `File` type (a path on the local filesystem).
// Why:      `openDescriptor` wraps a bare absolute path in a `File` to open it directly.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally just a filesystem path string.
// ```
import java.io.File

// What:     `import kotlinx.coroutines.CoroutineScope` brings in `CoroutineScope`, the owner of a
//           set of coroutines that can all be cancelled together.
// Why:      `resolveScope` owns the per-track gain resolution so `release()` can cancel it.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally an AbortController owning async tasks.
// ```
import kotlinx.coroutines.CoroutineScope

// What:     `import kotlinx.coroutines.Dispatchers` brings in the named thread pools
//           (`Dispatchers.IO` for blocking file and provider work).
// Why:      `resolveScope` runs on `Dispatchers.IO`.
//
// In TS you'd write (pseudocode):
// ```ts
// // No equivalent — JS is single-threaded.
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.SupervisorJob` brings in `SupervisorJob()`, a job whose
//           children fail INDEPENDENTLY (one failure does not cancel siblings or the scope).
// Why:      The resolve scope uses it so one failed measure does not kill later ones.
//
// In TS you'd write (pseudocode):
// ```ts
// // Mentally: one task's failure must not cancel its siblings.
// ```
import kotlinx.coroutines.SupervisorJob

// What:     `import kotlinx.coroutines.cancel` brings in the `cancel()` extension on `CoroutineScope`.
// Why:      `release()` cancels `resolveScope`.
//
// In TS you'd write (pseudocode):
// ```ts
// // resolveScope.cancel() ~ abortController.abort()
// ```
import kotlinx.coroutines.cancel

// =============================================================================
// File summary (folds in the old KDoc's domain content; corrects a stale claim)
// =============================================================================
//
// `RustEngine` is the production `AudioEngine`: a thin Kotlin FACADE over the native engine
// (`engine.rs`), which decodes with the shared Rust decoder and outputs through AAudio, ALL
// in-process. Playback does not go through platform MediaCodec or ExoPlayer.
//
// The native engine is PULL-based (no native-to-JVM callbacks), so this class translates that
// into the PUSH-style `AudioEngine` contract: a 200 ms main-thread poller reads the native
// playing/ended state and fires `onPlayingChanged`/`onTrackEnded` on transitions.
// `PlayerController` drives this engine entirely on the MAIN thread, which is also where the
// poller runs, so the callbacks land on the thread the controller's Compose state requires.
//
// Loading hands the native side a `content://` (or file) descriptor: the borrowed
// `ParcelFileDescriptor` fd is passed inside a `use {}` block, and the native `load` dups it
// synchronously, so the JVM keeps and closes the original while Rust owns the dup (the
// dup-ownership protocol that avoids the fdsan double-close).
//
// This file owns the Android behaviors the native engine needs around the sample pipeline: audio
// focus via `focusRequest`/`requestFocus`/`onFocusChange`, the becoming-noisy headphone-unplug pause
// via `noisyReceiver`, and true-peak normalization via `resolveNormalizationGain` +
// `NativeBridge.nativeEngineSetNormalizationGain`.

// What:     `class RustEngine(context: Context) : AudioEngine { ... }` declares a class with a
//           primary constructor taking a `Context` (no `val`, so not stored as a field) that
//           IMPLEMENTS the `AudioEngine` interface (the `: AudioEngine` has no `()` because an
//           interface is implemented, not constructed).
// Why:      Provide the native Rust implementation of the `AudioEngine` contract.
// Gotcha:   `: AudioEngine` WITHOUT `()` = implements an interface; a supertype WITH `()` would be
//           a superclass constructor call.
//
// In TS you'd write (pseudocode):
// ```ts
// class RustEngine implements AudioEngine {
//   constructor(context: Context) { /* ...fields below... */ }
// }
// ```
/**
 * Defines rust engine type for this music-player component; the TypeScript-oriented notes above explain its
 * role.
 */
class RustEngine(context: Context) : AudioEngine {
    // What:     `private val appContext: Context = context.applicationContext` declares a private
    //           read-only `Context` holding the long-lived application context.
    // Why:      For the content resolver, held without leaking the (short-lived) activity.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly appContext: Context = context.applicationContext;
    // ```
    /**
     * Defines app context value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private val appContext: Context = context.applicationContext

    // What:     `private var handle: Long = NativeBridge.nativeEngineCreate()` declares a private,
    //           REASSIGNABLE `Long` (64-bit) holding the opaque native engine handle, initialised by
    //           creating the native engine. Sibling `Int` (32-bit) is declined: the handle number
    //           needs 64 bits. It is `var` because `release()` later resets it to `0`.
    // Why:      Opaque native engine handle; `0` only if the worker thread could not be spawned.
    // Gotcha:   `handle` is an opaque number, not a number for math; only `== 0L` (invalid) is a
    //           meaningful test.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private handle: bigint = NativeBridge.nativeEngineCreate(); // 0n => spawn failed
    // ```
    /**
     * Defines handle value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var handle: Long = NativeBridge.nativeEngineCreate()

    // What:     `private var appVolumeGain: Float = 1.0f` holds the factor for the app's own volume slider.
    // Why:      A duck multiplies this factor, and ending a duck returns to it instead of 100%; the value starts at
    //           one and is replaced by the kept preference and the shared Rust rule before any track plays.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private appVolumeGain = 1.0;
    // ```
    /** Linear factor of the app-volume slider, before any message duck. */
    private var appVolumeGain: Float = 1.0f

    // What:     `private var onPlayingChanged: ((Boolean) -> Unit)? = null` declares a private,
    //           reassignable NULLABLE function-type field (`(Boolean) -> Unit` = takes a boolean,
    //           returns void; trailing `?` = nullable), initial `null`.
    // Why:      Play/pause-state callback, fired by the poller on a transition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private onPlayingChanged: ((playing: boolean) => void) | null = null;
    // ```
    /**
     * Defines on playing changed value for this music-player component; the TypeScript-oriented notes above
     * explain its source and use.
     */
    private var onPlayingChanged: ((Boolean) -> Unit)? = null

    // What:     `private var onTrackEnded: (() -> Unit)? = null` declares a private, reassignable
    //           nullable no-arg void callback, initial `null`.
    // Why:      Natural-end callback, fired by the poller once per ended track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private onTrackEnded: (() => void) | null = null;
    // ```
    /**
     * Defines on track ended value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private var onTrackEnded: (() -> Unit)? = null

    // What:     `private val resolveScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)`
    //           declares a private read-only coroutine scope. `SupervisorJob()` builds a supervisor
    //           job; `+` here is the OVERLOADED coroutine-context merge (NOT arithmetic), combining
    //           the job with `Dispatchers.IO`; `CoroutineScope(...)` wraps it.
    // Why:      Off-thread scope for resolving the per-track normalization gain (cache hit or native
    //           measure); cancelled in `release` so a pending measure cannot outlive the engine.
    // Gotcha:   `+` on coroutine contexts is OVERLOADED (context merge), not numeric addition.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const resolveScope = new AbortController(); // owns background gain-resolution tasks
    // ```
    /**
     * Defines resolve scope value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private val resolveScope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    // What:     `private val gainLookups: TrackGainLookups = TrackGainLookups(...)` builds the one place that
    //           starts this engine's gain lookups inside the shared measurement limit.
    // Why:      Every load passes through it, so a lookup of a skipped song leaves before opening its file and
    //           at most three measurements decode at once; it is built after `resolveScope` it launches in.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const gainLookups = new TrackGainLookups(resolveScope, resolveNormalizationGain, deliverGain);
    // ```
    /** Launcher of the engine's gain lookups, sharing one measurement limit across the engine. */
    private val gainLookups: TrackGainLookups = TrackGainLookups(
        scope = resolveScope,
        resolve = { uri: String -> resolveNormalizationGain(uri) },
        deliver = { generation: Int, gain: Float? -> deliverGain(generation, gain) },
    )

    // What:     `private var loadGeneration: Int = 0` declares a private reassignable 32-bit `Int`
    //           counter starting at 0. `Long` is unnecessary (never billions of loads per session).
    // Why:      Bumped each load; a resolved gain is applied only when its load is still current, so a
    //           measure that finishes after the user skipped ahead cannot retag the new track.
    //           Main-thread only, so it needs no `@Volatile`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private loadGeneration = 0;
    // ```
    /**
     * Defines load generation value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private var loadGeneration: Int = 0

    // What:     `private var loadedGeneration: Int = 0` declares the generation whose load command the native
    //           engine has queued, zero before the first successful load.
    // Why:      A late gain for the track the engine still holds may still apply while a newer file opens; once
    //           a newer load is queued this number moves, so the old gain cannot reach the new track.
    //           Main-thread only, so it needs no `@Volatile`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private loadedGeneration = 0;
    // ```
    /** Generation of the track whose load command the native engine has queued, or zero when none has. */
    private var loadedGeneration: Int = 0

    /** Whether no track is loaded, so position and duration read zero; set by `unload`, cleared by `load`. */
    private var unloaded: Boolean = false

    /** Track the native engine holds, named when its sound output stays away. */
    private var engineUri: String? = null

    /** The next track's address and the state of its file, kept from one poll to the next. */
    private val nextAhead: NextTrackAhead = NextTrackAhead()

    /** Count of tokens handed to the native engine. */
    private var tokenSeed: Long = 0L

    /** The native count of outputs that stayed away, as last seen. */
    private var outputFailuresSeen: Long = 0L

    /** Whether a missing output was told and has not been seen open since. */
    private var outputToldMissing: Boolean = false

    /** Told when a missing output opens again. */
    private var onOutputReturned: (() -> Unit)? = null

    /** Generation of the track whose known gain [knownGainValue] describes, or -1 when none does. */
    private var knownGainGeneration: Int = -1

    /** Track address whose known gain [knownGainValue] describes, or null when none does. */
    private var knownGainUri: String? = null

    /** Gain the [knownGainUri] track is known to have, or null when it started unmeasured. */
    private var knownGainValue: Float? = null

    /** Load whose descriptor is still opening, with the calls made meanwhile; main thread only. */
    private var pendingLoad: PendingLoad? = null

    /** Receives a load that could not start, so the controller can tell the user. */
    private var onLoadFailed: ((String, LoadFailure) -> Unit)? = null

    /** Told when a track opened behind the loaded one has taken over. */
    private var onOpened: ((String) -> Unit)? = null

    /** Told when a load that keeps no track has its file. */
    private var onOpenedFromSilence: (() -> Unit)? = null

    /** Track the engine worker last took, which is the one a stuck open goes back to; null before the first. */
    private var takenUri: String? = null

    /** Known gain of [takenUri] when it was taken. */
    private var takenGain: Float? = null

    /** Counts the loads queued with the native engine, to tell a decode failure of the latest one from an old one. */
    private val queuedLoads: QueuedLoadLedger = QueuedLoadLedger()

    /** Opens track descriptors on the I/O dispatcher with a time limit, never on the main thread. */
    private val descriptorOpener: TimedDescriptorOpen<ParcelFileDescriptor> = TimedDescriptorOpen(
        dispatcher = Dispatchers.IO,
        timeoutMs = OPEN_TIMEOUT_MS,
        opener = { uri -> openStartableDescriptor(uri) },
        report = { uri, failure -> Log.w(LOG_TAG, "descriptor open threw for $uri", failure) },
    )

    /** Opens the next track's descriptor off the main thread with a time limit, without a header probe. */
    private val nextDescriptorOpener: TimedDescriptorOpen<ParcelFileDescriptor> = TimedDescriptorOpen(
        dispatcher = Dispatchers.IO,
        timeoutMs = OPEN_TIMEOUT_MS,
        opener = { uri -> openDescriptor(uri) },
        report = { uri, failure -> Log.w(LOG_TAG, "next descriptor open threw for $uri", failure) },
    )

    /** In-memory track metadata keyed by version token so NormalizationGainResolver stays unchanged. */
    private val gainMetaByToken: java.util.concurrent.ConcurrentHashMap<Long, TrackFingerprint.CacheMeta> =
        java.util.concurrent.ConcurrentHashMap()

    /** Resolves normalization gains through the same time-limited descriptor open, off the Default compute pool. */
    private val normalizationGainResolver: NormalizationGainResolver<ParcelFileDescriptor> =
        NormalizationGainResolver(
            dispatcher = Dispatchers.IO,
            timeoutMs = OPEN_TIMEOUT_MS,
            fingerprintOf = { uri ->
                /** Parsed content URI of the track being resolved. */
                val parsed = Uri.parse(uri)
                /** Fingerprint metadata for the track, or null when its size cannot be read. */
                val meta = TrackFingerprint.metaOf(appContext, parsed) ?: return@NormalizationGainResolver null
                /** Opaque fingerprint used as the key for the pending metadata. */
                val token = NativeBridge.nativeFingerprint(uri, meta.size, meta.mtimeNs)
                gainMetaByToken[token] = meta
                token
            },
            openDescriptor = { uri -> openDescriptor(uri) },
            resolveGain = { descriptor, token ->
                /** Metadata stored when the fingerprint was computed, or null for a stale token. */
                val meta = gainMetaByToken.remove(token) ?: return@NormalizationGainResolver UNMEASURED_START_GAIN
                /** Gain resolved by the native decision service for the opened track. */
                val gain = NativeBridge.nativeResolveGain(
                    TruePeakGain.handle(appContext),
                    descriptor.fd,
                    meta.unit,
                    meta.folder,
                    meta.name,
                    meta.size,
                    meta.mtimeNs,
                )
                TruePeakGain.noteCacheAccess(appContext)
                gain
            },
            report = { uri, failure -> Log.w(LOG_TAG, "descriptor open threw for $uri", failure) },
        )

    // What:     `private var lastPlaying: Boolean = false` declares a private reassignable boolean,
    //           initial `false`.
    // Why:      Last play state the poller reported, to EDGE-TRIGGER `onPlayingChanged` (fire only on
    //           a change).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private lastPlaying = false;
    // ```
    /**
     * Defines last playing value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private var lastPlaying: Boolean = false

    // What:     `private var endedHandled: Boolean = false` declares a private reassignable boolean,
    //           initial `false`.
    // Why:      Whether the current ended state has already fired `onTrackEnded`; rearms when native
    //           clears it (so a track that ends fires exactly once).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private endedHandled = false;
    // ```
    /**
     * Defines ended handled value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private var endedHandled: Boolean = false

    // What:     `private val poller: Handler = Handler(Looper.getMainLooper())` declares a private
    //           read-only `Handler` bound to the MAIN looper (`Looper.getMainLooper()`), constructed
    //           with no `new`.
    // Why:      Main-looper poller that turns the native pull-state into the engine's push callbacks
    //           (and marshals work onto the main thread).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const poller = new Handler(Looper.getMainLooper());
    // ```
    /**
     * Defines poller value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private val poller: Handler = Handler(Looper.getMainLooper())

    // What:     `private val pollTask: Runnable = object : Runnable { override fun run() { ... } }`
    //           declares a private read-only `Runnable`. `object : Runnable { ... }` is an OBJECT
    //           EXPRESSION: an anonymous one-off instance implementing the `Runnable` interface
    //           inline (no `()` after `Runnable` because it is an interface). `run()` is its body.
    // Why:      A SELF-RESCHEDULING poll task: each run polls, then re-posts itself after `POLL_MS`.
    // Gotcha:   `object : Runnable {}` is an anonymous instance created right here, not a type.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const pollTask: Runnable = {
    //   run() { this.poll(); this.poller.postDelayed(pollTask, POLL_MS); },
    // };
    // ```
    /**
     * Defines poll task value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private val pollTask: Runnable = object : Runnable {
        // What:     `override fun run() { ... }` overrides the `Runnable.run` method (the work the
        //           handler executes).
        // Why:      Define one poll cycle plus its self-reschedule.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // run() { this.poll(); this.poller.postDelayed(this, POLL_MS); }
        // ```
        /**
         * Defines run behavior for this music-player component; the TypeScript-oriented notes above explain its
         * call shape and effects.
         */
        override fun run() {
            // What:     `poll()` calls the engine's private `poll` method (sample native state, fire
            //           callbacks on transitions).
            // Why:      Perform one poll of the native engine.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.poll();
            // ```
            poll()
            // What:     `poller.postDelayed(this, POLL_MS)` re-posts THIS runnable to the handler to run
            //           again after `POLL_MS` milliseconds. `this` here refers to the anonymous
            //           `Runnable` itself.
            // Why:      Keep the poll loop going on a fixed cadence.
            // Gotcha:   `this` is the anonymous `Runnable`, NOT the enclosing `RustEngine`; that is how
            //           the task reschedules itself.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.poller.postDelayed(this, POLL_MS); // `this` = the runnable
            // ```
            poller.postDelayed(this, POLL_MS)
        }
    }

    /** Waits for the worker to take a load, its pauses growing to the poller's step. */
    private val takeOverWatch: TakeOverWatch = TakeOverWatch(
        nowMs = SystemClock::elapsedRealtime,
        later = { pauseMs, step -> poller.postDelayed(step, pauseMs) },
        longestPauseMs = POLL_MS,
    )

    // What:     `private val audioManager: AudioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as
    //           AudioManager`
    //           declares a private read-only `AudioManager`. `getSystemService(Context.AUDIO_SERVICE)`
    //           returns a generic `Any?`/`Object`, so `as AudioManager` is an UNSAFE CAST narrowing it
    //           to `AudioManager` (it throws `ClassCastException` if the runtime type is wrong, which
    //           it never is for this well-known service).
    // Why:      System audio service, for focus and the music-stream becoming-noisy broadcast.
    // Gotcha:   `as` here is a RUNTIME-CHECKED cast (unlike TS's compile-only `as`); a wrong type
    //           throws rather than silently mis-typing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const audioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as AudioManager;
    // ```
    /**
     * Defines audio manager value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private val audioManager: AudioManager = appContext.getSystemService(Context.AUDIO_SERVICE) as AudioManager

    // What:     `private val focusRequest: AudioFocusRequest = AudioFocusRequest.Builder(...)....build()`
    //           declares a private read-only `AudioFocusRequest`, built by a FLUENT BUILDER CHAIN
    //           (commented step by step below). `AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)`
    //           starts a request for permanent ("gain") focus.
    // Why:      Persistent media focus request (gain, usage=media), reused for every play.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const focusRequest = new AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
    //   .setAudioAttributes(new
    //   AudioAttributes.Builder().setUsage(USAGE_MEDIA).setContentType(CONTENT_TYPE_MUSIC).build())
    //   .setOnAudioFocusChangeListener((change) => this.onFocusChange(change), this.poller)
    //   .setWillPauseWhenDucked(true)
    //   .build();
    // ```
    /**
     * Defines focus request value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private val focusRequest: AudioFocusRequest =
        AudioFocusRequest.Builder(AudioManager.AUDIOFOCUS_GAIN)
            // What:     `.setAudioAttributes( AudioAttributes.Builder().setUsage(...).setContentType(...).build() )`
            //           sets the request's attributes, built by a NESTED builder chain:
            //           `AudioAttributes.Builder()` -> `.setUsage(AudioAttributes.USAGE_MEDIA)` ->
            //           `.setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)` -> `.build()`.
            // Why:      Declare this as MEDIA/MUSIC audio so the focus system treats it correctly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .setAudioAttributes(
            //   new AudioAttributes.Builder().setUsage(USAGE_MEDIA).setContentType(CONTENT_TYPE_MUSIC).build(),
            // )
            // ```
            .setAudioAttributes(
                AudioAttributes.Builder()
                    .setUsage(AudioAttributes.USAGE_MEDIA)
                    .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                    .build(),
            )
            // What:     `.setOnAudioFocusChangeListener({ change -> onFocusChange(change) }, poller)`
            //           registers the focus-change listener. The FIRST argument is a LAMBDA
            //           `{ change -> onFocusChange(change) }` (named param `change`, forwarding to the
            //           engine's `onFocusChange`); the SECOND argument `poller` is the `Handler` on
            //           which the listener is invoked (so it runs on the main thread).
            // Why:      Route focus changes (loss/gain) to `onFocusChange`, delivered on the main thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .setOnAudioFocusChangeListener((change) => this.onFocusChange(change), this.poller)
            // ```
            .setOnAudioFocusChangeListener({ change -> onFocusChange(change) }, poller)
            // What:     `.setWillPauseWhenDucked(true)` tells the framework not to duck this app by itself but to
            //           report a transient-duck focus loss to the listener.
            // Why:      Android never ducks AAudio output (`PlaybackActivityMonitor.UNDUCKABLE_PLAYER_TYPES`), which
            //           is what this engine plays through, so the listener lowers the volume itself (D134).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .setWillPauseWhenDucked(true)
            // ```
            .setWillPauseWhenDucked(true)
            // What:     `.build()` finalises the builder and returns the `AudioFocusRequest`.
            // Why:      Produce the reusable request object.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // .build()
            // ```
            .build()

    // What:     `private val transport: TransportWish = TransportWish(...)` builds the one place that takes a play
    //           or a pause. Each `{ ... }` is a small function handed in; `name = value` names the argument.
    // Why:      A pause from the audio focus or from pulled headphones has to reach a load still opening as well
    //           as the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly transport = new TransportWish(() => this.pendingLoad, ...);
    // ```
    /** Where every play and pause goes; see [TransportWish]. */
    private val transport: TransportWish = TransportWish(
        opening = { pendingLoad },
        engineWishesToPlay = { NativeBridge.nativeEnginePlayWhenReady(handle) },
        enginePlay = { NativeBridge.nativeEnginePlay(handle) },
        enginePause = { NativeBridge.nativeEnginePause(handle) },
    )

    // What:     `private var ducked: Boolean = false` declares whether a can-duck focus loss is lowering the gain.
    // Why:      A notification sound or a navigation prompt asks other apps to play quieter, not to stop; the flag is
    //           set while that interruption lasts and cleared when focus returns or is lost for good (D134).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private ducked = false;
    // ```
    /** Whether a short interruption that allows ducking currently lowers the gain. */
    private var ducked: Boolean = false

    // What:     `private val noisyReceiver: BroadcastReceiver = object : BroadcastReceiver() { ... }`
    //           declares a private read-only `BroadcastReceiver` as an OBJECT EXPRESSION: an anonymous
    //           instance EXTENDING `BroadcastReceiver` (note the `()` after the base name = superclass
    //           constructor call, since it is a class, not an interface). `onReceive` is overridden.
    // Why:      Pauses on a headphone unplug (`ACTION_AUDIO_BECOMING_NOISY`) so audio never jumps to
    //           the speaker.
    // Gotcha:   `object : BroadcastReceiver()` (WITH `()`) extends a CLASS; contrast `object : Runnable`
    //           (no `()`) which implements an INTERFACE.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const noisyReceiver: BroadcastReceiver = new (class extends BroadcastReceiver {
    //   onReceive(context: Context | null, intent: Intent | null) { ... }
    // })();
    // ```
    /**
     * Defines noisy receiver value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private val noisyReceiver: BroadcastReceiver = object : BroadcastReceiver() {
        // What:     `override fun onReceive(context: Context?, intent: Intent?) { ... }` overrides the
        //           receiver callback. Both params are NULLABLE (`Context?`, `Intent?`) because the
        //           framework may pass `null`.
        // Why:      Handle the incoming broadcast and pause when it is the becoming-noisy action.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // onReceive(context: Context | null, intent: Intent | null) { ... }
        // ```
        /**
         * Defines on receive behavior for this music-player component; the TypeScript-oriented notes above
         * explain its call shape and effects.
         */
        override fun onReceive(context: Context?, intent: Intent?) {
            // What:     `if (intent?.action == AudioManager.ACTION_AUDIO_BECOMING_NOISY) { ... }` is a
            //           guarded check. `intent?.action` is a SAFE CALL: read `.action` only if `intent`
            //           is non-null (else `null`); `==` then compares that nullable string against the
            //           becoming-noisy action constant (`null` never equals the constant, so a null
            //           intent is safely ignored).
            // Why:      Only react to the headphone-unplug broadcast, not any other delivery.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (intent?.action === AudioManager.ACTION_AUDIO_BECOMING_NOISY) { ... }
            // ```
            if (intent?.action == AudioManager.ACTION_AUDIO_BECOMING_NOISY) {
                // What:     `pausedByPhone()` pauses both tracks for good and tells the controller.
                // Why:      Audio must not come from the phone speaker, and a later focus gain must not resume it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.pausedByPhone();
                // ```
                pausedByPhone()
            }
        }
    }

    // What:     `init { ... }` is an INITIALIZER BLOCK running during construction (after the property
    //           initialisers above).
    // Why:      Validate the native engine spawned, register the becoming-noisy receiver, and start the
    //           poll loop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // (inside the constructor body)
    // ```
    init {
        // What:     `if (handle == 0L) { throw IllegalStateException("native engine worker could not be spawned") }`
        //           checks the handle against `0L` (a `Long` zero) and throws if the native engine
        //           could not be created.
        // Why:      A zero handle means the native worker thread failed to spawn; fail construction loudly.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.handle === 0n) throw new IllegalStateException("native engine worker could not be spawned");
        // ```
        if (handle == 0L) {
            throw IllegalStateException("native engine worker could not be spawned")
        }
        // What:     Load the kept slider percentage and turn it into the shared Rust gain factor before any track
        //           can load, then apply it to the native engine at once.
        // Why:      A play started by a headset, notification or another app opens the service without the app's
        //           screen, so its very first sample must already carry the kept volume.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const kept = SessionStore.loadAppVolumePercent(appContext);
        // this.appVolumeGain = gainOfAppVolume(kept);
        // this.applyVolumeGain();
        // ```
        /** Kept slider percentage from the session preferences, or 100 when unreadable. */
        val keptPercent: Int = SessionStore.loadAppVolumePercent(appContext)
        appVolumeGain = gainOfAppVolume(keptPercent)
        applyVolumeGain()
        Log.i(LOG_TAG, "app volume start percent=$keptPercent gain=$appVolumeGain")
        // What:     `ContextCompat.registerReceiver(appContext, noisyReceiver,
        //           IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY), ContextCompat.RECEIVER_NOT_EXPORTED)`
        //           registers the receiver for the becoming-noisy action. `IntentFilter(...)` constructs
        //           a filter for that one action; `ContextCompat.RECEIVER_NOT_EXPORTED` flags the receiver
        //           as NOT visible to other apps.
        // Why:      Start listening for headphone-unplug so the engine can pause on it. The COMPAT call
        //           (not `appContext.registerReceiver(..., Context.RECEIVER_NOT_EXPORTED)`) is what keeps
        //           the minSdk floor at 26: `Context.RECEIVER_NOT_EXPORTED` is an API-33 field, so naming
        //           it directly would force minSdk 33, whereas `ContextCompat` carries the constant at all
        //           levels and applies the export flag only on API 33+ (a no-op on 26-32, where this
        //           system-protected broadcast registers fine without it).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ContextCompat.registerReceiver(
        //   appContext,
        //   noisyReceiver,
        //   new IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY),
        //   ContextCompat.RECEIVER_NOT_EXPORTED,
        // );
        // ```
        ContextCompat.registerReceiver(
            appContext,
            noisyReceiver,
            IntentFilter(AudioManager.ACTION_AUDIO_BECOMING_NOISY),
            ContextCompat.RECEIVER_NOT_EXPORTED,
        )
        // What:     `poller.postDelayed(pollTask, POLL_MS)` schedules the first poll after `POLL_MS`
        //           milliseconds, kicking off the self-rescheduling loop.
        // Why:      Begin polling the native pull-state to drive the push callbacks.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.poller.postDelayed(pollTask, POLL_MS);
        // ```
        poller.postDelayed(pollTask, POLL_MS)
    }

    // What:     `override fun load(uri: String, play: Boolean) { ... }` implements `AudioEngine.load`.
    // Why:      Start loading a track by URI into the native engine without touching the gain of the track still
    //           playing. The descriptor open asks the media provider, which can stall for seconds, so it runs on a
    //           background thread with a time limit; the gain lookup also starts now so an answer that arrives
    //           while the file opens is used at the start. The rest (focus, the native load at its starting gain,
    //           the optional seek) continues on the main thread when the open answers. Calls that arrive meanwhile
    //           (`play`, `pause`, `seekTo`) are kept on the pending load and applied when it completes. NOTE: it
    //           deliberately does NOT reset `endedHandled` here: the worker clears the native `ended` flag
    //           asynchronously, so an eager reset would let a poll between this load and that clear see the OLD
    //           `ended=true` with `endedHandled=false` and fire `onTrackEnded` a second time (a skipped track).
    //           The falling-edge rearm in `poll()` is the correct place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // load(uri: string, play: boolean, savedSessionGain: number | null = null): void {
    //   const generation = ++this.loadGeneration;
    //   const tableGain = TruePeakGain.tableGain(uri);
    //   this.pending = { generation, uri, play, seekSec: null, savedGain: savedSessionGain, tableGain,
    //     gainWhileOpening: null };
    //   if (gainLookupNeeded(tableGain)) this.launchGainLookup(generation, uri);
    //   this.opener.open(uri, (outcome) => mainThread.post(() => this.finishLoad(generation, outcome)));
    // }
    // ```
    /**
     * Starts loading [uri]; the descriptor opens off the main thread and playback begins when it answers.
     *
     * @param uri track to load
     * @param play whether playback should start once the track is loaded and audio focus is granted
     * @param savedSessionGain gain the saved session sealed with this track's address, or null for an ordinary load
     */
    override fun load(uri: String, play: Boolean, savedSessionGain: Float?) {
        startOpening(uri = uri, play = play, savedSessionGain = savedSessionGain, keepsCurrent = false)
    }

    /** Tells the engine which track follows the playing one; its file opens once the playing one is whole. */
    override fun prepareNext(uri: String?) {
        nextAhead.follow(uri)
    }

    /** Lets an unfinished next track of a leaving volume go and cancels an open on it. */
    override fun volumeLeaving(folder: String) {
        /** Whether the engine must be asked to let go a held next track on the leaving volume. */
        val askLetGo: Boolean = nextAhead.leaving { uri -> LeavingVolumes.liesOn(uri, folder) }
        if (!askLetGo) {
            return
        }
        /** Whether a whole next track remains held in memory. */
        val wholeRemains: Boolean =
            if (handle == 0L) false else NativeBridge.nativeEngineLetGoOfNextIfUnfinished(handle)
        nextAhead.afterLetGo(wholeRemains = wholeRemains)
    }

    /** A track is kept only while one is loaded and no earlier open stands in for it. */
    override fun keepsCurrentWhileOpening(): Boolean =
        !unloaded && engineUri != null && pendingLoad?.keepsCurrent != false

    /** Opens the file while the loaded track goes on. */
    override fun loadBehindCurrent(uri: String, play: Boolean, savedSessionGain: Float?) {
        startOpening(uri = uri, play = play, savedSessionGain = savedSessionGain, keepsCurrent = true)
    }

    /** Drops the open under way; its late descriptor is closed by [finishLoad]. */
    override fun cancelOpening(): LeftBehind? {
        if (pendingLoad != null) {
            Log.i(LOG_TAG, "RustEngine.cancelOpening")
            loadGeneration += 1
            // The cancelled load's lookups are no longer wanted, including one still waiting for a place.
            gainLookups.begin(loadGeneration)
            pendingLoad = null
            queuedLoads.withdrawn()
        }
        // A track the worker already holds cannot be withdrawn: the worker has closed the earlier track's output,
        // so that track is asked for again by the caller. Forgetting the hand-over also ends its watch.
        /** Where the earlier track stood, or null when the worker holds nothing that nobody was told about. */
        val left: LeftBehind? = handed.withdraw()
        if (left == null || unloaded) {
            return null
        }
        NativeBridge.nativeEnginePause(handle)
        return left
    }

    /** Says the track still opening is wanted playing, without starting one that is being left. */
    override fun playOpening() {
        // What:     `val load: PendingLoad? = pendingLoad` keeps the load whose file is still opening, or null.
        // Why:      such a load starts by its own flag; a track the worker holds is started in the engine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const load = this.pendingLoad;
        // ```
        /** Load still opening its file, or null when none is. */
        val load: PendingLoad? = pendingLoad
        if (load != null) {
            load.play = true
        } else if (handed.load != null && requestFocus()) {
            NativeBridge.nativeEnginePlay(handle)
        }
    }

    /** Keeps the second for the track still opening, leaving the loaded one where it is. */
    override fun seekOpening(positionSec: Double) {
        /** Load still opening, or null when none is. */
        val load: PendingLoad? = pendingLoad
        if (load == null) {
            seekTo(positionSec)
        } else {
            load.seekSec = positionSec
        }
    }

    /** A load that keeps no track is the one still opening. */
    // What:     `override` fills in the interface's method. The body is the plain function of the same name in
    //           OpeningBehind.kt; the long `dev.monochromatic...` path tells Kotlin to call that one and not this
    //           method again.
    // Why:      The decision is then testable without the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // opensFromSilence(): boolean { return opensFromSilence(this.pendingLoad); }
    // ```
    override fun opensFromSilence(): Boolean = dev.monochromatic.musicplayer.opensFromSilence(pendingLoad)

    /** Registers the handler told when such a load has its file. */
    override fun setOnOpenedFromSilence(callback: () -> Unit) {
        onOpenedFromSilence = callback
    }

    /** Registers the handler told when the worker has taken the newly opened track. */
    override fun setOnOpened(callback: (uri: String) -> Unit) {
        onOpened = callback
    }

    /** Opens [uri] off the main thread; with [keepsCurrent] the loaded track goes on until the file is open. */
    private fun startOpening(uri: String, play: Boolean, savedSessionGain: Float?, keepsCurrent: Boolean) {
        Log.i(LOG_TAG, "RustEngine.load ${uri.substringAfterLast('/')} play=$play keepsCurrent=$keepsCurrent")
        if (replacingUnplayable) {
            transport.carryToReplacement(keepsCurrent = keepsCurrent)
        } else {
            transport.personSpoke()
        }
        unloaded = false
        if (!keepsCurrent) {
            // This load replaces the engine's track: a take still awaited must not be told after it.
            handed.settled()
        }
        /** Number of this load; a later load makes every answer to this one stale. */
        val generation: Int = ++loadGeneration
        // A newer load wakes older lookups still waiting for a measurement place, so they leave before opening.
        gainLookups.begin(generation)
        // What:     `gainInMemory` reads this track's gain from the shared memory table, or from what the music
        //           folder's file holds, without creating the service and without waiting for the cache actor.
        // Why:      A start reads its saved gain from memory, so a hit asks the cache nothing more; a miss/null
        //           starts the cache lookup while the file opens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const tableGain = gainInMemory(app, uri);
        // ```
        /** Gain that stands in memory for this track, or null on a miss. */
        val tableGain: Float? = MusicFolderMeasuring.gainInMemory(appContext, uri)
        /** Token of this load, so bytes read ahead for its track become the playing ones. */
        val loadToken: Long = if (nextAhead.holds(uri)) nextAhead.token else freshToken()
        pendingLoad = PendingLoad(
            generation = generation,
            uri = uri,
            play = play,
            savedGain = savedSessionGain,
            keepsCurrent = keepsCurrent,
            askedAtMs = SystemClock.elapsedRealtime(),
            tableGain = tableGain,
            token = loadToken,
        )
        // A failure of an older queued load belongs to a replaced request from here on, queued or not.
        queuedLoads.requested()
        if (gainLookupNeeded(tableGain)) {
            launchGainLookup(generation = generation, uri = uri)
        }
        /** What of this track the engine has in memory. */
        val inMemory: TrackInMemory = nextAhead.inMemory(uri = uri, playingUri = engineUri) { token ->
            NativeBridge.nativeEngineNextIsWhole(handle, token)
        }
        /** The start that needs no file, or null; [finishLoad] opens the file after all when the engine says no. */
        val withoutFile: LoadStart? = when (inMemory) {
            TrackInMemory.NEXT_WHOLE -> LoadStart.FromHeld(token = loadToken)
            TrackInMemory.PLAYING -> LoadStart.Again
            TrackInMemory.NO -> null
        }
        if (withoutFile != null) {
            poller.post { finishLoad(generation = generation, uri = uri, start = withoutFile) }
            return
        }
        descriptorOpener.open(uri) { outcome ->
            poller.post {
                finishLoad(generation = generation, uri = null, start = LoadStart.FromDescriptor(outcome = outcome))
            }
        }
    }

    /**
     * Returns the gain known for [uri] while it is the loaded or still-opening track, or null when none is known.
     *
     * @param uri track address whose known gain is asked for
     */
    override fun knownGain(uri: String): Float? {
        // What:     `if (unloaded) return null` answers no known gain after an unload.
        // Why:      An unloaded engine holds no track to save a gain for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (unloaded) return null;
        // ```
        if (unloaded) {
            return null
        }
        // What:     `val opening: PendingLoad? = pendingLoad` reads the load whose file is still opening, if any.
        // Why:      A save while a resume opens must keep that load's known saved gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const opening = pendingLoad;
        // ```
        /** Load still opening its file, or null when none is. */
        val opening: PendingLoad? = pendingLoad
        if (opening != null && opening.uri == uri) {
            return knownStartingGain(
                tableGain = opening.tableGain,
                savedGain = opening.savedGain,
                gainFoundWhileOpening = opening.gainWhileOpening,
            )
        }
        // What:     `if (knownGainUri != uri || knownGainGeneration != loadedGeneration) return null` answers null when
        //           the recorded known gain belongs to no currently loaded track or another address.
        // Why:      An old track's gain must not be saved under a newer track's address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (knownGainUri !== uri || knownGainGeneration !== loadedGeneration) return null;
        // ```
        if (knownGainUri != uri || knownGainGeneration != loadedGeneration) {
            return null
        }
        return knownGainValue
    }

    // What:     `private fun launchGainLookup(generation: Int, uri: String)` hands one track's gain lookup to the
    //           shared launcher.
    // Why:      The launcher runs the lookup concurrent with the descriptor open inside the measurement limit and
    //           posts the answer back to the main thread, so a song a skip left opens no file.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private launchGainLookup(generation: number, uri: string): void {
    //   this.gainLookups.launch(generation, uri);
    // }
    // ```
    /**
     * Starts resolving a gain for load [generation] off the main thread and delivers it on the main thread.
     *
     * @param generation load generation the answer belongs to
     * @param uri track whose normalization gain is resolved
     */
    private fun launchGainLookup(generation: Int, uri: String) {
        gainLookups.launch(generation, uri)
    }

    // What:     `private fun deliverGain(generation: Int, gain: Float?)` posts one answered gain to the main
    //           thread and applies it to the loaded or opening song of `generation`.
    // Why:      The answer arrives on a lookup coroutine; the engine's pending load and loaded track are
    //           main-thread state, so the delivery runs there in order with loads and commands.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private deliverGain(generation: number, gain: number | null): void {
    //   this.poller.post(() => { /* apply gain to its generation */ });
    // }
    // ```
    /**
     * Posts [gain] to the main thread and applies it to load [generation]'s song when that song still owns it.
     *
     * @param generation load generation the answer belongs to
     * @param gain normalization gain from the cache or a measurement, or null when the lookup could not run
     */
    private fun deliverGain(generation: Int, gain: Float?) {
        poller.post {
            if (handle == 0L) {
                return@post
            }
            /** Where this answered gain belongs, or Ignore when it belongs to no current track. */
            val delivery: GainDelivery = gainDelivery(
                generation = generation,
                pendingGeneration = pendingLoad?.generation,
                loadedGeneration = loadedGeneration,
                gain = gain,
            )
            when (delivery) {
                is GainDelivery.ForOpening -> {
                    /** Load still opening this answer's file, or null when a newer load replaced it. */
                    val opening: PendingLoad? = pendingLoad
                    if (opening != null && opening.generation == generation) {
                        opening.gainWhileOpening = delivery.gain
                    }
                }
                is GainDelivery.ForLoadedTrack -> {
                    // What:     `knownGainValue = delivery.gain` records the late gain as the loaded track's known
                    //           gain for the saved session.
                    // Why:      The track is now known at this gain, and a later save stores it.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // knownGainValue = delivery.gain;
                    // ```
                    knownGainValue = delivery.gain
                    NativeBridge.nativeEngineSetNormalizationGain(handle, delivery.gain)
                }
                GainDelivery.Ignore -> {
                }
            }
        }
    }

    // What:     `private fun finishLoad(generation: Int, outcome: DescriptorOutcome<ParcelFileDescriptor>)`
    //           completes a load on the main thread once the descriptor open answered.
    // Why:      A stale answer (the user already chose another track) only closes its descriptor. A failed or
    //           stalled open stops the old track, so the deck does not keep playing something other than the chosen
    //           track, and tells the controller so it can show a message.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private finishLoad(generation: number, outcome: DescriptorOutcome): void {
    //   if (generation !== this.loadGeneration) { outcome.descriptor?.close(); return; }
    //   const load = this.pending; this.pending = null;
    //   if (outcome.kind !== "opened") { nativePause(); this.onLoadFailed?.(load.uri, reason); return; }
    //   const resolved = resolveStartGain(load.tableGain, () => TruePeakGain.tableGain(load.uri),
    //     load.savedGain, load.gainWhileOpening);
    //   nativeLoad(handle, fd, startPlaying, resolved.gain);
    //   loadedGeneration = generation;
    //   /* apply the kept seek, then resolved.lateGain when it differs from a saved gain */
    // }
    // ```
    /** Resolves the gain a pending load begins at from the table, the saved session and the answer that arrived. */
    private fun resolveLoadGain(load: PendingLoad): StartGainResolution {
        return resolveStartGain(
            tableGainAtLoad = load.tableGain,
            readTableGain = { MusicFolderMeasuring.gainInMemory(appContext, load.uri) },
            savedGain = load.savedGain,
            gainFoundWhileOpening = load.gainWhileOpening,
        )
    }

    /** Finishes a load whose native call started it, from the descriptor or from the bytes held ahead. */
    private fun loadStarted(
        generation: Int,
        load: PendingLoad,
        resolved: StartGainResolution,
        secondBefore: Double,
        playedBefore: Boolean,
    ) {
        knownGainGeneration = generation
        knownGainUri = load.uri
        knownGainValue = resolved.knownGain
        Log.i(LOG_TAG, "track start gain source=${resolved.source} gain=${resolved.gain}")
        queuedLoads.queued(load.uri)
        engineUri = load.uri
        transport.openingTookOver()
        loadedGeneration = generation
        load.seekSec?.let { seconds -> NativeBridge.nativeEngineSeek(handle, seconds) }
        resolved.lateGain?.let { lateGain ->
            knownGainValue = lateGain
            NativeBridge.nativeEngineSetNormalizationGain(handle, lateGain)
        }
        if (load.keepsCurrent) {
            handed.handedOver(
                HandedOverBehind.Load(
                    uri = load.uri,
                    number = queuedLoads.count(),
                    before = takenUri,
                    secondBefore = secondBefore,
                    playedBefore = playedBefore,
                ),
            )
            awaitTakeOver(
                uri = load.uri,
                gain = knownGainValue,
                loadNumber = queuedLoads.count(),
                deadlineMs = load.askedAtMs + OPEN_TIMEOUT_MS,
            )
        } else {
            takenUri = load.uri
            takenGain = knownGainValue
            onOpenedFromSilence?.invoke()
        }
    }

    /**
     * How a load is started:
     * from a descriptor just opened,
     * from the whole bytes held ahead,
     * or from the playing track's held bytes again.
     */
    private sealed interface LoadStart {
        /** Word for where the track's bytes come from, for the log. */
        val from: String

        /** Starts from the descriptor an open answered with. */
        class FromDescriptor(val outcome: DescriptorOutcome<ParcelFileDescriptor>) : LoadStart {
            /** Where these bytes come from, as the log names it. */
            override val from: String = "file"
        }

        /** Starts from the whole bytes held ahead under [token]. */
        class FromHeld(val token: Long) : LoadStart {
            /** Where these bytes come from, as the log names it. */
            override val from: String = "memory, read ahead"
        }

        /** Starts again from the bytes held for the playing track. */
        data object Again : LoadStart {
            /** Where these bytes come from, as the log names it. */
            override val from: String = "memory, played before"
        }
    }

    /**
     * Finishes a load on the main thread with [start], which says how the native engine is called.
     * A stale answer only closes its descriptor; a refused descriptor open or a failed native start stops the old track
     * and tells the controller. When the held bytes went after all, the file is opened and its descriptor starts it.
     */
    private fun finishLoad(
        generation: Int,
        uri: String?,
        start: LoadStart,
    ) {
        /** Outcome of a descriptor open when this load came from one. */
        val outcome: DescriptorOutcome<ParcelFileDescriptor>? =
            if (start is LoadStart.FromDescriptor) start.outcome else null
        if (generation != loadGeneration || handle == 0L) {
            Log.i(LOG_TAG, "dropping the answer of a stale load generation=$generation")
            if (outcome is DescriptorOutcome.Opened) {
                outcome.descriptor.close()
            }
            return
        }
        /** The load this answer belongs to, with the calls that arrived while it was opening. */
        val load: PendingLoad = pendingLoad ?: return
        if (uri != null && load.uri != uri) {
            return
        }
        pendingLoad = null
        /** Whether a -1 answer opens the file and starts it after all. */
        var mayOpenAgain: Boolean = false
        /** Calls the native start with whether to play and the starting gain. */
        var nativeStart: (Boolean, Float) -> Int = { _, _ -> -1 }
        when (start) {
            is LoadStart.FromDescriptor -> {
                if (start.outcome !is DescriptorOutcome.Opened) {
                    Log.w(
                        LOG_TAG,
                        "could not open a descriptor for ${load.uri}: ${start.outcome}",
                    )
                    failOpening(
                        load = load,
                        reason =
                            if (start.outcome == DescriptorOutcome.TimedOut) {
                                LoadFailure.TIMED_OUT
                            } else {
                                LoadFailure.UNREADABLE
                            },
                    )
                    return
                }
                /** The open descriptor this load starts from. */
                val opened: DescriptorOutcome.Opened<ParcelFileDescriptor> = start.outcome
                nativeStart = { startPlaying, gain ->
                    opened.descriptor.use {
                        NativeBridge.nativeEngineLoad(handle, it.fd, load.token, startPlaying, gain)
                    }
                }
            }
            is LoadStart.FromHeld -> {
                mayOpenAgain = true
                /** Token the held next track is known by. */
                val heldToken: Long = start.token
                nativeStart = { startPlaying, gain ->
                    NativeBridge.nativeEngineLoadNext(handle, heldToken, startPlaying, gain)
                }
            }
            LoadStart.Again -> {
                mayOpenAgain = true
                nativeStart = { startPlaying, gain -> NativeBridge.nativeEngineLoadAgain(handle, startPlaying, gain) }
            }
        }
        /** Whether to start playing: wanted by the caller (as last changed while loading) and granted focus. */
        val startPlaying: Boolean = load.play && requestFocus()
        /** One finished load's starting gain, source label, known gain, and any differing late answer. */
        val resolved: StartGainResolution = resolveLoadGain(load)
        /** Where the track that goes on stood before the worker was handed the new one. */
        val secondBefore: Double = if (load.keepsCurrent) NativeBridge.nativeEnginePositionSec(handle) else 0.0
        /** Whether that track was wanted playing; the load below replaces the engine's wish. */
        val playedBefore: Boolean = load.keepsCurrent && NativeBridge.nativeEnginePlayWhenReady(handle)
        /** Native return code, 0 for success. */
        val result: Int = nativeStart(startPlaying, resolved.gain)
        if (result == -1 && mayOpenAgain) {
            pendingLoad = load
            descriptorOpener.open(load.uri) { openOutcome ->
                poller.post {
                    finishLoad(
                        generation = generation,
                        uri = null,
                        start = LoadStart.FromDescriptor(outcome = openOutcome),
                    )
                }
            }
            return
        }
        if (result != 0) {
            Log.w(LOG_TAG, "native load failed (code $result) for ${load.uri}")
            failOpening(load = load, reason = LoadFailure.UNREADABLE)
            return
        }
        Log.i(LOG_TAG, "track start from=${start.from}")
        if (start != LoadStart.Again) {
            // The track ahead that was held either became this load or was let go by it; a repeat leaves it held.
            nextAhead.reset()
        }
        loadStarted(
            generation = generation,
            load = load,
            resolved = resolved,
            secondBefore = secondBefore,
            playedBefore = playedBefore,
        )
    }

    /** Keeps the next track's open descriptor in the native engine, or forgets it. */
    private fun finishOpeningNext(
        generation: Int,
        uri: String,
        token: Long,
        outcome: DescriptorOutcome<ParcelFileDescriptor>,
    ) {
        if (handle == 0L || unloaded || !nextAhead.acceptOpen(generation = generation, uri = uri, token = token)) {
            if (outcome is DescriptorOutcome.Opened) {
                outcome.descriptor.close()
            }
            return
        }
        if (outcome !is DescriptorOutcome.Opened) {
            nextAhead.noteRefused()
            return
        }
        /** Native return code, 0 held, 1 refused. */
        val result: Int = outcome.descriptor.use { descriptor ->
            NativeBridge.nativeEngineHoldNext(handle, token, descriptor.fd)
        }
        if (result == 0) {
            nextAhead.noteHeld()
        } else {
            if (result == 1) {
                Log.i(LOG_TAG, "the next track was refused for want of room")
            } else {
                Log.w(LOG_TAG, "could not hold the next track ahead (code $result)")
            }
            nextAhead.noteRefused()
        }
    }

    /** Forgets the next track held ahead, in the engine too, and lets a late open close its descriptor. */
    private fun clearNextAhead() {
        nextAhead.reset()
        if (handle != 0L) {
            NativeBridge.nativeEngineHoldNext(handle, 0L, -1)
        }
    }

    /**
     * Opens the next track's descriptor once the playing file is whole;
     * the native engine reads it at once or refuses it.
     */
    private fun tryOpenNext() {
        if (handle == 0L || unloaded) {
            return
        }
        /** Whether a load opens now; the track that follows is taken up once it has taken over. */
        val loading: Boolean = pendingLoad != null
        if (nextAhead.takeUp(loading = loading, playingUri = engineUri)) {
            NativeBridge.nativeEngineHoldNext(handle, 0L, -1)
        }
        /** Address of the next track, or null when none waits. */
        val desired: String = nextAhead.desiredUri ?: return
        /** Whether the playing file is whole in memory. */
        val playingWhole: Boolean = NativeBridge.nativeEnginePlayingIsWhole(handle)
        /** Whether the next track's volume is leaving or gone. */
        val away: Boolean = LeavingVolumes.isAway(desired)
        if (!nextAhead.shouldOpen(playingWhole = playingWhole, loading = loading, away = away)) {
            return
        }
        /** Token this open's file will be held under. */
        val token: Long = freshToken()
        /** Count of changes to the desired next track, so a late answer is told stale. */
        val generation: Int = nextAhead.generation
        nextAhead.startedOpening(token)
        nextDescriptorOpener.open(desired) { outcome ->
            poller.post { finishOpeningNext(generation = generation, uri = desired, token = token, outcome = outcome) }
        }
    }

    /** A number no earlier track of this engine was known by. */
    private fun freshToken(): Long {
        tokenSeed += 1
        return tokenSeed
    }

    /** Told when a failed read has stopped the sound and no announcement explains it. */
    private var onReadFailed: (() -> Unit)? = null

    /** Waits out the announcement of a leaving volume before a failed read is told. */
    private val readStops: ReadStopWatch = ReadStopWatch { SystemClock.elapsedRealtime() }

    /** Whether the load being asked for replaces a file that could not be played. */
    private var replacingUnplayable: Boolean = false

    /** Keeps the handler for a failed read. */
    override fun setOnReadFailed(callback: () -> Unit) {
        onReadFailed = callback
    }

    /** Marks the loads made by [load] as replacements, also when it throws. */
    override fun loadInPlaceOfUnplayable(load: () -> Unit) {
        replacingUnplayable = true
        try {
            load()
        } finally {
            replacingUnplayable = false
        }
    }

    /** Told when the phone paused for good on its own; the controller sets it. */
    private var onPausedByPhone: (() -> Unit)? = null

    /** Keeps the handler for [pausedByPhone]. */
    override fun setOnPausedByPhone(callback: () -> Unit) {
        onPausedByPhone = callback
    }

    /** Pauses for good because the phone says so: no later gain, and no replacement of a bad file, starts again. */
    private fun pausedByPhone() {
        handed.wish(play = false)
        readStops.hush()
        transport.pauseForGood()
        onPausedByPhone?.invoke()
    }

    /**
     * Ends a load that could not start. A track that goes on behind it is left as it is; with none, playing stops
     * and nothing counts as loaded, so no second of an earlier track is read under this one's name.
     */
    private fun failOpening(load: PendingLoad, reason: LoadFailure) {
        if (load.keepsCurrent) {
            queuedLoads.withdrawn()
        } else {
            transport.stopForFailedOpen()
            unloaded = true
        }
        onLoadFailed?.invoke(load.uri, reason)
    }

    /**
     * Tells [onOpened] once the engine worker has taken load [loadNumber]: from then the engine's seconds are those
     * of that track. A worker that sits on the file past [deadlineMs] makes the open a failed one, see
     * [giveUpOnWorker]. Nothing here waits on a thread.
     */
    private fun awaitTakeOver(uri: String, gain: Float?, loadNumber: Long, deadlineMs: Long) {
        takeOverWatch.watch(
            load = object : TakeOverWatch.Load {
                // An unload since has dropped the track, which must not come back as the loaded one; a load handed
                // over later is waited for by its own watch.
                /** Unloaded, withdrawn, replaced, or overtaken by a later hand-over. */
                override fun dropped(): Boolean = handle == 0L || unloaded || handed.load?.number != loadNumber

                /** The worker has finished with this load. */
                override fun taken(): Boolean =
                    !returnFromFailedBehind() && NativeBridge.nativeEngineHandledLoad(handle) >= loadNumber

                /** A newer open may still fail, after which this one is the one to give up. */
                override fun heldBack(): Boolean = pendingLoad != null

                /** Remembers the track as the one a stuck open goes back to, and tells the controller. */
                override fun onTaken() {
                    handed.settled()
                    takenUri = uri
                    takenGain = gain
                    onOpened?.invoke(uri)
                }

                /** Ends the open as a failed one. */
                override fun onGivenUp() {
                    giveUpOnWorker(uri, NativeBridge.nativeEnginePositionSec(handle), LoadFailure.TIMED_OUT)
                }
            },
            deadlineMs = deadlineMs,
        )
    }

    /**
     * Fails the open of [uri], which the worker holds and does not finish. The worker closed the output of the track
     * that went on before it began to read, so that track is opened again, paused at its second: it is shown and
     * saved as before, and the worker returns to it if it ever comes free.
     */
    private fun giveUpOnWorker(uri: String, second: Double, reason: LoadFailure) {
        handed.settled()
        Log.w(LOG_TAG, "the engine worker did not take ${uri.substringAfterLast('/')}: ${reason.name}")
        transport.pauseForGood()
        /** Track the worker last took, or null when there is none to go back to. */
        val before: String? = takenUri
        // A track whose own volume is leaving is not opened again here: the controller holds it and its place.
        if (before == null || LeavingVolumes.isAway(before)) {
            unloaded = true
        } else {
            startOpening(uri = before, play = false, savedSessionGain = takenGain, keepsCurrent = false)
            seekTo(second)
        }
        onLoadFailed?.invoke(uri, reason)
    }

    /**
     * Goes back to the track that played when the worker could not open the one handed to it behind that track, for
     * instance because its card left in between. The worker's seconds are gone with the failure, so the second noted
     * at the hand-over is used.
     *
     * @return whether there was such a failure
     */
    private fun returnFromFailedBehind(): Boolean {
        /** The load handed over behind a playing track, if one is still awaited. */
        val behind: HandedOverBehind.Load = handed.load ?: return false
        if (NativeBridge.nativeEngineFailedLoad(handle) != behind.number) {
            return false
        }
        giveUpOnWorker(behind.uri, behind.secondBefore, LoadFailure.UNREADABLE)
        return true
    }

    /** The load last handed over behind a playing track, until the worker's take of it is told. */
    private val handed: HandedOverBehind = HandedOverBehind()

    // What:     `private suspend fun resolveNormalizationGain(uri: String): Float? = ...` declares a
    //           PRIVATE SUSPEND function returning a NULLABLE `Float?`.
    // Why:      Resolve the track's true-peak normalization gain through the native decision service while its
    //           descriptor open uses the same time limit as every other descriptor open: a stalled provider costs
    //           one timeout and a closed late descriptor instead of pinning a Default compute thread. A track that
    //           cannot be fingerprinted or whose descriptor cannot be opened in time gets null and stays at the
    //           unknown-level start instead of falling back to full level.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private async resolveNormalizationGain(uri: string): Promise<number | null> {
    //   return await normalizationGainResolver.resolve(uri);
    // }
    // ```
    /**
     * Resolves [uri]'s normalization gain through the time-limited descriptor open, or null when the lookup
     * cannot run so the track stays at the unknown-level start.
     */
    private suspend fun resolveNormalizationGain(uri: String): Float? =
        // A track of a folder that holds its own levels is answered from that file, or measured into it.
        MusicFolderMeasuring.gainForPlayback(appContext, uri) { track -> normalizationGainResolver.resolve(track) }

    /**
     * Opens [uri] and keeps the descriptor only when the engine could start what it reads, so that a file that opens
     * and does not decode never takes the place of the track that plays. Runs on the thread that opens files, under
     * the same time limit as the open.
     */
    private fun openStartableDescriptor(uri: String): ParcelFileDescriptor? {
        /** Descriptor of the file as opened, before it is looked into. */
        val descriptor: ParcelFileDescriptor = openDescriptor(uri) ?: return null
        if (NativeBridge.nativeCanStart(descriptor.fd)) {
            return descriptor
        }
        Log.w(LOG_TAG, "the engine cannot start ${uri.substringAfterLast('/')}")
        descriptor.close()
        return null
    }

    // What:     `private fun openDescriptor(uri: String): ParcelFileDescriptor? = try { ... } catch (failure:
    //           Exception) { ... }`
    //           declares a private function returning a NULLABLE `ParcelFileDescriptor?` via an EXPRESSION
    //           BODY that is a TRY EXPRESSION (its value is the `try` block's value, or `null` from the catch).
    // Why:      Open a read-only descriptor for the track: a bare absolute path via
    //           `ParcelFileDescriptor.open`, everything else (the `content://` URIs the library actually
    //           yields) via the content resolver. Returns `null` when it cannot be opened.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private openDescriptor(uri: string): ParcelFileDescriptor | null {
    //   try {
    //     return uri.startsWith("/")
    //       ? ParcelFileDescriptor.open(new File(uri), ParcelFileDescriptor.MODE_READ_ONLY)
    //       : this.appContext.contentResolver.openFileDescriptor(Uri.parse(uri), "r");
    //   } catch (e) {
    //     console.warn(LOG_TAG, `openDescriptor failed for ${uri}`, e);
    //     return null;
    //   }
    // }
    // ```
    /**
     * Defines open descriptor behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    private fun openDescriptor(uri: String): ParcelFileDescriptor? =
        try {
            // What:     `if (uri.startsWith("/")) { ... } else { ... }` is an IF EXPRESSION: it evaluates to
            //           one of the two branch values (which becomes the `try`'s value). `uri.startsWith("/")`
            //           tests whether the URI is a bare absolute filesystem path.
            // Why:      An absolute path is opened directly as a file; anything else is a provider URI.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // uri.startsWith("/") ? <file path branch> : <content resolver branch>
            // ```
            if (uri.startsWith("/")) {
                // What:     `ParcelFileDescriptor.open(File(uri), ParcelFileDescriptor.MODE_READ_ONLY)`
                //           opens a `File(uri)` (constructed from the path, no `new`) in read-only mode and
                //           returns a `ParcelFileDescriptor`. This is the `then`-branch value.
                // Why:      Open a bare absolute path directly.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // ParcelFileDescriptor.open(new File(uri), ParcelFileDescriptor.MODE_READ_ONLY)
                // ```
                ParcelFileDescriptor.open(File(uri), ParcelFileDescriptor.MODE_READ_ONLY)
            } else {
                // What:     `appContext.contentResolver.openFileDescriptor(Uri.parse(uri), "r")` parses the
                //           string to a `Uri` and opens it read-only (`"r"`) through the content resolver,
                //           returning a nullable `ParcelFileDescriptor?`. This is the `else`-branch value.
                // Why:      Open a `content://` (provider) URI via the resolver.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.appContext.contentResolver.openFileDescriptor(Uri.parse(uri), "r")
                // ```
                appContext.contentResolver.openFileDescriptor(Uri.parse(uri), "r")
            }
        } catch (expectedFailure: Exception) {
            // What:     `Log.w(LOG_TAG, "openDescriptor failed for $uri", expectedFailure)` logs the open failure
            //           with the throwable.
            // Why:      Make the failure visible before falling back to `null`.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(LOG_TAG, `openDescriptor failed for ${uri}`, e);
            // ```
            Log.w(LOG_TAG, "openDescriptor failed for $uri", expectedFailure)
            // What:     `null` is the catch block's value (and thus the function's return on failure): the
            //           NULL variant of the `ParcelFileDescriptor?` return type.
            // Why:      Signal "could not open" to the caller without throwing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return null;
            // ```
            null
        }

    // What:     `override fun play() { ... }` implements `AudioEngine.play`.
    // Why:      Resume playback, but only if audio focus is granted.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // play(): void { if (this.requestFocus()) NativeBridge.nativeEnginePlay(this.handle); }
    // ```
    /**
     * Defines play behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    override fun play() {
        transport.personSpoke()
        handed.wish(play = true)
        readStops.restart()
        /** The load still opening its file, whose start state this call changes. */
        val load: PendingLoad? = pendingLoad
        if (load != null) {
            load.play = true
            // With no track going on behind it there is nothing more to start yet.
            if (!load.keepsCurrent) {
                return
            }
        }
        // What:     `if (requestFocus()) { NativeBridge.nativeEnginePlay(handle) }` requests focus (a side
        //           effect) and plays only if it was granted.
        // Why:      Do not play over another app that holds focus.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.requestFocus()) NativeBridge.nativeEnginePlay(this.handle);
        // ```
        if (requestFocus()) {
            // What:     `NativeBridge.nativeEnginePlay(handle)` calls the native play via JNI.
            // Why:      Begin/resume native playback.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // NativeBridge.nativeEnginePlay(this.handle);
            // ```
            NativeBridge.nativeEnginePlay(handle)
        }
    }

    // What:     `override fun pause() { ... }` implements `AudioEngine.pause`.
    // Why:      Pause playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // pause(): void { NativeBridge.nativeEnginePause(this.handle); }
    // ```
    /**
     * Defines pause behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    override fun pause() {
        // What:     `transport.pauseForGood()` pauses the load still opening and the native engine.
        // Why:      A pause from a person or the player also ends any wish to resume after an interruption.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.transport.pauseForGood();
        // ```
        handed.wish(play = false)
        readStops.hush()
        transport.pauseForGood()
    }

    // What:     `override fun seekTo(positionSec: Double) { ... }` implements `AudioEngine.seekTo`, taking
    //           a `Double` (64-bit) seconds position (sibling `Float` declined: seconds want the wider type).
    // Why:      Record the seek on the pending load when one is opening, or seek the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seekTo(positionSec: number): void { NativeBridge.nativeEngineSeek(this.handle, positionSec); }
    // ```
    /**
     * Defines seek to behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    override fun seekTo(positionSec: Double) {
        seekShown(pending = pendingLoad, positionSec = positionSec) { second ->
            NativeBridge.nativeEngineSeek(handle, second)
        }
    }

    // What:     `override fun setVolume(volume: Float) { ... }` implements `AudioEngine.setVolume`, taking
    //           a `Float` (32-bit) `0.0..1.0` linear app-volume gain.
    // Why:      The Settings slider gives the gain from the shared Rust function; a duck multiplies it and the
    //           native engine is updated at once while the slider moves.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setVolume(volume: number): void { this.appVolumeGain = volume; this.applyVolumeGain(); }
    // ```
    /**
     * Stores the app-volume gain and sends its combination with any current duck to the native engine.
     */
    override fun setVolume(volume: Float) {
        // What:     `appVolumeGain = volume` remembers the app's own slider factor, separate from the duck flag.
        // Why:      Ending a duck must return to this factor rather than 100%.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.appVolumeGain = volume;
        // ```
        appVolumeGain = volume
        applyVolumeGain()
    }

    // What:     `private fun applyVolumeGain()` sends the app volume times the duck factor to the native engine.
    // Why:      One place computes the engine's gain, so a slider move and a duck start or end cannot disagree and
    //           ending a duck goes back to the app's volume.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private applyVolumeGain(): void {
    //   if (this.handle === 0n) return;
    //   const gain = gainWhileDucked(this.ducked, this.appVolumeGain);
    //   NativeBridge.nativeEngineSetVolume(this.handle, gain);
    // }
    // ```
    /** Applies [appVolumeGain] combined with [ducked] to the native engine. */
    private fun applyVolumeGain() {
        if (handle == 0L) {
            return
        }
        NativeBridge.nativeEngineSetVolume(handle, gainWhileDucked(ducked = ducked, appVolumeGain = appVolumeGain))
    }

    // What:     `override fun positionSec(): Double` implements `AudioEngine.positionSec`: it reports
    //           0.0 while unloaded, the pending load's stored seek position while a load is opening,
    //           and otherwise delegates to `NativeBridge.nativeEnginePositionSec(handle)`.
    // Why:      Report the current position (seconds) from the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // positionSec(): number {
    //   if (this.unloaded) return 0.0;
    //   if (this.pendingLoad !== null) return this.pendingLoad.seekSec ?? 0.0;
    //   return NativeBridge.nativeEnginePositionSec(this.handle);
    // }
    // ```
    /**
     * Defines position sec behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    override fun positionSec(): Double = shownPositionSec(unloaded = unloaded, pending = pendingLoad) {
        // `?.secondBefore ?:` reads the noted second when a take is awaited, else asks the native engine. Until the
        // take is told the screen names the earlier track, so its second is the one to report and to save.
        handed.load?.secondBefore ?: NativeBridge.nativeEnginePositionSec(handle)
    }

    // What:     `override fun durationSec(): Double = NativeBridge.nativeEngineDurationSec(handle)`
    //           implements `AudioEngine.durationSec` as an expression body delegating to the native getter.
    // Why:      Report the track duration (seconds) from the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // durationSec(): number { return NativeBridge.nativeEngineDurationSec(this.handle); }
    // ```
    /**
     * Defines duration sec behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    override fun durationSec(): Double = shownDurationSec(unloaded = unloaded, pending = pendingLoad) {
        NativeBridge.nativeEngineDurationSec(handle)
    }

    // What:     `override fun playWhenReady(): Boolean = NativeBridge.nativeEnginePlayWhenReady(handle)`
    //           implements `AudioEngine.playWhenReady` as an expression body delegating to the native getter.
    // Why:      Report the intended play state ("should play once ready") from the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // playWhenReady(): boolean { return NativeBridge.nativeEnginePlayWhenReady(this.handle); }
    // ```
    /**
     * Defines play when ready behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    override fun playWhenReady(): Boolean =
        shownPlayWhenReady(pending = pendingLoad) { NativeBridge.nativeEnginePlayWhenReady(handle) }

    // What:     `override fun setOnPlayingChanged(callback: (Boolean) -> Unit) { ... }` implements the setter
    //           for the play-state callback (`callback: (Boolean) -> Unit` is a non-nullable function-type param).
    // Why:      Let the controller register its play-state handler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setOnPlayingChanged(callback: (playing: boolean) => void): void { this.onPlayingChanged = callback; }
    // ```
    /**
     * Defines set on playing changed behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    override fun setOnPlayingChanged(callback: (Boolean) -> Unit) {
        // What:     `onPlayingChanged = callback` stores the callback in the nullable field.
        // Why:      Remember it so the poller can invoke it on state changes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.onPlayingChanged = callback;
        // ```
        onPlayingChanged = callback
    }

    // What:     `override fun setOnTrackEnded(callback: () -> Unit) { ... }` implements the setter for the
    //           natural-end callback (`callback: () -> Unit` is a no-arg void function param).
    // Why:      Let the controller register its track-ended handler.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setOnTrackEnded(callback: () => void): void { this.onTrackEnded = callback; }
    // ```
    /**
     * Defines set on track ended behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    override fun setOnTrackEnded(callback: () -> Unit) {
        // What:     `onTrackEnded = callback` stores the callback in the nullable field.
        // Why:      Remember it so the poller can invoke it on a natural end.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.onTrackEnded = callback;
        // ```
        onTrackEnded = callback
    }

    /** Pauses the native engine, zeroes position and duration until the next load, and cancels a pending load. */
    override fun unload() {
        Log.i(LOG_TAG, "RustEngine.unload")
        transport.personSpoke()
        loadGeneration += 1
        // Unloading retires every lookup of the track, including one still waiting for a place.
        gainLookups.begin(loadGeneration)
        pendingLoad = null
        handed.settled()
        readStops.restart()
        unloaded = true
        knownGainGeneration = -1
        knownGainUri = null
        knownGainValue = null
        clearNextAhead()
        NativeBridge.nativeEnginePause(handle)
    }

    /** A load still opening its file is judged by its address; a loaded track by the file the engine holds. */
    override fun needsFilesUnder(folder: String): Boolean {
        // `?.let { return ... }` leaves the function from inside the block when there is a pending load.
        // A load that keeps the current track says nothing about it: that track is judged by the engine's file.
        pendingLoad?.takeUnless { load -> load.keepsCurrent }?.let { load ->
            return LeavingVolumes.liesOn(load.uri, folder)
        }
        // The engine's own answer judges the newest file it was handed; until the worker's take is told, the track
        // the screen names is the earlier one, and its files count as well.
        return !unloaded && (handed.heardLiesOn(folder) || NativeBridge.nativeEngineNeedsFilesUnder(handle, folder))
    }

    /** Stores the single handler of a returned output; a second call replaces it. */
    override fun setOnOutputReturned(callback: () -> Unit) {
        onOutputReturned = callback
    }

    /** Stores the single load-failure handler; a second call replaces it. */
    override fun setOnLoadFailed(callback: (uri: String, reason: LoadFailure) -> Unit) {
        onLoadFailed = callback
    }

    // What:     `override fun release() { ... }` implements `AudioEngine.release`: tear the engine down.
    // Why:      Stop the poller, cancel the gain scope, abandon focus, unregister the receiver, and release
    //           the native engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // release(): void { ... }
    // ```
    /**
     * Defines release behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    override fun release() {
        // What:     `poller.removeCallbacks(pollTask)` cancels any scheduled runs of the self-rescheduling
        //           poll task.
        // Why:      Stop the poll loop so it does not run after release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.poller.removeCallbacks(pollTask);
        // ```
        poller.removeCallbacks(pollTask)
        // What:     `resolveScope.cancel()` cancels the coroutine scope and any pending gain resolution.
        // Why:      So a pending measure cannot outlive the engine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.resolveScope.cancel();
        // ```
        resolveScope.cancel()
        // Stop an in-flight descriptor open and its watchdog, so neither outlives the engine.
        descriptorOpener.close()
        nextDescriptorOpener.close()
        normalizationGainResolver.close()
        transport.personSpoke()
        // What:     `audioManager.abandonAudioFocusRequest(focusRequest)` gives up the audio focus the
        //           engine held.
        // Why:      Release focus back to the system on teardown.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.audioManager.abandonAudioFocusRequest(focusRequest);
        // ```
        audioManager.abandonAudioFocusRequest(focusRequest)
        // What:     `try { appContext.unregisterReceiver(noisyReceiver) } catch (alreadyUnregistered:
        //           IllegalArgumentException) { ... }`
        //           unregisters the becoming-noisy receiver, catching the `IllegalArgumentException` Android
        //           throws when it was never registered (or already unregistered).
        // Why:      Stop listening for headphone-unplug; tolerate a double-release.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try {
        //   appContext.unregisterReceiver(noisyReceiver);
        // } catch (e) {
        //   console.warn(LOG_TAG, "noisy receiver already unregistered", e);
        // }
        // ```
        try {
            appContext.unregisterReceiver(noisyReceiver)
        } catch (alreadyUnregistered: IllegalArgumentException) {
            // What:     `Log.w(LOG_TAG, "noisy receiver already unregistered", alreadyUnregistered)` logs the
            //           benign double-unregister at WARN with the exception.
            // Why:      Benign: `release()` ran twice, or the receiver was never registered; nothing to undo.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.warn(LOG_TAG, "noisy receiver already unregistered", e);
            // ```
            Log.w(LOG_TAG, "noisy receiver already unregistered", alreadyUnregistered)
        }
        // What:     `NativeBridge.nativeEngineRelease(handle)` releases the native engine (stops its worker,
        //           frees resources) via JNI.
        // Why:      Free native resources.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // NativeBridge.nativeEngineRelease(this.handle);
        // ```
        NativeBridge.nativeEngineRelease(handle)
        // What:     `handle = 0L` resets the stored handle to `0` (a `Long` zero), marking it invalid.
        // Why:      So later calls (e.g. a stray poll or gain-apply) see `handle == 0L` and skip touching the
        //           freed native engine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.handle = 0n; // mark released
        // ```
        handle = 0L
    }

    // What:     `private fun requestFocus(): Boolean = audioManager.requestAudioFocus(focusRequest) ==
    //           AudioManager.AUDIOFOCUS_REQUEST_GRANTED`
    //           declares a private function returning `Boolean` as an EXPRESSION BODY: it requests focus and
    //           compares the result against the "granted" constant with `==`.
    // Why:      Request media audio focus; returns `true` when focus was granted (so playback may start).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private requestFocus(): boolean {
    //   return this.audioManager.requestAudioFocus(focusRequest) === AudioManager.AUDIOFOCUS_REQUEST_GRANTED;
    // }
    // ```
    /**
     * Defines request focus behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    private fun requestFocus(): Boolean =
        audioManager.requestAudioFocus(focusRequest) == AudioManager.AUDIOFOCUS_REQUEST_GRANTED

    // What:     `private fun onFocusChange(change: Int) { ... }` declares a private function taking the
    //           focus-change code (`Int`) and returning `Unit` (void).
    // Why:      React to a system audio-focus change so a phone call or another media app pauses (and a transient
    //           interruption resumes) this engine, and a notification sound or navigation prompt ducks it (D134).
    //           A permanent loss pauses and abandons focus; a transient loss pauses and arms resume-on-gain; a
    //           can-duck loss lowers the volume and keeps playing; a gain restores the volume and resumes only if a
    //           transient loss had paused us.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private onFocusChange(change: number): void { ... }
    // ```
    /**
     * Defines on focus change behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    private fun onFocusChange(change: Int) {
        // What:     `when (change) { ... }` is a WHEN STATEMENT: Kotlin's switch-like multi-way branch on the
        //           value of `change`. Each `LABEL -> { ... }` arm runs when `change` equals that label; a
        //           comma-separated label list (`A, B -> ...`) matches ANY of them. There is no `else` arm, so
        //           unlisted focus codes are ignored.
        // Why:      Dispatch on the specific focus-change kind (permanent loss, transient loss, gain).
        // Gotcha:   `when` arms do NOT fall through (no `break` needed), unlike a C/TS `switch`; each arm is
        //           self-contained.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // switch (change) {
        //   case AudioManager.AUDIOFOCUS_LOSS: { ...; break; }
        //   case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT:
        //   case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK: { ...; break; }
        //   case AudioManager.AUDIOFOCUS_GAIN: { ...; break; }
        // }
        // ```
        when (change) {
            // What:     `AudioManager.AUDIOFOCUS_LOSS -> { ... }` is the arm for a PERMANENT focus loss.
            // Why:      Another app took focus for good (e.g. a different media app); stop and let go of focus.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case AudioManager.AUDIOFOCUS_LOSS: { this.pausedByPhone();
            // this.audioManager.abandonAudioFocusRequest(focusRequest); break; }
            // ```
            AudioManager.AUDIOFOCUS_LOSS -> {
                // What:     `pausedByPhone()` pauses, drops any wish to resume and tells the controller.
                // Why:      Another app plays now, and a later gain must not start this one again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.pausedByPhone();
                // ```
                pausedByPhone()
                // What:     `ducked = false` and `applyVolumeGain()` put full gain back.
                // Why:      Focus is given up for good, so no gain event will end a duck that was in progress.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.ducked = false; this.applyVolumeGain();
                // ```
                ducked = false
                applyVolumeGain()
                // What:     `audioManager.abandonAudioFocusRequest(focusRequest)` gives up focus.
                // Why:      We are not resuming, so release focus to the system.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.audioManager.abandonAudioFocusRequest(focusRequest);
                // ```
                audioManager.abandonAudioFocusRequest(focusRequest)
            }
            // What:     `AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> { ... }` is the arm for a brief
            //           interruption that allows the music to go on quietly: a notification ping or a navigation
            //           prompt.
            // Why:      Lower the volume for the interruption instead of stopping the music (D134).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK:
            //   this.ducked = true; this.applyVolumeGain(); break;
            // ```
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT_CAN_DUCK -> {
                // What:     `ducked = true` and `applyVolumeGain()` lower the gain and keep playing.
                // Why:      A notification sound or a navigation prompt asks to be heard over the music, not instead
                //           of it. Android ducks other apps' output itself, but it never ducks this engine's AAudio
                //           output, and `setWillPauseWhenDucked(true)` makes it tell this listener, so the engine
                //           lowers its own gain (D134). A paused player stays paused and is lowered too, so a
                //           Play pressed during the interruption does not blare over it.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.ducked = true; this.applyVolumeGain();
                // ```
                ducked = true
                applyVolumeGain()
            }
            // What:     `AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> { ... }` is the arm for a transient loss that does
            //           not allow ducking.
            // Why:      A phone call or a voice recording needs the speaker: pause now and remember to resume if we
            //           were playing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case AudioManager.AUDIOFOCUS_LOSS_TRANSIENT: { this.transport.pauseForAWhile(); break; }
            // ```
            AudioManager.AUDIOFOCUS_LOSS_TRANSIENT -> {
                // What:     `transport.pauseForAWhile()` notes whether playing was wanted, then pauses.
                // Why:      The end of the interruption resumes only what it interrupted.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.transport.pauseForAWhile();
                // ```
                transport.pauseForAWhile()
            }
            // What:     `AudioManager.AUDIOFOCUS_GAIN -> { ... }` is the arm for (re)gaining focus.
            // Why:      The interruption ended; resume only if a transient loss had paused us.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // case AudioManager.AUDIOFOCUS_GAIN: { ...; this.transport.resumeAfterInterruption(); break; }
            // ```
            AudioManager.AUDIOFOCUS_GAIN -> {
                // What:     `ducked = false` and `applyVolumeGain()` put full gain back.
                // Why:      The interruption that lowered the gain has ended.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.ducked = false; this.applyVolumeGain();
                // ```
                ducked = false
                applyVolumeGain()
                // What:     `transport.resumeAfterInterruption()` starts again only if the interruption paused
                //           wanted playing and nobody spoke since.
                // Why:      Do not auto-start playback a person paused or never had going.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.transport.resumeAfterInterruption();
                // ```
                transport.resumeAfterInterruption()
            }
        }
    }

    // What:     `private fun poll() { ... }` declares a private function (no params) returning `Unit`.
    // Why:      Sample the native state and fire the push callbacks on a transition. `onPlayingChanged` is
    //           EDGE-TRIGGERED on the play state; `onTrackEnded` fires once on the RISING EDGE of `ended` and
    //           rearms when the native side clears `ended` (the worker resets it when the next track loads), so
    //           a track-change handoff cannot double-fire.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private poll(): void { ... }
    // ```
    /**
     * Defines poll behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    private fun poll() {
        // What:     `if (handle == 0L) { return }` early-returns when the engine is released (`handle == 0L`).
        // Why:      Do not call into a freed native engine.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.handle === 0n) return;
        // ```
        if (handle == 0L) {
            return
        }
        // The next track opens its file once the playing file is whole.
        tryOpenNext()
        // What:     `val playing: Boolean = NativeBridge.nativeEngineIsPlaying(handle)` reads the native
        //           play state via JNI into a read-only `Boolean`.
        // Why:      Compare against the last reported state to detect a transition.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const playing = NativeBridge.nativeEngineIsPlaying(this.handle);
        // ```
        /**
         * Defines playing value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val playing: Boolean = NativeBridge.nativeEngineIsPlaying(handle)
        // What:     `if (playing != lastPlaying) { ... }` fires only when the play state CHANGED since the
        //           last poll (`!=`).
        // Why:      Edge-trigger: notify only on a real transition, not every poll.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (playing !== this.lastPlaying) { this.lastPlaying = playing; this.onPlayingChanged?.(playing); }
        // ```
        if (playing != lastPlaying) {
            // What:     `lastPlaying = playing` records the new state.
            // Why:      So the next poll compares against it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.lastPlaying = playing;
            // ```
            lastPlaying = playing
            // What:     `onPlayingChanged?.invoke(playing)` safe-calls the nullable callback: invoke only if set.
            // Why:      Notify the controller of the play-state change.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.onPlayingChanged?.(playing);
            // ```
            onPlayingChanged?.invoke(playing)
        }
        // What:     `val ended: Boolean = NativeBridge.nativeEngineIsEnded(handle)` reads the native
        //           track-ended flag via JNI.
        // Why:      Detect the rising edge of "track ended".
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ended = NativeBridge.nativeEngineIsEnded(this.handle);
        // ```
        /**
         * Defines ended value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val ended: Boolean = NativeBridge.nativeEngineIsEnded(handle)
        // What:     `if (ended && !endedHandled) { ... } else if (!ended) { ... }` is the rising-edge /
        //           rearm logic. The first arm fires once when `ended` is newly true (`ended && !endedHandled`);
        //           the `else if (!ended)` arm rearms (`endedHandled = false`) once native `ended` clears.
        // Why:      Fire `onTrackEnded` exactly once per ended track, rearming only when the native flag
        //           actually clears (the worker clears it when the next track loads), so a track-change handoff
        //           cannot double-fire.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (ended && !this.endedHandled) { this.endedHandled = true; this.onTrackEnded?.(); }
        // else if (!ended) { this.endedHandled = false; }
        // ```
        if (ended && !endedHandled) {
            // What:     `endedHandled = true` marks this ended state as handled.
            // Why:      Prevent re-firing on subsequent polls while `ended` stays true.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.endedHandled = true;
            // ```
            endedHandled = true
            // What:     `onTrackEnded?.invoke()` safe-calls the nullable no-arg callback: invoke only if set.
            // Why:      Tell the controller the track ended so it can advance.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.onTrackEnded?.();
            // ```
            onTrackEnded?.invoke()
        } else if (!ended) {
            // What:     `endedHandled = false` rearms the one-shot for the next track.
            // Why:      Once native `ended` clears (next track loaded), allow the next end to fire again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.endedHandled = false;
            // ```
            endedHandled = false
        }
        // What:     `if (!unloaded && pendingLoad == null) { ... }` reads the worker's load failure number.
        // Why:      The native `load` call returned once the load was queued, so a file that opens but does not
        //           decode (a truncated or renamed file) fails later on the worker; its number is the only sign.
        //           A newer load still opening its descriptor, or an unloaded engine, makes an older failure stale.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.unloaded && this.pendingLoad === null) {
        //   const failedUri = this.queuedLoads.failureToReport(nativeEngineFailedLoad(this.handle));
        //   if (failedUri !== null) this.onLoadFailed?.(failedUri, "UNREADABLE");
        // }
        // ```
        // A track that goes on behind an opening one still reports its own sound output.
        // A failed read of the engine's track, with no other track on its way, is told once it has stood a while.
        // What:     `&&` chains the conditions; the native call runs only when the others hold.
        // Why:      a track opening behind takes over by itself, and only if it fails is the stop left to tell.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const stopped = !unloaded && !pending && !handed.load && nativeEngineReadStopped(handle);
        // ```
        /** Whether the sound stands stopped for a failed read that nothing else is about to replace. */
        val readStopped: Boolean = !unloaded && pendingLoad == null && handed.load == null &&
            NativeBridge.nativeEngineReadStopped(handle)
        if (readStops.look(stopped = readStopped)) {
            onReadFailed?.invoke()
        }
        if (!returnFromFailedBehind() && !unloaded && pendingLoad?.keepsCurrent != false) {
            /** File of the latest queued load when the worker has newly failed to decode it, else null. */
            val failedUri: String? = queuedLoads.failureToReport(NativeBridge.nativeEngineFailedLoad(handle))
            if (failedUri != null) {
                Log.w(LOG_TAG, "the engine worker could not decode ${failedUri.substringAfterLast('/')}")
                onLoadFailed?.invoke(failedUri, LoadFailure.UNREADABLE)
            }
            // What:     `val outputFailures: Long = ...` reads the engine's count; a higher one than seen is news.
            // Why:      The engine tries a lost output again by itself and counts only when it stays away.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (count > this.outputFailuresSeen) this.onLoadFailed?.(uri, "noOutput");
            // ```
            /** How many times the sound output has stayed away. */
            val outputFailures: Long = NativeBridge.nativeEngineOutputFailures(handle)
            if (outputFailures > outputFailuresSeen) {
                outputFailuresSeen = outputFailures
                /** Track that has no output to sound through. */
                val silentUri: String? = engineUri
                if (silentUri != null) {
                    Log.w(LOG_TAG, "no sound output for ${silentUri.substringAfterLast('/')}")
                    outputToldMissing = true
                    /** Whether a play, a seek or a load asked for sound since the output went. */
                    val asked: Boolean = NativeBridge.nativeEngineOutputFailureWasAsked(handle)
                    onLoadFailed?.invoke(silentUri, if (asked) LoadFailure.NO_OUTPUT else LoadFailure.OUTPUT_LOST)
                }
            }
            if (outputToldMissing && !NativeBridge.nativeEngineOutputMissing(handle)) {
                outputToldMissing = false
                onOutputReturned?.invoke()
            }
        }
    }

    /**
     * Defines companion object for this music-player component; the TypeScript-oriented notes above explain its
     * shared role.
     */
    // What:     `companion object { ... }` declares the class's static-like member bag.
    // Why:      Hosts the log tag, poll cadence, and open-timeout constants shared by all instances.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // static readonly LOG_TAG/POLL_MS/OPEN_TIMEOUT_MS on the class
    // ```
    companion object {
        // What:     `private const val LOG_TAG: String = "RustEngine"` declares a private compile-time
        //           `String` constant.
        // Why:      Logcat tag for this engine's lines.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // private static readonly LOG_TAG = "RustEngine";
        // ```
        /**
         * Defines log tag value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        private const val LOG_TAG: String = "RustEngine"

        // What:     `private const val POLL_MS: Long = 200L` declares a private compile-time `Long` (64-bit)
        //           constant `200` (the `L` suffix makes it `Long`, the unit `Handler.postDelayed` expects).
        //           Sibling `Int` is declined because the delay API takes a `Long`.
        // Why:      Poll cadence (milliseconds) for the play/ended state, matching the UI's position poll.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // private static readonly POLL_MS = 200; // milliseconds
        // ```
        /**
         * Defines poll ms value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        private const val POLL_MS: Long = 200L

        /** How long a track may wait for its descriptor before the load is reported as stalled. */
        internal const val OPEN_TIMEOUT_MS: Long = 8_000L

    }
}

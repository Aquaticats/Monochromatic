// ============================================================================
// File summary (folds in the old KDoc that sat on `class PlayerController`)
// ============================================================================
//
// This file is the BRAIN. `PlayerController` orchestrates the queue,
// pagination, shuffle/scope, and transport on top of an `AudioEngine`,
// mirroring the desktop's controller. It owns the ported `Queue` and the
// paginated view, drives the engine to play the current track, follows the
// playing track's page, and advances on a natural end. The state the UI renders
// is exposed as the Compose-observable `uiState`; position/duration are read
// live via `positionSec`/`durationSec`. It is created and called on the main
// thread.
//
// One thing to keep in mind as a TS reader: `uiState` is a PROPERTY-DELEGATED
// Compose state (the `by mutableStateOf(...)` line). Reading it gives the
// current snapshot; assigning a new snapshot makes the UI recompose. Treat it
// as a reactive signal/ref whose get/set are transparent.
// ============================================================================

// What:     `package dev.monochromatic.musicplayer` names the namespace this brain
//           lives in, reachable elsewhere as
//           `dev.monochromatic.musicplayer.PlayerController`.
// Why:      So the service, the UI, and `BrainPlayer` can refer to it.
//
// In TS you'd write (pseudocode):
// ```ts
// // No `package` line in TS; the file path is the module identity.
// ```
package dev.monochromatic.musicplayer
import dev.monochromatic.musicplayer.core.playSession

// What:     `import androidx.compose.runtime.getValue` imports the `getValue` OPERATOR
//           function. It is what makes the `by mutableStateOf(...)` property DELEGATION
//           READABLE: when a property is delegated with `by`, reading it calls the
//           delegate's `getValue`, and that operator must be in scope.
// Why:      The `uiState` property below uses `by`, so reading `uiState` needs this
//           import to resolve.
//
// In TS you'd write (pseudocode):
// ```ts
// // no import — TS getters don't need an operator function in scope
// ```
import androidx.compose.runtime.getValue

// What:     `import androidx.compose.runtime.mutableStateOf` imports `mutableStateOf(x)`,
//           the Compose factory that creates an OBSERVABLE state holder seeded with `x`.
//           When its value changes, any Compose UI that read it recomposes.
// Why:      `uiState` is delegated to a `mutableStateOf(...)` so the screen re-renders
//           when the brain swaps in a new snapshot.
//
// In TS you'd write (pseudocode):
// ```ts
// import { signal } from "@reactive/core"; // mutableStateOf(x) ~ signal(x)
// ```
import androidx.compose.runtime.mutableStateOf

// What:     `import androidx.compose.runtime.setValue` imports the `setValue` OPERATOR
//           function, the WRITE counterpart of `getValue`: assigning to a `by`-delegated
//           property calls the delegate's `setValue`, and that operator must be in scope.
// Why:      We ASSIGN new snapshots to `uiState`, which (because of `by`) needs this
//           import to resolve.
//
// In TS you'd write (pseudocode):
// ```ts
// // no import — TS setters don't need an operator function in scope
// ```
import androidx.compose.runtime.setValue

// What:     `import dev.monochromatic.musicplayer.core.Page` imports the `Page` type from
//           the `.core` package: one browsable tab (a label plus its entries).
// Why:      `pages` is a `List<Page>`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Page } from "./core/Page";
// ```
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.Page
// What:     `boundedMeasures` merges new reads into the held measures and lets the oldest go.
// Why:      The held measures must not grow with the library.
//
// In TS you'd write (pseudocode):
// ```ts
// import { boundedMeasures } from './core/MeasureBounds';
// ```
import dev.monochromatic.musicplayer.core.boundedMeasures
import dev.monochromatic.musicplayer.core.LoadOrderIndices
import dev.monochromatic.musicplayer.core.PageEntries
import dev.monochromatic.musicplayer.core.PageEntry

// What:     `SharedPlayQueue` and `QueuePage` are the shared Rust play queue's generated Kotlin surface.
// Why:      Kotlin keeps no rule of its own about which track plays next; the controller hands the shared queue
//           its pages and taps and shows the answers.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SharedPlayQueue, QueuePage } from "dev.monochromatic.musicplayer.queue";
// ```
import dev.monochromatic.musicplayer.queue.QueuePage
import dev.monochromatic.musicplayer.queue.SharedPlayQueue
// What:     `import ...core.QueuePartPlace` brings in the class that says which part of the queue is handed out.
// Why:      The media session is given a part of a long queue only (decision D169).
//
// In TS you'd write (pseudocode):
// ```ts
// import { QueuePartPlace } from './core/QueuePart';
// ```
import dev.monochromatic.musicplayer.core.QueuePartPlace

// What:     `import dev.monochromatic.musicplayer.core.Session` imports the pure
//           "where the user left off" model (selected track + settings + position).
// Why:      `currentSession` returns one and `applySettings`/`finishLoad` take one, so the
//           service can persist and restore via `SessionStore`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     `PlaybackMode` is the shared queue crate's generated four-mode enum.
// Why:      `setPlaybackMode` and the saved session share the crate's one set of stored names and states.
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlaybackMode } from "dev.monochromatic.musicplayer.queue";
// ```
import dev.monochromatic.musicplayer.queue.PlaybackMode
import dev.monochromatic.musicplayer.core.RowActivation
import dev.monochromatic.musicplayer.core.rowActivationFor

import dev.monochromatic.musicplayer.core.buildLibrary
/** Stable page identity distinguishes duplicate displayed labels. */
import dev.monochromatic.musicplayer.core.pageIdentity
// What:     the app's question of a page's entries: the track's load-order index at one place.
// Why:      a page's numbers are read without an entry made for each of its rows.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackIndexAt } from './core/PageEntries';
// ```
import dev.monochromatic.musicplayer.core.trackIndexAt

// What:     `import dev.monochromatic.musicplayer.core.TrackMeasure` imports the per-track duration and peak value.
// Why:      The controller publishes the measures the library rows read.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { TrackMeasure } from "./core/TrackMeasure";
// ```
import dev.monochromatic.musicplayer.core.TrackMeasure
// What:     `import dev.monochromatic.musicplayer.core.PlayerHostModel` brings in the pure host rules.
// Why:      The state rebuild asks it which library tracks the template editor previews (D138).
//
// In TS you'd write (pseudocode):
// ```ts
// import { PlayerHostModel } from "./core/PlayerHostModel";
// ```
import dev.monochromatic.musicplayer.core.PlayerHostModel
import dev.monochromatic.musicplayer.core.LoadOrigin
import dev.monochromatic.musicplayer.core.UnplayableReport
import dev.monochromatic.musicplayer.core.UnplayableWalk
import dev.monochromatic.musicplayer.core.resumesLoadedTrack
import dev.monochromatic.musicplayer.core.sitsAtItsEnd
import dev.monochromatic.musicplayer.core.trackFileNameOf
// What:     `import dev.monochromatic.musicplayer.core.trackTitleFor` imports the pure rule that turns a display path
//           into the title the app shows for it.
// Why:      A resumed track the library does not list has no row, so the media session's title is built from the saved
//           display path, and the same rule keeps that title the one the scan will show later.
//
// In TS you'd write (pseudocode):
// ```ts
// import { trackTitleFor } from "./core/TrackListEntries";
// ```
import dev.monochromatic.musicplayer.core.trackTitleFor

// What:     `class PlayerController(private val engine: AudioEngine, private val log: (String, Boolean) -> Unit)`
//           takes an engine and a log sink that receives one message and whether it is a warning.
// Why:      The controller drives the engine it is handed and reports its own events through the sink, so plain JVM
//           tests need no Android logger and the service wires Logcat in production.
//
// In TS you'd write (pseudocode):
// ```ts
// class PlayerController {
//   constructor(
//     private readonly engine: AudioEngine,
//     private readonly log: (message: string, warning: boolean) => void = () => {},
//   ) {}
//   // ...state and methods below...
// }
// ```
/**
 * Defines player controller type for this music-player component; the TypeScript-oriented notes above explain
 * its role.
 */
class PlayerController(
    private val engine: AudioEngine,
    private val log: (message: String, warning: Boolean) -> Unit = { _, _ -> },
) {
    // What:     `SharedPlayQueue(null)` builds the shared Rust queue with a clock-chosen shuffle seed.
    // Why:      Both players now answer what plays next from this one queue, so Kotlin keeps no order rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly queue: SharedPlayQueue = new SharedPlayQueue(null);
    // ```
    /** The shared play queue that owns mode, page scope, order and cursor. */
    private val queue: SharedPlayQueue = SharedPlayQueue(null)

    /** Raw display paths of the installed library, in load order. */
    private var rawPaths: List<String> = emptyList()

    /** Relative display paths of the installed library, in load order. */
    private var displayPaths: List<String> = emptyList()

    /** Playback order last read from the shared queue, kept while its revision stays the same. */
    private var orderSnapshot: LoadOrderIndices = LoadOrderIndices.NONE

    /** Revision of the shared queue's order that [orderSnapshot] was read at, or null before the first read. */
    private var orderRevision: ULong? = null
    // What:     `private var pages: List<Page> = emptyList()` declares a private,
    //           REASSIGNABLE (`var`) field of read-only list type `List<Page>` (sibling
    //           `MutableList<Page>`), initialised to the shared empty list `emptyList()`.
    // Why:      The current paginated view; replaced wholesale on each load.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private pages: readonly Page[] = [];
    // ```
    /**
     * Defines pages value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var pages: List<Page> = emptyList()

    /** Tab-order page of each load-order index, which turns "which page holds this track" into one read. */
    private var pageLookup: IntArray = IntArray(0)

    /** How many lists were installed; see [PlayerUiState.installedList]. */
    private var installedLists: Int = 0

    /** Stable identity of the page currently displayed by the UI. */
    private var selectedPageIdentity: String? = null

    // What:     `private var loadedUri: String? = null` declares a private, reassignable
    //           field of NULLABLE `String?` (the trailing `?` = "a `String` OR null"),
    //           initialised `null`.
    // Why:      The content URI of the track currently loaded in the engine, or null when
    //           nothing is loaded; lets `togglePlay` tell "resume" from "load and play".
    //           Deliberately the URI (a STABLE identity), NOT a load-order index: a live
    //           rescan re-derives the queue from disk, so the same track's index shifts.
    //           Keying on the URI survives that shift, where a stored index would silently
    //           point at the wrong track after `reconcileLibrary`. (Desktop's
    //           "reselect by identity, not index" decision, applied to Android URIs.)
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private loadedUri: string | null = null;
    // ```
    /**
     * Defines loaded uri value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var loadedUri: String? = null

    /** Track still opening behind [loadedUri], which stays the shown one until it has opened; null when none is. */
    private var openingUri: String? = null

    /** Whether the track that goes on ended while another was opening behind it. */
    private var endedWhileOpening: Boolean = false

    // What:     `private var pendingSavedSelection: Session? = null` holds the saved session whose selected track the
    //           library has not listed yet, waiting for the unseen folder walk, or null when none waits.
    // Why:      the media index can lack a track the folder still holds; the library stands without a selection until
    //           the walk lists that track, and the stored selection must stay untouched meanwhile.
    // Gotcha:   A newer choice or playback drops the wait, so an opened locked selection never replaces what the person
    //           picked while the cache was locked.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private pendingSavedSelection: Session | null = null;
    // ```
    /** Saved session whose selected track waits for the unseen folder walk to list it, or null. */
    private var pendingSavedSelection: Session? = null

    // What:     `private var earlySavedRestore: Session? = null` holds the session whose song loaded by address
    //           before the list held its row, or null.
    // Why:      a failed early load must say nothing and put the saved selection back to waiting for the list, without
    //           starting a walk past unplayable files.
    // Gotcha:   Cleared once the track opens or any other load starts.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private earlySavedRestore: Session | null = null;
    // ```
    /** Saved session loaded by address before the list stands, whose failure waits for the list again; or null. */
    private var earlySavedRestore: Session? = null

    // What:     `private var detachedDisplayPath: String? = null` is a reassignable field of nullable text: the
    //           display path the saved session held for a loaded track the library does not list yet, or null.
    // Why:      A Play request can be answered before any scan, and the media session has to name the track the engine
    //           holds although no library row exists for it; this is the one name available then.
    // Gotcha:   Only a resume fills it, never an ordinary load, so a loaded track the library stopped listing (a
    //           trashed file) still drops off the session as it did before.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private detachedDisplayPath: string | null = null;
    // ```
    /** Display path of a loaded track the library does not list yet, or null; only a resume fills it. */
    private var detachedDisplayPath: String? = null

    /** Chosen folder the shown list is of, or null for Android's media library and before any load named one. */
    private var folderShown: String? = null

    /** How often the library was closed; a list made before a close is not put into the library after it. */
    private var closes: Int = 0

    // What:     `private var folderChanges: Long = 0L` counts each file the app itself moved into or out of the
    //           chosen folder: one when a file went to the trash, one when it was put back.
    // Why:      a folder read begun before such a change must be left out when it answers, so a restored song is not
    //           dropped and a trashed song is not brought back by an older list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private folderChanges = 0n;
    // ```
    /** How often the app itself moved a file into or out of the chosen folder. */
    private var folderChanges: Long = 0L

    // What:     `private var requestSequence: Int = 0` counts every newer transport or selection request a person or
    //           the media session makes.
    // Why:      a Play request that waits for the cache to unlock drops itself when a newer Play, tap or pause arrives.
    // Gotcha:   Read from a worker thread, so it is volatile; writes happen on the main thread only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private requestSequence = 0;
    // ```
    /** Number of the newest request a person or the media session made, for a pending resume to compare. */
    @Volatile
    private var requestSequence: Int = 0

    /** The number of the newest transport or selection request, read by a waiting saved-session resume. */
    internal val requestNumber: Int get() = requestSequence

    // What:     `private var requestStartsPlayback: Boolean = false` records whether the newest request starts
    //           playback.
    // Why:      a waiting media-button Play removes its foreground notice when a newer request starts no playback,
    //           and keeps it when the newer request is about to play.
    // Gotcha:   Read from a worker thread, so it is volatile; writes happen on the main thread only.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private requestStartsPlayback = false;
    // ```
    /** Whether the newest transport or selection request is about to start playback. */
    @Volatile
    private var requestStartsPlayback: Boolean = false

    /** Whether the newest request starts playback, read by a waiting saved-session resume. */
    internal val latestRequestStartsPlayback: Boolean get() = requestStartsPlayback

    /** Records one newer transport or selection request, so a waiting saved-session resume drops itself. */
    private fun noteRequest(startsPlayback: Boolean = false) {
        requestSequence += 1
        requestStartsPlayback = startsPlayback
    }
    // What:     `private var isPlaying: Boolean = false` declares a private, reassignable
    //           boolean field, initialised `false`.
    // Why:      Mirrors the engine's playing state for the UI snapshot.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private isPlaying: boolean = false;
    // ```
    /**
     * Defines is playing value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var isPlaying: Boolean = false

    // What:     `private var isLoading: Boolean = true` declares a private, reassignable
    //           boolean field initialised `true`.
    // Why:      Whether a library load or folder scan is in flight. It STARTS true because
    //           the owning service begins loading as soon as it creates this controller,
    //           so the screen shows a loading notice from the first frame instead of
    //           flashing the empty-library message; `openLibrary` clears it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private isLoading: boolean = true;
    // ```
    /**
     * Defines is loading value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var isLoading: Boolean = true

    // What:     `Boolean` is true or false.
    // Why:      a list installed while the load still streams is a part of the list still arriving, not the whole list.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get loadingList(): boolean { return this.isLoading; }
    // ```
    /** Whether the library load is still streaming, so an installed list is only a part of it. */
    internal val loadingList: Boolean get() = isLoading

    // What:     `private var libraryUnavailable: Boolean = false` records that the last read failed.
    // Why:      The message without tracks must not call a failed device-library query a device with no audio.
    /** True when the last device-library read failed, so an empty library is not proof of no music. */
    private var libraryUnavailable: Boolean = false

    // What:     `private var uris: List<String> = emptyList()` declares a private,
    //           reassignable read-only `List<String>` field, initialised empty.
    // Why:      Playback URIs aligned by load-order index with the display paths fed to
    //           `queue`; the queue never reorders its track list (shuffle permutes a
    //           separate index list), so `uris[index]` is always the URI for the track the
    //           queue reports at that load-order index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private uris: readonly string[] = [];
    // ```
    /**
     * Defines uris value for this music-player component; the TypeScript-oriented notes above explain its source
     * and use.
     */
    private var uris: List<String> = emptyList()

    // What:     `var uiState: PlayerUiState by mutableStateOf(PlayerUiState(loading = true))`
    //           declares a PROPERTY whose storage is DELEGATED, via the `by` keyword, to a
    //           Compose `mutableStateOf(...)` holder. With `by`, reading `uiState` runs the
    //           delegate's `getValue` (the imported operator) to fetch the current value,
    //           and ASSIGNING `uiState = x` runs the delegate's `setValue` to store `x` AND
    //           trigger Compose recomposition. The initial value is
    //           `PlayerUiState(loading = true)` (a constructor call with the `loading`
    //           named argument).
    // Why:      It is the Compose-observable snapshot the screen renders; reassigning it by
    //           `refresh` is what repaints the UI. Seeding `loading = true` makes the first
    //           frame show the loading notice.
    // Gotcha:   `by` is PROPERTY DELEGATION, not assignment: `uiState` has no plain backing
    //           field; every get/set goes through the `mutableStateOf` holder. This is why
    //           `getValue`/`setValue` are imported at the top.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly _uiState = signal<PlayerUiState>(makePlayerUiState({ loading: true }));
    // get uiState(): PlayerUiState { return this._uiState.value; }
    // // (setter is restricted to this class — see `private set` below)
    // ```
    /**
     * Defines ui state value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    var uiState: PlayerUiState by mutableStateOf(PlayerUiState(loading = true))
        // What:     `private set` restricts the SETTER of `uiState` to this class while the
        //           GETTER stays public. It is written on its own indented line directly
        //           under the property. There is no setter BODY; `private` just narrows
        //           visibility of the (delegated) setter.
        // Why:      Outside code may READ `uiState` (the UI does) but only the controller
        //           may REPLACE it, so the brain stays the single writer.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // private set uiState(v: PlayerUiState) { this._uiState.value = v; }
        // ```
        private set

    // What:     `var onStateChanged: (() -> Unit)? = null` declares a public, reassignable
    //           field whose type is a NULLABLE FUNCTION TYPE: `(() -> Unit)` is "a function
    //           taking no args and returning `Unit` (void)", and the outer `?` makes the
    //           whole thing nullable (a function OR null). Initialised `null`.
    // Why:      Invoked at the end of every `refresh` so a `MediaSession` projection
    //           (`BrainPlayer`) can re-pull its state on a discontinuity. Left null when no
    //           session is attached; the callback must POST `invalidateState` to the looper
    //           rather than run it synchronously, since some refreshes happen inside a
    //           player command.
    // Gotcha:   The parentheses matter: `(() -> Unit)?` is a nullable function; `() -> Unit?`
    //           would be a function returning a nullable `Unit` (a different type).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onStateChanged: (() => void) | null = null;
    // ```
    /**
     * Defines on state changed value for this music-player component; the TypeScript-oriented notes above
     * explain its source and use.
     */
    var onStateChanged: (() -> Unit)? = null

    /**
     * The process's Search service, which a wholesale library change feeds, or null when nothing searches (the unit
     * tests). A scan that streams feeds it batch by batch instead, through a `LibraryFeed`.
     */
    var searchHost: SearchHost? = null

    // What:     `var onPersist: (() -> Unit)? = null` declares a SECOND public, reassignable
    //           nullable no-arg callback, initialised `null`.
    // Why:      Invoked alongside `onStateChanged` at the end of every `refresh` so the
    //           service can persist the session (selected track + settings + position) on
    //           any meaningful change. It is SEPARATE from `onStateChanged` because that one
    //           is already owned by `BrainPlayer` (the MediaSession projection); a single
    //           callback cannot serve both, and overwriting `onStateChanged` would freeze the
    //           MediaSession. Left null when no persister is attached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onPersist: (() => void) | null = null;
    // ```
    /**
     * Defines on persist value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    var onPersist: (() -> Unit)? = null

    /** Called when the person picks a track by tapping, searching, or choosing Play. */
    var onTrackPicked: (() -> Unit)? = null

    // What:     `var loadFailure: LoadFailureNotice? by mutableStateOf(null)` is observable state naming the last track
    //           the engine could not open, with a serial so the same failure twice still changes the value.
    // Why:      The file open happens after `load` returned, so the host learns of a failure from this state and shows
    //           a
    //           message (M6).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // loadFailure: LoadFailureNotice | null = null; // observable
    // ```
    /** Last track the engine could not open, observed by the host to show a message; null before any failure. */
    var loadFailure: LoadFailureNotice? by mutableStateOf(null)
        private set

    // What:     `private var askedAgainSerial: Int = 0` remembers which failure a later tap or Play has overtaken.
    // Why:      The host words a failure only after asking the folder, which can take seconds; by then the person may
    //           have asked for the same track again.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private askedAgainSerial = 0;
    // ```
    /** [LoadFailureNotice.serial] of the newest failure whose track the person has asked for again since. */
    private var askedAgainSerial: Int = 0

    /** Whether the person has asked for the track of [failure] again since it failed, so its message is stale. */
    fun askedAgainSince(failure: LoadFailureNotice): Boolean = failure.serial <= askedAgainSerial

    /** True from the moment the sound output is told to be gone until it opens again (D150). */
    var outputMissing: Boolean by mutableStateOf(false)
        private set

    /** Called when the sound output went away while nobody had asked for sound; the service tells the system. */
    var onOutputLost: (() -> Unit)? = null

    /** Called when a missing sound output opened again. */
    var onOutputReturned: (() -> Unit)? = null

    /** Called when the selected track's file is gone, with its display path and whether it was sounding. */
    var onSelectedTrackRemoved: ((String, Boolean) -> Unit)? = null

    /** URIs the person is moving to the trash, whose leaving the library is not news to them. */
    private val expectedRemovals: MutableSet<String> = mutableSetOf()

    /** The person asked to trash [uri], so its leaving the library is not reported. */
    fun expectRemoval(uri: String) {
        expectedRemovals.add(uri)
    }

    /** The trash of [uri] did not happen, so a later removal is reported again. */
    fun forgetExpectedRemoval(uri: String) {
        expectedRemovals.remove(uri)
    }

    /** Artist tags read so far by track URI, kept for the few tracks that played, for the media notification. */
    private val trackArtists: MutableMap<String, String> = LinkedHashMap()

    /** Timeline rows of the playback snapshot, kept between snapshots so a track change does not rebuild the queue. */
    private val snapshotItems: SnapshotItemCache = SnapshotItemCache()

    /** Which part of a long queue the last snapshot held. */
    private val queuePart: QueuePartPlace = QueuePartPlace()

    /** Called with the URI of each track that is loaded, so the service can read its tags off the main thread. */
    var onTrackLoaded: ((String) -> Unit)? = null

    /**
     * Called each time the player passes a track it was moving to by itself and could not open, with every file the
     * current walk has passed so far; the service turns it into one system notification (D122, D123).
     */
    var onUnplayableFiles: ((UnplayableReport) -> Unit)? = null

    // What:     a reassignable hook, `null` until somebody sets it; `PackedTracks?` is a packed list or null.
    // Why:      what is known of the tracks' levels is kept in the columns of the list the app holds.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // onListInstalled: ((list: PackedTracks | null) => void) | null = null;
    // ```
    /** Told the packed list of each library with tracks that is installed, or null for one that has none. */
    internal var onListInstalled: ((PackedTracks?) -> Unit)? = null

    /** How the load now in flight was started; a failure of it walks on unless the person chose the track. */
    private var latestLoadOrigin: LoadOrigin = LoadOrigin.TAP

    /** Whether the load now in flight asked to play, so a walk past an unreadable track keeps that intent. */
    private var latestLoadPlays: Boolean = false

    /** The failed loads of the walk in progress, which the next load begun afresh forgets. */
    private val unplayableWalk: UnplayableWalk = UnplayableWalk()

    // What:     `private var unplayableUris: Set<String> = emptySet()` names tracks whose row says they cannot be
    //           played.
    // Why:      D122 keeps the row's second line as the only in-window sign of such a file; a successful open, a
    //           fresh measurement with a peak, or a new list forgets the entry as on the desktop.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private unplayableUris: Set<string> = new Set();
    // ```
    /** URIs of tracks whose row says they cannot be played. */
    private var unplayableUris: Set<String> = emptySet()

    /** Records that the file of [uri] could not be opened, so its row says so (D122). */
    private fun markUnplayable(uri: String) {
        if (uri in unplayableUris) {
            return
        }
        unplayableUris = unplayableUris + uri
        uiState = uiState.copy(unplayable = unplayableUris)
    }

    /** Forgets that the files at [uris] could not be played, as a successful decode or measurement does on desktop. */
    internal fun forgetUnplayable(uris: Collection<String>) {
        if (uris.isEmpty() || unplayableUris.isEmpty()) {
            return
        }
        /** The marks whose tracks are not in [uris]. */
        val kept: Set<String> = unplayableUris.filterTo(LinkedHashSet()) { uri -> uri !in uris }
        if (kept.size == unplayableUris.size) {
            return
        }
        unplayableUris = kept
        uiState = uiState.copy(unplayable = unplayableUris)
    }

    /**
     * Records the artist tag of [uri] and republishes the media session so its notification shows the artist line.
     *
     * @param uri track whose tags were read
     * @param artist artist tag, or null when the file has none
     */
    fun setTrackArtist(uri: String, artist: String?) {
        if (artist == null) {
            return
        }
        trackArtists[uri] = artist
        while (trackArtists.size > MAX_TRACK_ARTISTS) {
            trackArtists.remove(trackArtists.keys.first())
        }
        onStateChanged?.invoke()
    }

    // What:     `private fun forgetLoadedTrack()` clears both fields that name the engine's track: `loadedUri` and the
    //           display path a resume saved for a track the library does not list.
    // Why:      Five places forget the loaded track (an open that failed, a new library, a folder re-pick, a reconcile
    //           that finds it gone, a walk past an unreadable file), and one function keeps each of them from clearing
    //           only half of the pair.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private forgetLoadedTrack(): void {
    //   this.loadedUri = null;
    //   this.detachedDisplayPath = null;
    // }
    // ```
    /** The loaded track that stopped because its card or drive left, with its place; null when none did. */
    private var heldForVolume: TrackHeldForVolume? = null

    /** The held track whose load is on its way, restored should that load fail; null otherwise. */
    private var reloading: TrackHeldForVolume? = null

    /** Told when Play is pressed for a waiting track whose volume is mounted again, with that volume's folder. */
    var onHeldTrackWanted: ((String) -> Unit)? = null

    /**
     * The volume at [folder] is leaving. A track that is not whole in memory pauses at the last sound heard and keeps
     * its place. Nothing is said: the person pulled the card, and the folder shows as not there (D148). Every other
     * track goes on.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * volumeLeaving(folder: string): void
     * ```
     */
    fun volumeLeaving(folder: String) {
        // The next track's file is let go before any file of the volume is closed.
        engine.volumeLeaving(folder)
        /** The track the engine holds; `?: return` leaves when there is none. */
        val uri: String = loadedUri ?: return
        // A track on its way from the leaving volume says nothing about the one that plays from elsewhere.
        /** Whether only the opening track is of the volume. */
        val onlyTheOpening: Boolean = openingUri?.let { LeavingVolumes.liesOn(it, folder) } == true &&
            !LeavingVolumes.liesOn(uri, folder)
        if (heldForVolume != null || onlyTheOpening || !engine.needsFilesUnder(folder)) {
            return
        }
        // Everything needed to have it as it was is read before the engine is touched.
        heldForVolume = TrackHeldForVolume(
            uri = uri,
            folder = folder,
            positionSec = engine.positionSec(),
            wasPlaying = engine.playWhenReady(),
            gain = engine.knownGain(uri),
        )
        log("the playing volume is leaving; paused at the last sound heard", false)
        engine.pause()
        // The pause is for the track that loses its files. A track of another volume that was asked to play while it
        // opens keeps that wish.
        /** Track still opening, if any. */
        val opening: String? = openingUri
        if (opening != null && latestLoadPlays && !LeavingVolumes.liesOn(opening, folder)) {
            engine.playOpening()
        }
        refresh()
    }

    /** Address of the track waiting for the volume at [folder], or null when none does. */
    fun trackHeldFor(folder: String): String? =
        // `takeIf` keeps the value only when the test holds; `?.` reads on only when there is a value.
        heldForVolume?.takeIf { held -> held.folder == folder && held.uri == loadedUri }?.uri

    /** Whether a track waits for a volume, during which the library is not listed anew. */
    fun waitsForAVolume(): Boolean = heldForVolume != null

    /**
     * The volume at [folder] is mounted and its provider answers. The track held for it is loaded again at its place:
     * paused when the volume had gone, and going on as before when the eject did not happen.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * volumeReturned(folder: string, ejected: boolean): void
     * ```
     */
    fun volumeReturned(folder: String, ejected: Boolean) {
        /** The track waiting for this volume and still the loaded one. */
        val held: TrackHeldForVolume = heldForVolume?.takeIf { it.folder == folder && it.uri == loadedUri } ?: return
        loadTrackUri(
            uri = held.uri,
            play = held.wasPlaying && (held.asked || !ejected),
            origin = LoadOrigin.TAP,
            displayPath = detachedDisplayPath,
            savedGain = held.gain,
            // The same track again: there is nothing to keep playing while it opens.
            keeps = false,
        )
        // Noted after the load, which forgets it: a failure of this load brings the held track back.
        reloading = held
        if (held.positionSec > 0.0) {
            engine.seekTo(held.positionSec)
        }
        refresh()
    }

    /** Says that the waiting track could not be read after all, which is only done when the person asked for it. */
    fun heldTrackStayedAway() {
        /** The waiting track, if any. */
        val held: TrackHeldForVolume = heldForVolume ?: return
        if (held.asked) {
            tellTrackIsAway(held.uri)
            refresh()
        }
    }

    /**
     * Whether the loaded track waits for its volume, in which case nothing is played. With the volume still away the
     * folder is told as not there; with it mounted again the track is asked for anew.
     */
    private fun waitsForVolume(): Boolean {
        /** The waiting track, when it is the one a Play would sound. */
        val held: TrackHeldForVolume = heldForVolume?.takeIf { it.uri == loadedUri && it.uri == currentUri() }
            ?: return false
        engine.pause()
        // `copy` makes a changed copy of an immutable record, like `{ ...held, asked: true }`.
        heldForVolume = held.copy(asked = true, wasPlaying = true)
        /** Who can ask the provider again. */
        val wanted: ((String) -> Unit)? = onHeldTrackWanted
        if (LeavingVolumes.isLeaving(held.folder) || wanted == null) {
            tellTrackIsAway(held.uri)
        } else {
            wanted(held.folder)
        }
        refresh()
        return true
    }

    /** Publishes [uri] as a track that could not be read, which the host words with the folder's name. */
    private fun tellTrackIsAway(uri: String) {
        /** Number that tells this notice from the one before, so the same words show again. */
        val serial: Int = (loadFailure?.serial ?: 0) + 1
        loadFailure = LoadFailureNotice(uri = uri, reason = LoadFailure.UNREADABLE, serial = serial)
    }

    /** Forgets the track the engine holds, and the saved name of a resumed track the library does not list. */
    private fun forgetLoadedTrack() {
        heldForVolume = null
        reloading = null
        if (openingUri != null) {
            openingUri = null
            engine.cancelOpening()
        }
        loadedUri = null
        detachedDisplayPath = null
    }

    /**
     * Library index of the track that is shown, heard and saved: while another opens behind it, the one that goes
     * on, and otherwise the queue's current one.
     */
    private fun shownIndex(): Int? = if (openingUri == null) {
        queue.currentIndex()?.toInt()
    } else {
        loadedUri?.let { uri -> uris.indexOf(uri) }?.takeIf { index -> index >= 0 }
    }

    /** Library address of the shown track, or null when none is or the list does not hold it. */
    private fun shownUri(): String? = shownIndex()?.let { uris[it] }

    /** Puts the queue's cursor back on the track that goes on, which a track that never opened had left. */
    private fun returnToLoadedTrack() {
        /** Where the list holds the track that goes on, or -1 when it does not. */
        val index: Int = loadedUri?.let { uri -> uris.indexOf(uri) } ?: -1
        if (index >= 0) {
            queue.playIndex(index.toUInt())
        } else {
            queue.clearSelection()
        }
    }

    // What:     `fun takeBackLoadedTrack(left: LeftBehind)` takes a record of two facts and returns nothing.
    // Why:      the engine's worker already holds the other track and has closed the shown one's output, so the shown
    //           track is opened again at its second, playing only if it was.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private takeBackLoadedTrack(left: LeftBehind): void { this.loadTrackUri(uri, left.wasPlaying); this.seek(left); }
    // ```
    /** Opens the loaded track again after an open behind it that was too far along to withdraw. */
    private fun takeBackLoadedTrack(left: LeftBehind) {
        /** The track the screen names. */
        val uri: String = loadedUri ?: return
        // A track whose volume is leaving or gone keeps its held place; it cannot be read now.
        if (heldForVolume != null || LeavingVolumes.isAway(uri)) {
            return
        }
        loadTrackUri(
            uri = uri,
            play = left.wasPlaying,
            origin = LoadOrigin.TAP,
            displayPath = detachedDisplayPath,
            keeps = false,
        )
        if (left.positionSec > 0.0) {
            engine.seekTo(left.positionSec)
        }
    }

    /** Gives up the track opening behind the shown one, which stays as it is. */
    private fun stayOnLoadedTrack() {
        openingUri = null
        /** What was given up when the other track could no longer be withdrawn, or null when it was. */
        val left: LeftBehind? = engine.cancelOpening()
        returnToLoadedTrack()
        if (left != null) {
            takeBackLoadedTrack(left)
        }
        refresh()
        if (endedWhileOpening) {
            endedWhileOpening = false
            handleNaturalEnd()
        }
    }

    // What:     `init { ... }` is Kotlin's INITIALIZER BLOCK: code that runs once as part
    //           of constructing every instance, after the field initializers above. It has
    //           no method name.
    // Why:      Wire the engine's callbacks (playing-changed and track-ended) at
    //           construction so the controller reacts to engine events.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // (inside the constructor body)
    // ```
    init {
        // What:     `engine.setOnPlayingChanged { playing -> ... }` registers a callback by
        //           passing a TRAILING LAMBDA. `{ playing -> ... }` is the lambda; its
        //           single parameter `playing` (a `Boolean`) is named before `->`. Because
        //           the lambda is the last (only) argument, Kotlin lets it sit outside the
        //           parentheses.
        // Why:      Keep `isPlaying` in sync with the engine and repaint when it flips.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.setOnPlayingChanged((playing) => {
        //   this.isPlaying = playing;
        //   this.refresh();
        // });
        // ```
        engine.setOnPlayingChanged { playing ->
            // What:     `isPlaying = playing` stores the engine's new playing flag into the
            //           field.
            // Why:      Record the play/pause change for the next snapshot.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.isPlaying = playing;
            // ```
            isPlaying = playing
            // What:     `refresh()` rebuilds `uiState` from the queue and pages.
            // Why:      Repaint the UI with the new playing state.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.refresh();
            // ```
            refresh()
        }
        // What:     `engine.setOnTrackEnded { ... }` registers a no-argument trailing-lambda
        //           callback for when a track finishes on its own.
        // Why:      A natural end should advance the queue and play the next track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.setOnTrackEnded(() => {
        //   this.log("track ended; advancing", false);
        //   this.queue.advance(true);
        //   this.playCurrent();
        // });
        // ```
        engine.setOnTrackEnded {
            // What:     `log("track ended; advancing", false)` reports the natural end.
            // Why:      Trace auto-advance for verification.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info("track ended; advancing");
            // ```
            if (openingUri != null) {
                // The track on its way takes over; should it not open, the end is answered then.
                log("track ended while another opens", false)
                endedWhileOpening = true
                return@setOnTrackEnded
            }
            log("track ended; advancing", false)
            // What:     `handleNaturalEnd()` moves on after the track ended by itself.
            // Why:      Kept in a named method so unit tests can drive a natural end without
            //           the Android logger.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.handleNaturalEnd();
            // ```
            handleNaturalEnd()
        }
        engine.setOnLoadFailed { uri, reason ->
            log("track could not be opened reason=${reason.name} origin=${latestLoadOrigin.name}", true)
            if (reason == LoadFailure.NO_OUTPUT || reason == LoadFailure.OUTPUT_LOST) {
                // Nothing is wrong with the file: keep it loaded and pause.
                engine.pause()
                outputMissing = true
                if (reason == LoadFailure.NO_OUTPUT) {
                    // The person asked for sound, so the answer is in the app.
                    loadFailure = LoadFailureNotice(uri = uri, reason = reason, serial = (loadFailure?.serial ?: 0) + 1)
                } else {
                    // Nobody asked: the system tells.
                    onOutputLost?.invoke()
                }
                refresh()
                return@setOnLoadFailed
            }
            // What:     `val early: Session? = if (uri == loadedUri) earlySavedRestore else null` reads the early
            //           restore of the loaded track when this failure names it.
            // Why:      a saved song gone or slow before the list stands waits for the list again with no report and no
            //           other load, as it does when the finished list lacks it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const early = uri === this.loadedUri ? this.earlySavedRestore : null;
            // ```
            /** Saved session whose early load this failure ends, or null. */
            val early: Session? = if (uri == loadedUri) earlySavedRestore else null
            if (early != null) {
                // What:     `earlySavedRestore = null`, `pendingSavedSelection = early` and `forgetLoadedTrack()`
                //           forget the early load and restore that same saved session to waiting;
                //           `restorePendingSavedSelection()` asks for it at once once the list stands.
                // Why:      the list or the ended walk decides whether that song comes back, and nothing is reported;
                //           a list already standing must not leave the adopted row waiting.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.earlySavedRestore = null;
                // this.pendingSavedSelection = early;
                // this.forgetLoadedTrack();
                // if (!this.isLoading) this.restorePendingSavedSelection();
                // this.refresh(followCurrent = true);
                // return;
                // ```
                earlySavedRestore = null
                pendingSavedSelection = early
                forgetLoadedTrack()
                if (!isLoading) {
                    restorePendingSavedSelection()
                }
                refresh(followCurrent = true)
                return@setOnLoadFailed
            }
            /** The held track whose reload this failure is, when it is one. */
            val returning: TrackHeldForVolume? = reloading?.takeIf { it.uri == uri && uri == loadedUri }
            if (returning != null) {
                // The provider was not ready after all: the track keeps its place and waits on.
                reloading = null
                heldForVolume = returning
                heldTrackStayedAway()
                refresh()
                return@setOnLoadFailed
            }
            /** Whether the failed track was opening behind the shown one, which therefore goes on. */
            val behind: Boolean = uri == openingUri
            if (behind && latestLoadOrigin != LoadOrigin.TAP && LeavingVolumes.isAway(uri)) {
                // The next track's card left while it opened: every other track of it would fail the same way, so
                // nothing is passed over or reported, and the shown track stays at its place.
                stayOnLoadedTrack()
                return@setOnLoadFailed
            }
            if (latestLoadOrigin != LoadOrigin.TAP) {
                // A track the player moved to by itself is passed and reported, never an in-app message (D122, D123).
                if (behind || uri == loadedUri) {
                    walkPastUnplayable(uri = uri, reason = reason)
                }
                return@setOnLoadFailed
            }
            // A chosen file that cannot be opened keeps its in-app answer and its row mark (D122, D128).
            if (reason != LoadFailure.TIMED_OUT) {
                markUnplayable(uri)
            }
            // Forget the failed track as loaded, so Play loads it again instead of resuming the previous track.
            if (behind) {
                openingUri = null
                returnToLoadedTrack()
            } else {
                forgetLoadedTrack()
            }
            loadFailure = LoadFailureNotice(uri = uri, reason = reason, serial = (loadFailure?.serial ?: 0) + 1)
            refresh()
            if (behind && endedWhileOpening) {
                endedWhileOpening = false
                handleNaturalEnd()
            }
        }
        engine.setOnOpened { uri ->
            if (uri != loadedUri) {
                // Another track has taken over: nothing waits for the card any more.
                heldForVolume = null
                reloading = null
            }
            // A file that opened decodes again, so its row no longer says it cannot be played (D122).
            forgetUnplayable(listOf(uri))
            AnalysisFailures.forgetFailedUris(listOf(uri))
            loadedUri = uri
            detachedDisplayPath = null
            // What:     `earlySavedRestore = null` forgets the early restore whose track has now opened.
            // Why:      its failure path must not act on a song that did open.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.earlySavedRestore = null;
            // ```
            earlySavedRestore = null
            // With nothing else opening, whatever the engine took is what sounds: a newer choice that failed left the
            // queue on the track before it.
            if (openingUri == uri || openingUri == null) {
                openingUri = null
                endedWhileOpening = false
                // A new list may have moved the cursor back to the track that went on meanwhile.
                /** Where the list holds the track that has taken over, or -1 when it does not. */
                val index: Int = uris.indexOf(uri)
                if (index >= 0 && queue.currentIndex()?.toInt() != index) {
                    queue.playIndex(index.toUInt())
                }
            }
            onTrackLoaded?.invoke(uri)
            refresh()
        }
        // What:     `{ refresh() }` is a lambda, TS's `() => refresh()`, registered with the engine.
        // Why:      The row's circle goes once the file is open, and no other event says so.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.setOnOpenedFromSilence(() => this.refresh());
        // ```
        // A load that replaces an unreadable track keeps the last word on playing, and the phone's pause is one.
        engine.setOnPausedByPhone { latestLoadPlays = false }
        engine.setOnReadFailed { walkPastFailedRead() }
        engine.setOnOpenedFromSilence { refresh() }
        engine.setOnOutputReturned {
            outputMissing = false
            onOutputReturned?.invoke()
        }
    }

    // What:     `fun beginLoad() { ... }` declares a public method, block body, returning
    //           `Unit`.
    // Why:      Mark a library load as in progress so the screen shows a loading notice
    //           instead of the empty-library message while a source scan runs. The owning
    //           service calls this before launching a (possibly slow) query or folder scan;
    //           `openLibrary` clears it on delivery.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // beginLoad(): void { this.isLoading = true; this.refresh(); }
    // ```
    /**
     * Defines begin load behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun beginLoad() {
        libraryUnavailable = false
        // What:     `isLoading = true` sets the loading flag.
        // Why:      Tell the next snapshot a scan is running.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.isLoading = true;
        // ```
        isLoading = true
        // What:     `refresh()` rebuilds the snapshot so the loading notice shows now.
        // Why:      Repaint immediately with the loading state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refresh();
        // ```
        refresh()
    }

    /**
     * Drops the shown library without concluding anything about its files: no track counts as removed, so nobody
     * is told of one, and the caller stops saving the session first, so the stored selection stays.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * closeLibrary(): void
     * ```
     */
    fun closeLibrary() {
        closes += 1
        // A closed list is nobody's folder, so whichever folder is opened next counts as another one.
        folderShown = null
        // What:     `noteRequest()` marks a newer request.
        // Why:      A restore still waiting for an earlier one must not act on the emptied list.
        noteRequest()
        /** The empty library. */
        val none: BuiltLibrary = buildLibrary(emptyList())
        // What:     `engine.unload()` stops playback and lets go of the file.
        // Why:      The file may not be read any more.
        if (loadedUri != null) {
            engine.unload()
        }
        forgetLoadedTrack()
        pendingSavedSelection = null
        installParts(none)
        queue.clearSelection()
        searchHost?.libraryReplaced(none.displayPaths, none.uris)
        isLoading = false
        refresh()
    }

    /**
     * Notes which chosen folder the list of a load is of, without changing anything: null for Android's media
     * library.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * listsFolder(folder: string | null): void
     * ```
     */
    fun listsFolder(folder: String?) {
        folderShown = folder
    }

    /**
     * The person opened [folder]. Another folder than the shown one first closes the shown library, so its track
     * stops and nothing sounds; the same folder opened again is only read again and keeps what plays.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * openFolder(folder: string): boolean
     * ```
     *
     * @return whether [folder] is another folder than the shown one
     */
    fun openFolder(folder: String): Boolean {
        if (folder == folderShown) {
            return false
        }
        closeLibrary()
        folderShown = folder
        return true
    }

    /** Ends a failed load without claiming the library is empty; the message without tracks reports it unread. */
    fun libraryLoadFailed() {
        isLoading = false
        libraryUnavailable = true
        refresh()
    }

    // What:     `fun openLibrary(tracks: List<Track>)` replaces the library with `tracks`, in load order.
    // Why:      Keep their playback URIs in `uris`, feed their display paths to the queue (whose pagination trims the
    //           shared root and groups by folder, exactly as on the desktop), repaginate, and show the first page
    //           without starting playback (Android is tap-to-play). Clears the loading state, since this is a load's
    //           delivery. The derived lists are built here for a plain call and off the main thread for a streaming
    //           scan, which calls `openBuilt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openLibrary(tracks: readonly Track[]): void { this.openBuilt(buildLibrary(tracks), true); }
    // ```
    /** Replaces the library with [tracks] and indexes them for Search. */
    fun openLibrary(tracks: List<Track>) {
        openBuilt(buildLibrary(tracks), feedSearch = true)
    }

    // What:     `fun openBuilt(built: BuiltLibrary, feedSearch: Boolean)` opens a library whose lists are built.
    // Why:      Installing is a few assignments, so a library built on a worker thread does not freeze the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // openBuilt(built: BuiltLibrary, feedSearch: boolean): void { /* install, clear selection, refresh */ }
    // ```
    /**
     * Opens a library that was built off the main thread: swaps it in, clears the selection and the loading flag.
     * Search is indexed from it only when [feedSearch] is true, because a streaming scan feeds it batch by batch.
     */
    fun openBuilt(built: BuiltLibrary, feedSearch: Boolean, whole: Boolean = true) {
        // Read from the list that is about to go, as the new one may not hold the loaded track (yet).
        // What:     `?.let { ... }` runs the block only for a loaded track, `?.displayPath` reads on only when the
        //           list has it, and `?:` gives the resumed track's saved name otherwise.
        // Why:      The swap drops the old rows, and with them the only place the name stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const loadedName = (this.loadedUri && this.trackAt(this.indexOfUri(this.loadedUri))?.displayPath)
        //   ?? this.detachedDisplayPath;
        // ```
        /** Name the loaded track goes by now, or null when none is loaded or nothing names it. */
        val loadedName: String? = loadedUri?.let { uri -> trackAt(indexOfUri(uri))?.displayPath } ?: detachedDisplayPath
        /** Whether this install ends a load whose kept list was still arriving. */
        val loading: Boolean = isLoading
        // Before the list, so the owner knows this is the whole list and not a part still arriving.
        isLoading = false
        installParts(built, whole)
        // What:     `pendingSavedSelection = null` drops a saved track that waited for an earlier folder's walk.
        // Why:      opening another library clears the selection, and no later walk restores the old folder's track;
        //           a place that arrived while the kept list was still arriving waits for this list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!loading) this.pendingSavedSelection = null;
        // ```
        if (!loading) {
            pendingSavedSelection = null
        }
        queue.clearSelection()
        if (feedSearch) {
            searchHost?.libraryReplaced(built.displayPaths, built.uris)
        }
        keepLoadedTrack(loadedName)
        /** Whether playback or a chosen row already names a track after this swap. */
        val newerChoiceExists: Boolean = loadedUri != null || currentUri() != null
        if (newerChoiceExists) {
            pendingSavedSelection = null
        } else {
            restorePendingSavedSelection()
        }
        refresh(followCurrent = true)
    }

    /**
     * Keeps the track the engine holds across a list swap: nothing here tells the engine to stop, so forgetting it
     * would leave it sounding without a name or a control. A list that holds it gets the cursor on it; otherwise it
     * goes by [name].
     */
    private fun keepLoadedTrack(name: String?) {
        // `String?` is text or null: a track can be loaded with no name known for it.
        // What:     `?: run { ... }` runs the block when `loadedUri` is null. `String` (not `String?`) is text that
        //           is never null, which the block keeps true by leaving the whole function with `return`.
        // Why:      With nothing loaded there is nothing to keep, only leftovers to clear.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.loadedUri === null) { this.forgetLoadedTrack(); return; }
        // const uri: string = this.loadedUri;
        // ```
        /** Track the engine holds. */
        val uri: String = loadedUri ?: run {
            forgetLoadedTrack()
            return
        }
        /** Where the new list holds it, or -1. */
        val index: Int = uris.indexOf(uri)
        if (index >= 0) {
            queue.playIndex(index.toUInt())
            detachedDisplayPath = null
        } else {
            detachedDisplayPath = name
        }
        // What:     `?: return` ends here when nothing is opening (`openingUri` is null).
        // Why:      Only a track on its way needs a row or has to be given up.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.openingUri === null) return;
        // ```
        /** Track still opening behind the loaded one. */
        val wanted: String = openingUri ?: return
        /** Where the new list holds it, or -1. */
        val wantedIndex: Int = uris.indexOf(wanted)
        if (wantedIndex >= 0) {
            queue.playIndex(wantedIndex.toUInt())
        } else {
            // It would take over with no row and no name, so it is given up and the named one goes on.
            openingUri = null
            engine.cancelOpening()?.let { left -> takeBackLoadedTrack(left) }
            // An end of the loaded track that waited for this open is acted on now, not at a later one's failure.
            if (endedWhileOpening) {
                endedWhileOpening = false
                handleNaturalEnd()
            }
        }
    }

    // What:     `private fun installParts(built: BuiltLibrary)` swaps in the derived lists of a library.
    // Why:      The three ways to install a library (open, restore, reconcile) share these assignments, and the
    //           expensive derivation already happened in the build.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private installParts(built: BuiltLibrary) {
    //   this.uris = built.uris; this.queue.setTracks(built.rawPaths, built); /* ... */
    // }
    // ```
    /** Adopts the URIs, queue, pages and page lookup of [built]. */
    private fun installParts(built: BuiltLibrary, whole: Boolean = true) {
        installedLists += 1
        libraryUnavailable = false
        // A whole new list, including another folder's empty one, forgets row marks as desktop does (D122).
        if (whole) {
            unplayableUris = emptySet()
            AnalysisFailures.forgetAllFailedUris()
        }
        // The list's columns are what is known of each song's file; the playing song keeps its facts if it leaves.
        HeldTrackFacts.hold(this, (built.uris as? PackedUris)?.packed, playing = loadedUri)
        uris = built.uris
        rawPaths = built.rawPaths
        displayPaths = built.displayPaths
        queue.installPages(built.tracks.size.toUInt(), queuePagesOf(built.pages))
        pages = built.pages
        pageLookup = built.pageOfIndex

        // What:     `as?` answers the value when it is of that kind, else null; `?.packed` reads its packed list.
        // Why:      what is known of the tracks is kept in the columns of the list the app holds, so whoever keeps it
        //           is told which list that is. The empty library of a closed one says nothing: the folder switch
        //           that follows lets the list go.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (built.tracks.length === 0) return;
        // this.onListInstalled?.(isPackedBacked(built.tracks) ? built.tracks.packed : null);
        // ```
        if (built.tracks.isNotEmpty()) {
            onListInstalled?.invoke((built.tracks as? PackedBacked)?.packed)
        }
    }

    // What:     `private fun currentUri(): String? = queue.currentIndex()?.toInt()?.let { uris[it] }`
    //           declares a private helper returning the current track's content URI, or null,
    //           expression body.
    //           - `queue.currentIndex()?.toInt()` is the current load-order index (or null).
    //           - `?.let { uris[it] }` runs only when non-null, mapping the index through the
    //             parallel `uris` list; null short-circuits to null.
    // Why:      The engine is keyed by URI (a stable identity), so "is the current track the
    //           one loaded?" and "what should the session save as selected?" both need the
    //           current URI, not its shifting index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private currentUri(): string | null {
    //   const i = this.queue.currentIndex()?.toInt();
    //   return i === null ? null : this.uris[i];
    // }
    // ```
    /**
     * Defines current uri behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    private fun currentUri(): String? = queue.currentIndex()?.toInt()?.let { uris[it] }

    /**
     * Turns the library's pages into the shared queue's records, each with its whole page of indices in one list.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const queuePagesOf = (pages: Page[]): QueuePage[] => pages.map((page) => ({
     *   identity: pageIdentity(page), indices: [...indicesOf(page)],
     * }));
     * ```
     */
    private fun queuePagesOf(builtPages: List<Page>): List<QueuePage> = builtPages.map { page ->
        /** Entries of the page, whose own array is shared when it has one. */
        val entries: List<PageEntry> = page.entries
        /** Load-order indices of this page's tracks, in page order, for the one install call. */
        val indices: List<UInt> = if (entries is PageEntries) {
            entries.loadOrderIndices().numbers.map { index -> index.toUInt() }
        } else {
            List(entries.size) { place -> entries.trackIndexAt(place).toUInt() }
        }
        QueuePage(identity = pageIdentity(page), indices = indices)
    }

    /**
     * Shows the page at [page] to the shared queue by its stable identity and returns that identity,
     * or null when none.
     */
    private fun showPage(page: Int): String? {
        /** Page the UI shows, or null when the library has no such page. */
        val shown: Page = pages.getOrNull(page) ?: return null
        /** Stable identity of the shown page, which the shared queue knows its pages by. */
        val identity: String = pageIdentity(shown)
        if (identity != selectedPageIdentity) {
            queue.setPage(identity)
        }
        return identity
    }

    /**
     * Returns the shared queue's playback order, reading it across the bridge only after the order changed.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * const playbackOrderList = (): readonly number[] => {
     *   const revision = queue.playbackOrderRevision();
     *   if (revision !== orderRevision) {
     *     orderSnapshot = unpack(queue.playbackOrderRangePacked(0, queue.playbackOrderLen()));
     *   }
     *   return orderSnapshot;
     * };
     * ```
     */
    private fun playbackOrderList(): List<Int> {
        /** Revision of the shared queue's order now. */
        val revision: ULong = queue.playbackOrderRevision()
        if (revision != orderRevision) {
            /** Number of slots the play order holds. */
            val count: Int = queue.playbackOrderLen().toInt()
            /** The order's slots, each as four little-endian bytes. */
            val packed: ByteArray = queue.playbackOrderRangePacked(0u, count.toUInt())
            /** View of [packed] as 32-bit little-endian slot numbers. */
            val buffer = java.nio.ByteBuffer.wrap(packed).order(java.nio.ByteOrder.LITTLE_ENDIAN).asIntBuffer()
            /** Load-order index of each slot. */
            val numbers = IntArray(buffer.remaining())
            buffer.get(numbers)
            orderSnapshot = if (numbers.isEmpty()) LoadOrderIndices.NONE else LoadOrderIndices(numbers)
            orderRevision = revision
        }
        return orderSnapshot
    }

    // What:     `private fun pageIndices(page: Int): List<Int>` maps one displayed
    //           page to its queue load-order indices.
    // Why:      The label shown in the playback-mode segment and the queue scope must
    //           always describe the same selected page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function pageIndices(page: number): readonly number[] { /* map entries */ }
    // ```
    /** Returns load-order indices for one displayed page, or an empty list. */
    private fun pageIndices(page: Int): List<Int> {
        /** The entries of the chosen page. */
        val entries: List<PageEntry> = pages.getOrNull(page)?.entries ?: return emptyList()
        // A page's own array is handed on, so that choosing a page copies and boxes no number for each track.
        return if (entries is PageEntries) {
            entries.loadOrderIndices()
        } else {
            List(entries.size) { place -> entries.trackIndexAt(place) }
        }
    }

    // What:     `fun currentSession(): Session { ... }` declares a public method returning a
    //           snapshot of the persistable state as a `core.Session`, expression body.
    // Why:      The service calls this to persist via `SessionStore`: the selected track URI,
    //           the display path the library shows for it, the live resume position, and the
    //           settings. The Source Root is NOT included (Android re-resolves it each launch
    //           via `LibrarySource`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // currentSession(): Session {
    //   return makeSession({
    //     selected: this.currentUri(),
    //     selectedDisplay: this.currentDisplayPath(),
    //     positionSecs: this.engine.positionSec(),
    //     playbackMode: this.queue.playbackMode(),
    //   });
    // }
    // ```
    /**
     * Defines current session behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    fun currentSession(): Session = playSession(
        selected = shownUri(),
        // What:     `selectedDisplay = currentDisplayPath()` passes the current track's display path by name.
        // Why:      A Play request that reaches a restarted service before any scan names the track it resumes from
        //           this saved text, and the URI alone would show a MediaStore id instead of the file name.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // selectedDisplay: this.currentDisplayPath(),
        // ```
        selectedDisplay = currentDisplayPath(),
        // What:     `selectedGain = currentSelectedGain()` asks the engine for the known gain of the current track.
        // Why:      The saved session keeps that gain sealed with the track's address; null for an unmeasured track
        //           keeps its unknown-level start from being saved as a measurement.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // selectedGain: this.currentSelectedGain(),
        // ```
        selectedGain = currentSelectedGain(),
        // A track waiting for its volume keeps the place it had, whatever the engine answers meanwhile.
        positionSecs = positionSec(),
        playbackMode = queue.playbackMode(),
    )

    // What:     `private fun currentSelectedGain(): Float?` returns the gain the engine knows for the current
    //           track, or null when no gain is known or no track is current; `?.let { ... }` runs the block only for
    //           a non-null URI. `Float?` is nullable 32-bit floating point, the sibling of `Double`; gains match the
    //           native `f32` attenuation path.
    // Why:      The saved session stores the selected track's known gain and never a guessed unknown-level start.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private currentSelectedGain(): number | null {
    //   const uri = this.currentUri();
    //   return uri === null ? null : this.engine.knownGain(uri);
    // }
    // ```
    /** Gain the engine knows for the current track, or null when none is known. */
    private fun currentSelectedGain(): Float? =
        shownUri()?.let { uri -> engine.knownGain(uri) }

    // What:     `private fun currentDisplayPath(): String?` returns the display path the library shows for the
    //           current track, or null when no track is current; `?.let { ... }` runs the block only for a non-null
    //           index and `getOrNull` reads a position that exists.
    // Why:      The saved session carries the name beside the URI, so a resume before any scan can show the track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private currentDisplayPath(): string | null {
    //   const index = this.queue.currentIndex()?.toInt();
    //   return index === null ? null : this.displayPaths[index] ?? null;
    // }
    // ```
    /** Display path the library shows for the current track, or null when no track is current. */
    private fun currentDisplayPath(): String? =
        shownIndex()?.let { index -> displayPaths.getOrNull(index) }

    // What:     `fun applySettings(session: Session) { ... }` declares a public method taking a
    //           saved session, block body, `Unit` return.
    // Why:      The settings-only half of the old `restoreLibrary`, applied EARLY (before the
    //           streaming load starts) so the playback mode is correct from the first frame and
    //           serves as the baseline the user can override mid-load. This is safe to apply before
    //           any tracks exist and before the terminal track load because shuffle is a stored mode
    //           field the queue re-reads on every `setTracks`/`playIndex`, so setting the mode on an
    //           empty queue still yields the correct scope once tracks arrive.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // applySettings(session) {
    //   this.queue.setPlaybackMode(session.playbackMode);
    // }
    // ```
    /**
     * Defines apply settings behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    fun applySettings(session: Session) {
        // Restore one mode before tracks arrive; later scope rebuilds read this value.
        queue.setPlaybackMode(session.playbackMode)
    }

    // What:     `private fun restoreSelectedTrack(built: BuiltLibrary, session: Session, feedSearch: Boolean)`
    //           adopts the full scanned library and reselects the saved track.
    // Why:      Rebuild the library from the authoritative full list once the scan finishes, put the saved track back
    //           in the engine without playing it, and seek to its saved position.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private restoreSelectedTrack(built, session, feedSearch) {
    //   this.installParts(built); this.loadedUri = null; this.isLoading = false;
    //   const i = session.selected ? this.uris.indexOf(session.selected) : -1;
    //   if (i >= 0) { this.queue.playIndex(i); this.loadedUri = this.uris[i]; this.engine.load(this.uris[i], false); if
    //   (session.positionSecs > 0) this.engine.seekTo(session.positionSecs); }
    //   else this.queue.clearSelection();
    //   this.refresh(true);
    // }
    // ```
    /** Adopts [built] as the library and puts the session's saved track back without playing it. */
    private fun restoreSelectedTrack(built: BuiltLibrary, session: Session, feedSearch: Boolean) {
        // Before the list, so the owner knows this is the whole list and not a part still arriving.
        isLoading = false
        installParts(built, whole = true)
        if (feedSearch) {
            searchHost?.libraryReplaced(built.displayPaths, built.uris)
        }
        forgetLoadedTrack()
        /** Load-order index of the saved track in the full library, or -1. */
        val savedIndex: Int = session.selected?.let { uris.indexOf(it) } ?: -1
        if (savedIndex >= 0) {
            // What:     `pendingSavedSelection = null` clears any older wait once this saved track restored.
            // Why:      one load resolves one saved selection; a stale wait must not restore another track later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingSavedSelection = null;
            // ```
            pendingSavedSelection = null
            queue.playIndex(savedIndex.toUInt())
            loadTrack(
                index = savedIndex,
                play = false,
                origin = LoadOrigin.FORWARD,
                savedGain = session.selectedGain,
            )
            if (session.positionSecs > 0.0) {
                engine.seekTo(session.positionSecs)
            }
        } else if (session.selected != null) {
            // What:     `pendingSavedSelection = session` remembers a saved track the loaded library does not list.
            // Why:      the media index can lack a track the folder walk still finds, so the saved selection must wait
            //           for that walk instead of being forgotten.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingSavedSelection = session;
            // ```
            pendingSavedSelection = session
            queue.clearSelection()
        } else if (!restorePendingSavedSelection()) {
            // A place that arrived before the kept list restores now when this list holds its track.
            queue.clearSelection()
        }
        refresh(followCurrent = true)
    }

    // What:     `fun finishLoad(tracks: List<Track>, session: Session): FinishLoadResult { ... }`
    //           declares a public method taking the full scanned library and the saved session,
    //           returning a `FinishLoadResult` tag, block body.
    // Why:      The terminal step of a streaming cold-start load. Because the list was interactive
    //           while it filled in, there are two outcomes: if the user tapped a track during the
    //           load, KEEP that choice and only adopt the full list; otherwise reselect the saved
    //           track and seek to the saved position. The returned tag tells the service which
    //           path ran so it can persist correctly.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // finishLoad(tracks, session): FinishLoadResult {
    //   if (this.loadedUri !== null) {
    //     this.isLoading = false;
    //     this.reconcileLibrary(tracks);
    //     return "KeptUserSelectionDuringLoad";
    //   }
    //   this.restoreSelectedTrack(tracks, session);
    //   return "RestoredSavedSession";
    // }
    // ```
    /**
     * Defines finish load behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun finishLoad(tracks: List<Track>, session: Session, feedSearch: Boolean = true): FinishLoadResult =
        finishBuilt(buildLibrary(tracks), session, feedSearch)

    // What:     `var lookedAtRow: () -> Int` is a function the screen sets, answering the first track row it shows.
    // Why:      the controller has no screen, and reads this only when another list takes the shown one's place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // lookedAtRow: () => number = () => -1;
    // ```
    /** Library index of the first track row on screen, negative without a screen or a row. */
    var lookedAtRow: () -> Int = { -1 }

    /**
     * What:
     * `fun keepingTheLookedAtRow(install: () -> Unit)` runs [install], which puts another list in place, and then
     * names the new index of the track that was first on screen.
     * Why:
     * the list screen scrolls to it, so the song a person looks at stays where it is.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * keepingTheLookedAtRow(install: () => void): void
     * ```
     */
    fun keepingTheLookedAtRow(install: () -> Unit) {
        /** The track looked at, while the old list still names it. */
        val looked: String? = uris.getOrNull(lookedAtRow())
        install()
        /** Where the new list holds it. */
        val row: Int = looked?.let { uri -> uris.indexOf(uri) } ?: -1
        if (row >= 0) {
            // A walk's first rows can all lie in one folder, which then is one page that the whole list splits.
            pageOfLibraryIndex(row)?.let { page -> selectPage(page) }
            uiState = uiState.copy(keptInView = KeptInView(row = row, turn = (uiState.keptInView?.turn ?: 0) + 1))
        }
    }

    /**
     * Finishes a load with the library already built off the main thread: it keeps a track the user tapped while the
     * scan ran, and otherwise restores the saved track. See [finishLoad].
     */
    fun finishBuilt(built: BuiltLibrary, session: Session, feedSearch: Boolean): FinishLoadResult {
        // What:     `if (loadedUri != null) { ... }` tests whether a track is loaded in the engine,
        //           which on a cold start means "the user tapped a row while it was loading."
        // Why:      That tap must win over the saved track; we keep it and just grow the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.loadedUri !== null) { ... }
        // ```
        if (loadedUri != null) {
            // What:     `isLoading = false` clears the loading flag BEFORE the reconcile, because
            //           `reconcileLibrary` does not touch it; without this an empty terminal would
            //           stay stuck on the spinner.
            // Why:      Release the spinner gate as part of this terminal delivery.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.isLoading = false;
            // ```
            isLoading = false
            // What:     `reconcileLibrary(tracks)` adopts the full list while preserving the tapped
            //           track by URI (it is present, since a tappable row was already discovered) and
            //           leaving the engine playing.
            // Why:      Grow to the complete library without disturbing the user's mid-load choice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.reconcileLibrary(tracks);
            // ```
            reconcileBuilt(built, feedSearch)
            // What:     `return FinishLoadResult.KeptUserSelectionDuringLoad` returns the kept-tap
            //           tag. `FinishLoadResult.KeptUserSelectionDuringLoad` reads a named constant
            //           off the enum type (the `.` selects an enum member, not a method call).
            // Why:      Tell the service this path ran so it saves immediately (the tapped track's
            //           position is already real).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return "KeptUserSelectionDuringLoad";
            // ```
            return FinishLoadResult.KeptUserSelectionDuringLoad
        }
        // What:     `restoreSelectedTrack(tracks, session)` runs the no-tap path: reselect the saved
        //           track, seek to the saved position, and clear `isLoading`.
        // Why:      With nothing tapped, restore where the user left off.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.restoreSelectedTrack(tracks, session);
        // ```
        restoreSelectedTrack(built, session, feedSearch)
        // What:     `return FinishLoadResult.RestoredSavedSession` returns the no-tap tag (a named
        //           enum constant).
        // Why:      Tell the service this path ran so it does NOT save immediately; the saved
        //           position was just restored, and a pending seek is held in the pending load and
        //           read back by `positionSec`, so the next ordinary save records that position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return "RestoredSavedSession";
        // ```
        return FinishLoadResult.RestoredSavedSession
    }

    // What:     `fun reconcileLibrary(tracks: List<Track>, feedSearch: Boolean = true)` adopts a fresh scan of the
    //           library while keeping the playing track.
    // Why:      Re-derive the queue from what is on disk now, point it at the track that is loaded by URI, and do not
    //           flash a loading state on a routine foreground rescan. The derived lists are built here for a plain
    //           call and off the main thread for a streaming scan, which calls `reconcileBuilt`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reconcileLibrary(tracks: readonly Track[], feedSearch = true): void {
    //   this.reconcileBuilt(buildLibrary(tracks), feedSearch);
    // }
    // ```
    /** Adopts [tracks] as the library, keeping the loaded track when it is still there. */
    fun reconcileLibrary(tracks: List<Track>, feedSearch: Boolean = true) {
        reconcileBuilt(buildLibrary(tracks), feedSearch)
    }

    // What:     `suspend fun reconcileFromScan(tracks: List<Track>)` adopts a scan that returned a whole list.
    // Why:      Compare, sort into pages and build run on a worker thread, so a foreground rescan of a big library does
    //           not freeze the screen, and a rescan that found the same tracks changes nothing but the page the view
    //           follows.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // async reconcileFromScan(tracks: readonly Track[]): Promise<void> { /* compare, build off thread, install */ }
    // ```
    /**
     * Reconciles with [tracks], building off the main thread and skipping the swap when nothing changed.
     *
     * The library can change while [tracks] is made or taken in: a song is deleted, another reload ends, the folder
     * is left. [since] is the library as it was when the work that made [tracks] began. What left the library after
     * that is not installed and what joined it is not lost; after a close nothing is installed.
     */
    internal suspend fun reconcileFromScan(
        tracks: List<Track>,
        followCurrent: Boolean = true,
        since: LibraryAsItWas = libraryNow(),
        keepFolders: Boolean = false,
    ) {
        // What:     `since.folderChanges < folderChanges` tests whether the app moved a file into or out of the
        //           folder after this read began.
        // Why:      a read made before a file was put back must not replace the list a later read made after it, and
        //           a read made before a trash must not bring the trashed song back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (since.folderChanges < this.folderChanges) return;
        // ```
        if (since.folderChanges < folderChanges) {
            return
        }
        /** The list to install, brought up to the library of [from]. */
        var wanted: List<Track> = tracks
        /** The library that [wanted] agrees with. */
        var from: LibraryAsItWas = since
        // Each turn waits for a worker thread, after which the library is looked at again. Nothing is walked when it
        // is still the same one.
        while (from.closes == closes) {
            // The app moved a file into or out of the folder while this list was being built, so this older list is
            // stale.
            if (since.folderChanges < folderChanges) {
                return
            }
            /** The library now, read before a worker thread reads it. */
            val now: LibraryAsItWas = libraryNow()
            if (now.uris !== from.uris) {
                /** The library that [wanted] agrees with so far. */
                val before: LibraryAsItWas = from
                /** The list to bring up to [now]. */
                val old: List<Track> = wanted
                wanted = withContext(Dispatchers.Default) { withChangesSince(old, before, now) }
                from = now
                continue
            }
            /** The packed list the library reads now, or null when it is not packed. */
            val packed: PackedTracks? = (now.uris as? PackedUris)?.packed
            // A walk that found nothing changed answers the very list the library reads: nothing is compared or built.
            if (packed != null && (wanted as? PackedBacked)?.packed === packed) {
                return
            }
            /** URI of the loaded track, which the build locates in the scan. */
            val playingUri: String? = loadedUri
            /** What this turn builds from. */
            val listed: List<Track> = wanted
            /** The scan built as a library, or null when it equals the library now. */
            val built: BuiltLibrary? = withContext(Dispatchers.Default) {
                /** The scan's rows, when it has some. */
                val newer: PackedTracks? = listed.packedRows()
                // An unchanged library stays as it is, and what the scan read about the files is written into its
                // rows. A list that cannot take that, being records or lacking a unit, gives way to the scan's.
                if (sameLibrary(listed, now.uris, now.paths) && (newer == null || packed?.takeFactsOf(newer) == true)) {
                    null
                } else {
                    buildLibrary(listed, playingUri, keepFolders)
                }
            }
            if (built == null) {
                return
            }
            if (since.folderChanges < folderChanges) {
                return
            }
            if (!changedSince(now)) {
                reconcileBuilt(built, feedSearch = true, followCurrent = followCurrent)
                return
            }
        }
    }

    /** The library as it is, to be compared with later; see [reconcileFromScan]. */
    internal fun libraryNow(): LibraryAsItWas =
        LibraryAsItWas(uris = uris, paths = rawPaths, closes = closes, folderChanges = folderChanges)

    // What:     `fun noteFolderChange()` adds one to the count of the app's own changes to the chosen folder.
    // Why:      every trash and every put back by the app bumps the count, so a read begun before it answers stale.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // noteFolderChange(): void { this.folderChanges += 1n; }
    // ```
    /** Counts one file the app itself moved into or out of the chosen folder, as a trash or a put back. */
    internal fun noteFolderChange() {
        folderChanges += 1
    }

    /** Whether another library was installed, or this one closed, since [then]. */
    internal fun changedSince(then: LibraryAsItWas): Boolean = then.uris !== uris || then.closes != closes

    /**
     * Ends a load whose library was changed by another since [since], the last time the load installed one itself:
     * [tracks], the load's whole list, is taken in as a later scan is, so what left the library stays gone.
     */
    internal suspend fun finishScanAfterOthers(tracks: List<Track>, since: LibraryAsItWas) {
        if (since.closes != closes) {
            return
        }
        isLoading = false
        reconcileFromScan(tracks, followCurrent = false, since = since)
        refresh()
    }

    // What:     `fun reconcileBuilt(built: BuiltLibrary, feedSearch: Boolean)` reconciles with a built library.
    // Why:      Installing is a few assignments plus one lookup of the loaded URI, so a library built on a worker
    //           thread does not freeze the screen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reconcileBuilt(built: BuiltLibrary, feedSearch: boolean): void {
    //   /* install, relocate the playing track, refresh */
    // }
    // ```
    /** Reconciles with a library that was built off the main thread; see [reconcileLibrary]. */
    fun reconcileBuilt(built: BuiltLibrary, feedSearch: Boolean, followCurrent: Boolean = true, whole: Boolean = true) {
        /** URI of the loaded track before the swap. */
        val playingUri: String? = loadedUri
        /** URI of the track still opening behind the loaded one before the swap, or null. */
        val wantedUri: String? = openingUri
        /** URI of the selected track before the swap, loaded or not. */
        val selectedUri: String? = playingUri ?: currentUri()
        /** Display path of the selected track when the library listed it, else null. */
        val selectedPath: String? = selectedUri?.let { uri -> trackAt(indexOfUri(uri))?.displayPath }
        /** Whether the selected track was sounding. */
        val wasPlaying: Boolean = isPlaying
        installParts(built, whole)
        if (feedSearch) {
            searchHost?.libraryReplaced(built.displayPaths, built.uris)
        }
        /** Index of the loaded track in the new library, or -1 when it is gone. */
        val newIndex: Int = when {
            playingUri == null -> -1
            playingUri == built.hintUri -> built.hintIndex
            else -> uris.indexOf(playingUri)
        }
        // A folder change empties the selection while loading, which is the person's doing and not a removal.
        if (!isLoading && selectedUri != null && selectedPath != null) {
            /** Whether the new library still lists the selected track. */
            val stillListed: Boolean = if (selectedUri == playingUri) newIndex >= 0 else selectedUri in uris
            if (!stillListed && !expectedRemovals.remove(selectedUri)) {
                onSelectedTrackRemoved?.invoke(selectedPath, wasPlaying)
            }
        }
        if (newIndex >= 0) {
            queue.playIndex(newIndex.toUInt())
        } else if (isLoading && playingUri != null) {
            // What:     The `else if (isLoading && playingUri != null)` arm runs when a library swap does not list the
            //           loaded track while a scan is still delivering batches; `&&` is logical AND.
            // Why:      A streaming scan publishes the tracks it has found so far, so a batch says nothing about a
            //           track it has not reached yet (the Pixel 6 run's first batch did not hold the resumed track and
            //           unloaded it). Keeping the track loaded, with the queue naming no current track, leaves the
            //           media session showing the resumed track until the batch that lists it adopts it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // } else if (this.isLoading && playingUri !== null) {
            //   this.queue.clearSelection();
            // ```
            queue.clearSelection()
        } else {
            if (playingUri != null) {
                engine.unload()
            }
            forgetLoadedTrack()
            queue.clearSelection()
        }
        // What:     `val newerChoiceExists: Boolean = loadedUri != null || currentUri() != null` checks whether the
        //           engine or the queue now names a track, which may be a person's choice over a waiting saved track.
        // Why:      a newer choice or playback wins over a saved track the library only now lists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const newerChoiceExists = this.loadedUri !== null || this.currentUri() !== null;
        // ```
        // The swap moved the cursor to the loaded track; the one asked for since stays asked for.
        /** Where the new list holds the track still opening, or -1 when none is or it is gone. */
        val wantedIndex: Int = wantedUri?.let { uri -> uris.indexOf(uri) } ?: -1
        if (wantedIndex >= 0) {
            queue.playIndex(wantedIndex.toUInt())
            if (openingUri == null) {
                // The loaded track is gone and took the open with it, so ask again with nothing to keep.
                loadTrack(index = wantedIndex, play = latestLoadPlays, origin = latestLoadOrigin)
            }
        }
        /** Whether playback or a chosen row already names a track after this library swap. */
        val newerChoiceExists: Boolean = loadedUri != null || currentUri() != null
        if (newerChoiceExists) {
            // What:     `pendingSavedSelection = null` drops the saved track's wait once a newer choice exists.
            // Why:      the saved track must never replace what the person or the session chose meanwhile.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingSavedSelection = null;
            // ```
            pendingSavedSelection = null
        }
        // What:     `val restoredPending: Boolean = restorePendingSavedSelection()` tries to restore the waiting saved
        //           track when this reconciled library now lists it and nothing else is chosen.
        // Why:      the unseen folder walk that found the track makes it selected paused at its saved second and gain.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const restoredPending = this.restorePendingSavedSelection();
        // ```
        /** Whether a waiting saved track was restored into this reconciled library. */
        val restoredPending: Boolean = restorePendingSavedSelection()
        if (restoredPending) {
            refresh(followCurrent = true)
            return
        }
        refresh(followCurrent = followCurrent)
    }

    // What:     `private fun restorePendingSavedSelection(): Boolean` restores the waiting saved track paused when
    //           the library now lists it, and leaves everything alone otherwise.
    // Why:      the unseen folder walk finds a track the media index lacked; as soon as it is listed the saved track
    //           returns as a normal launch restore would leave it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // private restorePendingSavedSelection(): boolean { ... }
    // ```
    /** Restores the waiting saved track paused when the library lists it and nothing newer is chosen. */
    private fun restorePendingSavedSelection(): Boolean {
        // What:     `val pending: Session = pendingSavedSelection ?: return false` leaves when no saved track waits.
        // Why:      an ordinary reconcile of a library with no wait changes nothing extra.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pending = this.pendingSavedSelection; if (pending === null) return false;
        // ```
        /** Saved session whose track is still waiting for the library to list it. */
        val pending: Session = pendingSavedSelection ?: return false
        // What:     `val pendingIndex: Int = pending.selected?.let { uri -> uris.indexOf(uri) } ?: -1` finds the
        //           waiting track in the library now, or -1 when it is still absent.
        // Why:      only a library that lists the track can select and load it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const pendingIndex = pending.selected === null ? -1 : this.uris.indexOf(pending.selected);
        // ```
        /** Load-order index of the waiting saved track, or -1 while the library still lacks it. */
        val pendingIndex: Int = pending.selected?.let { uri -> uris.indexOf(uri) } ?: -1
        if (pendingIndex < 0) {
            return false
        }
        // What:     `pendingSavedSelection = null` clears the wait before the load so its own refresh cannot restore it
        //           a second time.
        // Why:      one restore must happen once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingSavedSelection = null;
        // ```
        pendingSavedSelection = null
        queue.playIndex(pendingIndex.toUInt())
        loadTrack(
            index = pendingIndex,
            play = false,
            origin = LoadOrigin.FORWARD,
            savedGain = pending.selectedGain,
        )
        if (pending.positionSecs > 0.0) {
            engine.seekTo(pending.positionSecs)
        }
        return true
    }

    /**
     * Reports whether a saved track still waits for the unseen folder walk to list it; a newer choice or playback
     * clears the wait first.
     */
    fun hasPendingSavedSelection(): Boolean {
        if (pendingSavedSelection == null) {
            return false
        }
        if (loadedUri != null || currentUri() != null) {
            pendingSavedSelection = null
            return false
        }
        return true
    }

    /** Drops a saved track that is still waiting once the unseen folder walk ended without listing it. */
    fun finishPendingSavedSelectionAfterWalk() {
        pendingSavedSelection = null
    }

    /**
     * Chooses whether a session save must keep the stored selection: while the cache stayed locked or while the saved
     * track still waits for the unseen folder walk.
     *
     * @param selectionStayedLocked whether the cache stayed locked during the library load
     */
    fun keepStoredSelectionWhenSaving(selectionStayedLocked: Boolean): Boolean =
        selectionStayedLocked || hasPendingSavedSelection()

    // What:     `fun playIndex(index: Int) { ... }` declares a public method taking a
    //           load-order `Int` index, block body, `Unit` return.
    // Why:      Load and play the track at load-order index `index` (the track menu's Play, and a tap on a
    //           non-current row when Auto-play on select is on). An index past the library does nothing, so the
    //           track that was current is not started by mistake.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // playIndex(index: number): void {
    //   if (this.queue.playIndex(index) === null) return;
    //   this.playCurrent();
    // }
    // ```
    /**
     * Defines play index behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun playIndex(index: Int) {
        noteRequest(startsPlayback = true)
        // What:     `queue.playIndex(index.toUInt())?.toInt()` selects that track in the queue (switching
        //           scope if it is on another page).
        // Why:      Make the tapped track current.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.queue.playIndex(index.toUInt())?.toInt();
        // ```
        if (queue.playIndex(index.toUInt())?.toInt() == null) {
            return
        }
        onTrackPicked?.invoke()
        // What:     `playCurrent()` loads and plays the now-current track.
        // Why:      Start playback of the tapped track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playCurrent();
        // ```
        playCurrent(LoadOrigin.TAP)
    }

    // What:     `fun selectIndex(index: Int) { ... }` declares a public method taking a load-order `Int` index,
    //           block body, `Unit` return.
    // Why:      Make the track at `index` the current one WITHOUT starting it (D124): pause whatever plays, point the
    //           queue at the track, and load it paused so the deck shows it. An index past the library does nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // selectIndex(index: number): void {
    //   if (this.queue.playIndex(index.toUInt())?.toInt() === null) return;
    //   this.engine.pause(); this.loadedUri = this.uris[index]; this.engine.load(this.uris[index], false);
    //   this.onTrackLoaded?.(this.uris[index]); this.refresh(true);
    // }
    // ```
    /** Selects the track at [index] and loads it paused, stopping a playing track; an unknown index does nothing. */
    fun selectIndex(index: Int) {
        noteRequest()
        if (queue.playIndex(index.toUInt())?.toInt() == null) {
            return
        }
        onTrackPicked?.invoke()
        // With a track to go on behind the new one, it plays until the chosen one has opened.
        if (loadedUri == null || !engine.keepsCurrentWhileOpening()) {
            engine.pause()
        }
        loadTrack(index = index, play = false, origin = LoadOrigin.TAP)
        refresh(followCurrent = true)
    }

    /**
     * Restores [session]'s saved track paused at its saved second after the cache unlocked, unless a person or the
     * session already chose or played a track.
     *
     * @param session saved session whose selection was opened after the library load finished
     * @return whether the saved track was restored
     */
    internal fun restoreSavedSelectionAfterUnlock(session: Session): Boolean {
        // What:     `if (loadedUri != null || currentUri() != null) return false` leaves a newer choice or playback
        //           alone.
        // Why:      a person or the session choosing or playing something while the cache unlocked must win over the
        //           saved track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.loadedUri !== null || this.currentUri() !== null) return false;
        // ```
        if (loadedUriSnapshot() != null || currentUri() != null) {
            // What:     `pendingSavedSelection = null` drops an older wait once a newer choice or playback exists.
            // Why:      an opened locked selection must never replace what the person or session chose meanwhile.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingSavedSelection = null;
            // ```
            pendingSavedSelection = null
            return false
        }
        // What:     `val index: Int = session.selected?.let { uris.indexOf(it) } ?: -1` finds the saved track in the
        //           loaded library, or -1 when it is absent.
        // Why:      a track already in the list selects its row; one the list is still reading loads by its address.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = session.selected === null ? -1 : this.uris.indexOf(session.selected);
        // ```
        /** Load-order index of the saved track in the library, or -1 when absent. */
        val index: Int = session.selected?.let { uri -> uris.indexOf(uri) } ?: -1
        if (index < 0 && (!isLoading || session.selected == null)) {
            // What:     `pendingSavedSelection = if (session.selected != null) session else null` remembers an opened
            //           saved track the current library lacks, waiting for the unseen folder walk to find it.
            // Why:      the media index can lack a track the folder still holds, so unlocking before the walk ends must
            //           not lose the saved selection.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.pendingSavedSelection = session.selected === null ? null : session;
            // ```
            pendingSavedSelection = if (session.selected != null) session else null
            refresh(followCurrent = true)
            return false
        }
        // What:     `pendingSavedSelection = null` clears any wait once this opened saved track restored.
        // Why:      one saved track is resolved once.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.pendingSavedSelection = null;
        // ```
        pendingSavedSelection = null
        /** Address of the saved track, which the branch above leaves non-null. */
        val uri: String = session.selected ?: return false
        // What:     `if (index >= 0) { queue.playIndex(index.toUInt())?.toInt() }` selects the row only when the
        //           list already holds it.
        // Why:      the list still arriving cannot name the row yet; the loaded address is adopted once it stands.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index >= 0) this.queue.playIndex(index.toUInt())?.toInt();
        // ```
        if (index >= 0) {
            queue.playIndex(index.toUInt())
        }
        // What:     `loadTrackUri` loads the saved track paused by its address, shown under its saved path while the
        //           list does not hold it, then seeks and repaints as the restore does.
        // Why:      the last song stands with the first songs instead of waiting for every row of the list.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadTrackUri(uri, false, "forward", false, index >= 0 ? null : session.selectedDisplay,
        //   session.selectedGain);
        // if (session.positionSecs > 0) this.engine.seekTo(session.positionSecs);
        // this.refresh(true);
        // return true;
        // ```
        loadTrackUri(
            uri = uri,
            play = false,
            origin = LoadOrigin.FORWARD,
            displayPath = if (index >= 0) null else session.selectedDisplay,
            savedGain = session.selectedGain,
            savedBeforeList = if (index < 0) session else null,
        )
        if (session.positionSecs > 0.0) {
            engine.seekTo(session.positionSecs)
        }
        refresh(followCurrent = true)
        return true
    }

    // What:     `fun resumeTrack(uri: String, positionSecs: Double, displayPath: String?)` loads one saved track
    //           paused at a saved second. `String` is non-null text (the sibling `String?` allows null) and `Double` is
    //           the 64-bit float whose sibling is `Float`; both match what the saved session holds. `displayPath` is
    //           the name the run's last save recorded for that track, or null when the store holds none.
    // Why:      A Play request that reaches a session holding no current track resumes the saved session's track (D86)
    //           without waiting for the library scan: the media Play key, a headset button and the notification's Play
    //           all arrive this way after the system restarted the playback service. The saved name is what lets the
    //           media session show that track while no library row exists for it.
    // Gotcha:   The track is loaded paused on purpose. D86 says a launch restores the session paused, and media3's
    //           resumption asks for the item before it calls play, so the play arrives as its own request.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // resumeTrack(uri: string, positionSecs: number, displayPath: string | null = null,
    //   savedGain: number | null = null): void {
    //   const index = this.uris.indexOf(uri);
    //   if (index >= 0) this.queue.playIndex(index.toUInt())?.toInt();
    //   const shownPath = displayPath ?? uri.split("/").at(-1)!;
    //   this.loadTrackUri(uri, false, "tap", false, index >= 0 ? null : shownPath, savedGain);
    //   if (positionSecs > 0) this.engine.seekTo(positionSecs);
    //   this.refresh(true);
    // }
    // ```
    /**
     * Loads the saved track [uri] paused at [positionSecs] and makes it the current track when the library holds it.
     * The library scan may not have delivered the track yet: it is loaded by URI then, shown under [displayPath], and
     * the scan adopts it once it lands, which keeps the resumed track playing (see [finishBuilt]).
     *
     * @param uri content URI of the saved track
     * @param positionSecs saved second to resume at
     * @param displayPath name the last save recorded for the track, used while the library does not list it
     * @param savedGain gain the saved session sealed with the track's address, or null when it saved none
     */
    fun resumeTrack(
        uri: String,
        positionSecs: Double,
        displayPath: String? = null,
        savedGain: Float? = null,
    ) {
        noteRequest()
        // What:     `val index: Int = uris.indexOf(uri)` is the track's load-order position in the library, or -1 when
        //           the library does not hold that URI (a scan still running, or a file the device no longer lists).
        // Why:      The queue's selection and the timeline can only name a track the library holds, so the detached
        //           case below is told apart by this one number.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index: number = this.uris.indexOf(uri);
        // ```
        /** Load-order index of [uri] in the library now, or -1 when the library does not hold it. */
        val index: Int = uris.indexOf(uri)
        // What:     `if (index >= 0) { queue.playIndex(index.toUInt())?.toInt() }` selects the saved track in the
        //           queue only when the library lists it, because `playIndex` takes a load-order index and nothing
        //           else.
        // Why:      Selecting the track is what makes the row current, switches the page to its folder and lets the
        //           following Play resume it by URI.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index >= 0) this.queue.playIndex(index.toUInt())?.toInt();
        // ```
        if (index >= 0) {
            queue.playIndex(index.toUInt())
        }
        // What:     `val shownPath: String = displayPath ?: uri.substringAfterLast('/')` is the name the media session
        //           shows while the library does not list the track: the saved one when the store holds it, otherwise
        //           the last `/`-separated segment of the URI (a MediaStore item's id).
        // Why:      A store written before the display path was saved has only the URI, and a Play request must still
        //           leave the session showing one named item instead of nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const shownPath: string = displayPath ?? uri.split("/").at(-1)!;
        // ```
        /** Name to show for the resumed track until the scan delivers the library's own display path. */
        val shownPath: String = displayPath ?: uri.substringAfterLast('/')
        // What:     `loadTrackUri(uri = uri, play = false, origin = LoadOrigin.TAP, displayPath = ...)` hands the saved
        //           URI to the engine paused, recording it as the loaded track and marking the load as one a person
        //           asked for, so a file that cannot be opened reports in the app instead of walking on (D122, D128).
        //           The name is passed only when the library does not hold the track, because a row the library lists
        //           carries the scan's own name.
        // Why:      The engine opens a content URI whether or not the library lists it, so the play request is answered
        //           now rather than after a slow scan, and the media session can name the track in between.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadTrackUri(uri, false, "tap", false, index >= 0 ? null : shownPath);
        // ```
        loadTrackUri(
            uri = uri,
            play = false,
            origin = LoadOrigin.TAP,
            displayPath = if (index >= 0) null else shownPath,
            savedGain = savedGain,
            keeps = false,
        )
        // What:     `if (positionSecs > 0.0) { engine.seekTo(positionSecs) }` asks the engine for the saved second only
        //           when it is past the start; `>` compares two `Double` values.
        // Why:      Seek after the load, the order the restore uses, so the seek applies to the track just loaded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (positionSecs > 0) this.engine.seekTo(positionSecs);
        // ```
        if (positionSecs > 0.0) {
            engine.seekTo(positionSecs)
        }
        // What:     `refresh(followCurrent = true)` repaints the state, naming the argument by name, and with
        //           `followCurrent` true the page shown is the current track's folder.
        // Why:      D86 restores the folder as well as the track, so a resumed track on another page brings that folder
        //           on screen; with no current track yet the call keeps the page the app shows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refresh(true);
        // ```
        refresh(followCurrent = true)
    }

    // What:     `fun activateRow(index: Int, autoPlayOnSelect: Boolean)` declares a public method taking a load-order
    //           `Int` index and the Auto-play on select setting.
    // Why:      The one rule for a tap, Enter or Search result on a track (D124, D127, D129): the current row toggles
    //           play and pause through the same `togglePlay` as the deck's Play button, so a restored row that was
    //           never loaded starts and a row whose load failed tries again; any other row is only selected and stays
    //           paused, or is selected and started at once when Auto-play on select is on. `rowActivationFor` decides.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // activateRow(index: number, autoPlayOnSelect: boolean): void {
    //   switch (rowActivationFor(autoPlayOnSelect, this.queue.currentIndex()?.toInt() === index)) {
    //     case "togglePlay": this.togglePlay(); break;
    //     case "selectAndPlay": this.playIndex(index); break;
    //     case "selectOnly": this.selectIndex(index); break;
    //   }
    // }
    // ```
    /**
     * Handles a tap, Enter or Search result on the row of [index]: toggles play on the current row, otherwise selects
     * the row and also starts it when [autoPlayOnSelect] is on.
     */
    fun activateRow(index: Int, autoPlayOnSelect: Boolean) {
        if (openingUri != null) {
            // The shown row means stay here: it takes the place of the one on its way.
            if (index == shownIndex()) {
                noteRequest()
                stayOnLoadedTrack()
                return
            }
            // The row already on its way is left to open; a second tap asks for sound if the first did not.
            if (index == queue.currentIndex()?.toInt()) {
                if (autoPlayOnSelect && !latestLoadPlays) {
                    playIndex(index)
                }
                return
            }
        }
        when (
            rowActivationFor(
                autoPlayOnSelect = autoPlayOnSelect,
                isCurrent = queue.currentIndex()?.toInt() == index,
            )
        ) {
            RowActivation.TOGGLE_PLAY -> togglePlay()
            RowActivation.SELECT_AND_PLAY -> playIndex(index)
            RowActivation.SELECT_ONLY -> selectIndex(index)
        }
    }

    /**
     * What:     The visit that is showing, or null when the list is the person's own. `by mutableStateOf` makes
     *           the screen redraw when it changes.
     * Why:      While songs from outside are listed, the header names their folder and nothing about the place
     *           is saved.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * visit: OutsideVisit | null
     * ```
     */
    internal var visit: OutsideVisit? by mutableStateOf(null)

    /**
     * What:     The folder whose list is shown, as `listsFolder` was told it.
     * Why:      An opening reads a folder only when it is not the one shown.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * listedFolder(): string | null
     * ```
     */
    fun listedFolder(): String? = folderShown

    /**
     * What:     Selects the first song opened from outside, and plays it where "Auto-play on select" is on. The
     *           song that is loaded already goes on: it is neither paused nor started over.
     * Why:      A song handed over is treated as one clicked in the list, except that opening the current song
     *           again never pauses it.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function selectOpened(uri: string, autoPlayOnSelect: boolean): void
     * ```
     */
    fun selectOpened(uri: String, autoPlayOnSelect: Boolean) {
        /** The row of the song. */
        val index: Int = indexOfUri(uri)
        if (index < 0) {
            return
        }
        if (uri != loadedUri || openingUri != null) {
            if (autoPlayOnSelect) {
                playIndex(index)
            } else {
                selectIndex(index)
            }
            return
        }
        noteRequest(startsPlayback = autoPlayOnSelect)
        queue.playIndex(index.toUInt())
        if (autoPlayOnSelect && !isPlaying) {
            playLoadedTrack()
        }
        refresh(followCurrent = true)
    }

    // What:     `fun seekToScopeIndex(scopeIndex: Int, positionSec: Double = 0.0) { ... }`
    //           declares a public method with two params, the second having a DEFAULT VALUE
    //           (`= 0.0`): callers may omit `positionSec` and it defaults to `0.0` (a 64-bit
    //           `Double`; sibling `Float` is 32-bit). Block body, `Unit` return.
    // Why:      Move to scope position `scopeIndex` (a `MediaSession` timeline window index
    //           the framework computed for Next/Previous or a queue-item jump) and play it;
    //           an out-of-range index does nothing, matching the framework's no-op. When
    //           `positionSec` is positive the new track starts there instead of at 0.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seekToScopeIndex(scopeIndex: number, positionSec: number = 0): void { ... }
    // ```
    /**
     * Defines seek to scope index behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    fun seekToScopeIndex(scopeIndex: Int, positionSec: Double = 0.0) {
        noteRequest(startsPlayback = true)
        // What:     `if (queue.moveCursorTo(scopeIndex.toUInt())?.toInt() == null) { return }`. `moveCursorTo`
        //           returns `Int?` (the now-current index, or null for out-of-range);
        //           `== null` tests that; `return` bails out (returning `Unit`).
        // Why:      An out-of-range target moves nothing, so we exit early.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.queue.moveCursorTo(scopeIndex.toUInt())?.toInt() === null) return;
        // ```
        if (queue.moveCursorTo(scopeIndex.toUInt())?.toInt() == null) {
            // What:     `return` exits the method early (bare `return`, `Unit`).
            // Why:      Nothing to play for an out-of-range index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return
        }
        // What:     `playCurrent()` loads and plays the newly-current track.
        // Why:      Start the track the cursor moved to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playCurrent();
        // ```
        playCurrent(LoadOrigin.TAP)
        // What:     `if (positionSec > 0.0) { engine.seekTo(positionSec) }` seeks within the
        //           new track only when a positive start position was requested.
        // Why:      An external controller may seek to a specific item AND position; honour
        //           the position when given.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (positionSec > 0) this.engine.seekTo(positionSec);
        // ```
        if (positionSec > 0.0) {
            // What:     `engine.seekTo(positionSec)` moves the playhead to `positionSec`
            //           seconds.
            // Why:      Start the new track at the requested offset.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.engine.seekTo(positionSec);
            // ```
            engine.seekOpening(positionSec)
        }
    }

    // What:     `private fun playLoadedTrack()` plays the track the engine holds, seeking it to its start first when
    //           the playhead already sits at that track's end.
    // Why:      A play at the end only opens the engine's gate: its ring is empty and its decoder is done, so nothing
    //           is heard and the engine reports no second end (`RustEngine` fires `onTrackEnded` once per load or
    //           seek).
    //           The resumed session reaches exactly that state when its track plays to its last frame.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private playLoadedTrack(): void {
    //   if (sitsAtItsEnd(this.engine.positionSec(), this.engine.durationSec())) this.engine.seekTo(0);
    //   this.engine.play();
    // }
    // ```
    /** Plays the loaded track, from its start when its playhead already sits at its end. */
    private fun playLoadedTrack() {
        // What:     `if (sitsAtItsEnd(positionSecs = engine.positionSec(), durationSecs =
        //           engine.durationSec()))` asks the pure rule whether this play would only reach the end the playhead
        //           sits at.
        // Why:      One rule for the deck's Play and the media session's Play, so neither can keep the silent play.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (sitsAtItsEnd(this.engine.positionSec(), this.engine.durationSec())) this.engine.seekTo(0);
        // ```
        if (sitsAtItsEnd(positionSecs = engine.positionSec(), durationSecs = engine.durationSec())) {
            // What:     `engine.seekTo(0.0)` moves the playhead back to the start of the loaded track.
            // Why:      Only a seek (or a load) clears the engine's ended state, so the play that follows is audible.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.engine.seekTo(0);
            // ```
            engine.seekTo(0.0)
        }
        // What:     `engine.play()` starts the loaded track from wherever its playhead now is.
        // Why:      That is the play the request (or the toggle) asked for.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.play();
        // ```
        engine.play()
    }

    // What:     `fun togglePlay() { ... }` declares a public method, block body, `Unit`.
    // Why:      Toggle play/pause: pause if playing, resume the loaded track, else load and
    //           play the current track.
    // In TS you'd write (pseudocode):
    // ```ts
    // togglePlay(): void { ... }
    // ```
    /**
     * Defines toggle play behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun togglePlay() {
        noteRequest(startsPlayback = !isPlaying)
        if (!isPlaying && waitsForVolume()) {
            return
        }
        // What:     `if (isPlaying) { ... } else if (loadedUri != null && loadedUri == currentUri()) { ... } else { ...
        //           }`
        //           is an if / else-if / else CHAIN. `loadedUri != null` is a null check;
        //           `&&` is logical AND; `loadedUri == currentUri()` compares the URI loaded
        //           in the engine to the current track's URI (both `String?`; `==` is
        //           null-safe value equality). Comparing URIs, not indices, keeps "is the
        //           current track already loaded?" correct after a rescan shifts indices.
        // Why:      Three cases: currently playing -> pause; the current track is already
        //           loaded -> resume; otherwise -> load and play.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.isPlaying) this.engine.pause();
        // else if (this.loadedUri !== null && this.loadedUri === this.currentUri()) this.engine.play();
        // else this.playCurrent();
        // ```
        if (openingUri != null) {
            // Play and pause act on the track that is heard, and the one on its way takes the same wish.
            latestLoadPlays = !isPlaying
            if (isPlaying) {
                engine.pause()
            } else {
                engine.play()
            }
            refresh()
            return
        }
        if (isPlaying) {
            // What:     `engine.pause()` pauses playback.
            // Why:      We were playing; the toggle pauses.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.engine.pause();
            // ```
            engine.pause()
        } else if (resumesLoadedTrack(loadedUri = loadedUri, currentUri = currentUri())) {
            // What:     `playLoadedTrack()` resumes the already-loaded track, from its start when its playhead sits at
            //           the end of the file.
            // Why:      The current track is loaded, or a resumed saved track is loaded and no scan has made one
            //           current yet, so resume it without reloading; a track that has reached its end must start over,
            //           because a play there is silent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.playLoadedTrack();
            // ```
            playLoadedTrack()
        } else {
            // What:     `playCurrent()` loads and plays the current track.
            // Why:      Nothing relevant is loaded, so load and play from scratch.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.playCurrent();
            // ```
            playCurrent(LoadOrigin.TAP)
        }
        // What:     `refresh()` rebuilds the snapshot after the play/pause change.
        // Why:      Repaint the play/pause icon.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refresh();
        // ```
        refresh()
    }

    // What:     `fun setPlayWhenReady(play: Boolean) { ... }` declares a public method
    //           taking a `Boolean`, block body, `Unit`.
    // Why:      Set the play intent EXPLICITLY (the `MediaSession`'s play/pause command and
    //           the system media buttons): resume/start the current track, or pause it.
    //           Unlike `togglePlay` the caller names the target state, so a duplicate
    //           command (pause while already paused) is a safe no-op.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setPlayWhenReady(play: boolean): void { ... }
    // ```
    /**
     * Defines set play when ready behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    fun setPlayWhenReady(play: Boolean) {
        noteRequest(startsPlayback = play)
        if (play && waitsForVolume()) {
            return
        }
        // While another track is still opening, a media key is a word for it and for the one that goes on, never a
        // new load: a second load would throw away the open under way, its pending second and its saved gain.
        if (openingUri != null) {
            latestLoadPlays = play
            if (play) {
                engine.play()
            } else {
                engine.pause()
            }
            refresh()
            return
        }
        // What:     `if (play) { ... } else { engine.pause() }` branches on the requested
        //           intent: play vs pause.
        // Why:      Apply exactly the named state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (play) { ... } else { this.engine.pause(); }
        // ```
        if (play) {
            // What:     `if (resumesLoadedTrack(loadedUri, currentUri())) { playLoadedTrack() } else { playCurrent() }`
            //           is the same "already-loaded?" rule as in `togglePlay`: resume the engine's track if it is the
            //           current one, or if no scan has made one current yet, else load and play.
            // Why:      Resume cheaply when possible; otherwise load and play. URI identity
            //           (not index) survives a rescan reshuffling the load order, and a track whose playhead sits at
            //           its end is started over, because a play there is silent.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (resumesLoadedTrack(this.loadedUri, this.currentUri())) this.playLoadedTrack();
            // else this.playCurrent();
            // ```
            if (resumesLoadedTrack(loadedUri = loadedUri, currentUri = currentUri())) {
                // What:     `playLoadedTrack()` resumes the loaded track, from its start when its playhead sits at the
                //           end of the file.
                // Why:      The current track is already loaded, and this is the play the media key sends.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.playLoadedTrack();
                // ```
                playLoadedTrack()
            } else {
                // What:     `playCurrent()` loads and plays the current track.
                // Why:      The current track is not loaded, so load and play.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.playCurrent();
                // ```
                playCurrent(LoadOrigin.TAP)
            }
        } else {
            // What:     `engine.pause()` pauses playback.
            // Why:      The named intent is "pause".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.engine.pause();
            // ```
            engine.pause()
        }
        // What:     `refresh()` rebuilds the snapshot after the intent change.
        // Why:      Repaint to reflect the new play/pause state.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refresh();
        // ```
        refresh()
    }

    // What:     `fun next() { ... }` declares a public method, block body, `Unit`.
    // Why:      Skip to the next track in scope and play it (user pressed Next).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // next(): void { this.queue.advance(false); this.playCurrent(); }
    // ```
    /**
     * Defines next behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    fun next() {
        noteRequest(startsPlayback = true)
        // What:     `queue.advance(false)?.toInt()` advances the queue with the `natural`
        //           argument by NAME as `false` (a manual Next does NOT honour repeat-track).
        // Why:      Move forward one track on an explicit Next.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.queue.advance(false);
        // ```
        queue.advance(false)
        // What:     `playCurrent()` loads and plays the next track.
        // Why:      Start whatever `advance` selected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playCurrent();
        // ```
        playCurrent(LoadOrigin.FORWARD)
    }

    // What:     `fun prev() { ... }` declares a public method, block body, `Unit`.
    // Why:      Skip to the previous track in scope and play it (user pressed Prev).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // prev(): void { this.queue.prev()?.toInt(); this.playCurrent(); }
    // ```
    /**
     * Defines prev behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    fun prev() {
        noteRequest(startsPlayback = true)
        // What:     `queue.prev()?.toInt()` moves the cursor to the previous track in scope.
        // Why:      Step backward on an explicit Prev.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.queue.prev()?.toInt();
        // ```
        queue.prev()
        // What:     `playCurrent()` loads and plays the previous track.
        // Why:      Start the track `prev` selected.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.playCurrent();
        // ```
        playCurrent(LoadOrigin.BACKWARD)
    }

    // What:     `fun setVolume(volume: Float)` passes the app-volume gain to the engine.
    // Why:      Settings hears the slider while it moves, and the controller is the one layer holding the engine
    //           there; the persisted percentage is saved by the host when the drag ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // function setVolume(volume: number): void { this.engine.setVolume(volume); }
    // ```
    /** Passes the app-volume linear [volume] gain to the engine at once. */
    fun setVolume(volume: Float) {
        // What:     hand the gain to the engine without waiting for a track change.
        // Why:      the native callback ramps it quickly so the slider is heard while it moves (D194).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // engine.setVolume(volume);
        // ```
        engine.setVolume(volume)
    }

    // What:     `fun setPlaybackMode(mode: PlaybackMode) { ... }` declares a public method taking
    //           a `PlaybackMode` enum, block body, `Unit`.
    // Why:      Change shuffle/scope, keeping the current track current.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // setPlaybackMode(mode: PlaybackMode): void { this.queue.setPlaybackMode(mode); this.refresh(); }
    // ```
    /**
     * Defines set shuffle behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun setPlaybackMode(mode: PlaybackMode) {
        // Scope the choice to the page whose displayed name labels the segment.
        showPage(uiState.selectedPage)
        queue.setPlaybackMode(mode)
        refresh()
    }

    // What:     `fun selectPage(page: Int) { ... }` declares a public method taking an `Int`
    //           page index, block body, `Unit`.
    // Why:      Show a different page tab without moving playback.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // selectPage(page: number): void { ... }
    // ```
    /**
     * Defines select page behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun selectPage(page: Int) {
        // What:     `if (page in pages.indices) { ... }` uses Kotlin's `in` operator for
        //           RANGE MEMBERSHIP: `pages.indices` is the `0 until pages.size` range, and
        //           `page in <range>` tests whether `page` is a valid index.
        // Why:      Only switch to a real page; ignore out-of-range requests.
        // Gotcha:   `page in pages.indices` is RANGE membership, NOT JS's `key in object`
        //           property check.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (page >= 0 && page < this.pages.length) {
        //   this.uiState = { ...this.uiState, selectedPage: page, pageItems: this.pages[page].entries };
        // }
        // ```
        if (page in pages.indices) {
            selectedPageIdentity = showPage(page)
            // What:     `uiState = uiState.copy(selectedPage = page, pageItems = pages[page].entries)`
            //           reassigns `uiState` to a near-duplicate built by `copy(...)`. `.copy`
            //           is the data-class method that returns a NEW value with the named
            //           fields replaced (here `selectedPage` and `pageItems`) and all others
            //           kept. Assigning goes through the Compose delegate (recompose).
            // Why:      Change only the visible page and its rows, leaving playback alone.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.uiState = { ...this.uiState, selectedPage: page, pageItems: this.pages[page].entries };
            // ```
            uiState = uiState.copy(selectedPage = page, pageItems = pages[page].entries)
        }
    }

    // What:     `fun seek(positionSec: Double) { ... }` declares a public method taking a
    //           `Double` seconds value, block body, `Unit`.
    // Why:      Seek within the current track.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // seek(positionSec: number): void { this.engine.seekTo(positionSec); }
    // ```
    /**
     * Defines seek behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    fun seek(positionSec: Double) {
        noteRequest()
        // What:     `engine.seekTo(positionSec)` moves the playhead within the current track.
        // Why:      Scrub to the requested position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.seekTo(positionSec);
        // ```
        // A track that waits for its volume has no file to seek in, and its place must stay.
        if (heldForVolume == null) {
            engine.seekTo(positionSec)
        }
        // What:     `onStateChanged?.invoke()` tells the `MediaSession` projection that the playhead moved.
        // Why:      The scrubber, the seek buttons and restart call this method directly, so nothing else announced a
        //           seek: while paused, the session kept the position from before the seek (26 s behind the app in an
        //           emulator run) because no pull happened to correct it. This is the media session call only; the
        //           full `refresh` would also rebuild the UI state and save the session on every scrub.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.onStateChanged?.();
        // ```
        onStateChanged?.invoke()
    }

    // What:     `fun positionSec(): Double` declares a public method
    //           returning a `Double`, as an EXPRESSION body that returns the engine's
    //           current position.
    // Why:      Live playback position for the seek bar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // positionSec(): number { return this.engine.positionSec(); }
    // ```
    /**
     * Defines position sec behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun positionSec(): Double = heldForVolume?.positionSec ?: engine.positionSec()

    /**
     * What:     `fun chosenPositionSec(uri: String): Double?` answers the second where [uri] stands when it is the
     *           loaded track, and zero when it is only the chosen or opening track; any other track answers null.
     * Why:      A trash records that second only for a song that was playing or chosen, so Undo brings that song back.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * chosenPositionSec(uri: string): number | null {
     *   if (uri === this.loadedUri) return this.positionSec();
     *   if (uri === this.openingUri || uri === this.currentUri()) return 0;
     *   return null;
     * }
     * ```
     */
    fun chosenPositionSec(uri: String): Double? {
        if (uri == loadedUri) {
            return positionSec()
        }
        if (uri == openingUri || uri == currentUri()) {
            return 0.0
        }
        return null
    }

    // What:     `fun durationSec(): Double = engine.durationSec()` declares a public method
    //           returning a `Double`, expression body, returning the engine's track
    //           duration (0.0 when unknown).
    // Why:      Live track duration for the seek bar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // durationSec(): number { return this.engine.durationSec(); }
    // ```
    /**
     * Defines duration sec behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun durationSec(): Double = engine.durationSec()

    // What:     `fun libraryTracks(): List<Track>` returns every library track in load order.
    // Gotcha:   the answer holds no `Track`: [TracksAskedFor] makes one at each ask, over the lists held now.
    // Why:      Search and the template preview read the library as tracks, and each track's position in the list
    //           is its load-order index, which playback uses.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // libraryTracks(): Track[] { return libraryTracksFrom(this.uris, this.pages); }
    // ```
    /** Returns every library track in load order, each made from the stored URI and shown path when asked for. */
    fun libraryTracks(): List<Track> = TracksAskedFor(uris = uris, paths = displayPaths)

    // What:     `fun uriAt(index: Int): String?` returns the URI of the track at one load-order index, or null
    //           when the index is outside the library.
    // Why:      The measures are keyed by URI, while the rows and the page name their tracks by index.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // uriAt(index: number): string | null { return this.uris[index] ?? null; }
    // ```
    /** Returns the URI of the track at a load-order index, or null when the index is outside the library. */
    fun uriAt(index: Int): String? = uris.getOrNull(index)

    /**
     * Returns the URI of the loaded track, or null. A worker thread may read it to ask a library build to locate that
     * track; a stale answer only costs the main thread one lookup, because the install checks the URI again.
     */
    fun loadedUriSnapshot(): String? = loadedUri

    /** Returns the URI of every track in load order, which the library holds until it is replaced. */
    fun urisSnapshot(): List<String> = uris

    /** The library as the one packed list it is, for a walk to compare a folder with; null when it is not packed. */
    fun listedRows(): List<Track>? = (uris as? PackedUris)?.packed?.let { packed -> LibraryRows(packed) }

    /** Returns the raw display path of every track in load order, which the queue holds until it is replaced. */
    fun pathsSnapshot(): List<String> = rawPaths

    /** Returns the tab-order page that holds a load-order index, or null when none does. */
    private fun pageOfLibraryIndex(index: Int): Int? = pageLookup.getOrNull(index)?.takeIf { page -> page >= 0 }

    /** Returns the load-order index of the track with [uri], or -1 when the library does not hold it; one scan. */
    fun indexOfUri(uri: String): Int = uris.indexOf(uri)

    /** Returns the track at a load-order index with its display path as the pages show it, or null past the end. */
    fun trackAt(index: Int): Track? {
        /** URI of the track at the index. */
        val uri: String = uris.getOrNull(index) ?: return null
        /** Display path of the track at the index. */
        val path: String = displayPaths.getOrNull(index) ?: return null
        return Track(uri = uri, displayPath = path)
    }

    // What:     `fun mergeMeasures(updates: Map<String, TrackMeasure>)` publishes newly read measures.
    // Why:      The refresh reads tracks in batches, and each batch replaces only its own keys.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // mergeMeasures(updates): void { this.uiState = { ...this.uiState, measures: { ...old, ...updates } }; }
    // ```
    /** Publishes measures read for some tracks, keeping the measures of every other track unchanged. */
    fun mergeMeasures(updates: Map<String, TrackMeasure>) {
        if (updates.isEmpty()) {
            return
        }
        // A track whose measurement now has a peak decodes again, so its row mark goes as on desktop (D113, D122).
        /** URIs of tracks whose update carries a peak. */
        val decoded: MutableSet<String> = LinkedHashSet()
        for ((uri, measure) in updates) {
            if (measure.peakDbtp != null) {
                decoded += uri
            }
        }
        forgetUnplayable(decoded)
        AnalysisFailures.forgetFailedUris(decoded)
        uiState = uiState.copy(measures = boundedMeasures(uiState.measures, updates, keep = loadedUri))
    }

    // What:     `private fun detachedItem(): SnapshotItem?` builds the one timeline row a resumed track gets while
    //           the library does not list it, or answers null when the library's own queue decides the playlist.
    // Why:      The track a media Play key resumed has to be the one the notification shows and media3 plays, and the
    //           library has no row for it until the scan reaches it.
    // Gotcha:   `?: return null` pairs the Elvis operator with an early return: a null loaded track, or a null saved
    //           name, ends the function at once, which is the ordinary "the library decides" case.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private detachedItem(): SnapshotItem | null {
    //   const uri = this.loadedUri;
    //   if (uri === null) return null;
    //   if (this.queue.currentIndex()?.toInt() !== null) return null;
    //   const displayPath = this.detachedDisplayPath;
    //   if (displayPath === null) return null;
    //   return { uri, title: trackTitleFor(displayPath), loadIndex: -1, entryId: -1n, artist: ... };
    // }
    // ```
    /** Row the media session shows for the loaded track while the library does not list it, or null. */
    private fun detachedItem(): SnapshotItem? {
        // What:     `val uri: String = loadedUri ?: return null` reads the loaded track's URI, leaving the function
        //           when nothing is loaded; `String` is non-null text and `?:` is the Elvis operator.
        // Why:      Without a loaded track there is no row to report, and the library's queue is the only source left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const uri: string = this.loadedUri; if (uri === null) return null;
        // ```
        /** URI of the track the engine holds. */
        val uri: String = loadedUri ?: return null
        if (shownIndex() != null) {
            return null
        }
        // What:     `val displayPath: String = detachedDisplayPath ?: return null` reads the name a resume saved,
        //           leaving the function when the loaded track came from the library rather than from a resume.
        // Why:      Only a resumed track outside the library needs a row of its own; every other load has a library
        //           row.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const displayPath: string = this.detachedDisplayPath; if (displayPath === null) return null;
        // ```
        /** Display path the saved session recorded for the resumed track. */
        val displayPath: String = detachedDisplayPath ?: return null
        // What:     `return SnapshotItem(uri = uri, title = trackTitleFor(displayPath), loadIndex =
        //           RESUMED_LOAD_INDEX, entryId = RESUMED_ENTRY_ID, artist = trackArtists[uri])` builds the row with
        //           named arguments: the URI the engine opened, the title the app shows for that file name, the two
        //           markers that name no library row, and the artist tag when the service has read it.
        // Why:      One row for one track: media3 shows this, and its `STATE_READY` report turns the platform session's
        //           `STATE_NONE` into `STATE_PLAYING` once the play follows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return { uri, title: trackTitleFor(displayPath), loadIndex: -1, entryId: -1n, artist: this.trackArtists[uri]
        //           };
        // ```
        return SnapshotItem(
            uri = uri,
            title = trackTitleFor(displayPath),
            loadIndex = RESUMED_LOAD_INDEX,
            entryId = RESUMED_ENTRY_ID,
            artist = trackArtists[uri],
        )
    }

    // What:     `fun snapshot(): PlaybackSnapshot { ... }` declares a public method, block
    //           body, returning a `PlaybackSnapshot`.
    // Why:      Point-in-time view of the current scope and transport for the `MediaSession`
    //           projection (`BrainPlayer`). The scope's tracks are reported in playback
    //           order so the session's framework-computed Next/Previous matches this queue;
    //           position and duration are sampled here and extrapolated by the session
    //           between pulls.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // snapshot(): PlaybackSnapshot { ... }
    // ```
    /**
     * Defines snapshot behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    fun snapshot(): PlaybackSnapshot {
        // What:     `val order: List<Int> = playbackOrderList()` declares a read-only
        //           `List<Int>` local `order`: the current scope's load-order indices in
        //           playback order.
        // Why:      The timeline reports tracks in this order.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const order: readonly number[] = this.playbackOrderList();
        // ```
        /**
         * Defines order value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val order: List<Int> = playbackOrderList()
        // What:     `val display: List<String> = displayPaths` declares a read-only
        //           `List<String>` local `display`: the per-track display strings in load
        //           order.
        // Why:      We title each timeline row with the track's display path.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const display: readonly string[] = this.displayPaths;
        // ```
        /**
         * Defines display value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val display: List<String> = displayPaths
        // What:     `val detached: SnapshotItem? = detachedItem()` asks for the one row a resumed track outside the
        //           library gets, or null when the library's queue decides what the session shows.
        // Why:      A Play request answered before any scan leaves the queue with no current track, and media3 reports
        //           `STATE_IDLE` (the platform's `STATE_NONE`) for a player whose playlist is empty, so the one
        //           resumed track has to be reported as the playlist until the scan lists it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const detached: SnapshotItem | null = this.detachedItem();
        // ```
        /** Row of the resumed track while the library does not list it, or null when the library's queue decides. */
        val detached: SnapshotItem? = detachedItem()

        /** Shown track while another opens behind it, or null when the queue's own cursor names the shown one. */
        val held: Int? = if (openingUri == null) null else shownIndex()

        /** Position of that track in the playback order, -1 when the order of the viewed page lacks it. */
        val heldPosition: Int = held?.let { index -> order.indexOf(index) } ?: -1
        /** Whether the shown song stands alone: the resumed one, or one the viewed page's order lacks. */
        val alone: Boolean = detached != null || (held != null && heldPosition < 0)
        // What:     `val part: IntRange = if (alone) 0..0 else ...` uses `if` as a value (TS's `cond ? a : b`).
        //           `0..0` is the range holding only 0, and `?: 0` is "0 when the left side is null".
        // Why:      Decision D169: the session holds rows for a part of the queue around the shown song. A song that
        //           stands alone has no queue around it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const part = alone ? { first: 0, last: 0 }
        //   : this.queuePart.place(
        //       held !== null ? heldPosition : this.queue.cursorPosition()?.toInt() ?? 0,
        //       order.length,
        //     );
        // ```
        /** Positions of the playback order that get rows. */
        val part: IntRange = if (alone) {
            0..0
        } else {
            /** Position of the shown song: the one still shown while another opens, else the queue's cursor. */
            val shown: Int = if (held != null) heldPosition else queue.cursorPosition()?.toInt() ?: 0
            queuePart.place(current = shown, size = order.size)
        }
        // What:     `snapshotItems.itemsFor(...)` returns the timeline rows from a cache that rebuilds only what
        //           changed.
        // Why:      Building a row per queue position on every media session refresh made a track change cost time
        //           proportional to the queue size; the order, display and URI lists are replaced when they change,
        //           so identical instances and an unmoved part mean identical rows, and an artist tag patches only
        //           its own rows. The `if (detached != null) listOf(detached) else ...` expression is Kotlin's
        //           `if` used as a value, because one row is cheaper than asking the cache to rebuild nothing.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const items = detached !== null
        //   ? [detached]
        //   : this.snapshotItems.itemsFor({ order, display, uris: this.uris, artists: this.trackArtists, part });
        // ```
        /** The visit showing as the snapshot is built, or null for the person's own library. */
        val showingVisit: OutsideVisit? = visit
        /** Folder line beside the artist: the virtual folder's name while one shows, else null. */
        val folderLine: String? = if (showingVisit != null && showingVisit.folder == null) OPENED_SONGS_NAME else null
        /** Timeline rows: the one shown song, or the part of the library's playback order. */
        val items: List<SnapshotItem> = if (detached != null) {
            listOf(detached)
        } else if (held != null && heldPosition < 0) {
            snapshotItems.itemsFor(
                order = listOf(held),
                display = display,
                uris = uris,
                artists = trackArtists,
                folderLine = folderLine,
            )
        } else {
            snapshotItems.itemsFor(
                order = order,
                display = display,
                uris = uris,
                artists = trackArtists,
                part = part,
                folderLine = folderLine,
            )
        }
        // What:     `return PlaybackSnapshot( ... )` constructs and returns the snapshot with
        //           NAMED arguments. Two of them convert seconds to milliseconds:
        //           `(durationSec() * MILLIS_PER_SEC).toLong()` multiplies a `Double` by the
        //           `Double` constant `1000.0` (real division/multiplication), then
        //           `.toLong()` truncates to a 64-bit `Long` (milliseconds). Same for
        //           `positionMs`.
        // Why:      Hand the session a complete, immutable picture of scope + transport, with
        //           position/duration in the milliseconds the framework expects.
        // Gotcha:   `.toLong()` TRUNCATES toward zero (drops the fraction), it does not
        //           round; `Double * Double` is float math, then the cast narrows to `Long`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return {
        //   items,
        //   currentIndex: this.queue.cursorPosition()?.toInt(),
        //   playWhenReady: this.engine.playWhenReady(),
        //   durationMs: Math.trunc(this.durationSec() * MILLIS_PER_SEC),
        //   positionMs: Math.trunc(this.positionSec() * MILLIS_PER_SEC),
        // };
        // ```
        return PlaybackSnapshot(
            // What:     `items = items` passes the built timeline rows by name.
            // Why:      The snapshot's track list.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // items,
            // ```
            items = items,
            // What:     `currentIndex = if (detached != null) 0 else queue.cursorPosition()?.toInt()` passes the
            //           current timeline position by name: the one resumed row is at position 0, and every other
            //           case is the queue's own cursor.
            // Why:      Which timeline row is current; media3 reads the item to show from this index.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // currentIndex: detached !== null ? 0 : this.queue.cursorPosition()?.toInt(),
            // ```
            currentIndex = when {
                alone -> 0
                held != null -> heldPosition - part.first
                else -> queue.cursorPosition()?.toInt()?.minus(part.first)
            },
            // What:     `playWhenReady = engine.playWhenReady()` passes the engine's play
            //           intent (a `Boolean`) by name.
            // Why:      The notification's play/pause state follows this.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // playWhenReady: this.engine.playWhenReady(),
            // ```
            playWhenReady = engine.playWhenReady(),
            // What:     `durationMs = (durationSec() * MILLIS_PER_SEC).toLong()` converts the
            //           duration seconds to a `Long` milliseconds (multiply by 1000.0, then
            //           `.toLong()` truncates).
            // Why:      media3 reports durations in milliseconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // durationMs: Math.trunc(this.durationSec() * MILLIS_PER_SEC),
            // ```
            durationMs = (durationSec() * MILLIS_PER_SEC).toLong(),
            // What:     `positionMs = (positionSec() * MILLIS_PER_SEC).toLong()` converts the
            //           position seconds to a `Long` milliseconds (same multiply + truncate).
            // Why:      media3 reports positions in milliseconds.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // positionMs: Math.trunc(this.positionSec() * MILLIS_PER_SEC),
            // ```
            positionMs = (positionSec() * MILLIS_PER_SEC).toLong(),
            // What:     `partStart = part.first` passes the queue position of the first row by name; `first` is the
            //           lower end of the range.
            // Why:      A place a controller names is a place in the rows, and this turns it into one in the queue.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // partStart: part.first,
            // ```
            partStart = part.first,
        )
    }

    // What:     `fun currentScopeIndex(): Int? = queue.cursorPosition()?.toInt()` declares a public
    //           method returning a NULLABLE `Int?`, expression body, returning the queue's
    //           cursor position directly.
    // Why:      Current scope position (timeline window index), cheaply, without building a
    //           full `snapshot`; the `MediaSession` projection uses it to tell an in-place
    //           seek from a jump to another track. Null when the queue is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // currentScopeIndex(): number | null { return this.queue.cursorPosition()?.toInt(); }
    // ```
    /**
     * Defines current scope index behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    fun currentScopeIndex(): Int? = queue.cursorPosition()?.toInt()

    // What:     `fun release() { ... }` declares a public method, block body, `Unit`.
    // Why:      Release the underlying engine.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // release(): void { this.engine.release(); }
    // ```
    /**
     * Defines release behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    fun release() {
        // What:     `engine.release()` releases the engine's resources.
        // Why:      Free audio focus, buffers, and file handles.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.release();
        // ```
        engine.release()
        HeldTrackFacts.release(this)
    }

    // What:     `internal fun handleNaturalEnd()` asks the queue for the track after a natural end
    //           (`advance(natural = true)`, which honours Repeat) and plays it. `advance` returns
    //           `null` when nothing follows: In order has played the last track of its folder
    //           (D2), or the queue is empty.
    // Why:      Move to the next track (or replay under Repeat) on a natural end, and stop at
    //           the end of the folder instead of wrapping.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // handleNaturalEnd(): void {
    //   if (this.queue.advance(true) === null) this.stopAtScopeEnd();
    //   else this.playCurrent();
    // }
    // ```
    /** Reacts to a track that ended on its own: plays the next one, or stops at the end of an In order folder. */
    internal fun handleNaturalEnd() {
        if (queue.advance(true)?.toInt() == null) {
            stopAtScopeEnd()
        } else {
            playCurrent(LoadOrigin.NATURAL_END)
        }
    }

    // What:     `private fun stopAtScopeEnd()` pauses, puts the queue cursor on the first track of
    //           the scope and loads that track paused.
    // Why:      D2: In order plays to the end of the folder and stops. Loading the first track
    //           means the next Play starts the folder over, as a disc player does; an engine
    //           left at the end of the last file would end again at once.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private stopAtScopeEnd(): void {
    //   this.engine.pause();
    //   const first = this.queue.rewindScope()?.toInt();
    //   if (first === null) { this.readyLoadedTrackAtItsStart(); this.refresh(); return; }
    //   this.loadedUri = this.uris[first];
    //   this.engine.load(this.uris[first], false);
    //   this.onTrackLoaded?.(this.uris[first]);
    //   this.refresh(true);
    // }
    // ```
    /** Stops playback at the end of an In order folder and readies its first track. */
    private fun stopAtScopeEnd() {
        engine.pause()
        /** Load-order index of the scope's first track, or null when nothing is queued. */
        val first: Int? = queue.rewindScope()?.toInt()
        if (first == null) {
            // What:     The `if (first == null)` arm runs when no queue track can be readied, which is the resumed
            //           session whose library scan has not listed the saved track yet: `readyLoadedTrackAtItsStart()`
            //           puts the engine's playhead back at the start of the track it still holds.
            // Why:      Without it the app stays parked at the last frame of the resumed track, where the engine's
            //           ended state makes every later Play silent (the Pixel 6 run of 2026-12-03).
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (first === null) { this.readyLoadedTrackAtItsStart(); this.refresh(); return; }
            // ```
            readyLoadedTrackAtItsStart()
            refresh()
            return
        }
        // The readied first track is the loaded track, so its artist tag is read like that of any other load.
        loadTrack(index = first, play = false, origin = LoadOrigin.FORWARD)
        refresh(followCurrent = true)
    }

    // What:     `private fun readyLoadedTrackAtItsStart()` seeks the track the engine still holds back to its first
    //           frame, unless no track is loaded.
    // Why:      The engine reports its natural end once and keeps it until a load or a seek, so a track left at its
    //           last frame can never be played again: setting every later Play at the start is what makes the deck's
    //           Play and the media key audible after the resumed track has run out.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readyLoadedTrackAtItsStart(): void {
    //   if (this.loadedUri === null) return;
    //   this.engine.seekTo(0);
    // }
    // ```
    /** Seeks the loaded track back to its start so the next Play starts it instead of ending at once. */
    private fun readyLoadedTrackAtItsStart() {
        // What:     `if (loadedUri == null) { return }` leaves the engine alone when it holds no track, which is the
        //           ordinary empty-queue case.
        // Why:      A seek would name a position in a track that is not there; nothing is readied then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.loadedUri === null) return;
        // ```
        if (loadedUri == null) {
            return
        }
        // What:     `engine.seekTo(0.0)` moves the playhead of the loaded track back to its first frame.
        // Why:      That also clears the engine's ended state, so the following Play produces sound.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.engine.seekTo(0);
        // ```
        engine.seekTo(0.0)
    }

    // What:     `private fun loadTrack(index: Int, play: Boolean, origin: LoadOrigin, continuesWalk: Boolean = false)`
    //           records the track being loaded and hands it to the engine.
    // Why:      Every load goes through here so the origin of the load in flight is always known when its failure
    //           arrives, however late. A load the walk makes after a failure continues that walk; every other load
    //           begins a new one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private loadTrack(index, play, origin, continuesWalk = false, savedGain = null): void {
    //   if (!continuesWalk) this.walk.reset();
    //   this.loadedUri = this.uris[index]; this.latestOrigin = origin; this.latestPlays = play;
    //   this.engine.load(this.uris[index], play, savedGain); this.onTrackLoaded?.(this.uris[index]);
    // }
    // ```
    /** Loads the track at [index], remembering how the load started; a walk's own next load keeps its walk. */
    private fun loadTrack(
        index: Int,
        play: Boolean,
        origin: LoadOrigin,
        continuesWalk: Boolean = false,
        savedGain: Float? = null,
    ) {
        // What:     `loadTrackUri(uri = uris[index], ...)` delegates to the URI load below with the library's URI for
        //           `index` and the saved session's gain when the saved track is being restored.
        // Why:      Every caller that names a load-order index keeps working, and the one load that starts from a URI
        //           the library may not hold yet (a resume) shares the same bookkeeping.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadTrackUri(this.uris[index], play, origin, continuesWalk, savedGain);
        // ```
        loadTrackUri(
            uri = uris[index],
            play = play,
            origin = origin,
            continuesWalk = continuesWalk,
            savedGain = savedGain,
        )
    }

    // What:     `private fun loadTrackUri(uri, play, origin, continuesWalk = false, displayPath = null, savedGain =
    //           null)` records the track being loaded by its URI and hands it to the engine; `displayPath` is the name
    //           to show while the library does not list that URI, or null, and `savedGain` is the gain the saved
    //           session sealed with a restored track's address, or null for an ordinary load.
    // Why:      One place records the URI in flight, the origin, the play intent, the name, and the saved gain, so a
    //           failure that arrives later is answered the same way whether the track came from the library or from
    //           the saved session, and an ordinary load clears a name a previous resume left behind.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // loadTrackUri(uri, play, origin, continuesWalk = false, displayPath = null, savedGain = null): void {
    //   if (!continuesWalk) this.walk.reset();
    //   this.loadedUri = uri; this.detachedDisplayPath = displayPath;
    //   this.latestOrigin = origin; this.latestPlays = play;
    //   this.engine.load(uri, play, savedGain); this.onTrackLoaded?.(uri);
    // }
    // ```
    /** Loads [uri] paused or playing, remembering how the load started and the name to show until the scan lists it. */
    private fun loadTrackUri(
        uri: String,
        play: Boolean,
        origin: LoadOrigin,
        continuesWalk: Boolean = false,
        displayPath: String? = null,
        savedGain: Float? = null,
        keeps: Boolean = true,
        savedBeforeList: Session? = null,
    ) {
        if (!continuesWalk) {
            unplayableWalk.reset()
        }
        // What:     `earlySavedRestore = savedBeforeList` remembers this load as the saved song loaded before the list,
        //           and forgets any earlier such load when another load starts.
        // Why:      its failure waits for the list again; any other load clears that memory.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.earlySavedRestore = savedBeforeList;
        // ```
        earlySavedRestore = savedBeforeList
        latestLoadOrigin = origin
        latestLoadPlays = play
        /** The newest failure, when the person now asks for the track it named. */
        val asksAgainAfter: LoadFailureNotice? = loadFailure?.takeIf { origin == LoadOrigin.TAP && it.uri == uri }
        if (asksAgainAfter != null) {
            askedAgainSerial = asksAgainAfter.serial
        }
        if (keeps && loadedUri != null && engine.keepsCurrentWhileOpening()) {
            // A held track stays held until the new one has taken over; a failed open leaves it as it was.
            openingUri = uri
            engine.loadBehindCurrent(uri, play = play, savedSessionGain = savedGain)
            return
        }
        openingUri = null
        endedWhileOpening = false
        heldForVolume = null
        reloading = null
        loadedUri = uri
        // What:     `detachedDisplayPath = displayPath` stores the name to show, or null for a track the library lists.
        // Why:      The media session names the loaded track from this field while the queue has no current track, so
        //           every load either sets the name it was given or clears the one a resume left.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.detachedDisplayPath = displayPath;
        // ```
        detachedDisplayPath = displayPath
        latestLoadOrigin = origin
        latestLoadPlays = play
        engine.load(uri, play = play, savedSessionGain = savedGain)
        onTrackLoaded?.invoke(uri)
    }

    // What:     `fun walkPastFailedRead()` takes nothing and returns nothing;
    //           `?: return` leaves when nothing is loaded.
    // Why:      A failed read of a volume that stays is a file that cannot be played, met without a tap. A volume that
    //           is leaving or gone is not: its track stays paused at its place for the volume's return.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private walkPastFailedRead(): void { if (!uri || opening || held || isAway(uri)) return; this.walkPast(uri); }
    // ```
    /** Goes on past a track whose file stopped being readable, the one place that is told apart from a pulled card. */
    private fun walkPastFailedRead() {
        /** The track the engine holds. */
        val uri: String = loadedUri ?: return
        if (openingUri != null || heldForVolume != null || LeavingVolumes.isAway(uri)) {
            return
        }
        // The sound stopped by itself while it was wanted, so the walk goes forward and plays.
        latestLoadOrigin = LoadOrigin.NATURAL_END
        latestLoadPlays = true
        walkPastUnplayable(uri = uri, reason = LoadFailure.UNREADABLE, whilePlaying = true)
    }

    // What:     `private fun walkPastUnplayable(uri: String, reason: LoadFailure)` answers the failed load of a track
    //           the player moved to by itself.
    // Why:      D122 and D128: a playback-driven move keeps walking past unreadable files and reports them, and D123
    //           keeps that report out of the app. The report grows with every file passed and the host replaces its
    //           notification. The walk steps the way the move went, stops when every track has had one try (so a
    //           queue of bad files cannot spin) and stops at once on a timeout, because a library that does not
    //           answer would stall the next file too and each try waits for the limit.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private walkPastUnplayable(uri: string, reason: LoadFailure): void {
    //   this.loadedUri = null;
    //   const more = this.walk.record(uri, this.rawPaths.size);
    //   this.onUnplayableFiles?.({ fileNames: names, timedOut: reason === "TIMED_OUT" });
    //   if (!more || reason === "TIMED_OUT") { this.engine.pause(); this.refresh(); return; }
    //   const next = this.stepAfterFailure(); /* load it, or ready the first track of the folder */
    // }
    // ```
    /** Passes the unreadable track [uri] by loading the next one the move would have reached, and reports it. */
    private fun walkPastUnplayable(uri: String, reason: LoadFailure, whilePlaying: Boolean = false) {
        // The file could not be opened, so its row says so even when the notification cannot be posted (D122, D123).
        // A timeout says the music library did not answer, not that this file is broken.
        if (reason != LoadFailure.TIMED_OUT) {
            markUnplayable(uri)
        }
        /** Whether the failed track was opening behind the shown one, which therefore goes on. */
        val behind: Boolean = uri == openingUri
        if (!behind) {
            forgetLoadedTrack()
        }
        /** Whether the walk may still try another track. */
        val mayTryAnother: Boolean =
            unplayableWalk.record(uri = uri, limit = rawPaths.size, whilePlaying = whilePlaying)
        /** Whether this failure says the music library was slow rather than the file broken. */
        val timedOut: Boolean = reason == LoadFailure.TIMED_OUT
        /** Bare names of every file this walk has passed so far, in the order met. */
        val fileNames: List<String> = unplayableWalk.failedUris().map { failed -> bareNameOf(failed) }
        onUnplayableFiles?.invoke(
            UnplayableReport(fileNames = fileNames, timedOut = timedOut, readFailed = unplayableWalk.metFailedRead),
        )
        if (!mayTryAnother || timedOut) {
            if (behind) {
                openingUri = null
                returnToLoadedTrack()
                refresh()
                return
            }
            engine.pause()
            refresh()
            return
        }
        /** How the move that began this walk was going, which decides the direction of the next try. */
        val origin: LoadOrigin = latestLoadOrigin
        /** Whether the move started playback, which the next try keeps. */
        val play: Boolean = latestLoadPlays
        /** Load-order index of the next track to try, or null at the end of an In order folder. */
        val next: Int? = when {
            origin == LoadOrigin.BACKWARD -> queue.prev()?.toInt()
            origin == LoadOrigin.NATURAL_END && queue.playbackMode() != PlaybackMode.REPEAT ->
                queue.advance(true)?.toInt()
            else -> queue.advance(false)?.toInt()
        }
        if (next == null) {
            engine.pause()
            /** First track of the folder, readied paused as when a folder plays to its end. */
            val first: Int? = queue.rewindScope()?.toInt()
            if (first == null) {
                if (behind) {
                    openingUri = null
                    returnToLoadedTrack()
                }
                refresh()
                return
            }
            engine.loadInPlaceOfUnplayable {
                loadTrack(index = first, play = false, origin = LoadOrigin.FORWARD, continuesWalk = true)
            }
        } else {
            engine.loadInPlaceOfUnplayable {
                loadTrack(index = next, play = play, origin = origin, continuesWalk = true)
            }
        }
        refresh(followCurrent = true)
    }

    // What:     `private fun bareNameOf(uri: String): String` is the file name the report shows for a track.
    // Why:      The report names files, never folders; the library knows the track's display path, and a track the
    //           library no longer lists falls back to the last segment of its URI.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private bareNameOf(uri: string): string {
    //   return fileNameOf(this.trackAt(this.indexOfUri(uri))?.displayPath ?? uri);
    // }
    // ```
    /** Bare file name of the track at [uri], as the library names it. */
    private fun bareNameOf(uri: String): String =
        trackFileNameOf(trackAt(indexOfUri(uri))?.displayPath ?: uri)

    // What:     `private fun startOfScope(): Int?` selects the first track of the folder on screen in the queue
    //           and returns it, or returns null for an empty library.
    // Why:      Play with nothing selected (a fresh install, or after the playing track was trashed) used to do
    //           nothing while the button flipped to Pause; it now starts the folder on screen, as the desktop does.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private startOfScope(): number | null {
    //   const first = this.pageIndices(this.uiState.selectedPage)[0] ?? 0;
    //   return this.uris.length === 0 ? null : this.queue.playIndex(first.toUInt())?.toInt();
    // }
    // ```
    /** Selects the first track of the folder on screen, or of the library, and returns it; null when empty. */
    private fun startOfScope(): Int? {
        /** First track of the folder on screen, else of the whole library, else none. */
        val first: Int = pageIndices(uiState.selectedPage).firstOrNull() ?: uris.indices.firstOrNull() ?: return null
        return queue.playIndex(first.toUInt())?.toInt()
    }

    // What:     `private fun playCurrent() { ... }` declares a PRIVATE method (this-class
    //           only), block body, `Unit`.
    // Why:      Load the queue's current track and play it, or refresh idle state when the
    //           queue is empty.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private playCurrent(): void { ... }
    // ```
    /**
     * Defines play current behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    private fun playCurrent(origin: LoadOrigin) {
        // What:     `val index = queue.currentIndex()?.toInt()` declares a read-only local `index`
        //           (type INFERRED as `Int?`) from the queue's current load-order index.
        // Why:      Decide whether there is a track to play.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const index = this.queue.currentIndex()?.toInt();
        // ```
        /**
         * Defines index value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val selected: Int? = queue.currentIndex()?.toInt()
        /** Load-order index to load: the selected track, else the first track of the folder on screen. */
        val index = selected ?: startOfScope()
        // What:     `if (index == null) { refresh(); return }` handles the empty-queue case:
        //           when there is no current track, repaint idle state and bail.
        // Why:      Nothing to load when the queue is empty.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (index === null) { this.refresh(); return; }
        // ```
        if (index == null) {
            // What:     `refresh()` rebuilds the (idle) snapshot.
            // Why:      Show idle state when nothing is current.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.refresh();
            // ```
            refresh()
            // What:     `return` exits early (bare `return`, `Unit`).
            // Why:      No track to load.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return
        }
        // What:     `loadedUri = uris[index]` records the URI being loaded (the stable
        //           identity), not the index. Inside this block `index` is smart-cast to a
        //           non-null `Int` (the null case returned above), so `uris[index]` is safe.
        // Why:      Remember the loaded track by URI so `togglePlay`/`setPlayWhenReady` can
        //           resume it without reloading, and so the check survives a rescan that
        //           shifts indices (the same URI keeps matching).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadedUri = this.uris[index];
        // ```
        // What:     `loadTrack(...)` records the URI being loaded and loads it, starting it.
        // Why:      A Play with nothing selected starts at the first track by itself, so the person named no row and
        //           a failure walks on (D128); every other call passes the origin it was started with.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadTrack(index, true, selected === null ? "forward" : origin);
        // ```
        loadTrack(index = index, play = true, origin = if (selected == null) LoadOrigin.FORWARD else origin)
        // What:     `refresh(followCurrent = true)` rebuilds the snapshot, switching to the
        //           current track's page (named arg `followCurrent = true`).
        // Why:      Keep the highlighted row on screen after loading a track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.refresh(true);
        // ```
        refresh(followCurrent = true)
    }

    // What:     `private fun resolveViewedPage(): Int { ... }` declares a PRIVATE helper, block
    //           body, returning an `Int` page index. It is declared BEFORE `refresh` (which calls
    //           it) so the file reads top-down.
    // Why:      When `refresh` is not following a current track, it must decide which page tab to
    //           show. Plain index-clamping breaks during a streaming load, because newly
    //           discovered earlier-sorting folders shift every page's index, so the tab the user
    //           was looking at would jump. Resolving by LABEL keeps the same tab; only when that
    //           label no longer exists do we fall back to the clamp.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private resolveViewedPage(): number {
    //   const previousLabel = this.uiState.pageLabels[this.uiState.selectedPage] ?? null;
    //   const byLabel = previousLabel === null
    //     ? -1
    //     : this.pages.findIndex((p) => p.label === previousLabel);
    //   return byLabel >= 0 ? byLabel : clamp(this.uiState.selectedPage, 0, Math.max(0, this.pages.length - 1));
    // }
    // ```
    /**
     * Defines resolve viewed page behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    private fun resolveViewedPage(): Int {
        // What:     `val previousLabel: String? = uiState.pageLabels.getOrNull(uiState.selectedPage)`
        //           reads the label of the tab the user was on, or null. `getOrNull(i)` returns the
        //           element or null for an out-of-range index (no throw); the result type `String?`
        //           is "a String OR null".
        // Why:      The label is the stable identity of the viewed tab across a re-pagination; we
        //           need it to find where that tab moved to.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const previousLabel: string | null = this.uiState.pageLabels[this.uiState.selectedPage] ?? null;
        // ```
        /**
         * Defines previous label value for this music-player component; the TypeScript-oriented notes above
         * explain its source and use.
         */
        val previousIdentity: String? = selectedPageIdentity
        // What:     `val byLabel: Int = previousLabel?.let { label -> pages.indexOfFirst { it.label == label } } ?: -1`
        //           finds the new index of that label, or -1.
        //           - `previousLabel?.let { label -> ... }` runs the block only when the label is
        //             non-null, binding it as `label`.
        //           - `pages.indexOfFirst { it.label == label }` returns the index of the first page
        //             whose `label` matches (`it` is the implicit single-lambda parameter, here a
        //             `Page`), or -1 if none.
        //           - `?: -1` covers the "no previous label at all" case.
        // Why:      Locate where the viewed tab landed after the pages shifted.
        // Gotcha:   `indexOfFirst` already returns -1 when nothing matches, so both "no label" and
        //           "label vanished" collapse to the same -1 sentinel handled below.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const byLabel = previousLabel === null ? -1 : this.pages.findIndex((p) => p.label === previousLabel);
        // ```
        /**
         * Defines by label value for this music-player component; the TypeScript-oriented notes above explain
         * its source and use.
         */
        val byIdentity: Int = previousIdentity
            ?.let { identity -> pages.indexOfFirst { page -> pageIdentity(page) == identity } }
            ?: -1
        // What:     `if (byLabel >= 0) { return byLabel }` returns the resolved index early when the
        //           label was found.
        // Why:      The viewed tab still exists; keep showing it at its new position.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (byLabel >= 0) return byLabel;
        // ```
        if (byIdentity >= 0) {
            return byIdentity
        }
        // What:     `return uiState.selectedPage.coerceIn(0, maxOf(0, pages.size - 1))` is the
        //           fallback. `coerceIn(min, max)` CLAMPS the old numeric index into range;
        //           `maxOf(0, pages.size - 1)` is the last valid index but never below 0 (so an
        //           empty `pages` clamps to 0).
        // Why:      The viewed label is gone (or there was none), so fall back to the old
        //           index-keeping behaviour, never out of bounds.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return clamp(this.uiState.selectedPage, 0, Math.max(0, this.pages.length - 1));
        // ```
        return uiState.selectedPage.coerceIn(0, maxOf(0, pages.size - 1))
    }

    // What:     `private fun refresh(followCurrent: Boolean = false) { ... }` declares a
    //           PRIVATE method with one DEFAULT-VALUED parameter (`followCurrent` defaults
    //           to `false`), block body, `Unit`.
    // Why:      Rebuild `uiState` from the queue and pages. When `followCurrent` is true,
    //           switch the visible page to the current track's page so the highlighted row
    //           stays on screen; otherwise keep the user's selected page.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private refresh(followCurrent: boolean = false): void { ... }
    // ```
    /** Tells the engine which track follows the playing one, or that none does. */
    private fun prepareNextAhead() {
        /** Load-order index of the track that can start next, or null when none can. */
        val nextIndex: Int? = queue.peekWorthReadingAhead()?.toInt()
        /** Address of that track, or null when none can. */
        val nextUri: String? = nextIndex?.let { index -> uris.getOrNull(index) }
        engine.prepareNext(if (loadedUri == null) null else nextUri)
    }

    /**
     * Defines refresh behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    private fun refresh(followCurrent: Boolean = false) {
        // What:     `val current = queue.currentIndex()?.toInt()` declares a read-only local `current`
        //           (inferred `Int?`) from the queue's current index.
        // Why:      Used both to pick the page and to fill the snapshot's `currentIndex`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const current = this.queue.currentIndex()?.toInt();
        // ```
        /**
         * Defines current value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val current = queue.currentIndex()?.toInt()

        /** The track shown and heard, which lags [current] while that one is still opening. */
        val shown: Int? = shownIndex()
        // What:     `val selected = if (followCurrent && current != null) { ... } else { ... }`
        //           declares `selected` from an `if/else` EXPRESSION. The condition combines
        //           `followCurrent` with a null check `current != null` via `&&` (the null
        //           check also SMART-CASTS `current` to non-null `Int` inside the `then`
        //           branch).
        // Why:      Choose the page to show: follow the current track's page, or keep the
        //           user's selection clamped into range.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const selected = (followCurrent && current !== null)
        //   ? (pageOfIndex(this.pages, current) ?? this.uiState.selectedPage)
        //   : clamp(this.uiState.selectedPage, 0, Math.max(0, this.pages.length - 1));
        // ```
        /**
         * Defines selected value for this music-player component; the TypeScript-oriented notes above explain
         * its source and use.
         */
        val selected = if (followCurrent && current != null) {
            // What:     `pageOfIndex(pages, current) ?: uiState.selectedPage` is the `then`
            //           branch value. `pageOfIndex(...)` returns the page holding `current`
            //           (an `Int?`); the ELVIS `?:` falls back to the existing
            //           `uiState.selectedPage` when that is null.
            // Why:      Follow the current track's page, but keep the old selection if the
            //           track is on no page.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pageOfIndex(this.pages, current) ?? this.uiState.selectedPage
            // ```
            pageOfLibraryIndex(current) ?: uiState.selectedPage
        } else {
            // What:     `resolveViewedPage()` is the `else` branch value: the page index to keep
            //           when we are NOT following a current track. It preserves the page the user
            //           was viewing by its LABEL (re-resolving its index against the new pages),
            //           falling back to a clamp when the label is gone.
            // Why:      During a streaming load the pages shift as earlier-sorting folders are
            //           discovered late, so a numeric index would point at a different tab; keying
            //           on the label keeps the viewed tab stable while the list fills in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.resolveViewedPage()
            // ```
            resolveViewedPage()
        }
        selectedPageIdentity = showPage(selected)
        // What:     `uiState = PlayerUiState( ... )` reassigns `uiState` to a brand-new
        //           snapshot built with NAMED constructor arguments (the assignment goes
        //           through the Compose delegate, triggering recompose). Two arguments use
        //           helpers: `pages.map { it.label }` builds the tab labels (implicit-`it`
        //           lambda), and `pages.getOrNull(selected)?.entries ?: emptyList()` reads the
        //           selected page's entries safely (`getOrNull` returns null for an
        //           out-of-range index, `?.entries` reads its entries if present, and `?:`
        //           falls back to the empty list).
        // Why:      Produce the fresh immutable snapshot the UI renders.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.uiState = {
        //   pageLabels: this.pages.map((p) => p.label),
        //   selectedPage: selected,
        //   pageItems: this.pages[selected]?.entries ?? [],
        //   currentIndex: current,
        //   playing: this.isPlaying,
        //   playbackMode: this.queue.playbackMode(),
        //   queueSize: this.rawPaths.size,
        //   loading: this.isLoading,
        // };
        // ```
        /** Tab-order index of the page that holds the current track, or null when no track is current. */
        val playingPage: Int? = shown?.let { index -> pageOfLibraryIndex(index) }
        uiState = PlayerUiState(
            installedList = installedLists,
            // What:     `pageLabels = pages.map { it.label }` passes the page-tab labels by
            //           name; `pages.map { it.label }` maps each `Page` to its `label`
            //           (implicit `it`).
            // Why:      The tab captions.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pageLabels: this.pages.map((p) => p.label),
            // ```
            pageLabels = pages.map { it.label },
            // What:     `selectedPage = selected` passes the chosen page index by name.
            // Why:      Which tab is active.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // selectedPage: selected,
            // ```
            selectedPage = selected,
            // What:     `pageItems = pages.getOrNull(selected)?.entries ?: emptyList()` passes
            //           the visible page's rows. `getOrNull(selected)` returns the `Page` or
            //           null (no throw on a bad index); `?.entries` reads its entries if
            //           present; `?: emptyList()` falls back to the empty list.
            // Why:      The rows for the active page, safely defaulting to none.
            // Gotcha:   `getOrNull` is the no-throw indexed read (vs `pages[selected]` which
            //           would throw out of range); chained with `?.`/`?:` for a total result.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // pageItems: this.pages[selected]?.entries ?? [],
            // ```
            pageItems = pages.getOrNull(selected)?.entries ?: emptyList(),
            // What:     `currentIndex = current` passes the current track's load-order index
            //           (`Int?`) by name.
            // Why:      Drives the current-row highlight.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // currentIndex: current,
            // ```
            currentIndex = shown,
            // Behind a track that goes on, or with nothing heard at all.
            openingIndex = (openingUri ?: loadedUri?.takeIf { engine.opensFromSilence() })
                ?.let { uri -> uris.indexOf(uri) }
                ?.takeIf { index -> index >= 0 },
            // What:     `playingPageIndex` and `playingItems` pass the playing track's own folder by name.
            // Why:      The deck names the playing track even when its folder is not the one on screen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // playingItems: pages[pageOfIndex(pages, current)]?.entries ?? [],
            // ```
            playingPageIndex = playingPage,
            playingItems = playingPage?.let { page -> pages[page].entries } ?: emptyList(),
            // What:     `exampleTracks = PlayerHostModel.templatePreviewTracksFor(pages)` picks the Settings examples.
            // Why:      D138 makes the preview and the field list show the first library tracks that sit in a folder,
            //           so the examples are chosen from the whole library rather than from the page on screen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // exampleTracks: this.templatePreviewTracksFor(this.pages),
            // ```
            exampleTracks = PlayerHostModel.templatePreviewTracksFor(pages),
            // What:     `playing = isPlaying` passes the play/pause flag by name.
            // Why:      The play vs pause icon.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // playing: this.isPlaying,
            // ```
            playing = isPlaying,
            // Mirror the one queue mode into the single-select control.
            playbackMode = queue.playbackMode(),
            // What:     `measures = uiState.measures` carries the read track measures forward by name.
            // Why:      A rebuild of the snapshot must not drop the peaks and durations already read.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // measures: this.uiState.measures,
            // ```
            measures = uiState.measures,
            // What:     `queueSize = rawPaths.size` passes the total track count by name.
            // Why:      Lets the UI tell "empty" from "has tracks".
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // queueSize: this.rawPaths.size,
            // ```
            queueSize = rawPaths.size,
            // What:     `loading = isLoading` passes the loading flag by name.
            // Why:      Show the loading notice while a scan runs.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // loading: this.isLoading,
            // ```
            loading = isLoading,
            libraryUnavailable = libraryUnavailable,
            unplayable = unplayableUris,
        )
        prepareNextAhead()
        // What:     `onStateChanged?.invoke()` SAFE-CALLs `.invoke()` on the nullable
        //           function field `onStateChanged`: if a callback is attached, call it (a
        //           function value is invoked with `.invoke()` or `()`); if null, do nothing.
        // Why:      Notify a `MediaSession` projection that the state changed so it can
        //           re-pull.
        // Gotcha:   `?.invoke()` is the null-safe way to call a nullable function; bare
        //           `onStateChanged()` would not compile on a nullable function type.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.onStateChanged?.();
        // ```
        onStateChanged?.invoke()
        // What:     `onPersist?.invoke()` SAFE-CALLs the separate persist callback: if a
        //           persister is attached (the service), call it; if null, do nothing.
        // Why:      Save the session on any state change (selection, settings, play/pause), so
        //           a later kill does not lose it. Distinct from `onStateChanged` because that
        //           one is reserved for the MediaSession projection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.onPersist?.();
        // ```
        onPersist?.invoke()
    }

    /**
     * Defines companion object for this music-player component; the TypeScript-oriented notes above explain its
     * shared role.
     */
    // What:     `companion object { ... }` declares the static-like object on
    //           `PlayerController`; its member is read as `PlayerController.MILLIS_PER_SEC`
    //           (within the class, just `MILLIS_PER_SEC`).
    // Why:      Hold the milliseconds-per-second constant used by `snapshot`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // static member of PlayerController:
    // //   private static readonly MILLIS_PER_SEC = 1000;
    // ```
    companion object {
        // What:     `private const val MILLIS_PER_SEC: Double = 1000.0` declares a private
        //           compile-time `Double` constant (64-bit float; sibling `Float` is 32-bit).
        //           The literal `1000.0` is a `Double` (a bare `1000` would be an `Int`).
        // Why:      Milliseconds per second, for the snapshot's millisecond position/
        //           duration. It is a `Double` so `seconds * MILLIS_PER_SEC` stays
        //           floating-point before the `.toLong()` truncation.
        // Gotcha:   `1000.0` is a `Double` literal on purpose; `Double * Double` keeps the
        //           fraction, which the later `.toLong()` then truncates.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // private static readonly MILLIS_PER_SEC = 1000;
        // ```
        /**
         * Defines millis per sec value for this music-player component; the TypeScript-oriented notes above
         * explain its source and use.
         */
        private const val MILLIS_PER_SEC: Double = 1000.0

        /** How many artist tags the controller keeps; the notification only reads the playing track's. */
        private const val MAX_TRACK_ARTISTS: Int = 32

        // What:     `private const val RESUMED_LOAD_INDEX: Int = -1` is the load-order position a resumed track outside
        //           the library reports; `Int` is the 32-bit integer whose sibling `Long` is 64-bit.
        // Why:      Every library position is zero or greater, so a negative one names no row and the media session
        //           never confuses the resumed track with a library track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const RESUMED_LOAD_INDEX = -1;
        // ```
        /** Load-order position a resumed track reports while the library does not list it. */
        private const val RESUMED_LOAD_INDEX: Int = -1

        // What:     `private const val RESUMED_ENTRY_ID: Long = -1L` is the timeline id of that one row; `Long` is the
        //           64-bit integer whose sibling `Int` is 32-bit, and the `L` suffix makes the literal 64-bit.
        // Why:      media3 rejects a playlist with two equal ids, and `playbackEntryIds` gives every library row a load
        //           index or that index plus a repeat count, all zero or greater, so this id is always unique.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const RESUMED_ENTRY_ID = -1n;
        // ```
        /** Timeline id of the one row a resumed track outside the library gets. */
        private const val RESUMED_ENTRY_ID: Long = -1L
    }
}

/** Reports whether [tracks] are exactly the library the player holds, in order, by URI and by raw display path. */
private fun sameLibrary(tracks: List<Track>, uris: List<String>, rawPaths: List<String>): Boolean {
    if (tracks.size != uris.size || tracks.size != rawPaths.size) {
        return false
    }
    return tracks.indices.all { index ->
        tracks[index].uri == uris[index] && tracks[index].displayPath == rawPaths[index]
    }
}

// What:     `data class LoadFailureNotice(...)` names one track the engine could not open.
// Why:      The host turns it into a message; the serial makes a repeat of the same failure a new value.
//
// In TS you'd write (pseudocode):
// ```ts
// type LoadFailureNotice = { uri: string; reason: LoadFailure; serial: number };
// ```
/** One failed attempt to open a track for playback. */
data class LoadFailureNotice(
    /** Location of the track that could not be opened. */
    val uri: String,
    /** Why it could not be opened. */
    val reason: LoadFailure,
    /** Count of failures so far, so two failures of one track differ. */
    val serial: Int,
)

/** A track that stopped because its volume left, with what is needed to have everything as it was. */
private data class TrackHeldForVolume(
    /** Address of the track. */
    val uri: String,
    /** Mount folder of the volume it waits for. */
    val folder: String,
    /** Place of the last sound heard. */
    val positionSec: Double,
    /** Whether it was playing, which an eject that does not happen keeps. */
    val wasPlaying: Boolean,
    /** Its gain as far as known. */
    val gain: Float?,
    /** Whether the person pressed Play while it waited. */
    val asked: Boolean = false,
)

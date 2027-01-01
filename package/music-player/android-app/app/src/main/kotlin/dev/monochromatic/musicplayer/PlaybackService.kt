// ============================================================================
// File summary (folds in the old KDoc that sat on `class PlaybackService`)
// ============================================================================
//
// This file HOSTS the player so audio survives the activity being backgrounded
// or destroyed. It owns the one `PlayerController` brain and the app's
// `AudioEngine` (built via `createAudioEngine`), projects the brain to a
// `MediaSession` through `BrainPlayer`, and registers that session with the
// media notification manager itself (`addSession`) so the system notification,
// lockscreen, headset buttons, and foreground-on-play work without any app-side
// `MediaController`.
//
// The in-app activity reaches the SAME brain through a private `LocalBinder`
// (single process), so it reads the brain's page/scope UI state and drives
// actions directly while the session projects the very same brain to the
// system; one source of truth, two views. The audio-read permission can only be
// obtained by the activity, so the library loads either here on a headless
// restart (the grant persists) or on the activity's signal after a fresh grant,
// whichever comes first.
//
// A Play request that arrives before any of that (the system restarted this
// service, so the session holds no current track) is answered by media3's
// playback-resumption callback with the saved session's track and position
// (D86): `SavedSessionResume` reads the store and loads the track paused, and
// the Play that follows starts it from the saved second.
//
// Threading note for a TS reader: this service does real multithreading that
// has no clean JS analogue. It keeps a coroutine SCOPE on the main thread for
// the library-load work and cancels it on destroy; treat the `scope`/`launch`/
// `Job` machinery as "a cancelable async task tied to the UI thread."
// ============================================================================

// What:     `package dev.monochromatic.musicplayer` names the namespace this service
//           lives in, reachable elsewhere as
//           `dev.monochromatic.musicplayer.PlaybackService`.
// Why:      So the manifest and the activity can refer to the service class.
//
// In TS you'd write (pseudocode):
// ```ts
// // No `package` line in TS; the file path is the module identity.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Intent` pulls in `Intent`, Android's "what to do /
//           how I was started" message object. `onBind` receives one; `onStart`-style
//           binds compare its action.
// Why:      `onBind` inspects the binding `Intent`'s action.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Intent } from "android/content";
// ```
import android.content.Intent

// What:     `import android.net.Uri` pulls in `Uri`, Android's parsed URI type.
// Why:      `reloadFromRoot` takes a tree `Uri`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Uri } from "android/net";
// ```
import android.net.Uri

// What:     `import android.os.Binder` pulls in `Binder`, the base class for a local
//           IPC stub. Subclassing it gives the activity a direct in-process handle.
// Why:      The inner `LocalBinder` extends `Binder`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Binder } from "android/os";
// ```
import android.os.Binder

// What:     `import android.os.IBinder` pulls in `IBinder`, the INTERFACE type a bound
//           service returns from `onBind`.
// Why:      `onBind`'s declared return type is `IBinder?`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { IBinder } from "android/os";
// ```
import android.os.IBinder

// What:     `import android.os.Looper` pulls in `Looper`, the object owning a thread's
//           message loop. `Looper.getMainLooper()` is the main/UI thread's looper.
// Why:      `BrainPlayer` is built on the main looper so its callbacks run on the UI
//           thread.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Looper } from "android/os";
// ```
import android.database.ContentObserver
import dev.monochromatic.musicplayer.core.buildLibrary
import dev.monochromatic.musicplayer.core.joinedAround
import dev.monochromatic.musicplayer.core.BuiltLibrary
import dev.monochromatic.musicplayer.core.FolderIndexWalkOverlay
// What:     `import dev.monochromatic.musicplayer.core.FolderWalkResult` and `tracksAfterWalk` bring the walk result
//           type and the rule that keeps unlisted folders' tracks.
// Why:      every caller acts on whether the walk was whole instead of treating it as a bare list.
//
// In TS you'd write (pseudocode):
// ```ts
// import { FolderWalkResult, tracksAfterWalk } from "./core/FolderWalkResult";
// ```
import dev.monochromatic.musicplayer.core.FolderWalkResult
import dev.monochromatic.musicplayer.core.FolderWalkGate
import dev.monochromatic.musicplayer.core.MediaStoreMark
import dev.monochromatic.musicplayer.core.tracksAfterWalk
import dev.monochromatic.musicplayer.core.RescanPlan
// What:     `import dev.monochromatic.musicplayer.core.Session` brings the pure saved-session value.
// Why:      the load reads the plain session first and later applies the one whose selection opened from the cache.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { Session } from "./core/Session";
// ```
import dev.monochromatic.musicplayer.core.Session

// What:     The keeper of the last track and position.
// Why:      The service owns one, so every save passes its rule of when the music folder is written.
//
// In TS you'd write (pseudocode):
// ```ts
// import { LastPlaceKeeper } from "./core/LastPlaceKeeper";
// ```
import dev.monochromatic.musicplayer.core.LastPlaceKeeper
import dev.monochromatic.musicplayer.core.UnplayableReport
import dev.monochromatic.musicplayer.core.SystemNoticeKind
import dev.monochromatic.musicplayer.core.selectedTrackRemovedNotice
import dev.monochromatic.musicplayer.core.soundOutputLostNotice
import dev.monochromatic.musicplayer.core.trackFileNameOf
import android.os.Handler
import android.os.Looper

// What:     `SystemClock` reads the clocks of the device.
// Why:      the log says how long the first list of a folder took.
//
// In TS you'd write (pseudocode):
// ```ts
// performance.now();
// ```
import android.os.SystemClock
import android.provider.DocumentsContract
import android.provider.MediaStore

// What:     `import android.util.Log` pulls in `Log`, Android's logger
//           (`Log.i(tag, msg)`).
// Why:      We log lifecycle events and load counts.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import androidx.media3.session.MediaSession` pulls in `MediaSession`, the
//           media3 object that exposes a player to the system (notification,
//           lockscreen, external controllers).
// Why:      The service builds and owns one `MediaSession`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MediaSession } from "media3/session";
// ```
import androidx.media3.session.MediaSession

// What:     `import androidx.media3.session.MediaSessionService` pulls in
//           `MediaSessionService`, the media3 BASE CLASS for a service that hosts one
//           or more sessions (it wires up the foreground notification machinery).
// Why:      `PlaybackService` EXTENDS `MediaSessionService`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { MediaSessionService } from "media3/session";
// ```
import androidx.media3.session.MediaSessionService

// What:     `import androidx.core.content.ContextCompat` gives the main-thread executor for the notification future.
// Why:      the deferred-sweep retry must run on the service's main thread after media3's update completes.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ContextCompat } from "androidx/core/content";
// ```
import androidx.core.content.ContextCompat

// What:     `import com.google.common.util.concurrent.ListenableFuture` is media3's promise of the notification
//           update.
// Why:      attaching a listener to its completion is how the service knows whether playback reached the foreground.
//
// In TS you'd write (pseudocode):
// ```ts
// import type { ListenableFuture } from "guava";
// ```
import com.google.common.util.concurrent.ListenableFuture

// What:     `import android.view.ViewConfiguration` holds the device's own touch and key timings.
// Why:      media3 waits this device's double-tap time before it handles a play/pause key.
//
// In TS you'd write (pseudocode):
// ```ts
// import { ViewConfiguration } from "android/view";
// ```
import android.view.ViewConfiguration

// What:     `import androidx.annotation.OptIn` declares that a function knowingly uses media3's unstable API.
// Why:      `triggerNotificationUpdate` is marked unstable.
//
// In TS you'd write (pseudocode):
// ```ts
// import { OptIn } from "androidx/annotation";
// ```
import androidx.annotation.OptIn

// What:     `import androidx.media3.common.util.UnstableApi` names the marker of unstable media3 API.
// Why:      `OptIn` needs the marker it agrees to.
//
// In TS you'd write (pseudocode):
// ```ts
// import { UnstableApi } from "media3/common/util";
// ```
import androidx.media3.common.util.UnstableApi

// What:     `import kotlinx.coroutines.CoroutineScope` pulls in `CoroutineScope`, the
//           type that bounds the lifetime of a group of coroutines (cancel the scope,
//           cancel all its coroutines).
// Why:      The service keeps a `scope` for its library-load coroutines.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineScope } from "kotlinx/coroutines"; // ~ owner of async tasks
// ```
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineScope

// What:     `import kotlinx.coroutines.Dispatchers` pulls in `Dispatchers`; we use
//           `Dispatchers.Main` (the UI thread) for the scope.
// Why:      The load coroutine touches the controller/UI state, so it runs on Main.
//
// In TS you'd write (pseudocode):
// ```ts
// // no equivalent — Dispatchers.Main ~ the single UI event loop
// ```
import kotlinx.coroutines.Dispatchers

// What:     `import kotlinx.coroutines.Job` pulls in `Job`, the cancelable HANDLE to a
//           running coroutine (returned by `launch`).
// Why:      `loadJob` holds the in-flight load so a newer load can cancel it.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Job } from "kotlinx/coroutines"; // ~ cancelable task handle
// ```
import kotlinx.coroutines.Job

// What:     `import kotlinx.coroutines.SupervisorJob` pulls in `SupervisorJob()`, a
//           factory for a parent `Job` whose CHILDREN fail INDEPENDENTLY (one child's
//           failure does not cancel its siblings or the scope).
// Why:      The scope uses a `SupervisorJob` so a failed load does not tear down the
//           scope for future loads.
//
// In TS you'd write (pseudocode):
// ```ts
// import { SupervisorJob } from "kotlinx/coroutines"; // children fail independently
// ```
import kotlinx.coroutines.SupervisorJob

// What:     `import kotlinx.coroutines.cancel` imports an EXTENSION FUNCTION `cancel()`
//           usable on a `CoroutineScope` (cancels all its coroutines). It is a free
//           function called with dot-syntax; you must import it for `scope.cancel()`
//           to resolve.
// Why:      `onDestroy` calls `scope.cancel()` to stop any in-flight load.
//
// In TS you'd write (pseudocode):
// ```ts
// import { cancel } from "kotlinx/coroutines"; // call as scope.cancel() ~ abort()
// ```
import kotlinx.coroutines.cancel

// What:     `import kotlinx.coroutines.launch` imports the EXTENSION FUNCTION `launch`
//           on `CoroutineScope`: a fire-and-forget coroutine builder that starts a new
//           coroutine and returns a `Job` handle. Importing the function enables the
//           `scope.launch { ... }` call.
// Why:      The two load methods use `scope.launch { ... }` to do the source scan in
//           the background.
//
// In TS you'd write (pseudocode):
// ```ts
// import { launch } from "kotlinx/coroutines"; // scope.launch { } ~ fire-and-forget async
// ```
import kotlinx.coroutines.launch

// What:     `import kotlinx.coroutines.delay` waits inside a coroutine without blocking its thread.
// Why:      the notification is brought up to date only after media3 has handled a play key.
//
// In TS you'd write (pseudocode):
// ```ts
// const delay = (ms: number) => new Promise((done) => setTimeout(done, ms));
// ```
import kotlinx.coroutines.delay

// What:     `import kotlinx.coroutines.withContext` imports the coroutine function
//           `withContext(dispatcher) { ... }`, which runs a block on a given dispatcher
//           (thread pool), suspends until it finishes, and returns the block's value.
// Why:      The streaming batch callback runs on the background (IO) scan, so it uses
//           `withContext(Dispatchers.Main) { ... }` to hop to the main thread before
//           touching the controller's Compose state.
//
// In TS you'd write (pseudocode):
// ```ts
// import { withContext } from "kotlinx/coroutines"; // ~ await runOn(thread, fn)
// ```
import kotlinx.coroutines.withContext

// What:     `class PlaybackService : MediaSessionService() { ... }` declares a class
//           named `PlaybackService` that EXTENDS `MediaSessionService`. The `: Super()`
//           after the name means "extend `MediaSessionService` and call its no-argument
//           constructor." There is no explicit primary constructor here because
//           Android instantiates the service for us.
// Why:      Subclassing `MediaSessionService` is what makes this a hostable media
//           service with the foreground-notification machinery.
//
// In TS you'd write (pseudocode):
// ```ts
// class PlaybackService extends MediaSessionService {
//   // ...fields and lifecycle methods below...
// }
// ```
/**
 * Defines playback service type for this music-player component; the TypeScript-oriented notes above explain its
 * role.
 */
class PlaybackService : MediaSessionService() {
    // What:     `private lateinit var controller: PlayerController` declares a private,
    //           REASSIGNABLE (`var`) field whose type is the NON-NULLABLE
    //           `PlayerController`. `lateinit` is the special modifier that says "I
    //           promise to assign this before anyone reads it, so do NOT require an
    //           initializer here and do NOT make the type nullable." It exists for
    //           fields set in a lifecycle callback (`onCreate`) rather than at
    //           construction.
    // Why:      The controller is created in `onCreate` (Android calls that after
    //           construction), so we cannot initialize it on the declaration line, yet
    //           we want it to stay non-null everywhere it is used.
    // Gotcha:   Reading a `lateinit` field BEFORE it is assigned throws
    //           `UninitializedPropertyAccessException` at runtime (it is not null; it is
    //           "not yet set"). `lateinit` only works on non-null `var`s of reference
    //           types.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private controller!: PlayerController; // assigned in onCreate, asserted non-null
    // ```
    /**
     * Defines controller value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private lateinit var controller: PlayerController
    // What:     `private lateinit var brainPlayer: BrainPlayer` declares another private,
    //           deferred-init non-null field (see `controller` for what `lateinit`
    //           means): the media3 projection of the brain.
    // Why:      Also built in `onCreate`, so it needs `lateinit` for the same reason.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private brainPlayer!: BrainPlayer;
    // ```
    /**
     * Defines brain player value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private lateinit var brainPlayer: BrainPlayer
    // What:     `private var session: MediaSession? = null` declares a private,
    //           reassignable field whose type is the NULLABLE `MediaSession?` (the
    //           trailing `?` = "a `MediaSession` OR null"), initialised to `null`.
    // Why:      The session exists only between `onCreate` and `onDestroy`; modelling it
    //           as nullable lets `onDestroy` clear it and lets `onGetSession` return it
    //           (possibly null).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private session: MediaSession | null = null;
    // ```
    /**
     * Defines session value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var session: MediaSession? = null

    // What:     `private var libraryLoaded: Boolean = false` declares a private,
    //           reassignable boolean field, initialised `false`.
    // Why:      Guards the one-time library load so the activity signal and the headless
    //           self-load do not double it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private libraryLoaded: boolean = false;
    // ```
    /**
     * Defines library loaded value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private var libraryLoaded: Boolean = false

    // What:     `private var sessionRestored: Boolean = false` declares a private,
    //           reassignable boolean field, initialised `false`.
    // Why:      Gates `saveSession`: it stays false until a library has actually been
    //           DELIVERED to the controller (the saved session read and applied), then flips
    //           true. This is the fix for the resume clobber: `beginLoad`'s repaint and every
    //           streaming batch's repaint find it still false and skip the write, so the saved
    //           session survives untouched until it has been read. It is SEPARATE from
    //           `libraryLoaded`, which flips at load START (and keeps the load single + gates
    //           the foreground rescan); gating saves on load start was the bug, because the
    //           guard then passed too early to protect anything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private sessionRestored: boolean = false;
    // ```
    /**
     * Defines session restored value for this music-player component; the TypeScript-oriented notes above
     * explain its source and use.
     */
    private var sessionRestored: Boolean = false

    // What:     `by lazy { }` makes the value at its first use; the arguments are function values.
    // Why:      The keeper needs the service's context and handler, which exist only after construction.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // get lastPlaces() { return this.#lastPlaces ??= new LastPlaceKeeper(...); }
    // ```
    /** Decides when the music folder is written and stamps every save. */
    private val lastPlaces: LastPlaceKeeper by lazy {
        LastPlaceKeeper(
            keepInFolder = { folder, trackUri, positionSecs, atNanos ->
                MusicFolderProcessOwner.keepPlace(this, folder, trackUri, positionSecs, atNanos)
            },
            nowNanos = { nanosOfMillis(System.currentTimeMillis()) },
            later = { delayMillis, task ->
                /** The one pending save while playing, held so the end of the service can drop it. */
                val tick = Runnable(task)
                pendingPositionSave = tick
                handler.postDelayed(tick, delayMillis)
            },
            saveAgain = { saveSession() },
        )
    }

    /** The pending save while playing, or null before the first. */
    private var pendingPositionSave: Runnable? = null

    // What:     `private var selectionStayedLocked: Boolean = false` records that the saved selection could not open
    //           because the cache stayed locked during the library load.
    // Why:      saves must keep the stored sealed selection instead of overwriting it with none while that is true.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private selectionStayedLocked = false;
    // ```
    /** Whether the library load left the stored selection unopened because the cache stayed locked. */
    @Volatile
    private var selectionStayedLocked: Boolean = false

    // What:     `private var deferredSelectionJob: Job? = null` holds the coroutine waiting for a locked saved
    //           selection to open after the library load finished.
    // Why:      a new load or folder pick cancels the old wait, and the service scope cancels it on destroy.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private deferredSelectionJob: Job | null = null;
    // ```
    /** Job waiting for the saved selection of the current load to unlock, or null when none waits. */
    private var deferredSelectionJob: Job? = null

    // What:     `private var mediaButtonForegroundPromoted: Boolean = false` records that this service was promoted to
    //           foreground for a media-button start and the waiting notice is still posted.
    // Why:      when the Play request resumes nothing no media notification replaces the waiting notice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private mediaButtonForegroundPromoted = false;
    // ```
    /** Whether the waiting media-button foreground notice is currently posted by this service. */
    private var mediaButtonForegroundPromoted: Boolean = false

    // What:     `private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main)`
    //           declares a private read-only `CoroutineScope` field. The value is built
    //           by `CoroutineScope(context)`, where the context is
    //           `SupervisorJob() + Dispatchers.Main`. The `+` here is COROUTINE-CONTEXT
    //           COMBINATION (an overloaded operator on `CoroutineContext`), merging two
    //           pieces: a `SupervisorJob()` (children fail independently) and
    //           `Dispatchers.Main` (run on the UI thread).
    // Why:      A main-thread scope for the cursor I/O of the initial library query; the
    //           supervisor job keeps one failed load from killing the scope.
    // Gotcha:   The `+` is NOT numeric addition; it is operator overloading that MERGES
    //           coroutine-context elements. TS has no such operator overloading.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly scope: CoroutineScope = newScope({
    //   job: supervisorJob(),     // children fail independently
    //   dispatcher: Dispatchers.Main, // run on the UI thread
    // });
    // ```
    /**
     * Defines scope value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private val scope: CoroutineScope = CoroutineScope(SupervisorJob() + Dispatchers.Main)

    /** Main-thread handler that debounces change signals into one rescan. */
    private val handler: Handler = Handler(Looper.getMainLooper())

    /** Brings back what a leaving volume stopped, once its provider answers. */
    private val returnOfVolume: ReturnOfVolume by lazy {
        ReturnOfVolume(
            controller = controller,
            answers = { folder, track ->
                withContext(Dispatchers.IO) { volumeAnswers(this@PlaybackService, folder, track) }
            },
            writeFacts = {
                MusicFolderProcessOwner.followRememberedFolder(this)
                MusicFolderProcessOwner.of(this).flush()
                // What was measured as the card left was never written.
                MusicFolderProcessOwner.writeWaiting(this)
            },
            measureAgain = {
                rescan()
                analyzeNewTracks()
            },
        )
    }

    /** Hears volumes leave and return, on the watch's thread, and hands both to the controller on the main one. */
    private val volumeListener: LeavingVolumeListener = object : LeavingVolumeListener {
        /** Pauses a track that still reads from the volume. */
        override fun leaving(folder: String) {
            // The player lives on the main thread, and it must have read its place before this returns.
            if (!runAndWait(post = { work -> handler.post(work) }, work = { controller.volumeLeaving(folder) })) {
                Log.w(LOG_TAG, "the main thread was busy; the files are closed before the player paused")
            }
        }

        /** Loads the waiting track again. */
        override fun returned(folder: String, ejected: Boolean) {
            scope.launch(Dispatchers.Main) { returnOfVolume.returned(folder, ejected) }
        }
    }

    /** Latest report of the files the player passed in its current walk, read when the delayed post runs. */
    private var latestUnplayableReport: UnplayableReport? = null

    /**
     * Posts the unplayable-files notification once for a burst of failures, so a walk past many files makes one
     * notification and the system's limit on notification updates cannot drop the last one (D122, D123).
     */
    private val unplayableNoticeTrigger: CoalescedTrigger = CoalescedTrigger(
        schedule = { task -> handler.postDelayed({ task() }, UNPLAYABLE_NOTICE_DELAY_MS) },
        action = {
            latestUnplayableReport?.let { report -> postUnplayableFilesNotification(this, report) }
        },
    )

    /** Remembers change signals that arrive while a library load runs, so no rescan is lost (D113). */
    private val rescanPlan: RescanPlan = RescanPlan()

    /** Runs the debounced rescan, or leaves it owed to the running load. */
    private val rescanRunnable: Runnable = Runnable {
        if (rescanPlan.signal()) {
            rescanNow()
        }
    }

    /** Tree URI of the held folder grant, read off the main thread, or null while the library is the system one. */
    @Volatile
    private var grantedTree: Uri? = null

    /** URI of the granted folder's children that [treeObserver] watches now, or null when it watches nothing. */
    private var watchedChildren: Uri? = null

    /**
     * Follows the system audio index: any change to it asks for a rescan, so the library follows the disk. With a
     * granted folder the index still moves when a file lands in it, so the same signal asks for a rescan of the grant.
     */
    private val mediaObserver: ContentObserver = object : ContentObserver(handler) {
        /** A row of the system audio index was added, changed or removed. */
        override fun onChange(selfChange: Boolean) {
            Log.i(LOG_TAG, "system audio index changed; a rescan follows folder=${grantedTree != null}")
            rescan()
        }
    }

    /** Follows the granted folder's own document tree, which a document provider may notify when a file arrives. */
    private val treeObserver: ContentObserver = object : ContentObserver(handler) {
        /** The provider reported a change under the granted folder. */
        override fun onChange(selfChange: Boolean, uri: Uri?) {
            // What:     `folderChangeCount += 1` counts this report of the granted folder's own observer.
            // Why:      a walk records the count it started with, so this report makes the next return walk again.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.folderChangeCount += 1;
            // ```
            folderChangeCount += 1
            Log.i(LOG_TAG, "granted folder changed; a rescan follows")
            rescan()
        }
    }

    /** The process's Search service and its answers, which every library change feeds. */
    private val searchHost: SearchHost = SearchHost()

    /** Runs scans through the ingest; created with the controller. */
    private lateinit var scanner: LibraryScanner

    // What:     `private var loadJob: Job? = null` declares a private, reassignable field
    //           of the NULLABLE handle type `Job?` (a running coroutine, or null),
    //           initialised `null`.
    // Why:      Holds the in-flight library load so a newer load (a folder re-pick
    //           superseding the initial self-load) can cancel it first; without this a
    //           slow MediaStore self-load could deliver after a fast folder scan and
    //           wrongly overwrite the chosen library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private loadJob: Job | null = null;
    // ```
    /**
     * Defines load job value for this music-player component; the TypeScript-oriented notes above explain its
     * source and use.
     */
    private var loadJob: Job? = null

    /** Job of the unseen folder walk that follows a media index listing, or null when none runs. */
    private var backgroundWalkJob: Job? = null

    /** Count of reports the granted folder's own observer made, which a walk records when it starts. */
    private var folderChangeCount: Long = 0L

    /** Whether the last unseen walk of this load finished, so a later unlocked selection need not wait for it. */
    private var walkFinishedForSelection: Boolean = false

    /**
     * Walks the granted folder unseen and reconciles the library when the walk ends, so files the media index lacks
     * (hidden folders, `.nomedia` folders, files not yet indexed) or still lists are added or removed without a jump
     * of the list, the selection or the playing track, and remembers the difference for later index listings.
     *
     * @param treeUri granted folder tree URI to walk
     * @param indexed tracks listed when this walk started
     * @param fromIndex whether the media index listed them; only then is the difference to the walk remembered
     */
    private fun startBackgroundWalk(treeUri: Uri, indexed: List<Track>, fromIndex: Boolean = true) {
        backgroundWalkJob?.cancel()
        walkFinishedForSelection = false
        // What:     `val folderChangesAtStart: Long = folderChangeCount` captures how many folder observer reports
        //           had arrived when this walk started.
        // Why:      a report that arrives during the walk differs at the next foreground and asks for another walk.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const folderChangesAtStart = this.folderChangeCount;
        // ```
        /** Folder observer report count when this walk started. */
        val folderChangesAtStart: Long = folderChangeCount
        /** The list the folder has now, which the walk is compared with, so that no second list of it is built. */
        val listed: List<Track>? = controller.listedRows()
        /** The library as the walk begins: a song that leaves it while the walk runs is not brought back by it. */
        val since: LibraryAsItWas = controller.libraryWhenScanBegan()
        // The listing is held through the walk only where the walk cannot say itself what differs.
        /** The listing to compare the walk's songs with afterwards, or null when the walk compares as it goes. */
        val unlisted: List<Track>? =
            if (listed?.firstOrNull()?.uri?.startsWith("$treeUri/") == true) null else indexed
        backgroundWalkJob = scope.launch {
            // What:     `val markAtStart: MediaStoreMark? = withContext(Dispatchers.IO) { ... }` reads the media index
            //           mark of this folder before the walk queries the folder.
            // Why:      a walk records the mark it observed, and a change during the walk makes the next foreground
            //           walk again rather than skip it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const markAtStart = await io(() => FolderIndexSource.mediaStoreMarkOf(this, treeUri));
            // ```
            /** Media index mark the walk observed at its start, or null when it could not be read. */
            val markAtStart: MediaStoreMark? = withContext(Dispatchers.IO) {
                FolderIndexSource.mediaStoreMarkOf(this@PlaybackService, treeUri)
            }
            // What:     `val walk: FolderWalkResult? = try { ... }` asks the folder walk and keeps null only when it
            //           threw before returning a result; a failed folder inside the walk already comes back marked
            //           incomplete with whatever it listed.
            // Why:      callers must act on the walk's own completeness and keep the library when it failed entirely.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let walk: FolderWalkResult | null;
            // try { walk = await SafTreeSource.query(contentResolver, treeUri); } catch (e) { walk = null; }
            // ```
            /** Result of the unseen folder walk, or null when it threw before returning. */
            val walk: FolderWalkResult? = try {
                SafTreeSource.query(contentResolver, treeUri, listed = listed)
            } catch (cancellation: CancellationException) {
                throw cancellation
            } catch (expectedFailure: Exception) {
                Log.w(
                    LOG_TAG,
                    "the unseen folder walk failed; the library stays as the media index listed it",
                    expectedFailure,
                )
                null
            }
            if (walk != null) {
                // What:     `if (walk.complete) { ... } else { ... }` applies the whole-walk rules or the
                //           incomplete-walk rules. Its sibling is treating every result as whole, which would treat
                //           unlisted folders' tracks as deleted.
                // Why:      only a whole walk removes tracks, records the finished look and tells the cache files are
                //           gone; an incomplete walk keeps unlisted folders and adds what it found.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (walk.complete) { /* replace, record, register */ }
                // else { /* merge, add overlay, forget gate, register merged */ }
                // ```
                if (walk.complete) {
                    if (fromIndex) {
                        FolderIndexWalkOverlay.record(
                            folderKey = treeUri.toString(),
                            indexed = unlisted,
                            walk = walk,
                        )
                    }
                    controller.reconcileFromScan(walk.tracks, followCurrent = false, since = since)
                    controller.finishPendingSavedSelectionAfterWalk()
                    walkFinishedForSelection = true
                    if (markAtStart != null) {
                        // The rows are named beside the mark: adoption is asynchronous, and the identity check in
                        // heldListIsWhole refuses the old rows until the walk's own list is the held one.
                        FolderWalkGate.recordFinishedWalk(
                            folderKey = treeUri.toString(),
                            mark = markAtStart,
                            folderChanges = folderChangesAtStart,
                            heldRows = controller.listedRows()?.packedRows(),
                        )
                    }
                    TruePeakGain.registerViews(this@PlaybackService, walk.tracks)
                    analyzeNewTracks()
                    Log.i(LOG_TAG, "the unseen folder walk finished; the library was reconciled")
                } else {
                    // What:     `val tracks: List<Track> = tracksAfterWalk(...)` keeps the tracks of folders this
                    //           incomplete walk could not list, adds the ones it found and leaves the playing and
                    //           selected track in place.
                    // Why:      a drive that is unplugged or a folder that fails must not clear the screen.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // const tracks = tracksAfterWalk(walk.tracks, controller.libraryTracks(), false);
                    // ```
                    /** Tracks to show after the incomplete walk. */
                    val tracks: List<Track> = joinedAround(
                        installed = { controller.urisSnapshot() },
                        join = {
                            walk.tracksKeepingMissing(controller.listedRows() ?: controller.libraryTracks())
                        },
                    ) {
                        if (fromIndex) {
                            FolderIndexWalkOverlay.record(
                                folderKey = treeUri.toString(),
                                indexed = unlisted,
                                walk = walk,
                            )
                        }
                    }
                    // What:     `FolderWalkGate.forgetFinishedWalk(...)` forgets any earlier finished walk so the next
                    //           return asks for a whole walk again.
                    // Why:      an incomplete walk must not count as complete in the gate.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // FolderWalkGate.forgetFinishedWalk(treeUri.toString());
                    // ```
                    FolderWalkGate.forgetFinishedWalk(treeUri.toString())
                    controller.reconcileFromScan(tracks, followCurrent = false, since = since)
                    TruePeakGain.registerViews(this@PlaybackService, tracks)
                    TruePeakGain.walkEnded(treeUri.toString())
                    analyzeNewTracks()
                    Log.w(
                        LOG_TAG,
                        "the unseen folder walk was not whole; kept unlisted tracks and found ${walk.files.size}",
                    )
                }
            } else {
                // What:     `FolderWalkGate.forgetFinishedWalk(...)` forgets any earlier finished walk after a walk
                //           that threw before returning.
                // Why:      an incomplete look must not leave an earlier finished walk standing.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // FolderWalkGate.forgetFinishedWalk(treeUri.toString());
                // ```
                FolderWalkGate.forgetFinishedWalk(treeUri.toString())
                // What:     `TruePeakGain.walkEnded(treeUri.toString())` tells the peak cache that no more
                //           folders come.
                // Why:      The cache starts anew only after the walk it waits for. A finished walk says so by
                //           registering what it found, a failed one here. A cancelled one says nothing: a newer
                //           listing takes its place, and the old cache must still get the times that one brings.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // TruePeakGain.walkEnded(treeUri.toString());
                // ```
                TruePeakGain.walkEnded(treeUri.toString())
                analyzeNewTracks()
            }
        }
    }

    // What:     `private val localBinder: LocalBinder = LocalBinder()` declares a private
    //           read-only field holding one `LocalBinder` instance, built by calling its
    //           constructor `LocalBinder()` (no `new` keyword).
    // Why:      `onBind` hands this same instance to the activity for direct
    //           (same-process) access to the brain.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private readonly localBinder: LocalBinder = new LocalBinder();
    // ```
    /**
     * Defines local binder value for this music-player component; the TypeScript-oriented notes above explain
     * its source and use.
     */
    private val localBinder: LocalBinder = LocalBinder()

    /**
     * Reads a folder that is listed already, by walking it against its list: only what differs is kept while the walk
     * runs, and the list the app holds changes once, when it ends.
     */
    private suspend fun walkListedFolder(
        treeUri: Uri,
        listed: List<Track>,
    ) {
        /** Watches for a change of the library while the folder is read. */
        val installs = ScanInstalls(controller)
        /** What the walk found, compared with the list as it went. */
        val walk: FolderWalkResult = LibrarySource.scanRoot(this@PlaybackService, treeUri, listed = listed)
        /** The folder's songs, with unlisted folders kept while the walk is incomplete. */
        val tracks: List<Track> = joinedAround(
            installed = { controller.urisSnapshot() },
            join = { walk.tracksKeepingMissing(controller.listedRows() ?: controller.libraryTracks()) },
        ) { tracks ->
            TruePeakGain.registerViews(this@PlaybackService, tracks)
        }
        sessionRestored = true
        if (!walk.complete && tracks.isEmpty()) {
            controller.libraryLoadFailed()
        } else {
            /** The pages of the new list, made off the main thread. */
            val built: BuiltLibrary = withContext(Dispatchers.Default) { buildLibrary(tracks) }
            installs.whole(tracks) { controller.openBuilt(built, feedSearch = true) }
        }
        Log.i(LOG_TAG, "PlaybackService loaded ${tracks.size} tracks from picked folder, read again")
        walkFinishedForSelection = walk.complete
        if (walk.complete) controller.finishPendingSavedSelectionAfterWalk()
        analyzeNewTracks()
    }

    // What:     `inner class LocalBinder : Binder() { ... }` declares a NESTED class
    //           `LocalBinder` that EXTENDS `Binder`. The `inner` keyword is the crucial
    //           part: an `inner` class holds an implicit reference to its OUTER
    //           `PlaybackService` instance, so it can reach the outer's members (via
    //           `this@PlaybackService`). A plain nested `class` (without `inner`) would
    //           NOT have that outer reference.
    // Why:      It hands the in-app activity a direct handle to the service-owned brain
    //           (same process), plus a permission-gated library-load trigger; being
    //           `inner` is what lets it forward to the outer service's `controller` and
    //           methods.
    // Gotcha:   Inside `LocalBinder`, bare `this` is the BINDER, not the service; the
    //           service is `this@PlaybackService` (see the qualified-this lines below).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // class LocalBinder extends Binder {
    //   // (conceptually carries a reference `outer` to the PlaybackService)
    // }
    // ```
    /**
     * Defines local binder type for this music-player component; the TypeScript-oriented notes above explain its
     * role.
     */
    inner class LocalBinder : Binder() {
        // What:     `val controller: PlayerController get() = this@PlaybackService.controller`
        //           declares a read-only property `controller` with a CUSTOM GETTER: the
        //           `get() = <expr>` means "every read of this property runs `<expr>`."
        //           The expression `this@PlaybackService.controller` is a QUALIFIED `this`:
        //           `this@PlaybackService` is the OUTER service instance (not the binder),
        //           and `.controller` reads its field.
        // Why:      It exposes the service-owned brain to the activity, always reflecting
        //           the service's current `controller` (recomputed on each access, so it
        //           is never a stale snapshot).
        // Gotcha:   `this@PlaybackService` is REQUIRED because bare `this` here is the
        //           `LocalBinder`; the `@Name` qualifies which `this` you mean.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // get controller(): PlayerController {
        //   return this.outer.controller;
        // }
        // ```
        /**
         * Defines controller value for this music-player component; the TypeScript-oriented notes above explain
         * its source and use.
         */
        val controller: PlayerController get() = this@PlaybackService.controller

        // What:     `fun ensureLibraryLoaded() = this@PlaybackService.ensureLibraryLoaded()`
        //           declares a method with an EXPRESSION body (`= <expr>` is the return)
        //           that simply FORWARDS to the outer service's `ensureLibraryLoaded()`
        //           via qualified `this`.
        // Why:      The activity calls this (once it has the audio grant) to ask the
        //           service to load the library; the binder just relays it inward.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // ensureLibraryLoaded(): void {
        //   this.outer.ensureLibraryLoaded();
        // }
        // ```
        /**
         * Defines ensure library loaded behavior for this music-player component; the TypeScript-oriented notes
         * above explain its call shape and effects.
         */
        fun ensureLibraryLoaded() = this@PlaybackService.ensureLibraryLoaded()

        // What:     `fun openFromOutside(addresses: List<Uri>)` opens songs another app handed over.
        // Why:      The activity holds the intent and its grant; the player and the saved place are here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // openFromOutside(addresses: Uri[]): void
        // ```
        /** Opens songs another app handed over. */
        fun openFromOutside(addresses: List<Uri>) = this@PlaybackService.openFromOutside(addresses)

        // What:     `fun reloadFromRoot(treeUri: Uri) = this@PlaybackService.reloadFromRoot(treeUri)`
        //           declares an expression-body method forwarding to the outer service's
        //           `reloadFromRoot(treeUri)`.
        // Why:      The activity calls this after taking a persistable grant for a picked
        //           folder; the binder relays the chosen tree URI to the service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // reloadFromRoot(treeUri: Uri): void {
        //   this.outer.reloadFromRoot(treeUri);
        // }
        // ```
        /**
         * Defines reload from root behavior for this music-player component; the TypeScript-oriented notes above
         * explain its call shape and effects.
         */
        fun reloadFromRoot(treeUri: Uri) = this@PlaybackService.reloadFromRoot(treeUri)

        // What:     `fun rescan() = this@PlaybackService.rescan()` declares an
        //           expression-body method forwarding to the outer service's `rescan()`.
        // Why:      The activity calls this when it comes to the foreground (on rebind), so
        //           the service re-scans the source and reconciles the queue (live update),
        //           preserving the playing track.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // rescan(): void { this.outer.rescan(); }
        // ```
        /**
         * Defines rescan behavior for this music-player component; the TypeScript-oriented notes above explain
         * its call shape and effects.
         */
        fun rescan() = this@PlaybackService.rescan()

        /** Asks for a rescan because the app returned to the front. */
        fun rescanOnForeground() = this@PlaybackService.rescanOnForeground()

        // What:     `fun saveSession() = this@PlaybackService.saveSession()` declares an
        //           expression-body method forwarding to the outer service's `saveSession()`.
        // Why:      The activity calls this in `onStop` (before unbinding) so the live resume
        //           position is captured even when the user backgrounds mid-track while
        //           playing (no state-change event fires then, so `onPersist` would miss it).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // saveSession(): void { this.outer.saveSession(); }
        // ```
        /**
         * Defines save session behavior for this music-player component; the TypeScript-oriented notes above
         * explain its call shape and effects.
         */
        fun saveSession(leavingFront: Boolean = true) = this@PlaybackService.saveSession(leavingFront = leavingFront)
    }

    // What:     `override fun onCreate() { ... }` overrides the service lifecycle hook
    //           Android calls when the service is first created. `override` is mandatory
    //           when replacing a base method.
    // Why:      Build the brain, the projection, and the session, start the notification
    //           machinery, and (if a grant persists) self-load the library.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onCreate(): void { ... }
    // ```
    /**
     * Defines on create behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    @OptIn(UnstableApi::class)
    override fun onCreate() {
        // What:     `super.onCreate()` calls the BASE class's `onCreate` first.
        //           `super` refers to `MediaSessionService`; this runs its setup before
        //           ours.
        // Why:      The framework must do its own initialization before we add a session.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // super.onCreate();
        // ```
        super.onCreate()
        ProcessStartCacheGate.needCache()
        // What:     `setListener(object : MediaSessionService.Listener { ... })` installs the callback media3 invokes
        //           after it catches a refused foreground start.
        // Why:      media3 catches `ForegroundServiceStartNotAllowedException`, and the default listener swallows it;
        //           this app logs it, clears any waiting notice, and stops the started service unless it plays.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.setListener({
        //   onForegroundServiceStartNotAllowedException() {
        //     if (this.mediaButtonForegroundPromoted) { ...removePlaybackResumeNotice(this); }
        //     stopPlaybackServiceAfterForegroundRefusal(this, this.session?.player.playWhenReady === true);
        //   },
        // });
        // ```
        setListener(
            object : MediaSessionService.Listener {
                /** Handles media3's caught foreground-start refusal on the main thread. */
                override fun onForegroundServiceStartNotAllowedException() {
                    if (mediaButtonForegroundPromoted) {
                        mediaButtonForegroundPromoted = false
                        removePlaybackResumeNotice(this@PlaybackService)
                    }
                    stopPlaybackServiceAfterForegroundRefusal(
                        service = this@PlaybackService,
                        playing = session?.player?.playWhenReady == true,
                    )
                }
            },
        )
        // What:     `Log.i(LOG_TAG, "PlaybackService.onCreate")` logs an info line. `LOG_TAG`
        //           is the shared tag declared in `MainActivity.kt`. There is no variant suffix:
        //           the current build has one engine and no `BuildConfig.FLAVOR` constant.
        // Why:      Record service creation in logcat, for verification.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // console.info(`[${LOG_TAG}] PlaybackService.onCreate`);
        // ```
        Log.i(LOG_TAG, "PlaybackService.onCreate")
        // What:     `controller = PlayerController(engine = createAudioEngine(this), log = ...)` ASSIGNS the
        //           `lateinit` field with the production engine and the Android logger sink.
        // Why:      Create the one brain wired to the app's audio engine; the service owns the Logcat call.
        // Gotcha:   This is the assignment the `lateinit` promised; reading `controller`
        //           before this line would throw.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.controller = new PlayerController(
        //   createAudioEngine(this),
        //   (message, warning) => (warning ? Log.w(LOG_TAG, message) : Log.i(LOG_TAG, message)),
        // );
        // ```
        controller = PlayerController(
            engine = createAudioEngine(this),
            log = { message, warning ->
                if (warning) {
                    Log.w(LOG_TAG, message)
                } else {
                    Log.i(LOG_TAG, message)
                }
            },
        )
        // A card or drive that leaves is the controller's to hear: the track that read from it pauses.
        LeavingVolumes.add(volumeListener)
        controller.onHeldTrackWanted = { folder ->
            scope.launch(Dispatchers.Main) { returnOfVolume.returned(folder, ejected = false) }
        }
        // What:     `brainPlayer = BrainPlayer(controller, Looper.getMainLooper())` assigns
        //           the other `lateinit` field by constructing a `BrainPlayer` from the
        //           brain and the MAIN looper (`Looper.getMainLooper()` returns the UI
        //           thread's looper).
        // Why:      Build the media3 projection of the brain, pinned to the UI thread.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.brainPlayer = new BrainPlayer(this.controller, Looper.getMainLooper());
        // ```
        controller.onTrackLoaded = { uri -> readArtistTag(uri) }
        // The levels of the folder's tracks are kept in the list the controller holds.
        MusicFolderProcessOwner.keepLevelsInTheList(this, controller)
        controller.onUnplayableFiles = { report ->
            latestUnplayableReport = report
            unplayableNoticeTrigger.request()
        }
        // What came about by itself is told by the system (D148).
        controller.onOutputLost = { SystemNotices.of(this).begin(soundOutputLostNotice()) }
        controller.onOutputReturned = { SystemNotices.of(this).end(SystemNoticeKind.SOUND_OUTPUT_LOST) }
        controller.onSelectedTrackRemoved = { displayPath, wasPlaying ->
            SystemNotices.of(this).happened(
                selectedTrackRemovedNotice(fileName = trackFileNameOf(displayPath), wasPlaying = wasPlaying),
            )
        }
        contentResolver.registerContentObserver(MediaStore.Audio.Media.EXTERNAL_CONTENT_URI, true, mediaObserver)
        watchGrantedTree()
        // Opens the chosen folder's library for its levels; it returns at once and nothing waits for the folder.
        MusicFolderProcessOwner.followRememberedFolder(this)
        brainPlayer = BrainPlayer(controller, Looper.getMainLooper())
        // What:     `controller.onPersist = { saveSession() }` wires the controller's persist
        //           callback to this service's `saveSession`. The lambda is invoked at the end
        //           of every `refresh` (selection/settings/play-state changes).
        // Why:      Persist the session on any meaningful change so a later kill keeps the
        //           latest selection/settings. This is SEPARATE from `onStateChanged`, which
        //           `BrainPlayer` already owns for the MediaSession projection.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.controller.onPersist = () => this.saveSession();
        // ```
        controller.onPersist = { saveSession() }
        controller.onTrackPicked = { KeystoreNotices.trackPicked() }
        controller.searchHost = searchHost
        scanner = LibraryScanner(controller, searchHost)
        // What:     `val savedSessionAnswer: SavedSessionResumption = SavedSessionResume(controller = controller,
        //           savedSession = { SessionStore.load(this@PlaybackService) })` builds the app's answer to a Play
        //           request that reaches the session holding no current track: the brain that loads the track, and a
        //           lambda that reads the saved session when the request arrives (so it always sees the latest save).
        // Why:      D86 restores the saved folder, track and position with no setting, and after the system restarts
        //           this service a Play key arrives before any library scan has finished; the media session needs one
        //           answer to hand back when that happens.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const savedSessionAnswer: SavedSessionResumption = new SavedSessionResume(
        //   this.controller,
        //   () => SessionStore.load(this),
        // );
        // ```
        /** Answers a Play request that finds no current track, from the saved session. */
        val savedSessionAnswer: SavedSessionResumption = SavedSessionResume(
            controller = controller,
            source = ContextSavedSessionSource(this@PlaybackService),
            onFolderPlace = { trackUri, positionSecs, atNanos -> lastPlaces.restored(trackUri, positionSecs, atNanos) },
            onNothingResumed = {
                // What:     Remove the waiting foreground notice when the request resumed no track.
                // Why:      no media3 playback replaces that notice, so it must not stay in the notification shade.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (this.mediaButtonForegroundPromoted) {
                //   this.mediaButtonForegroundPromoted = false;
                //   removePlaybackResumeNotice(this);
                // }
                // ```
                if (mediaButtonForegroundPromoted) {
                    mediaButtonForegroundPromoted = false
                    removePlaybackResumeNotice(this@PlaybackService)
                }
            },
        )
        // What:     `val built: MediaSession = MediaSession.Builder(this, brainPlayer).setCallback(...).build()`
        //           declares a read-only `MediaSession` local `built`. `MediaSession.Builder(this, brainPlayer)`
        //           constructs a builder seeded with the service context and the projected
        //           player; `.setCallback(PlatformSessionCallback(savedSessionAnswer))` installs the connection policy
        //           and the resumption answer; `.build()` finalises it into the immutable `MediaSession`.
        // Why:      Create the session that exposes the brain to the system. The callback keeps the playing queue
        //           out of the platform session, so a track change does not copy a 10 000-track queue, and it resumes
        //           the saved session when a Play request arrives before the library is back.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const built: MediaSession = new MediaSession.Builder(this, this.brainPlayer)
        //   .setCallback(new PlatformSessionCallback(savedSessionAnswer)).build();
        // ```
        /**
         * Defines built value for this music-player component; the TypeScript-oriented notes above explain its
         * source and use.
         */
        val built: MediaSession = MediaSession.Builder(this, brainPlayer)
            .setCallback(PlatformSessionCallback(savedSessionAnswer))
            .build()
        // What:     `session = built` stores the freshly built session into the nullable
        //           `session` field.
        // Why:      Keep the session so `onGetSession`/`onDestroy` can use it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.session = built;
        // ```
        session = built
        // What:     `addSession(built)` calls the base class method that registers the
        //           session with the media notification manager. (Folds in the old inline
        //           note: start the notification/foreground machinery now, without waiting
        //           for an external controller; `addSession` registers the media
        //           notification manager's own player listener for this session.)
        // Why:      Make the system notification/foreground work without any app-side
        //           `MediaController`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.addSession(built);
        // ```
        addSession(built)
        // What:     `if (LibraryRoot.heldRoot(this) != null || hasAudioPermission(this)) { ... }`
        //           is a control-flow check. `LibraryRoot.heldRoot(this)` returns a
        //           persisted folder URI or null; `!= null` tests "we still hold a chosen
        //           folder grant." `||` is logical OR; `hasAudioPermission(this)` tests the
        //           device-wide audio permission. (Folds in the old inline note: both a
        //           chosen-folder grant and the audio permission persist across process
        //           death, so a headless restart can self-load from whichever the user set
        //           up.)
        // Why:      On a headless restart (no activity yet) we can self-load the library if
        //           either grant persists.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (LibraryRoot.heldRoot(this) !== null || hasAudioPermission(this)) {
        //   this.ensureLibraryLoaded();
        // }
        // ```
        // The grant is read on the I/O dispatcher, because its preference file and permission list are disk reads that
        // StrictMode flagged on the main thread; the load starts as soon as the answer is in.
        scope.launch {
            /** Whether a persisted grant or the audio permission lets the service load a library by itself. */
            val canLoad: Boolean = hasAudioPermission(this@PlaybackService) ||
                withContext(Dispatchers.IO) { LibraryRoot.heldRoot(this@PlaybackService) != null }
            if (canLoad) {
                // What:     `ensureLibraryLoaded()` calls this service's own load method (implicit `this`).
                // Why:      Kick off the headless self-load.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // this.ensureLibraryLoaded();
                // ```
                ensureLibraryLoaded()
            }
        }
    }

    // What:     `override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session`
    //           overrides the base hook the framework calls to ask which session a
    //           connecting controller should get. It takes a `ControllerInfo` (the
    //           caller's identity, unused here) and returns the nullable `MediaSession?`,
    //           as an EXPRESSION body returning the `session` field directly.
    // Why:      We expose our single session to any controller that connects.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession | null {
    //   return this.session;
    // }
    // ```
    /**
     * Defines on get session behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    override fun onGetSession(controllerInfo: MediaSession.ControllerInfo): MediaSession? = session

    // What:     `override fun onBind(intent: Intent?): IBinder? = if (intent?.action == ACTION_LOCAL_BIND) localBinder
    //           else super.onBind(intent)`
    //           overrides the bind hook with an EXPRESSION body whose value is an
    //           `if/else` EXPRESSION. `intent` is a nullable `Intent?`; `intent?.action`
    //           SAFE-CALLs `.action` (null if `intent` is null); `== ACTION_LOCAL_BIND`
    //           tests the in-app bind action. When it matches we return our `localBinder`;
    //           otherwise we delegate to `super.onBind(intent)` (the base behaviour for
    //           system/media binds).
    // Why:      The in-app activity uses a private action to obtain the `LocalBinder`;
    //           every other binder request falls through to the framework.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onBind(intent: Intent | null): IBinder | null {
    //   return intent?.action === ACTION_LOCAL_BIND
    //     ? this.localBinder
    //     : super.onBind(intent);
    // }
    // ```
    /**
     * Defines on bind behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    override fun onBind(intent: Intent?): IBinder? =
        if (intent?.action == ACTION_LOCAL_BIND) localBinder else super.onBind(intent)

    // What:     `override fun onStartCommand(intent, flags, startId)` promotes a media-button start to the foreground
    //           before media3 handles the key when the player holds no track.
    // Why:      its Play request may wait for the cache to unlock, and a service started through
    //           `startForegroundService` must enter the foreground within the platform's window; a play key for a
    //           loaded track enters it under the player's own notification, which media3 then brings up to date.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onStartCommand(intent, flags, startId): number {
    //   let loadedPlay = false;
    //   promoteMediaButtonStart(this, intent, session?.player, () => { loadedPlay = true; }, () => {
    //     mediaButtonForegroundPromoted = true;
    //   });
    //   const answer = super.onStartCommand(intent, flags, startId);
    //   if (loadedPlay) updateNotificationAfterPlayKey();
    //   return answer;
    // }
    // ```
    // What:     `override fun onUpdateNotificationAsync(session, startInForegroundRequired)` runs media3's
    //           notification update and then retries a sweep that waited for an allowed moment while playback runs.
    // Why:      a sweep refused during a background library load may start once playback holds the foreground, and
    //           the notification update's completion says whether that foreground state was reached.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onUpdateNotificationAsync(session, startInForegroundRequired) {
    //   const update = super.onUpdateNotificationAsync(session, startInForegroundRequired);
    //   update.addListener(() => { if (this.isPlaybackOngoing()) this.retryDeferredAnalysis(); }, mainExecutor);
    //   return update;
    // }
    // ```
    /** Lets media3 update its notification, then retries a deferred sweep once playback is ongoing. */
    @OptIn(UnstableApi::class)
    override fun onUpdateNotificationAsync(
        session: MediaSession,
        startInForegroundRequired: Boolean,
    ): ListenableFuture<Void?> {
        /** Media3's notification update, after which the foreground state is settled. */
        val update: ListenableFuture<Void?> = super.onUpdateNotificationAsync(session, startInForegroundRequired)
        // What:     `update.addListener({ if (isPlaybackOngoing()) retryDeferredAnalysis() }, mainExecutor)` runs the
        //           retry when media3's update finishes.
        // Why:      the foreground state is only known after media3's update completes, and playback in the
        //           foreground is an allowed moment to start the measuring service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // update.addListener(
        //   () => { if (this.isPlaybackOngoing()) this.retryDeferredAnalysis(); },
        //   ContextCompat.getMainExecutor(this),
        // );
        // ```
        update.addListener(
            {
                if (isPlaybackOngoing()) {
                    retryDeferredAnalysis()
                }
            },
            ContextCompat.getMainExecutor(this),
        )
        return update
    }

    /** Brings a media-button start into the foreground, then lets media3 handle the start command. */
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        /** Whether this start is a play key for a loaded track that does not play. */
        var loadedPlay: Boolean = false
        // What:     `promoteMediaButtonStart(service = this, ..., onLoadedPlay = { ... }) { ... }` enters the
        //           foreground when Android expects it; the last function in braces runs for a player without a track.
        //           The player comes from the session as media3's stable `Player`.
        // Why:      Android ends an app whose service was started for the foreground and did not enter it in time.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // promoteMediaButtonStart(this, intent, session?.player, () => { loadedPlay = true; }, () => {
        //   mediaButtonForegroundPromoted = true;
        // });
        // ```
        promoteMediaButtonStart(
            service = this,
            intent = intent,
            player = session?.player,
            onLoadedPlay = { loadedPlay = true },
        ) {
            mediaButtonForegroundPromoted = true
        }
        // What:     `super.onStartCommand(intent, flags, startId)` lets media3 handle the key event.
        // Why:      media3 owns the session dispatch and the foreground notification machinery.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const answer = super.onStartCommand(intent, flags, startId);
        // ```
        /** Media3's answer to Android about restarting the service. */
        val answer: Int = super.onStartCommand(intent, flags, startId)
        // What:     Takes the songs the activity left for this start, and empties the slot.
        // Why:      This service is exported, so an intent alone must not be able to name songs: only what this
        //           process's own activity put down is opened. The intent itself only carries the read grant.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (intent?.action === ACTION_OPEN_OUTSIDE) { const songs = OutsideHandOff.take(); if (songs) open(songs); }
        // ```
        if (intent?.action == ACTION_OPEN_OUTSIDE) {
            OutsideHandOff.take()?.let { addresses -> openFromOutside(addresses) }
        }
        if (loadedPlay) {
            updateNotificationAfterPlayKey()
        }
        return answer
    }

    // What:     `private fun updateNotificationAfterPlayKey()` waits until media3 has handled the key and asks it to
    //           post its notification again. `scope.launch { ... }` starts work that ends with the service;
    //           `delay(...)` waits without blocking.
    // Why:      when the player was refused the audio nothing changes in it, so media3 would post nothing and the
    //           service would stay in the foreground. media3 waits one double-tap time before it handles a play/pause
    //           key, in case a second press makes it a skip; two of them leave room for the handling itself.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private async updateNotificationAfterPlayKey() {
    //   await wait(2 * ViewConfiguration.getDoubleTapTimeout());
    //   this.triggerNotificationUpdate();
    // }
    // ```
    /** Has media3 post its notification again, in or out of the foreground, once it has handled a play key. */
    @OptIn(UnstableApi::class)
    private fun updateNotificationAfterPlayKey() {
        scope.launch {
            delay(PLAY_KEY_HANDLED_DOUBLE_TAPS * ViewConfiguration.getDoubleTapTimeout().toLong())
            triggerNotificationUpdate()
        }
    }

    // What:     `fun ensureLibraryLoaded() { ... }` declares a public (Kotlin default)
    //           method, block body, returning `Unit` (void).
    // Why:      Load the library and hand it to the brain, ONCE. Safe to call from both
    //           the headless self-load and the activity's post-grant signal; the
    //           `libraryLoaded` guard keeps it to a single load. A library is available at
    //           this point, so the charging-plus-idle peak sweep is enqueued here too
    //           (`PeakSweepScheduler.enqueue` is idempotent).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // ensureLibraryLoaded(): void { ... }
    // ```
    /**
     * Defines ensure library loaded behavior for this music-player component; the TypeScript-oriented notes
     * above explain its call shape and effects.
     */
    fun ensureLibraryLoaded() {
        // What:     `if (libraryLoaded) { return }` is an early-return guard: if the load
        //           already happened, exit (returning `Unit`).
        // Why:      Keep the load to a single run no matter how many callers ask.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.libraryLoaded) return;
        // ```
        // What:     While an opening is still being looked at, only note that a load was asked for.
        // Why:      A song from outside must sound without waiting for the person's own library, and the load
        //           would run beside it. When the opening turns out to hold no song, the load runs then.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (opening) { loadAskedFor = true; return; }
        // ```
        if (outsideOpening?.isActive == true) {
            loadAskedWhileOpening = true
            return
        }
        if (libraryLoaded) {
            // What:     `return` exits the method early (bare `return`, returning `Unit`).
            // Why:      Nothing more to do; the library is already (being) loaded.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // return;
            // ```
            return
        }
        // What:     `libraryLoaded = true` flips the one-time guard before starting work.
        // Why:      Mark the load as begun so a re-entrant call bails at the guard above.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.libraryLoaded = true;
        // ```
        libraryLoaded = true
        // The person's own folder is the library again, so no opened visit's cache stays beside it.
        OpenedSongsCache.clear()
        // What:     `PeakSweepScheduler.enqueue(this)` schedules the background true-peak
        //           sweep (idempotent: enqueuing twice is a no-op).
        // Why:      A library exists now, so the charging-plus-idle sweep can be queued.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PeakSweepScheduler.enqueue(this);
        // ```
        PeakSweepScheduler.enqueue(this)
        /** Whether this launch closes a saved folder with a sealed track to reopen. */
        val launchReopened: Boolean = SessionStore.hasStoredSealedSelection(this)
        if (launchReopened) {
            KeystoreNotices.launchFolderReopened()
        } else {
            KeystoreNotices.folderOpened()
        }
        // What:     `val read: StoredSessionRead = SessionStore.read(this)` reads the persisted session's plain
        //           values and
        //           its sealed selection bytes, synchronously on the main thread, without opening the sealed bytes.
        // Why:      the saved settings apply before any repaint, while the selection opens off the main thread so a
        //           locked cache neither blocks the main thread nor looks like a store with nothing saved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const read = SessionStore.read(this);
        // ```
        /** The saved session's plain values and sealed selection bytes. */
        val read: StoredSessionRead = SessionStore.read(this)
        /** Plain saved session values, whose selection is filled once the cache opens it. */
        val session: Session = read.session
        // What:     `controller.applySettings(session)` applies the saved playback mode to the
        //           controller NOW, before the load starts.
        // Why:      The controls are live during the streaming load, so the saved setting must
        //           be the baseline the user can override mid-load; applying it at the end
        //           would silently undo a mid-load change. Applying it early also makes the mode
        //           look correct from the first frame.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.controller.applySettings(session);
        // ```
        controller.applySettings(session)
        // What:     `controller.beginLoad()` tells the brain a load is in progress so the
        //           screen shows a loading notice instead of the empty-library message.
        // Why:      Avoid flashing "no music" while a (possibly slow) scan runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.controller.beginLoad();
        // ```
        controller.beginLoad()
        /** Request count at the start of this load; a later request is the person's newer choice. */
        val requestAtStart: Int = controller.requestNumber
        // What:     `loadJob?.cancel()` SAFE-CALLs `.cancel()` on the nullable `loadJob`:
        //           if a previous load coroutine is still running, cancel it; if `loadJob`
        //           is null, do nothing.
        // Why:      A newer load supersedes an older in-flight one, so we cancel the old
        //           Job first to avoid a stale result overwriting the new library.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadJob?.cancel();
        // ```
        // What:     `deferredSelectionJob?.cancel()` stops an older load's saved-selection wait.
        // Why:      a new load replaces the saved selection target.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.deferredSelectionJob?.cancel(); this.deferredSelectionJob = null;
        // ```
        deferredSelectionJob?.cancel()
        deferredSelectionJob = null
        backgroundWalkJob?.cancel()
        walkFinishedForSelection = false
        loadJob?.cancel()
        // What:     `loadJob = scope.launch { ... }` starts a new coroutine on `scope` and
        //           stores its `Job` handle in `loadJob`. `scope.launch { ... }` is the
        //           FIRE-AND-FORGET coroutine builder: it runs the trailing lambda
        //           asynchronously on the scope's (Main) thread and immediately returns a
        //           `Job` (it does NOT block or await here).
        // Why:      Do the source scan in the background while keeping a handle so a later
        //           load can cancel this one.
        // Gotcha:   `launch { }` returns immediately with a `Job`; the lambda runs later.
        //           It is NOT `await` (that would be `withContext`/`async { }.await()`).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadJob = launch(this.scope, async () => {
        //   const tracks = await LibrarySource.load(this);
        //   this.controller.openLibrary(tracks);
        //   console.info(`[${LOG_TAG}] PlaybackService loaded ${tracks.length} tracks`);
        // });
        // ```
        loadJob = launchLoad {
            // What:     `val sessionLoader = LibraryLoadSession(controller, read, openNow, awaitOpen)` holds the
            //           immediate non-waiting open and the later waiting restore for this library load.
            // Why:      the load finishes while the keystore is still locked, and a locked saved selection restores
            //           paused later when the cache opens it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const sessionLoader = new LibraryLoadSession(controller, read, openNow, awaitOpen);
            // ```
            /** Saved-selection helper for this library load. */
            val sessionLoader: LibraryLoadSession = LibraryLoadSession(
                controller = controller,
                read = read,
                openNow = { sealed ->
                    openSelectionNow(context = this@PlaybackService, sealed = sealed)
                },
                awaitOpen = { sealed ->
                    openSelectionAwaitingUnlock(context = this@PlaybackService, sealed = sealed)
                },
            )
            // What:     `val outcome = scanner.scan(source = { onBatch -> LibrarySource.load(this, onBatch) },
            //           publish = { built -> controller.reconcileBuilt(built, feedSearch = false) })`
            //           declares a read-only local `outcome` (a `ScanOutcome`) from the `suspend` `scan`.
            //           The `source` lambda runs the scan with `onBatch`, which receives the tracks found
            //           since the previous batch, in the order found and not sorted. The `publish` lambda
            //           is called on the main thread with a finished `BuiltLibrary`.
            // Why:      Stream the cold-start load without blocking the screen (D111): the scanner's
            //           ingest sorts, derives the pages and builds the Search index on its own thread,
            //           and the main thread only swaps in the finished library, so the user sees music
            //           almost immediately and a batch never costs a frame. Search is fed after the
            //           player shows each batch. `feedSearch = false` because the scanner feeds it.
            // Gotcha:   The callback is a SUSPENSION POINT on the scan thread; cancelling this load
            //           (a newer load supersedes it) surfaces there as a `CancellationException`,
            //           which the SAF source re-throws so the superseded scan stops emitting.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const outcome = await scanner.scan({
            //   source: (onBatch) => LibrarySource.load(this, onBatch),
            //   publish: (built) => this.controller.reconcileBuilt(built, false),
            // });
            // ```
            /** Tree URI of the held folder grant, or null when the library is the device-wide source. */
            val heldTree: Uri? = withContext(Dispatchers.IO) { LibraryRoot.heldRoot(this@PlaybackService) }
            // A chosen folder without its grant is not read, and nothing about it is restored or saved.
            if (heldTree == null && closedUnreadableFolder()) return@launchLoad
            // Named before the list arrives, so that opening this same folder meanwhile stops nothing.
            controller.listsFolder(heldTree?.toString())
            KeystoreNotices.folderListed(heldTree?.toString())
            // What:     `lastPlaces.awaiting = heldTree != null` marks the folder's place awaited, and
            //           `restoreLastPlace` starts that restore before the list's rows are built.
            // Why:      the place and the row building are two independent steps, so the last song stands with
            //           the first songs instead of waiting for every other row.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.lastPlaces.awaiting = heldTree !== null;
            // if (heldTree !== null) this.restoreLastPlace(heldTree, read, requestAtStart, launchReopened);
            // ```
            lastPlaces.awaiting = heldTree != null
            if (heldTree != null) {
                restoreLastPlace(heldTree, read, requestAtStart, launchReopened = launchReopened)
            }
            /** Tracks the media index lists for the held folder before any remembered difference, or null. */
            val rawIndexed: List<Track>? = if (heldTree == null) {
                null
            } else {
                LibrarySource.loadFromIndex(this@PlaybackService, heldTree)
            }
            // What:     `val indexed: List<Track>? = ... FolderIndexWalkOverlay.apply(...)` lays the folder's
            //           remembered index-versus-walk difference over the raw listing.
            // Why:      a launch in the same process still keeps the track only the last finished walk found.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const indexed = rawIndexed === null || heldTree === null ? null
            //   : FolderIndexWalkOverlay.apply(heldTree.toString(), rawIndexed);
            // ```
            /** Tracks the launch lists for the held folder with the remembered walk difference laid over it. */
            val indexed: List<Track>? = if (rawIndexed == null || heldTree == null) {
                null
            } else {
                FolderIndexWalkOverlay.apply(folderKey = heldTree.toString(), indexed = rawIndexed)
            }
            /**
             * Defines tracks value for this music-player component; the TypeScript-oriented notes above explain
             * its source and use.
             */
            // The list in the folder's file, when it stood in for an index that had nothing.
            var fromFile: List<Track>? = null
            // What:     `var listTookPlace: Boolean` is a changeable yes or no.
            // Why:      a list that replaced the walk's rows is installed without moving the screen.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // let listTookPlace = false;
            // ```
            /** Whether the file's list replaced rows of the walk. */
            var listTookPlace = false
            /** Watches for a change of the library while the scan runs. */
            val installs = ScanInstalls(controller)
            /** What the scan of the first list found. */
            val outcome: ScanOutcome = scanner.scan(
                source = { onBatch ->
                    if (indexed != null) {
                        onBatch(indexed)
                        FolderWalkResult(tracks = indexed, files = emptyList(), complete = true)
                    } else if (heldTree != null) {
                        /** When the first list was asked for, on the clock that runs while the device sleeps. */
                        val askedAt: Long = SystemClock.elapsedRealtime()
                        /** First list of a folder the media index has nothing for. */
                        val first: FirstListOfFolder = firstListOfFolder(
                            walkScope = scope,
                            fileList = MusicFolderProcessOwner.fileListOf(this@PlaybackService, heldTree),
                            walk = { shown -> LibrarySource.load(this@PlaybackService, shown) },
                            factsOfFile = { MusicFolderProcessOwner.fileFactsOf(this@PlaybackService, heldTree) },
                            unit = heldTree.toString(),
                            onBatch = onBatch,
                        )
                        Log.i(
                            LOG_TAG,
                            "first list of the folder: fromFile=${first.fromFile} " +
                                "tracks=${first.listing.tracks.size} ms=${SystemClock.elapsedRealtime() - askedAt}",
                        )
                        if (first.fromFile) {
                            fromFile = first.listing.tracks
                        }
                        listTookPlace = first.takesPlace
                        first.listing
                    } else {
                        LibrarySource.load(this@PlaybackService, onBatch)
                    }
                },
                publish = { built ->
                    // A list that takes the walk's place is installed once, whole.
                    if (indexed == null && !listTookPlace) {
                        installs.part { controller.reconcileBuilt(built, feedSearch = false, whole = false) }
                    }
                },
                replacesBatches = { listTookPlace },
            )
            /** The complete library built by the ingest, or null when the source and the ingest disagreed. */
            val final = outcome.final
            /** Whether the walk or listing that supplied the tracks was whole. */
            val complete: Boolean = outcome.complete
            /** The source's sorted list, with unlisted folders kept while the walk is incomplete. */
            val tracks: List<Track> = tracksAfterWalk(
                walked = outcome.returned,
                previous = controller.listedRows() ?: controller.libraryTracks(),
                complete = complete,
            )
            TruePeakGain.registerViews(
                this@PlaybackService,
                tracks,
                walkFollows = indexed != null || fromFile != null,
            )
            // What:     `val result = controller.finishLoad(tracks, session)` declares a read-only
            //           `FinishLoadResult` local. `finishLoad` runs the terminal step: it keeps a
            //           mid-load tap if one happened, otherwise reselects the saved track at the
            //           saved position, and reports WHICH path it took. `session` is the one read
            //           up front (captured from the enclosing scope), never re-read here.
            // Why:      Finalize the streamed load with the authoritative full list, and learn
            //           which path ran so we can persist correctly.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const result = this.controller.finishLoad(tracks, session);
            // ```
            // What:     `val resolved: SessionForLoad = withContext(Dispatchers.IO) { sessionLoader.resolveNow() }`
            //           resolves the saved selection without waiting for the keystore.
            // Why:      the library load finishes and sessionRestored flips even while an unreachable keystore
            //           retries or a keystore call never returns; a locked selection is restored after the load.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const resolved = read.sealedSelection === null ? { session, selectionLocked: false,
            //   selectionUnusable: false } : await io(() => sessionLoader.resolveNow());
            // selectionStayedLocked = resolved.selectionLocked;
            // ```
            /** Session to restore, with whether its selection stayed locked or could not be opened. */
            // With a chosen folder the selection follows once the folder answered (see `restoreLastPlace`), so
            // the list never waits for it and the key store is not asked here.
            val resolved: SessionForLoad = if (heldTree != null) {
                SessionForLoad(
                    session = session.copy(selected = null, selectedDisplay = null),
                    selectionLocked = false,
                    selectionUnusable = false,
                )
            } else if (read.sealedSelection != null) {
                withContext(Dispatchers.IO) { sessionLoader.resolveNow() }
            } else {
                SessionForLoad(
                    session = session,
                    selectionLocked = false,
                    selectionUnusable = false,
                )
            }
            selectionStayedLocked = resolved.selectionLocked
            if (resolved.selectionLocked) {
                Log.w(LOG_TAG, "library load found the cache locked; keeping the stored selection")
            } else if (resolved.selectionUnusable) {
                Log.i(LOG_TAG, "library load found no unlocked cache opening the stored selection")
            }
            /** Saved session whose selection is filled when the cache opened it. */
            val loadSession: Session = resolved.session
            /**
             * Defines result value for this music-player component; the TypeScript-oriented notes above explain
             * its source and use.
             */
            val result = try {
                if (!complete && tracks.isEmpty()) {
                    controller.libraryLoadFailed()
                    null
                } else {
                    // A load that another got between keeps what plays, as after a track tapped while it ran.
                    /** Which way the load ended. */
                    var ended: FinishLoadResult = FinishLoadResult.KeptUserSelectionDuringLoad
                    /** Whether the whole list was installed. */
                    val installed: Boolean = installs.whole(tracks) {
                        // What:     `fun install()` is a function inside this block, which assigns `ended`.
                        // Why:      it runs with or without the looked-at row being kept.
                        //
                        // In TS you'd write (pseudocode):
                        // ```ts
                        // const install = (): void => { ended = ...; };
                        // ```
                        /** Installs the whole list. */
                        fun install() {
                            ended = if (complete && final != null) {
                                controller.finishBuilt(final.built, loadSession, feedSearch = false)
                            } else {
                                controller.finishLoad(tracks, loadSession)
                            }
                        }
                        if (listTookPlace) controller.keepingTheLookedAtRow(::install) else install()
                    }
                    if (installed && complete && final != null) {
                        outcome.complete()
                    }
                    ended
                }
            } finally {
                outcome.close()
            }
            // What:     `sessionRestored = true` flips the save gate AFTER `finishLoad` returns.
            // Why:      Until now `saveSession` was a no-op (protecting the saved session). On the
            //           no-tap path a seek made while the load is still opening is recorded in the
            //           pending load, and `positionSec` reads that pending seek back, so flipping the
            //           flag here (without saving on that path) lets the next ordinary save record
            //           the restored position.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.sessionRestored = true;
            // ```
            // Set before the first save can run, so that no save removes the selection that is still awaited.
            sessionRestored = true
            // What:     `if (result == FinishLoadResult.KeptUserSelectionDuringLoad) { saveSession() }`
            //           saves immediately ONLY on the kept-tap path. `==` is value equality on the
            //           enum tag; `FinishLoadResult.KeptUserSelectionDuringLoad` reads the named
            //           enum constant.
            // Why:      A mid-load tap has been playing for seconds, so its position is already
            //           real and safe to persist at once; the no-tap path deliberately does NOT
            //           save here, because the restored position is recorded on the next ordinary save.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (result === "KeptUserSelectionDuringLoad") this.saveSession();
            // ```
            if (result == FinishLoadResult.KeptUserSelectionDuringLoad) {
                saveSession()
            }
            // With no chosen folder the app's sealed name is the only record, so what kept it shut is final here.
            if (launchReopened && controller.lastTrackStayedSealed(resolved.selectionUnusable, requestAtStart)) {
                KeystoreNotices.lastTrackStayedSealed()
            }
            // What:     `if (resolved.selectionLocked) { deferredSelectionJob = scope.launch { ... } }` waits for the
            //           locked saved selection off the load path.
            // Why:      the load is already finished and saved; a later unlock restores the saved track paused unless
            //           a person or the session chose or played something meanwhile.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (resolved.selectionLocked) {
            //   this.deferredSelectionJob = this.scope.launch(async () => {
            //     const restored = await sessionLoader.restoreWhenUnlocked();
            //     if (restored.open.kind !== "locked") this.selectionStayedLocked = false;
            //     /* log opened/restored or skipped, locked kept, unusable */
            //   });
            // }
            // ```
            if (resolved.selectionLocked) {
                deferredSelectionJob = scope.launch {
                    /** Result of waiting for the locked saved selection and restoring it when it opens. */
                    val restored: DeferredSelectionRestore = sessionLoader.restoreWhenUnlocked()
                    if (restored.open !is SelectionOpen.Locked) {
                        selectionStayedLocked = false
                    }
                    when (restored.open) {
                        is SelectionOpen.Opened -> {
                            // What:     `val waitingForWalk: Boolean = controller.hasPendingSavedSelection()` asks
                            //           whether the opened saved track still waits for the unseen folder walk.
                            // Why:      an opened track the library lacks is restored when the walk lists it, and
                            //           dropped once the finished walk did not list it.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const waitingForWalk = this.controller.hasPendingSavedSelection();
                            // ```
                            /** Whether the opened saved track still waits for the folder walk. */
                            val waitingForWalk: Boolean = controller.hasPendingSavedSelection()
                            // What:     `val droppedAfterWalk: Boolean = waitingForWalk && walkFinishedForSelection`
                            //           tells a wait the finished walk did not satisfy.
                            // Why:      the walk is the final word on a track the index lacked, so no wait outlives it.
                            //
                            // In TS you'd write (pseudocode):
                            // ```ts
                            // const droppedAfterWalk = waitingForWalk && this.walkFinishedForSelection;
                            // ```
                            /** Whether the finished folder walk did not list the waiting saved track. */
                            val droppedAfterWalk: Boolean = waitingForWalk && walkFinishedForSelection
                            if (droppedAfterWalk) {
                                controller.finishPendingSavedSelectionAfterWalk()
                            }
                            when {
                                restored.restored -> {
                                    Log.i(LOG_TAG, "library load restored the saved track after the cache unlocked")
                                }
                                droppedAfterWalk -> {
                                    Log.i(
                                        LOG_TAG,
                                        "library load dropped the saved track because the folder walk did not list it",
                                    )
                                }
                                waitingForWalk -> {
                                    Log.i(LOG_TAG, "library load waits for the folder walk to list the saved track")
                                }
                                else -> {
                                    Log.i(LOG_TAG, "library load skipped the saved track because a newer choice exists")
                                }
                            }
                        }
                        SelectionOpen.Locked -> {
                            Log.i(LOG_TAG, "library load kept the stored selection because the cache stayed locked")
                        }
                        SelectionOpen.Unusable -> {
                            Log.i(LOG_TAG, "library load found no unlocked cache opening the stored selection")
                        }
                    }
                    /** Whether the wait ended with the stored name still shut. */
                    val stayedSealed: Boolean = restored.open !is SelectionOpen.Opened
                    if (launchReopened && controller.lastTrackStayedSealed(stayedSealed, requestAtStart)) {
                        KeystoreNotices.lastTrackStayedSealed()
                    }
                }
            }
            // What:     `Log.i(LOG_TAG, "PlaybackService streamed ${tracks.size} tracks ($result)")`
            //           logs the final count and which terminal path ran (`$result` interpolates
            //           the enum tag's name).
            // Why:      Record the streamed load and outcome for on-device verification.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info(`[${LOG_TAG}] PlaybackService streamed ${tracks.length} tracks (${result})`);
            // ```
            Log.i(LOG_TAG, "PlaybackService streamed ${tracks.size} tracks ($result)")
            if (rawIndexed != null && heldTree != null) {
                startBackgroundWalk(heldTree, rawIndexed)
            } else if (fromFile != null && heldTree != null) {
                // The list from the folder's file is followed by a walk, as an index listing is.
                startBackgroundWalk(heldTree, tracks, fromIndex = false)
            } else {
                // No walk follows, so a track the listing lacks is gone.
                walkFinishedForSelection = complete
                if (complete) controller.finishPendingSavedSelectionAfterWalk()
                analyzeNewTracks()
            }
            // What:     Tells once that the music comes from Android's media library.
            // Why:      Nothing can be kept beside the music without a chosen folder, which people may not know.
            //           An empty listing says nothing: the permission for the media library may still be missing.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (heldTree === null && tracks.length > 0) musicFolderProcessOwner.mediaLibraryOpened(this);
            // ```
            if (heldTree == null && tracks.isNotEmpty()) {
                MusicFolderProcessOwner.mediaLibraryOpened(this@PlaybackService)
            }
        }
    }

    /**
     * What:     The opening of handed songs that is under way, and whether a library load was asked for
     *           meanwhile. `Job?` is a handle to a running coroutine, or null.
     * Why:      A newer opening or a chosen folder ends the older one.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * let outsideOpening: Job | null = null; let loadAskedWhileOpening = false;
     * ```
     */
    private var outsideOpening: Job? = null

    /** Whether [ensureLibraryLoaded] was asked while [outsideOpening] ran; see there. */
    private var loadAskedWhileOpening: Boolean = false

    /**
     * What:     Opens songs another app handed over. When none of them is a song, nothing changes, and a
     *           library load that waited runs now.
     * Why:      The activity calls this through its binder or through a start of the service.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function openFromOutside(addresses: Uri[]): void
     * ```
     */
    fun openFromOutside(addresses: List<Uri>) {
        outsideOpening?.cancel()
        outsideOpening = scope.launch {
            // A player that never loaded its library has not read the stored mode either.
            if (!libraryLoaded) {
                controller.applySettings(SessionStore.read(this@PlaybackService).session)
            }
            /** This opening. */
            val opening: OutsideOpening = OutsideOpening(
                context = this@PlaybackService,
                controller = controller,
                leaveOwnFolder = ::leaveOwnFolder,
                listed = { analyzeNewTracks() },
                registerLevels = { tracks -> registerOpenedLevels(this@PlaybackService, tracks) },
            )
            /** Whether any address was a song. */
            val opened: Boolean = opening.open(addresses)
            if (opened && controller.visit?.folder == null) {
                analyzeNewTracks()
            }
            outsideOpening = null
            if (!opened && loadAskedWhileOpening) {
                ensureLibraryLoaded()
            }
            loadAskedWhileOpening = false
        }
    }

    /**
     * What:     Saves the place in the person's own folder once, and stops whatever is still loading it.
     * Why:      Everything saved after this moment belongs to the visit, and a load that finished later would
     *           replace the songs.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * function leaveOwnFolder(): void
     * ```
     */
    private fun leaveOwnFolder() {
        if (controller.visit == null) {
            saveSession(leavingFront = true)
        }
        loadJob?.cancel()
        backgroundWalkJob?.cancel()
        deferredSelectionJob?.cancel()
        deferredSelectionJob = null
        libraryLoaded = true
    }

    // What:     `fun reloadFromRoot(treeUri: Uri) { ... }` declares a public method taking
    //           a tree `Uri`, block body, returning `Unit`.
    // Why:      Replace the library with a just-picked folder's contents, OVERRIDING the
    //           one-shot `libraryLoaded` guard because an explicit re-pick is meant to
    //           supersede whatever loaded first.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // reloadFromRoot(treeUri: Uri): void { ... }
    // ```
    /**
     * Defines reload from root behavior for this music-player component; the TypeScript-oriented notes above
     * explain its call shape and effects.
     */
    fun reloadFromRoot(treeUri: Uri) {
        KeystoreNotices.folderOpened()
        // What:     `libraryLoaded = true` sets the guard (an explicit re-pick is also a
        //           "load has happened").
        // Why:      Mark a load as active; unlike `ensureLibraryLoaded` there is no early
        //           guard here because a re-pick intentionally supersedes.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.libraryLoaded = true;
        // ```
        libraryLoaded = true
        // What:     `selectionStayedLocked = false` clears the locked-cache guard for the newly picked folder.
        // Why:      a folder pick has no saved selection to keep, and the controller's new state may be saved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // selectionStayedLocked = false;
        // ```
        // Leaving a folder stops its playback: its place is written while its library may still be open.
        saveSession(leavingFront = true)
        // What:     A chosen folder ends a visit and an opening that is still under way.
        // Why:      From here on the list is the person's own again, and its place is saved.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // opening?.cancel(); controller.visit = null;
        // ```
        outsideOpening?.cancel()
        controller.visit = null
        OpenedSongsCache.clear()
        /** The app's own storage before the other folder's load can change it. */
        val read: StoredSessionRead = SessionStore.read(this)
        lastPlaces.awaiting = true
        selectionStayedLocked = false
        deferredSelectionJob?.cancel()
        deferredSelectionJob = null
        backgroundWalkJob?.cancel()
        walkFinishedForSelection = false
        controller.finishPendingSavedSelectionAfterWalk()
        // Another folder stops the old one's track and drops its list now; the same folder again keeps what plays.
        /** Whether the picked folder is another than the shown one. */
        val anotherFolder: Boolean = controller.openFolder(treeUri.toString())
        KeystoreNotices.folderListed(treeUri.toString())
        // With no list on screen there is nothing to hold back for: the new one grows batch by batch.
        /** Whether batches of the walk are shown as they come. */
        val showsBatches: Boolean = anotherFolder || controller.uiState.queueSize == 0
        watchGrantedTree()
        // The picked folder's library replaces the one open before; it returns at once.
        MusicFolderProcessOwner.followRememberedFolder(this)
        // What:     `PeakSweepScheduler.enqueue(this)` schedules the background peak sweep
        //           (idempotent).
        // Why:      A new library exists, so re-ensure the sweep is queued.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // PeakSweepScheduler.enqueue(this);
        // ```
        PeakSweepScheduler.enqueue(this)
        // What:     `controller.beginLoad()` marks the load in-progress for the UI.
        // Why:      Show the loading notice while the folder scan runs.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.controller.beginLoad();
        // ```
        controller.beginLoad()
        /** Request count at the start of this load; a later request is the person's newer choice. */
        val requestAtStart: Int = controller.requestNumber
        // What:     `loadJob?.cancel()` safe-calls cancel on any in-flight load Job.
        // Why:      The re-pick supersedes any running load; cancel it so its result cannot
        //           overwrite the chosen folder.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadJob?.cancel();
        // ```
        loadJob?.cancel()
        // What:     `restoreLastPlace(treeUri, read, requestAtStart)` starts the folder's place restore before the
        //           picked folder's rows are read.
        // Why:      the last song and its place do not wait for the picked list's other rows.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.restoreLastPlace(treeUri, read, requestAtStart);
        // ```
        restoreLastPlace(treeUri, read, requestAtStart)
        // What:     `loadJob = scope.launch { ... }` starts a new background coroutine and
        //           stores its `Job` (see the same pattern in `ensureLibraryLoaded`).
        // Why:      Scan the picked folder off the UI thread, with a cancelable handle.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadJob = launch(this.scope, async () => {
        //   const tracks = await LibrarySource.scanRoot(this, treeUri);
        //   this.controller.openLibrary(tracks);
        //   console.info(`[${LOG_TAG}] PlaybackService loaded ${tracks.length} tracks from picked folder`);
        // });
        // ```
        loadJob = launchLoad {
            // What:     `val tracks = LibrarySource.scanRoot(this@PlaybackService, treeUri)`
            //           declares `tracks` (inferred `List<Track>`) from the `suspend` call
            //           `scanRoot`, scanning the picked tree. `this@PlaybackService` is
            //           qualified `this` (the service, not the coroutine receiver).
            // Why:      Fetch the chosen folder's tracks off the UI thread.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tracks = await LibrarySource.scanRoot(this, treeUri);
            // ```
            /** Tracks the media index lists for the picked folder before any remembered difference, or null. */
            val rawIndexed: List<Track>? = LibrarySource.loadFromIndex(this@PlaybackService, treeUri)
            // What:     `val indexed: List<Track>? = ... FolderIndexWalkOverlay.apply(...)` lays the picked folder's
            //           remembered difference over its index listing.
            // Why:      picking the same folder again in one process keeps what its last finished walk established.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const indexed = rawIndexed === null ? null
            //   : FolderIndexWalkOverlay.apply(treeUri.toString(), rawIndexed);
            // ```
            /** Tracks the picked folder lists with its remembered walk difference laid over the index rows. */
            val indexed: List<Track>? = if (rawIndexed == null) {
                null
            } else {
                FolderIndexWalkOverlay.apply(folderKey = treeUri.toString(), indexed = rawIndexed)
            }
            // A folder that is listed and has no index listing is walked against its list, with no scan beside it.
            /** The list of this folder, or null when there is none to compare a walk with. */
            val listed: List<Track>? = if (indexed == null && !showsBatches) controller.listedRows() else null
            if (listed != null) {
                walkListedFolder(treeUri = treeUri, listed = listed)
                return@launchLoad
            }
            /** Watches for a change of the library while the scan runs. */
            val installs = ScanInstalls(controller)
            /**
             * Defines tracks value for this music-player component; the TypeScript-oriented notes above explain
             * its source and use.
             */
            val outcome: ScanOutcome = scanner.scan(
                source = { onBatch ->
                    if (indexed != null) {
                        onBatch(indexed)
                        FolderWalkResult(tracks = indexed, files = emptyList(), complete = true)
                    } else {
                        LibrarySource.scanRoot(this@PlaybackService, treeUri, onBatch)
                    }
                },
                publish = { built ->
                    // A folder read again keeps its whole list until the new one is whole.
                    if (indexed == null && showsBatches) {
                        installs.part { controller.openBuilt(built, feedSearch = false, whole = false) }
                    }
                },
            )
            /** Whether the picked folder's walk listed every folder. */
            val complete: Boolean = outcome.complete
            /** Previous tracks that belonged to this same picked folder, kept when its walk is incomplete. */
            val previousInFolder: List<Track> = if (complete) {
                // A whole walk keeps none of them, so none is gathered.
                emptyList()
            } else {
                controller.listedRows()?.packedRows()?.let { listed -> rowsOfUnit(listed, treeUri.toString()) }
                    ?: controller.libraryTracks().filter { track -> track.uri.startsWith("$treeUri/") }
            }
            /** The picked folder's tracks, with unlisted folders kept while the walk is incomplete. */
            val tracks: List<Track> = tracksAfterWalk(
                walked = outcome.returned,
                previous = previousInFolder,
                complete = complete,
            )
            TruePeakGain.registerViews(this@PlaybackService, tracks, walkFollows = indexed != null)
            // What:     `sessionRestored = true` flips the save gate just BEFORE delivering the
            //           picked folder.
            // Why:      A folder pick has no saved session to read first; flipping before
            //           `openLibrary` lets its repaint persist normally, so a first-run user who
            //           picks a folder actually saves a session (without this, `saveSession` would
            //           stay a no-op forever on the folder-pick path). This is why it is safe here
            //           but NOT on the cold-start path, where flipping before the saved session is
            //           read would let a repaint save the defaults over it.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.sessionRestored = true;
            // ```
            sessionRestored = true
            // What:     `controller.openLibrary(tracks)` hands the picked folder's tracks to
            //           the brain.
            // Why:      Deliver the re-pick result to the brain/UI.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // this.controller.openLibrary(tracks);
            // ```
            /** The complete library built by the ingest, or null when the source and the ingest disagreed. */
            val final = outcome.final
            try {
                if (!complete && tracks.isEmpty()) {
                    controller.libraryLoadFailed()
                } else {
                    /** Whether the whole list was installed. */
                    val installed: Boolean = installs.whole(tracks) {
                        if (complete && final != null) {
                            controller.openBuilt(final.built, feedSearch = false)
                        } else {
                            controller.openLibrary(tracks)
                        }
                    }
                    if (installed && complete && final != null) {
                        outcome.complete()
                    }
                }
            } finally {
                outcome.close()
            }
            // What:     `Log.i(LOG_TAG, "PlaybackService loaded ${tracks.size} tracks from picked folder")`
            //           logs the picked-folder load count.
            // Why:      Record the re-pick load for verification.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info(`[${LOG_TAG}] PlaybackService loaded ${tracks.length} tracks from picked folder`);
            // ```
            Log.i(LOG_TAG, "PlaybackService loaded ${tracks.size} tracks from picked folder")
            if (rawIndexed != null) {
                startBackgroundWalk(treeUri, rawIndexed)
            } else {
                // No walk follows, so a track the listing lacks is gone.
                walkFinishedForSelection = complete
                if (complete) controller.finishPendingSavedSelectionAfterWalk()
                analyzeNewTracks()
            }
        }
    }

    // What:     `fun rescan() { ... }` declares a public method, no params, `Unit` return,
    //           block body. The LIVE-UPDATE entry point (the desktop "Rescan" analog).
    // Why:      Called when the app returns to the foreground: re-resolve the current source
    //           and reconcile the queue, preserving the playing track. Two guards make it
    //           safe: it does nothing before the first load, and it does NOTHING WHILE A LOAD
    //           IS IN FLIGHT, so a foreground arriving during the cold-start restore does not
    //           cancel that restore (the in-flight load already yields fresh state).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rescan(): void {
    //   if (!this.libraryLoaded) return;
    //   if (this.loadJob?.isActive) return;
    //   this.loadJob = launch(this.scope, async () => {
    //     this.controller.reconcileLibrary(await LibrarySource.load(this));
    //   });
    // }
    // ```
    /**
     * Closes the library when the chosen folder's access was taken away, and answers whether it was.
     *
     * The session is saved first and not again until a load has restored it, so the place stays. Nothing about the
     * folder's files is concluded. Called on the main thread from a library load, which then ends.
     *
     * In TS you'd write (pseudocode):
     * ```ts
     * async closedUnreadableFolder(): Promise<boolean>
     * ```
     */
    private suspend fun closedUnreadableFolder(): Boolean {
        // What:     `?: return false` leaves when the folder's access was not taken away.
        // Why:      The load goes on then.
        withContext(Dispatchers.IO) { LibraryRoot.folderAccessTaken(this@PlaybackService) } ?: return false
        Log.w(LOG_TAG, "the chosen folder may not be read any more; its library closes")
        saveSession(leavingFront = true)
        // What:     Both flags fall back to their values from before the first load.
        // Why:      No empty session is saved over the stored one, and the folder's return loads afresh.
        sessionRestored = false
        libraryLoaded = false
        // No chosen folder is open from here, so nothing said for the closed one stays.
        KeystoreNotices.folderListed(null)
        deferredSelectionJob?.cancel()
        deferredSelectionJob = null
        backgroundWalkJob?.cancel()
        walkFinishedForSelection = false
        controller.closeLibrary()
        watchGrantedTree()
        MusicFolderProcessOwner.followRememberedFolder(this)
        return true
    }

    /**
     * Defines rescan behavior for this music-player component; the TypeScript-oriented notes above explain its
     * call shape and effects.
     */
    private fun rescanNow() {
        // What:     `if (!libraryLoaded) return` bails before the first load.
        // Why:      Nothing to reconcile until a library has been loaded; the first load is
        //           `ensureLibraryLoaded`'s job, not a rescan's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.libraryLoaded) return;
        // ```
        if (!libraryLoaded) return
        // A track that waits for its card must not be taken for one that left the library; the return lists anew.
        if (controller.waitsForAVolume()) return
        // What:     During a visit a rescan lists the visited folder, or nothing when the songs have none.
        // Why:      A rescan of the person's own folder would put its tracks in the place of the opened songs
        //           and stop them (seen on the emulator).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (controller.visit) { if (!busy) relistVisit(); return; }
        // ```
        if (controller.visit != null) {
            if (loadJob?.isActive != true && outsideOpening?.isActive != true) {
                loadJob = launchLoad { relistVisit(this@PlaybackService, controller) }
            }
            return
        }
        // A lost grant or another folder is followed here; it returns at once.
        MusicFolderProcessOwner.followRememberedFolder(this)
        // What:     `if (loadJob?.isActive == true) return` bails when a load/reload/restore (or
        //           a prior rescan) is still running. `loadJob?.isActive` is the coroutine's
        //           live flag (true from `launch` until completion), null-safe via `?.`.
        // Why:      CRITICAL: the cold-start `ensureLibraryLoaded` launches the restore, then a
        //           foreground bind fires `rescan`; without this guard `rescan` would cancel the
        //           restore mid-scan and reconcile with `loadedUri == null`, clearing the
        //           restored selection. The in-flight load already produces fresh state, so
        //           skipping is correct (also de-dupes rapid double-foregrounds).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.loadJob?.isActive) return;
        // ```
        if (loadJob?.isActive == true) return
        // What:     `loadJob = scope.launch { ... }` runs the reconcile off the UI thread,
        //           keeping the `Job` handle. Inside: scan the source, then reconcile.
        // Why:      Re-derive the queue from disk now and reconcile it, preserving playback.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.loadJob = launch(this.scope, async () => { ... });
        // ```
        backgroundWalkJob?.cancel()
        loadJob = launchLoad {
            /** The library as the rescan begins: what leaves it while the listing is read stays gone. */
            val since: LibraryAsItWas = controller.libraryWhenScanBegan()
            // What:     `val tracks = LibrarySource.load(this@PlaybackService)` re-resolves the
            //           CURRENT source (held SAF root, else MediaStore) and scans it.
            // Why:      The live state of the source on this foreground.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const tracks = await LibrarySource.load(this);
            // ```
            /** Tree URI of the held folder grant, or null when the library is the device-wide source. */
            val heldTree: Uri? = withContext(Dispatchers.IO) { LibraryRoot.heldRoot(this@PlaybackService) }
            // Access taken away in Android's settings shows here, when the app comes back to the front.
            if (heldTree == null && closedUnreadableFolder()) return@launchLoad
            /** Tracks the media index lists for the held folder before any remembered difference, or null. */
            val rawIndexed: List<Track>? = if (heldTree == null) {
                null
            } else {
                LibrarySource.loadFromIndex(this@PlaybackService, heldTree)
            }
            // What:     `val indexed: List<Track>? = ... FolderIndexWalkOverlay.apply(...)` lays the folder's
            //           remembered difference over the fresh index listing.
            // Why:      a return to the front with an unchanged library then lists exactly the tracks the last
            //           finished walk left, so nothing on screen, in the queue or on disk changes.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const indexed = rawIndexed === null || heldTree === null ? null
            //   : FolderIndexWalkOverlay.apply(heldTree.toString(), rawIndexed);
            // ```
            /** Tracks the index lists for the held folder with the remembered walk difference laid over it. */
            val indexed: List<Track>? = if (rawIndexed == null || heldTree == null) {
                null
            } else {
                FolderIndexWalkOverlay.apply(folderKey = heldTree.toString(), indexed = rawIndexed)
            }
            /**
             * Defines tracks value for this music-player component; the TypeScript-oriented notes above explain
             * its source and use.
             */
            /** Result of this rescan's walk or listing, with whether every folder was listed. */
            val loaded: FolderWalkResult = if (indexed != null) {
                FolderWalkResult(tracks = indexed, files = emptyList(), complete = true)
            } else {
                LibrarySource.load(this@PlaybackService, listed = controller.listedRows())
            }
            /** Tracks to show, keeping unlisted folders when the walk was not whole. */
            val tracks: List<Track> = joinedAround(
                installed = { controller.urisSnapshot() },
                join = { loaded.tracksKeepingMissing(controller.listedRows() ?: controller.libraryTracks()) },
            ) { tracks ->
                if (loaded.complete || tracks.isNotEmpty()) {
                    TruePeakGain.registerViews(this@PlaybackService, tracks, walkFollows = indexed != null)
                }
            }
            if (!loaded.complete && tracks.isEmpty()) {
                controller.libraryLoadFailed()
            } else {
                controller.reconcileFromScan(tracks, since = since)
            }
            // What:     `Log.i(...)` records the reconcile count for verification.
            // Why:      Trace the live-update path.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // console.info(`[${LOG_TAG}] PlaybackService reconciled ${tracks.length} tracks (live update)`);
            // ```
            Log.i(LOG_TAG, "PlaybackService reconciled ${tracks.size} tracks (live update)")
            if (rawIndexed != null && heldTree != null) {
                // What:     `val markNow: MediaStoreMark? = withContext(Dispatchers.IO) { ... }` reads the media index
                //           version and generation of the held folder's volume after the listing.
                // Why:      the gate compares both against the last finished walk before leaving a walk out.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const markNow = await io(() => FolderIndexSource.mediaStoreMarkOf(this, heldTree));
                // ```
                /** Media index mark read after this listing, or null when it cannot be read. */
                val markNow: MediaStoreMark? = withContext(Dispatchers.IO) {
                    FolderIndexSource.mediaStoreMarkOf(this@PlaybackService, heldTree)
                }
                // What:     `val walkNeeded: Boolean = markNow == null || FolderWalkGate.needsWalk(...)` asks
                //           whether the index mark or the folder's observer reported a change since the last finished
                //           walk.
                // Why:      the folder walk is left out only when both are unchanged and the release has the mark.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // const walkNeeded = markNow === null || FolderWalkGate.needsWalk(
                //   heldTree.toString(), markNow, this.folderChangeCount);
                // ```
                /** Whether this return to the front still needs the unseen folder walk. */
                val walkNeeded: Boolean = markNow == null ||
                    FolderWalkGate.needsWalk(
                        folderKey = heldTree.toString(),
                        mark = markNow,
                        folderChanges = folderChangeCount,
                    )
                if (walkNeeded) {
                    startBackgroundWalk(heldTree, rawIndexed)
                } else {
                    Log.i(LOG_TAG, "the media index and the granted folder are unchanged; the folder walk is left out")
                    // What:     `TruePeakGain.walkEnded(heldTree.toString())` ends the wait this listing began.
                    // Why:      The listing was registered as one a walk follows, and an earlier walk of this
                    //           process has already brought every time the folder has.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // TruePeakGain.walkEnded(heldTree.toString());
                    // ```
                    TruePeakGain.walkEnded(heldTree.toString())
                    analyzeNewTracks()
                }
            } else {
                if (loaded.complete) controller.finishPendingSavedSelectionAfterWalk()
                analyzeNewTracks()
            }
        }
    }

    // What:     `fun rescan()` asks for a rescan of the current source, debounced.
    // Why:      D113: the library follows the disk without a user action. The app returning to the front, a change of
    //           the
    //           system audio index and the service connecting all call this; a burst of signals becomes one rescan a
    //           moment after the last one, and a signal during a load is remembered and answered when the load ends.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // rescan(): void { clearTimeout(this.timer); this.timer = setTimeout(() => { if (plan.signal()) this.rescanNow();
    // }, 1500); }
    // ```
    /**
     * Reads the held folder grant off the main thread and moves the folder observer to its children, or removes the
     * observer when no folder is granted.
     */
    fun watchGrantedTree() {
        scope.launch {
            /** The held grant, read where disk access is allowed. */
            val root: Uri? = withContext(Dispatchers.IO) { LibraryRoot.heldRoot(this@PlaybackService) }
            grantedTree = root
            /** Children of the granted folder's root document, or null without a grant. */
            val children: Uri? = root?.let { tree ->
                DocumentsContract.buildChildDocumentsUriUsingTree(tree, DocumentsContract.getTreeDocumentId(tree))
            }
            if (children == watchedChildren) {
                return@launch
            }
            contentResolver.unregisterContentObserver(treeObserver)
            watchedChildren = children
            if (children != null) {
                contentResolver.registerContentObserver(children, true, treeObserver)
                Log.i(LOG_TAG, "watching the granted folder $children")
            }
        }
    }

    /** Asks for a rescan because the app returned to the front or the activity bound again (D113). */
    fun rescanOnForeground() {
        // What:     `retryDeferredAnalysis()` retries a sweep refused while the app was in the background.
        // Why:      the app coming to the front is an allowed moment to start the measuring foreground service.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.retryDeferredAnalysis();
        // ```
        retryDeferredAnalysis()
        if (rescanPlan.foreground(libraryLoaded = libraryLoaded)) {
            Log.i(LOG_TAG, "the app is in front; a rescan follows")
            rescan()
        }
    }

    /** Schedules one rescan after the signals of the last moment have settled. */
    fun rescan() {
        handler.removeCallbacks(rescanRunnable)
        handler.postDelayed(rescanRunnable, RESCAN_DEBOUNCE_MS)
    }

    // What:     `private fun launchLoad(block)` starts a library load or rescan and tells the rescan plan when it ends.
    // Why:      Every load goes through here, so a change signal that arrived during any of them is answered once the
    //           load finishes.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private launchLoad(block: () => Promise<void>): Job { plan.loadStarted(); const job = run(block);
    // job.finally(...); return job; }
    // ```
    /** Launches [block] as the current load and, when it ends, rescans once more if a signal was owed. */
    private fun launchLoad(block: suspend CoroutineScope.() -> Unit): Job {
        rescanPlan.loadStarted()
        /** The load or rescan that runs [block]. */
        val job: Job = scope.launch {
            try {
                block()
            } catch (cancellation: CancellationException) {
                throw cancellation
            } catch (expected: Exception) {
                Log.w(LOG_TAG, "library load failed", expected)
                controller.libraryLoadFailed()
            }
        }
        job.invokeOnCompletion {
            handler.post {
                if (rescanPlan.loadFinished()) {
                    Log.i(LOG_TAG, "a change arrived during the load; rescanning once more")
                    rescan()
                }
            }
        }
        return job
    }

    // What:     `private fun readArtistTag(uri: String)` reads the artist tag of a loaded track off the main thread and
    //           hands it to the controller, which republishes the media session.
    // Why:      The media notification shows an artist line when tags exist; reading a tag opens the file, which must
    //           not block the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private async readArtistTag(uri: string) { controller.setTrackArtist(uri, await TrackTags.artistOf(this, uri)); }
    // ```
    /** Reads the artist tag of [uri] on the I/O dispatcher and gives it to the controller on the main thread. */
    private fun readArtistTag(uri: String) {
        scope.launch {
            /** The artist tag, or null when the file has none. */
            val artist: String? = withContext(Dispatchers.IO) { TrackTags.artistOf(this@PlaybackService, uri) }
            controller.setTrackArtist(uri, artist)
        }
    }

    // What:     `private fun analyzeNewTracks()` starts the true-peak analysis when the library holds tracks it has not
    //           looked at.
    // Why:      M9: the analysis used to start once, for the first full index; files added later never got a peak.
    //           Every
    //           completed load or rescan asks now, and the analysis service starts only for tracks it has not seen.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // private analyzeNewTracks(): void { void PeakSweepService.startIfNeeded(this, this.controller.urisSnapshot()); }
    // ```
    /** Asks the analysis service to run for the library's new tracks; the ledger check runs off the main thread. */
    private fun analyzeNewTracks() {
        /** URIs of the library as the controller holds it now. */
        val uris: List<String> = controller.urisSnapshot()
        scope.launch(Dispatchers.Default) {
            PeakSweepService.startIfNeeded(this@PlaybackService, uris)
        }
    }

    /** Retries a sweep that stayed waiting after Android refused its background start. */
    private fun retryDeferredAnalysis() {
        // What:     `if (!PeakSweepService.hasDeferredRetry()) return` skips the snapshot and disk check when no
        //           sweep is waiting.
        // Why:      this runs on every foreground return and notification update, and most such moments have
        //           nothing waiting.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!PeakSweepService.hasDeferredRetry()) return;
        // ```
        if (!PeakSweepService.hasDeferredRetry()) {
            return
        }
        /** URIs of the library as the controller holds it now. */
        val uris: List<String> = controller.urisSnapshot()
        scope.launch(Dispatchers.Default) {
            PeakSweepService.retryDeferredIfAny(this@PlaybackService, uris)
        }
    }

    // What:     A private function that starts a coroutine; `Uri` is Android's address type.
    // Why:      A launch and a picked folder both take the folder's last place when its answer is there.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // #restoreLastPlace(folder: URL, read: StoredSessionRead, requestNumber: number): void
    // ```
    /** Restores the last track and position of [folder], paused, without delaying the list. */
    private fun restoreLastPlace(
        folder: Uri,
        read: StoredSessionRead,
        requestNumber: Int,
        launchReopened: Boolean = false,
    ) {
        deferredSelectionJob = scope.launch {
            /** Chosen place; this waits for the folder's answer and, for a newer sealed track, the key store. */
            val outcome: RestoreOutcome = FolderPlaceRestore(
                controller = controller,
                keeper = lastPlaces,
                walkEnded = { walkFinishedForSelection },
                // Only a launch that reopens a sealed last track has a line to show.
                tellStayedSealed = { if (launchReopened) KeystoreNotices.lastTrackStayedSealed() },
            ).apply(
                FolderPlaceQuestion(
                    folder = folder.toString(),
                    read = read,
                    answer = MusicFolderProcessOwner.lastPlaceOf(this@PlaybackService, folder.toString()),
                    openNow = { sealed -> openSelectionNow(context = this@PlaybackService, sealed = sealed) },
                    awaitOpen = { sealed ->
                        openSelectionAwaitingUnlock(context = this@PlaybackService, sealed = sealed)
                    },
                    requestNumber = requestNumber,
                ),
            )
            if (outcome.keepStoredSelection) {
                selectionStayedLocked = true
            }
            Log.i(
                LOG_TAG,
                "last place of the folder: restored=${outcome.session != null} " +
                    "fromFolder=${outcome.folderPlace != null} keptSealed=${outcome.keepStoredSelection}",
            )
        }
    }

    // What:     `fun saveSession() { ... }` declares a public method, no params, `Unit` return,
    //           block body.
    // Why:      Persist the current session (selected track URI + settings + live position) via
    //           `SessionStore`. Called from the controller's `onPersist` on state changes, from
    //           the activity's `onStop` (to capture a mid-track-background position), and from
    //           `onDestroy` (final save). No-op until the saved session has been READ and APPLIED
    //           (`sessionRestored`), so the startup repaints cannot overwrite a good saved session
    //           with an empty one before it is read back.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // saveSession(): void {
    //   if (!this.sessionRestored) return;
    //   SessionStore.save(this, this.controller.currentSession());
    // }
    // ```
    /**
     * Defines save session behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    fun saveSession(leavingFront: Boolean = false) {
        // What:     `if (!sessionRestored) return` guards against saving before the saved session
        //           has been read and applied to the controller.
        // Why:      During startup (`beginLoad` and every streaming batch repaint) the controller
        //           has no real selection yet; saving then would clobber the persisted session
        //           with defaults BEFORE it is read. Gating on delivery, not on load start, is the
        //           resume-clobber fix.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!this.sessionRestored) return;
        // ```
        // What:     During a visit only the settings are stored.
        // Why:      The track, the position and the folder's own place stay as the person left them (D171).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (savedSettingsOfVisit(controller)) return;
        // ```
        if (savedSettingsOfVisit(this, controller)) {
            return
        }
        if (!sessionRestored) return
        // What:     `val keepStoredSelection: Boolean =
        //           controller.keepStoredSelectionWhenSaving(selectionStayedLocked)` asks whether a stored
        //           selection must stay because the cache stayed locked or because the saved track still waits for the
        //           unseen folder walk.
        // Why:      a saved track the index lacks is not overwritten while the walk may still find it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const keepStoredSelection = this.controller.keepStoredSelectionWhenSaving(this.selectionStayedLocked);
        // SessionStore.save(this, this.controller.currentSession(), { keepLockedSelection: keepStoredSelection });
        // ```
        /** Whether this save leaves the stored selection in place. */
        val keepStoredSelection: Boolean =
            controller.keepStoredSelectionWhenSaving(selectionStayedLocked || lastPlaces.awaiting)
        /** The save with its library and time; the keeper writes the music folder when this moment calls for it. */
        val session: Session = lastPlaces.stamp(controller.currentSession(), controller.uiState.playing, leavingFront)
        SessionStore.save(this, session, keepLockedSelection = keepStoredSelection)
    }

    // What:     `override fun onTaskRemoved(rootIntent: Intent?) { ... }` overrides the service hook Android calls when
    //           the user removes the task, before the service may end.
    // Why:      The last playing position and selection must be handed to the session store before the task removal
    //           can kill the process; the store captures now and writes off the main thread.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onTaskRemoved(rootIntent: Intent | null): void { this.saveSession(); super.onTaskRemoved(rootIntent); }
    // ```
    /**
     * Saves the session before forwarding the task-removal callback to the base service.
     *
     * @param rootIntent intent that launched the task being removed
     */
    override fun onTaskRemoved(rootIntent: Intent?) {
        saveSession(leavingFront = true)
        super.onTaskRemoved(rootIntent)
    }

    // What:     `override fun onDestroy() { ... }` overrides the lifecycle hook Android
    //           calls when the service is being destroyed.
    // Why:      Release the session and its player, clear state, and cancel the load
    //           scope so nothing leaks.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override onDestroy(): void { ... }
    // ```
    /**
     * Defines on destroy behavior for this music-player component; the TypeScript-oriented notes above explain
     * its call shape and effects.
     */
    override fun onDestroy() {
        LeavingVolumes.remove(volumeListener)
        contentResolver.unregisterContentObserver(mediaObserver)
        contentResolver.unregisterContentObserver(treeObserver)
        handler.removeCallbacks(rescanRunnable)
        // What:     `unplayableNoticeTrigger.cancel()` drops the pending delayed notice.
        // Why:      A notice requested just before teardown must not post from the destroyed service.
        unplayableNoticeTrigger.cancel()
        // What:     `saveSession()` persists the final session BEFORE anything is released.
        // Why:      Capture the latest selection/settings/position while the controller and
        //           engine are still alive (`currentSession()` reads `engine.positionSec()`);
        //           the releases below tear the engine down, so this must run first. No-op if
        //           the library never loaded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.saveSession();
        // ```
        saveSession(leavingFront = true)
        // The save above may have asked for one more while playing.
        pendingPositionSave?.let(handler::removeCallbacks)
        // What:     `session?.run { player.release(); release() }` uses the SCOPE FUNCTION
        //           `run` after a SAFE-CALL `?.`: when `session` is non-null, `run { ... }`
        //           executes the trailing lambda WITH `session` as the lambda's `this`
        //           RECEIVER, so the unqualified `player` and `release()` inside resolve
        //           against the session. When `session` is null the whole thing is skipped.
        // Why:      Release the session's player and then the session itself, but only if a
        //           session exists.
        // Gotcha:   Inside `run { }` the receiver is `session`, so bare `player`/`release()`
        //           are `session.player`/`session.release()`; this is Kotlin's
        //           receiver-scoped block, with no TS equivalent beyond an explicit `if`.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (this.session) {
        //   this.session.player.release();
        //   this.session.release();
        // }
        // ```
        scanner.supersede()
        searchHost.close()
        session?.run {
            // What:     `player.release()` releases the session's underlying player (frees
            //           audio focus, buffers, file handles). `player` resolves against the
            //           `run` receiver (`session`).
            // Why:      Free the engine the session was driving.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // session.player.release();
            // ```
            player.release()
            // What:     `release()` releases the session itself (the receiver `session`).
            // Why:      Tear down the media session.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // session.release();
            // ```
            release()
        }
        // What:     `session = null` clears the nullable `session` field.
        // Why:      The session is gone; null it so nothing uses a released session.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.session = null;
        // ```
        session = null
        // What:     `scope.cancel()` cancels the coroutine scope, stopping any in-flight
        //           library load (`cancel` is the imported extension function).
        // Why:      Don't leave a load coroutine running after the service is destroyed.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // this.scope.cancel();
        // ```
        scope.cancel()
        // What:     `super.onDestroy()` calls the base class teardown LAST, after our own
        //           cleanup.
        // Why:      Let `MediaSessionService` finish its destruction once we have released
        //           our resources.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // super.onDestroy();
        // ```
        super.onDestroy()
    }

    /**
     * Defines companion object for this music-player component; the TypeScript-oriented notes above explain its
     * shared role.
     */
    // What:     `companion object { ... }` declares the single static-like object attached
    //           to `PlaybackService`; its member is read as
    //           `PlaybackService.ACTION_LOCAL_BIND`.
    // Why:      Hold the private bind-action constant the activity uses to obtain the
    //           `LocalBinder`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // // static member of PlaybackService:
    // //   static readonly ACTION_LOCAL_BIND = "dev.monochromatic.musicplayer.LOCAL_BIND";
    // ```
    companion object {
        // What:     `const val ACTION_LOCAL_BIND: String = "dev.monochromatic.musicplayer.LOCAL_BIND"`
        //           declares a PUBLIC (no modifier = Kotlin default public) compile-time
        //           `String` constant (`const` = compile-time + inlined; `val` = never
        //           reassigned).
        // Why:      The private bind action the in-app activity uses to obtain the
        //           `LocalBinder`; public so the activity (same package) can reference it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // static readonly ACTION_LOCAL_BIND = "dev.monochromatic.musicplayer.LOCAL_BIND";
        // ```
        /** Quiet time after the last change signal before the library is rescanned. */
        private const val RESCAN_DEBOUNCE_MS: Long = 1_500L

        /** Time the player gathers files it passes into one notification before posting it. */
        private const val UNPLAYABLE_NOTICE_DELAY_MS: Long = 400L

        /** Double-tap times after which media3 has handled a play key: one it waits for a second press, one to act. */
        private const val PLAY_KEY_HANDLED_DOUBLE_TAPS: Long = 2L

        /**
         * Defines action local bind value for this music-player component; the TypeScript-oriented notes above
         * explain its source and use.
         */
        const val ACTION_LOCAL_BIND: String = "dev.monochromatic.musicplayer.LOCAL_BIND"

        // What:     The action of the start by which the activity hands the service a read grant.
        // Why:      Android keeps the grant of a song for as long as the service it was started with runs, also
        //           after the activity is swiped away.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const ACTION_OPEN_OUTSIDE = "dev.monochromatic.musicplayer.OPEN_OUTSIDE";
        // ```
        /** Names the start that carries the grant of songs opened from outside. */
        const val ACTION_OPEN_OUTSIDE: String = "dev.monochromatic.musicplayer.OPEN_OUTSIDE"
    }
}

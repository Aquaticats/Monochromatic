// Auto-started foreground service that runs the INITIAL full true-peak index in one continuous
// session, in parallel, on the performance cores. The periodic WorkManager sweep
// (PeakSweepScheduler) is throttled into ~10-minute charging windows and never finished a
// multi-thousand-track library on a real phone; a user-foreground service escapes that windowing.
// `startIfNeeded` starts it after each completed library load or rescan, and only when the sweep ledger
// (files/sweep-ledger.bin) shows tracks that are new, replaced or previously failed. See
// DECISION.peak-sweep-parallelism.md for the on-device benchmark that set the worker count and
// priority.
//
// Decision D107: this service is the process owner of the analysis notification. Its mandatory foreground
// notification IS the progress notification (title, count, determinate bar, Pause and Resume button), posted
// from a coroutine of its own so the sweep workers and the UI thread never wait on the notification service.
// The sweep lives as long as this service, which outlives the activity; the pause gate is process-wide
// (AnalysisControl) because the button is a broadcast receiver.

package dev.monochromatic.musicplayer

import android.app.NotificationManager
import android.app.Service
import android.content.Context
import android.content.Intent
import android.content.pm.ServiceInfo
import android.net.Uri
import android.os.Build
import android.os.IBinder
import android.os.SystemClock
import android.util.Log
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicBoolean
import androidx.core.app.ServiceCompat
import androidx.core.content.ContextCompat
import androidx.core.net.toUri
import dev.monochromatic.musicplayer.core.AnalysisNotificationContent
import dev.monochromatic.musicplayer.core.AnalysisNotificationPublisher
import dev.monochromatic.musicplayer.core.AnalysisUpdatePacer
import dev.monochromatic.musicplayer.core.KeystoreScreenRows
import dev.monochromatic.musicplayer.core.MediaStoreMark
// What:     `AtPlaces` reads the entries of a list at some places.
// Why:      The planned songs are read out of the library where they stand.
//
// In TS you'd write (pseudocode):
// ```ts
// import { AtPlaces } from "./core/SongsAtPlaces";
// ```
import dev.monochromatic.musicplayer.core.AtPlaces
// What:     `TrackSignatures` answers the signature of an address.
// Why:      A list without rows is asked by address.
//
// In TS you'd write (pseudocode):
// ```ts
// import { TrackSignatures } from "./core/TrackSignatures";
// ```
import dev.monochromatic.musicplayer.core.TrackSignatures
import dev.monochromatic.musicplayer.core.analysisNotificationContent
import dev.monochromatic.musicplayer.core.SweepLedger
import dev.monochromatic.musicplayer.core.SweepPlan
import dev.monochromatic.musicplayer.core.SweepRecord
import dev.monochromatic.musicplayer.core.trackFileNameOf
import dev.monochromatic.musicplayer.core.shouldStartAnalysis
import kotlinx.coroutines.CancellationException
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/**
 * Foreground service that performs the parallel true-peak analysis of the tracks the analysis has not looked at.
 * Started by [PlaybackService] after every completed library load or rescan that finds such tracks: the whole library
 * on the first run, and the new files whenever the library gains tracks later (M9); self-terminates as soon as those
 * tracks are measured. Its foreground notification
 * is the analysis progress notification of decision D107.
 */
class PeakSweepService : Service() {
    /** Service-scoped coroutine scope for the sweep; cancelled in [onDestroy]. */
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Default)

    /** Dispatcher the sweep coroutine launches on; tests hold it to observe a start race without running the sweep. */
    internal var sweepDispatcher: CoroutineDispatcher = Dispatchers.Default

    /** Reads the chosen folder's media index mark; tests supply a mark Robolectric does not hold. */
    internal var markOf: suspend (Context, Uri) -> MediaStoreMark? = { appContext, root ->
        withContext(Dispatchers.IO) { FolderIndexSource.mediaStoreMarkOf(appContext, root) }
    }

    /** Registers the library views with the peak cache; tests replace the native call it makes. */
    internal var registerViews: suspend (Context, List<Track>) -> Unit = { appContext, tracks ->
        TruePeakGain.registerViews(appContext, tracks)
    }

    /** Publisher of the run in progress, or null before the first start command; touched on the main thread. */
    private var publisher: AnalysisNotificationPublisher? = null

    /** Job of the run in progress, so a repeated start command does not begin a second sweep. */
    private var sweepJob: Job? = null

    /** Set by a start command that arrives during a pass, so the run plans and sweeps once more before it stops. */
    @Volatile
    private var rerunRequested: Boolean = false

    /** Whether the next pass tries earlier failures again, set from the start command's intent. */
    @Volatile
    private var retryFailed: Boolean = false

    /** Marks this process as needing the peak cache before the service runs any sweep. */
    override fun onCreate() {
        super.onCreate()
        ProcessStartCacheGate.needCache()    }

    /** Bound clients are not supported; this service is start-only. */
    override fun onBind(intent: Intent?): IBinder? = null

    /**
     * Promotes the service to foreground, runs the sweep, persists the done flag, then stops. A start command
     * that arrives while a sweep runs (the activity was recreated) only refreshes the foreground promotion.
     */
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        ensureAnalysisChannel(this)
        /** Publisher of the run that is already in progress, if there is one. */
        val running: AnalysisNotificationPublisher? = publisher
        if (running != null && sweepJob?.isActive == true) {
            Log.i(TAG, "PeakSweepService start command while a sweep runs; another pass follows it")
            rerunRequested = true
            retryFailed = retryFailed || (intent?.getBooleanExtra(EXTRA_RETRY_FAILED, false) ?: false)
            promoteToForeground(running.currentContent())
            return START_NOT_STICKY
        }
        retryFailed = intent?.getBooleanExtra(EXTRA_RETRY_FAILED, false) ?: false
        /** Frame shown until the library is read and the total is known, an indeterminate bar. */
        val firstFrame: AnalysisNotificationContent = analysisNotificationContent(done = 0, total = 0, paused = false)
        // What:     `if (!promoteToForeground(firstFrame)) { ... }` stops a service whose foreground promotion
        //           Android refused because the app is in the background.
        // Why:      without a foreground promotion the started service would be ended by the platform and the
        //           sweep would never run; instead stop it cleanly and leave the sweep for an allowed moment.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (!promoteToForeground(firstFrame)) {
        //   markDeferredRetry(retryFailed);
        //   removeNotification();
        //   stopSelf();
        //   return START_NOT_STICKY;
        // }
        // ```
        if (!promoteToForeground(firstFrame)) {
            markDeferredRetry(retryFailed = retryFailed)
            removeNotification()
            stopSelf()
            return START_NOT_STICKY
        }
        /** Publisher of the first pass, assigned before the coroutine launches so a repeat start sees it. */
        val firstPublisher: AnalysisNotificationPublisher = newPublisherFor(firstFrame)
        publisher = firstPublisher
        sweepJob = scope.launch(sweepDispatcher) {
            /** Number of passes made in this run; a start command that arrives during a pass makes another one. */
            var pass = 0
            /** Publisher of the pass about to run; the first pass reuses [firstPublisher]. */
            var passPublisher: AnalysisNotificationPublisher = firstPublisher
            /** Whether every pass could enter the foreground; false ends the run with a deferred retry. */
            var foregroundReady: Boolean = true
            do {
                rerunRequested = false
                if (pass > 0) {
                    // What:     `if (!promoteToForeground(firstFrame)) { foregroundReady = false; break }` stops
                    //           a later pass whose foreground promotion was refused.
                    // Why:      the pass must not run without its foreground notification, and the waiting sweep
                    //           is retried at the next allowed moment instead.
                    //
                    // In TS you'd write (pseudocode):
                    // ```ts
                    // if (!promoteToForeground(firstFrame)) { foregroundReady = false; break; }
                    // ```
                    if (!promoteToForeground(firstFrame)) {
                        foregroundReady = false
                        break
                    }
                    passPublisher = newPublisherFor(firstFrame)
                    publisher = passPublisher
                }
                pass += 1
                /** Publisher of this pass, which the notification follows. */
                val newPublisher: AnalysisNotificationPublisher = passPublisher
                /** Posting loop, on the IO dispatcher because a post is a binder call. */
                val poster: Job = launch(Dispatchers.IO) { newPublisher.run() }
                /** True only when the pass walked its plan without being cut short. */
                val completed: Boolean = try {
                    runSweep(newPublisher)
                } finally {
                    newPublisher.abandon()
                }
                poster.join()
                AnalysisControl.setActiveTotal(0)
                Log.i(TAG, "PeakSweepService pass $pass finished completed=$completed again=$rerunRequested")
            } while (rerunRequested)
            // What:     `if (!foregroundReady)` marks the sweep as waiting and removes the notification; otherwise
            //           it only stops the foreground state.
            // Why:      the refused pass left no valid notification to keep, and its work must be retried later.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!foregroundReady) {
            //   markDeferredRetry(retryFailed);
            //   removeNotification();
            // } else {
            //   ServiceCompat.stopForeground(this, START_NOT_STICKY);
            // }
            // stopSelf();
            // ```
            if (!foregroundReady) {
                markDeferredRetry(retryFailed = retryFailed)
                removeNotification()
            } else {
                ServiceCompat.stopForeground(this@PeakSweepService, ServiceCompat.STOP_FOREGROUND_REMOVE)
            }
            stopSelf()
        }
        return START_NOT_STICKY
    }

    /** Builds the publisher of one pass, whose first frame the foreground promotion already posted. */
    private fun newPublisherFor(firstFrame: AnalysisNotificationContent): AnalysisNotificationPublisher {
        /** Pacer that knows the first frame was posted by the foreground promotion. */
        val pacer = AnalysisUpdatePacer()
        pacer.markPosted(content = firstFrame, nowMs = SystemClock.elapsedRealtime())
        return AnalysisNotificationPublisher(
            paused = AnalysisControl.pauseGate.paused,
            pacer = pacer,
            clockMs = SystemClock::elapsedRealtime,
            post = { content -> postContent(content) },
            remove = { removeNotification() },
        )
    }

    /** Loads the library and measures every uncached track across the parallel decode pool. */
    private suspend fun runSweep(newPublisher: AnalysisNotificationPublisher): Boolean =
        try {
            // The charging job may hold the turn; it gives way at its next song (`SweepTurn.kt`).
            SweepTurn.shared.forService { sweepLibrary(newPublisher) }
        } finally {
            HeldTrackFacts.release(this)
        }

    /**
     * The body of [runSweep]. It prepares the list to measure from the app's held rows, or walks only when the app
     * holds none, then measures the planned songs; the list it holds is let go afterwards.
     */
    private suspend fun sweepLibrary(newPublisher: AnalysisNotificationPublisher): Boolean {
        AnalysisControl.pauseGate.resume()
        SweepProgress.reset()
        /** What this pass has ready before any song is measured: the list, the ledger and the plan. */
        val prepared: PreparedSweep = prepareSweep(
            context = applicationContext,
            holder = this,
            retryFailed = retryFailed,
            markOf = markOf,
            registerViews = registerViews,
        ) ?: return false
        retryFailed = false
        /** Chosen folder tree URI text used as the stored look's key, or null without a chosen folder. */
        val chosenKey: String? = prepared.chosenKey
        /** Media index mark read before the listing, kept for the completed look record. */
        val chosenMark: MediaStoreMark? = prepared.chosenMark
        /** Whether the folder's file is the place for levels. */
        val inFile: Boolean = prepared.inFile
        /** The library this pass measures: the app's held rows, or the one walk its service made alone. */
        val library: List<Track> = prepared.library
        /** The listing's rows, which hold the size and time of each song. */
        val rows: PackedTracks? = prepared.rows
        /** Every listed address, in the list's order. */
        val listed: List<String> = prepared.listed
        /** Read of the stored sweep ledger, which is locked when the cache stayed locked. */
        val ledgerRead: SweepLedgerRead = prepared.ledgerRead
        /** Tracks the analysis ran for earlier, or failed on, as the cache holds them. */
        val stored: SweepLedger = prepared.stored
        /** The same, without failures for files whose folder's file holds their level by now. */
        val ledger: SweepLedger = prepared.ledger
        /** What to analyze: new and changed files, and the earlier failures when this start retries them. */
        val plan: SweepPlan = prepared.plan
        /** The planned tracks in plan order. */
        val tracks: List<Track> = prepared.tracks
        /** Finds the place of a planned address. */
        val places: PlaceOfAddress = prepared.places
        if (tracks.isEmpty()) {
            // Nothing is known as failed any more, so a notice that says so has become wrong.
            if (ledgerRead.ledgerOrNull() != null && ledger.failedCount != stored.failedCount) {
                writeSweepLedger(applicationContext, ledger)
            }
            if (ledgerRead.ledgerOrNull() != null && ledger.failedCount == 0) {
                AnalysisFailures.withdraw(applicationContext)
                AnalysisFailures.forgetAllFailedUris()
            }
            if (prepared.complete) TruePeakGain.viewLookupsDone(library)
            if (chosenKey != null && chosenMark != null) {
                writeSweepLook(
                    applicationContext,
                    chosenKey,
                    chosenMark,
                    trackCount = library.size,
                    complete = prepared.complete,
                )
            }
            Log.i(TAG, "PeakSweepService found no new tracks to index library=${library.size}")
            return false
        }
        Log.i(
            TAG,
            "PeakSweepService indexing ${tracks.size} tracks fresh=${plan.fresh} retried=${plan.retried} " +
                "of ${library.size}",
        )
        /** URIs the cache already holds an exact peak for, asked once per page before any decode. */
        val exactUris: Set<String> = if (inFile) {
            emptySet()
        } else {
            exactPeaksByPage(
                context = applicationContext,
                library = library,
                wanted = AddressesAt(listed, bitsAt(tracks), places),
            )
        }
        // What:     `SweepMarks` notes how each song's measuring ended in one number at the song's place.
        // Why:      A queue of what was done would grow by an object for every song measured.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const marks = new SweepMarks(listed);
        // ```
        /** How the measuring of each planned song ended; the workers write it without a lock. */
        val marks = SweepMarks(listed) { at -> rows?.signatureAt(at) ?: TrackSignatures.of(listed[at]) }
        SweepProgress.report(done = 0, total = tracks.size)
        newPublisher.report(done = 0, total = tracks.size)
        AnalysisControl.setActiveTotal(tracks.size)
        /** Tracks the app passed over: not reached, or on a card that left. */
        val passedOver = AtomicInteger(0)
        /** Outcome tally from the shared parallel coordinator over the foreground decode pool. */
        val tally = try {
            sweepTracksInParallel(
                items = tracks,
                workers = FOREGROUND_SWEEP_WORKERS,
                dispatcher = foregroundSweepDispatcher,
                notifyEvery = NOTIFY_EVERY,
                maxTracks = Int.MAX_VALUE,
                process = { track ->
                    /** Outcome of this track: already exact from the page lookup, or measured now. */
                    val outcome: SweepOutcome = if (track.uri in exactUris) {
                        SweepOutcome.CACHED
                    } else {
                        measureAndCache(applicationContext, track.uri.toUri(), foregroundSweepDispatcher)
                    }
                    if (outcome == SweepOutcome.SKIPPED) {
                        passedOver.incrementAndGet()
                    }
                    marks.note(places.of(track.uri), outcome)
                    outcome
                },
                onFlush = { MusicFolderProcessOwner.of(applicationContext).flush() },
                onProgress = { done, total ->
                    newPublisher.report(done = done, total = total)
                },
                onProgressItem = { done, total, track ->
                    SweepProgress.report(done = done, total = total, song = track.uri)
                },
                pauseGate = AnalysisControl.pauseGate,
                // The first worker is the one thread there always was; the rest work while D173 allows several.
                seatOpen = { worker -> worker == 0 || severalMayMeasure(applicationContext) },
            )
        } catch (cancellation: CancellationException) {
            SweepProgress.reset()
            throw cancellation
        }
        SweepProgress.report(done = tally.total, total = tally.total)
        newPublisher.report(done = tally.total, total = tally.total)
        newPublisher.complete()
        if (prepared.complete) TruePeakGain.viewLookupsDone(library)
        Log.i(TAG, "PeakSweepService indexed ${tally.processed} of ${tally.total} tracks")
        /** The songs measured or cached, each made when read. */
        val done: List<Pair<String, Long>> = marks.done()
        MeasureInvalidation.report(done.namedBy { (uri, _) -> uri })
        // A level in the folder's file is not noted as swept: if the folder stops taking writes, the private
        // cache still has to measure it.
        /** Whether the folder may no longer be read, which the screen says; nothing is held against a file then. */
        val accessTaken: Boolean = LibraryRoot.folderAccessTaken(applicationContext) != null
        /** The ledger with this sweep's results, and the failures that are new. */
        val record: SweepRecord = ledger.record(
            done = done,
            failures = if (accessTaken) emptyList() else marks.failures(),
            noteSwept = !inFile,
        )
        if (ledgerRead.ledgerOrNull() != null) {
            writeSweepLedger(applicationContext, record.ledger)
        }
        // A run that passed tracks over has not looked at the folder, so the background check still will.
        if (chosenKey != null && chosenMark != null && passedOver.get() == 0) {
            writeSweepLook(
                applicationContext,
                chosenKey,
                chosenMark,
                trackCount = library.size,
                complete = prepared.complete,
            )
        }
        // A successful measurement clears the row mark, and every decode failure marks its row (D122, D113).
        AnalysisFailures.keepOnlyFailedUris(listed)
        AnalysisFailures.forgetFailedUris(marks.measured().namedBy { (uri, _) -> uri })
        if (!accessTaken) {
            AnalysisFailures.rememberFailedUris(marks.decodeFailures().namedBy { (uri, _) -> uri })
        }
        /** Files that were read and could not be decoded, for the first time. */
        val undecodable: List<String> = undecodableOf(record.newFailures, marks, places)
        if (undecodable.isNotEmpty()) {
            Log.w(TAG, "PeakSweepService could not decode ${undecodable.size} files")
            AnalysisFailures.report(
                context = applicationContext,
                fileNames = AtPlaces(library, IntArray(undecodable.size) { at -> places.of(undecodable[at]) })
                    .namedBy { track -> trackFileNameOf(track.displayPath) },
            )
        } else if (ledgerRead.ledgerOrNull() != null && record.ledger.failedCount == 0) {
            AnalysisFailures.withdraw(applicationContext)
            AnalysisFailures.forgetAllFailedUris()
        }
        return true
    }

    /** Promotes the service to foreground with the notification for [content], answering whether Android allowed it. */
    private fun promoteToForeground(content: AnalysisNotificationContent): Boolean {
        // What:     `return try { ServiceCompat.startForeground(...); true } catch (refusal: IllegalStateException)`
        //           answers whether the promotion succeeded.
        // Why:      Android 12 and later throw `ForegroundServiceStartNotAllowedException` when the app is in the
        //           background, and the service must stop and defer its sweep instead of letting that end the app.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { ServiceCompat.startForeground(...); return true; }
        // catch (refusal) {
        //   if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
        //   Log.w(TAG, "...", refusal); return false;
        // }
        // ```
        return try {
            ServiceCompat.startForeground(
                this,
                ANALYSIS_NOTIFICATION_ID,
                buildAnalysisNotification(this, content),
                if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    ServiceInfo.FOREGROUND_SERVICE_TYPE_DATA_SYNC
                } else {
                    0
                },
            )
            true
        } catch (refusal: IllegalStateException) {
            // What:     `if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal` rethrows every error that
            //           is not Android's background refusal.
            // Why:      a missing permission or another failure is not this condition and must stay visible.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
            // ```
            if (!isForegroundServiceStartNotAllowed(refusal)) {
                throw refusal
            }
            Log.w(TAG, "PeakSweepService could not enter the foreground; retrying when allowed", refusal)
            false
        }
    }

    /**
     * Posts [content] over the foreground notification. Called from the posting coroutine only; a failure is
     * logged and swallowed so one refused post cannot end the posting loop.
     */
    private fun postContent(content: AnalysisNotificationContent) {
        runCatching {
            getSystemService(NotificationManager::class.java)
                .notify(ANALYSIS_NOTIFICATION_ID, buildAnalysisNotification(this, content))
        }.onFailure { refused ->
            Log.w(TAG, "PeakSweepService could not post the analysis notification", refused)
        }
    }

    /**
     * Takes the notification away: ends the foreground promotion with removal, then cancels any plain copy.
     * Called from the posting coroutine after the final value, so no post can follow it.
     */
    private fun removeNotification() {
        // The sweep is over, so whatever was measured again is measured, whether or not a screen is on show.
        KeystoreNotices.rowsChanged(KeystoreScreenRows.MEASURED)
        runCatching {
            ServiceCompat.stopForeground(this, ServiceCompat.STOP_FOREGROUND_REMOVE)
            getSystemService(NotificationManager::class.java).cancel(ANALYSIS_NOTIFICATION_ID)
        }.onFailure { refused ->
            Log.w(TAG, "PeakSweepService could not remove the analysis notification", refused)
        }
    }

    /** Cancels the sweep scope so a destroyed service does not leak its workers. */
    override fun onDestroy() {
        scope.cancel()
        AnalysisControl.setActiveTotal(0)
        super.onDestroy()
    }

    /**
     * API 34 time-limit signal, which the system sends only to a short foreground service. The sweep is a dataSync
     * service, whose limit arrives through the two-argument overload, so on the platforms measured this one is
     * never called for it and only stays as a safe stop should the service type ever change.
     */
    override fun onTimeout(startId: Int) {
        Log.w(TAG, "PeakSweepService hit the foreground-service time limit; stopping")
        stopSelf()
    }

    /**
     * API 35+ time-limit signal for a dataSync foreground service: stop promptly, because the system raises
     * `ForegroundServiceDidNotStopInTimeException` and ends the app a few seconds after this callback if the
     * service keeps running (measured on an API 37 emulator with the limit shortened to one minute). The native
     * decision cache commits each write itself, so a stop here loses at most the tracks being decoded, and the next
     * launch continues from the cache while the sweep ledger only records tracks of a run that finished.
     */
    override fun onTimeout(startId: Int, fgsType: Int) {
        Log.w(TAG, "PeakSweepService hit the foreground-service time limit fgsType=$fgsType; stopping")
        stopSelf()
    }

    /** Static entry points and tuning constants for the sweep service. */
    companion object {
        /** Shared logcat tag with the rest of the sweep code. */
        private const val TAG = "PeakSweep"

        /**
         * Visit count between progress reports: every file, so that the count stands where the run stands while one
         * file is waited for. The publisher paces what is posted.
         */
        private const val NOTIFY_EVERY = 1

        /** Intent extra that tells the service to try the earlier failures again in this run. */
        private const val EXTRA_RETRY_FAILED = "retry-failed"

        /** True until the first check of this process, which is the start that retries failed files. */
        private val processStart = AtomicBoolean(true)

        /** Whether a refused sweep start waits for an allowed moment. */
        private val deferredRetry: AtomicBoolean = AtomicBoolean(false)

        /** Whether the deferred sweep tries earlier failures again on its retry. */
        @Volatile
        private var deferredRetryFailed: Boolean = false

        /** Guards updates to [deferredRetry] and [deferredRetryFailed] so they stay one state. */
        private val deferredRetryLock: Any = Any()

        /** Keeps one deferred retry from starting the same sweep twice when two allowed moments arrive together. */
        private val deferredRetryInFlight: AtomicBoolean = AtomicBoolean(false)

        /** Records that a refused start still owes a sweep, keeping an earlier failure retry request. */
        private fun markDeferredRetry(retryFailed: Boolean) {
            synchronized(deferredRetryLock) {
                deferredRetry.set(true)
                deferredRetryFailed = deferredRetryFailed || retryFailed
            }
        }

        /** Clears the waiting state after the sweep started or the ledger showed nothing to measure. */
        private fun clearDeferredRetry() {
            synchronized(deferredRetryLock) {
                deferredRetry.set(false)
                deferredRetryFailed = false
            }
        }

        /** Answers whether a refused sweep start still waits for an allowed moment. */
        internal fun hasDeferredRetry(): Boolean = deferredRetry.get()

        /** Forgets the process-wide start state; tests use it between cases. */
        internal fun resetStartStateForTests() {
            synchronized(deferredRetryLock) {
                deferredRetry.set(false)
                deferredRetryFailed = false
            }
            deferredRetryInFlight.set(false)
            processStart.set(true)
        }

        /**
         * Retries a sweep start that Android refused in the background, once when [hasDeferredRetry] holds.
         *
         * @param context any context of this app
         * @param uris URIs of every track of the library as it is now
         */
        internal fun retryDeferredIfAny(context: Context, uris: List<String>) {
            if (!deferredRetry.get()) {
                return
            }
            // What:     `if (!deferredRetryInFlight.compareAndSet(false, true)) return` lets only one retry run at a
            //           time.
            // Why:      the app returning to the front and a playback notification update may arrive together, and
            //           the same refused sweep must start once, not twice.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // if (!deferredRetryInFlight.compareAndSet(false, true)) return;
            // try { if (deferredRetry.get()) startIfNeeded(context, uris); }
            // finally { deferredRetryInFlight.set(false); }
            // ```
            if (!deferredRetryInFlight.compareAndSet(false, true)) {
                return
            }
            try {
                if (deferredRetry.get()) {
                    startIfNeeded(context, uris)
                }
            } finally {
                deferredRetryInFlight.set(false)
            }
        }

        /**
         * Starts the foreground sweep when a music source can be read and the library holds work for the analysis: new
         * files, files whose size or time changed, and, at the app's start or beside such work, files that failed
         * before (D84, D107, D113). Call it after each completed library load or rescan, off the main thread, with the
         * scan's file signatures recorded; the scans keep them for the process's life, so no check sees them missing.
         *
         * @param context any context of this app
         * @param uris URIs of every track of the library as it is now
         */
        fun startIfNeeded(context: Context, uris: List<String>) {
            /** Whether the library can be listed: music access or a held folder grant. */
            val sourceReadable: Boolean = hasAudioPermission(context) || LibraryRoot.heldRoot(context) != null
            /** Chosen folder the tracks belong to, or null. */
            val folder: String? = uris.firstOrNull()?.let { uri -> MusicFolderMeasuring.folderOf(context, uri) }
            /** Where that folder's levels belong. */
            val place: MusicFolderPlace? = folder?.let { MusicFolderProcessOwner.of(context).known.placeOf(it) }
            if (folder != null && place == MusicFolderPlace.ASKING) {
                // What stands in the folder is not known yet, so whether there is work is asked again then.
                MusicFolderProcessOwner.followRememberedFolder(context)
                MusicFolderProcessOwner.of(context).known.atFirstAnswer(folder, AtFirstAnswer.START_MEASURING) {
                    startIfNeeded(context, uris)
                }
                return
            }
            /** Whether the folder's file is the place for levels. */
            val inFile: Boolean = place == MusicFolderPlace.FILE
            /** Read of the stored sweep ledger, which is locked when the cache stayed locked. */
            val ledgerRead: SweepLedgerRead = readSweepLedger(context)
            // What:     `val ledger: SweepLedger = ledgerRead.ledgerOrNull() ?: run { Log.i(...); return }`
            //           stops starting
            //           a sweep when the cache stayed locked.
            // Why:      planning from an empty ledger would treat every track as new and later overwrite the stored
            //           ledger.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // const ledger = ledgerRead.ledgerOrNull(); if (ledger === null) { log("not started; locked"); return; }
            // ```
            /** Ledger to plan against, read only when the cache was not locked. */
            val ledger: SweepLedger = ledgerRead.ledgerOrNull() ?: if (inFile) {
                SweepLedger.EMPTY
            } else {
                Log.i(TAG, "PeakSweepService not started; the cache stayed locked")
                return
            }
            /** Whether the deferred retry still has to try earlier failures again. */
            val deferredFailureRetry: Boolean = synchronized(deferredRetryLock) { deferredRetryFailed }
            /** The packed list behind the addresses, when there is one. */
            val packedRows: PackedTracks? = (uris as? PackedUris)?.packed
            /** What is known of the folder's tracks. */
            val known: MusicFolderKnownLevels = MusicFolderProcessOwner.of(context).known
            /** What a sweep would analyze now. */
            val plan: SweepPlan = (if (inFile) ledger.failuresOnly() else ledger).planOver(
                uris = uris,
                list = packedRows,
                retryFailed = processStart.getAndSet(false) || deferredFailureRetry,
                unreached = UnreachedTracks::has,
                measured = { uri -> known.measuredWhole(uri) },
                measuredAt = packedRows?.let { list -> { at -> known.measuredWhole(list, at) } },
            )
            if (!shouldStartAnalysis(sourceReadable = sourceReadable, plan = plan)) {
                Log.i(TAG, "PeakSweepService not started readable=$sourceReadable work=${plan.todo.size}")
                if (plan.todo.isEmpty()) {
                    clearDeferredRetry()
                }
                return
            }
            Log.i(TAG, "PeakSweepService starting fresh=${plan.fresh} retried=${plan.retried}")
            // What:     `try { ContextCompat.startForegroundService(...); clearDeferredRetry() } catch (refusal:
            //           IllegalStateException)` asks Android to start the service and keeps a refused request.
            // Why:      Android 12 and later refuse foreground-service starts from a background app, and this must
            //           never throw out of the app; the sweep waits for an allowed moment instead.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // try {
            //   ContextCompat.startForegroundService(context, intent);
            //   clearDeferredRetry();
            // } catch (refusal) {
            //   if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
            //   Log.w(TAG, "...", refusal);
            //   markDeferredRetry(plan.retried > 0);
            // }
            // ```
            try {
                // What:     `clearDeferredRetry()` runs before the start call so a service that refuses its
                //           foreground promotion afterwards leaves its own waiting mark in place.
                // Why:      clearing after the call could wipe a mark `onStartCommand` set when promotion failed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // clearDeferredRetry();
                // ContextCompat.startForegroundService(context, intent);
                // ```
                // What:     `clearDeferredRetry()` runs before the start call so a service that refuses its
                //           foreground promotion afterwards leaves its own waiting mark in place.
                // Why:      clearing after the call could wipe a mark `onStartCommand` set when promotion failed.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // clearDeferredRetry();
                // ContextCompat.startForegroundService(context, intent);
                // ```
                clearDeferredRetry()
                ContextCompat.startForegroundService(
                    context,
                    Intent(context, PeakSweepService::class.java).putExtra(EXTRA_RETRY_FAILED, plan.retried > 0),
                )
            } catch (refusal: IllegalStateException) {
                // What:     `if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal` keeps other start
                //           failures visible.
                // Why:      only the background refusal is deferred; any other error is not this condition.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!isForegroundServiceStartNotAllowed(refusal)) throw refusal;
                // ```
                if (!isForegroundServiceStartNotAllowed(refusal)) {
                    throw refusal
                }
                Log.w(
                    TAG,
                    "PeakSweepService start refused while the app was in the background; retrying when allowed",
                    refusal,
                )
                markDeferredRetry(retryFailed = plan.retried > 0)
            }
        }
    }
}

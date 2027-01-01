// The application class of the player. It does one thing: before the first screen needs them, it reads the two
// preference files and loads the native library on a worker thread, so the main thread meets them already in memory.
// StrictMode in the debug build found each of these as a disk read on the main thread: the native library load (about
// 78 ms a time, several times) when the playback service built its engine, and the session and library root files
// (up to 529 ms) when the first-run decision and the activity asked for them.

// What:     `package dev.monochromatic.musicplayer` places the class beside the activity and the service it serves.
// Why:      The manifest names the class by its package-relative name.
//
// In TS you'd write (pseudocode):
// ```ts
// // Module identity comes from the file path.
// ```
package dev.monochromatic.musicplayer

import android.app.Application
import android.util.Log

/** Log tag of the warm-up. */
private const val WARM_UP_TAG: String = "AppWarmUp"

/** Name of the worker thread of the warm-up. */
private const val WARM_UP_THREAD: String = "app-warm-up"

// What:     `open class MusicPlayerApplication : Application()` is the process-wide singleton Android creates first.
// Why:      Its `onCreate` runs before any activity or service of the process, so it is the earliest place to start
//           work that must not be left to the main thread. It is open so the debug build can add StrictMode on top.
//
// In TS you'd write (pseudocode):
// ```ts
// class MusicPlayerApplication extends Application { onCreate() { startThread(warmUp); } }
// ```
/** Application of the player: starts the warm-up of the files and the native library that the main thread needs. */
open class MusicPlayerApplication : Application() {
    /** What to do when the volume service interrupts the process; set before the warm-up starts. */
    private var interruptedByVolumeService: () -> Unit = {}

    /** Starts the warm-up on a daemon thread, so it never delays the first frame and never keeps the process alive. */
    override fun onCreate() {
        super.onCreate()
        // Write the generated Theme's line-height factors once, before any screen composes.
        applyGeneratedLineHeightFactors()
        SystemNotices.of(this).withdrawLeftovers()
        // What:     `rememberMeasuring` writes down that a measuring began.
        // Why:      D170 asks about notifications at the first measuring, also when no window saw it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // notificationQuestion.rememberMeasuring(app);
        // ```
        NotificationQuestion.rememberMeasuring(this)
        KeystoreNotices.onDecisionChanged = { previous, next ->
            SystemNotices.of(this).followKeystoreDecision(previous, next)
        }
        // The library in the chosen folder is told of every finished walk; the handover returns at once.
        ChosenFolderWalks.receiver = { folder, walk -> MusicFolderProcessOwner.walked(this, folder, walk) }
        // Heard from the first moment of the process: a file held on a card that leaves ends the app.
        interruptedByVolumeService = startLeavingVolumeWatch(this)
        Thread({ warmUp() }, WARM_UP_THREAD).apply { isDaemon = true }.start()
    }

    /** Force class initialization on this worker. A startup test can exercise the failure path explicitly. */
    internal open fun loadNativeBridge() {
        Class.forName(NativeBridge::class.java.name)
    }

    /**
     * Starts the native cache service and its quiet keystore unlock on this warm-up worker thread.
     * A startup test overrides this method to observe which thread creates the service.
     */
    internal open fun startCacheService() {
        TruePeakGain.startEarly(this)
    }

    /** Loads the native library and reads the preference files, logging each step's outcome and time. */
    private fun warmUp() {
        // What:     `SessionStore.startReading(this)` has Android read the settings file on a thread of its own.
        // Why:      The saved memory limit must be known before the cache service starts, and that start must not wait
        //           for the disk: the file is read while the native library loads.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { void storage.readAll(); } catch (e) { Log.w(TAG, "session preferences could not be opened early", e); }
        // ```
        try {
            SessionStore.startReading(this)
        } catch (expectedFailure: Throwable) {
            Log.w(WARM_UP_TAG, "session preferences could not be opened early", expectedFailure)
        }
        /** Start of the native library load. */
        val nativeStart: Long = System.nanoTime()
        /** Whether the native library loaded, which the cache service needs before it can exist. */
        var nativeLoaded: Boolean = false
        try {
            loadNativeBridge()
            nativeLoaded = true
            Log.i(WARM_UP_TAG, "native library loaded ms=${(System.nanoTime() - nativeStart) / NANOS_PER_MILLI}")
        } catch (expectedFailure: Throwable) {
            Log.e(
                WARM_UP_TAG,
                "native library load failed ms=${(System.nanoTime() - nativeStart) / NANOS_PER_MILLI}",
                expectedFailure,
            )
        }
        // What:     `TrackLevelMemoryLimitProcess.ensureStarted(...)` applies the saved memory limit once at start.
        // Why:      D144 applies the saved limit at process start, and the process-wide runtime later serves every
        //           change and every activity recreation without applying the start limit again. It comes before the
        //           cache service, so the cache opens under the saved limit and fills no more than that.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // try { startMemoryLimit(this, deviceMemoryMegabytes(this)); }
        // catch (e) { Log.e(TAG, "memory limit start failed", e); }
        // ```
        try {
            TrackLevelMemoryLimitProcess.ensureStarted(
                context = this,
                deviceMemoryMb = deviceMemoryMegabytes(this),
            )
        } catch (expectedFailure: Throwable) {
            Log.e(WARM_UP_TAG, "memory limit start failed", expectedFailure)
        }
        /** Start of the preference reads. */
        val prefsStart: Long = System.nanoTime()
        /** Whether either preference file could not be read. */
        var preferencesFailed: Boolean = false
        try {
            LibraryRoot.warmUp(this)
        } catch (expectedFailure: Throwable) {
            preferencesFailed = true
            Log.e(WARM_UP_TAG, "library preferences read failed", expectedFailure)
        }
        try {
            SessionStore.warmUp(this)
        } catch (expectedFailure: Throwable) {
            preferencesFailed = true
            Log.e(WARM_UP_TAG, "session preferences read failed", expectedFailure)
        }
        if (!preferencesFailed) {
            Log.i(WARM_UP_TAG, "preferences read ms=${(System.nanoTime() - prefsStart) / NANOS_PER_MILLI}")
        }
        // What:     `if (nativeLoaded) { ProcessStartCacheGate.awaitNeed(); ... }` starts the cache on this worker once
        //           something in the process needs it.
        // Why:      a background check of an unchanged library ends without the cache, while an app launch asks for it
        //           at once in its activity or service, also when it comes later in the same process.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (nativeLoaded) { await needed; try { startCacheService(); } catch (e) { Log.e(...); } }
        // ```
        // Taken at the start and not at the first file of a card: a file there can be opened by the player, the
        // measuring or a library of the platform, and one thread that waits costs nothing.
        if (nativeLoaded) {
            try {
                startInterruptWatch(interruptedByVolumeService)
            } catch (expectedFailure: Throwable) {
                Log.e(WARM_UP_TAG, "the volume service's interrupt could not be taken", expectedFailure)
            }
        }
        if (nativeLoaded) {
            ProcessStartCacheGate.awaitNeed()
            try {
                startCacheService()
                Log.i(WARM_UP_TAG, "cache service start requested")
            } catch (expectedFailure: Throwable) {
                Log.e(WARM_UP_TAG, "cache service start failed", expectedFailure)
            }
        }
    }

    /** Constants of the warm-up. */
    private companion object {
        /** Nanoseconds in a millisecond. */
        const val NANOS_PER_MILLI: Long = 1_000_000L
    }
}

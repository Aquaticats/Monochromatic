// A background true-peak sweep that waits until charging, then hands the decision and sweep to BackgroundSweepRun.
// An unchanged library ends without listing the folder, opening the peak cache or opening a music file; a changed
// media index mark lists the media index once, plans from the sweep ledger and measures only new or changed tracks.
// A single worker execution is time-bounded by WorkManager, so doWork reports success even when the run was cut
// short: the next period continues, because only a complete look records the new mark.

// What:     `package dev.monochromatic.musicplayer` names the namespace this worker lives in, reachable elsewhere as
//           `dev.monochromatic.musicplayer.PeakSweepWorker`.
// Why:      so WorkManager and `PeakSweepScheduler` can refer to the worker class and share its companion constants.
//
// In TS you'd write (pseudocode):
// ```ts
// // No `package` line in TS; the file path is the module identity.
// ```
package dev.monochromatic.musicplayer

// What:     `import android.content.Context` is the application context WorkManager hands the worker's constructor.
// Why:      the run needs it for preferences, permissions and content queries.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Context } from "android/content";
// ```
import android.content.Context

// What:     `import android.util.Log` writes the run's result under the sweep tag.
// Why:      on-device verification can read which branch the periodic run took.
//
// In TS you'd write (pseudocode):
// ```ts
// import { Log } from "android/util";
// ```
import android.util.Log

// What:     `import androidx.work.CoroutineWorker` is WorkManager's base class for a suspend worker.
// Why:      `PeakSweepWorker` extends it and overrides `doWork`.
//
// In TS you'd write (pseudocode):
// ```ts
// import { CoroutineWorker } from "androidx/work";
// ```
import androidx.work.CoroutineWorker

// What:     `import androidx.work.WorkerParameters` carries the input data WorkManager built for this run.
// Why:      the test cap `KEY_MAX_TRACKS` travels in it, beside the base constructor's needs.
//
// In TS you'd write (pseudocode):
// ```ts
// import { WorkerParameters } from "androidx/work";
// ```
import androidx.work.WorkerParameters

/** Logcat tag shared with the rest of the sweep code. */
private const val WORKER_TAG: String = "PeakSweep"

// What:     `class PeakSweepWorker(context, parameters) : CoroutineWorker(context, parameters)` declares WorkManager's
//           periodic charging sweep.
// Why:      WorkManager constructs it by name and calls `doWork`; the body stays in `BackgroundSweepRun` so host
//           tests can drive it with counted seams.
//
// In TS you'd write (pseudocode):
// ```ts
// class PeakSweepWorker extends CoroutineWorker {
//   constructor(context: Context, parameters: WorkerParameters) { super(context, parameters); }
//   override async doWork(): Promise<Result> { /* ... */ }
// }
// ```
/**
 * WorkManager worker of the periodic charging sweep; each run checks the media index mark before doing any work.
 */
class PeakSweepWorker(
    // What:     `context: Context` is the plain constructor parameter WorkManager supplies.
    // Why:      it is forwarded straight to the base class, which exposes `applicationContext`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // context: Context
    // ```
    context: Context,
    // What:     `parameters: WorkerParameters` is the plain constructor parameter holding the run's input data.
    // Why:      it is forwarded to the base class, which exposes `inputData`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // parameters: WorkerParameters
    // ```
    parameters: WorkerParameters,
) : CoroutineWorker(context, parameters) {
    // What:     `override suspend fun doWork(): Result` runs one periodic sweep attempt.
    // Why:      it reads the test track cap and delegates to `BackgroundSweepRun`, always reporting success so
    //           periodic scheduling keeps its next period without exponential backoff.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // override async doWork(): Promise<Result> {
    //   const limit = this.inputData.getInt(KEY_MAX_TRACKS, DEFAULT_MAX_TRACKS);
    //   const result = await new BackgroundSweepRun(this.applicationContext, limit, () => this.isStopped).run();
    //   Log.i(WORKER_TAG, `PeakSweepWorker result=${result} stopped=${this.isStopped}`);
    //   return Result.success();
    // }
    // ```
    /** Runs one periodic sweep attempt and reports success so periodic scheduling keeps its next period. */
    override suspend fun doWork(): Result {
        /** Track cap for this run; production leaves it unset, while a device test keeps one run short. */
        val limit: Int = inputData.getInt(KEY_MAX_TRACKS, DEFAULT_MAX_TRACKS)
        /** Outcome branch this run took, used only for the log line. */
        val result: BackgroundSweepResult = runFor(applicationContext, limit) { isStopped }.run()
        Log.i(WORKER_TAG, "PeakSweepWorker finished branch=$result stopped=$isStopped")
        return Result.success()
    }

    /** Constants shared with the instrumented worker test and the scheduler. */
    companion object {
        /** Input-data key capping how many tracks one test run processes. */
        internal const val KEY_MAX_TRACKS: String = "max_tracks"

        /** Default cap, which leaves production runs unbounded. */
        internal const val DEFAULT_MAX_TRACKS: Int = Int.MAX_VALUE

        // What:     a `var` holding a function: `(Context, Int, () -> Boolean) -> BackgroundSweepRun`.
        // Why:      WorkManager builds the worker itself, so a test can only change what the worker runs from here.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // static runFor: (context, limit, stopped) => BackgroundSweepRun;
        // ```
        /** Makes the run of one worker execution. */
        internal var runFor: (Context, Int, () -> Boolean) -> BackgroundSweepRun = ::productionRun

        /** The run the app makes. */
        private fun productionRun(context: Context, maxTracks: Int, stopped: () -> Boolean): BackgroundSweepRun =
            BackgroundSweepRun(context = context, maxTracks = maxTracks, stopped = stopped)

        /** Puts the app's own run back, after a test replaced it. */
        internal fun resetForTests() {
            runFor = ::productionRun
        }
    }
}
